use serde_json::{json, Value};
use std::{io::{BufRead, BufReader, Write}, path::PathBuf, process::{ChildStdin, Command, Stdio}, sync::{Arc, Mutex}};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
#[cfg(windows)] use std::os::windows::process::CommandExt;

#[derive(Default)]
pub struct NativeRecorder(Mutex<Option<Session>>);
struct Session { input: ChildStdin, status: Arc<Mutex<Value>> }
fn helper(app: &AppHandle) -> Result<PathBuf,String> {
    let p=app.path().resource_dir().map_err(|e|e.to_string())?.join("native-bin").join("M-Capture-Recorder.exe");
    if !p.is_file() { return Err("Native recorder helper missing. Reinstall the Windows build.".into()); }
    Ok(p)
}
fn command(app:&AppHandle)->Result<Command,String>{
    let mut c=Command::new(helper(app)?);
    #[cfg(windows)] c.creation_flags(0x08000000); // CREATE_NO_WINDOW, not an OS capture-indicator override.
    Ok(c)
}
fn active(v:&Value)->bool { matches!(v["state"].as_str(),Some("starting"|"recording"|"paused"|"finishing")) }
impl NativeRecorder {
    pub fn is_active(&self)->bool { self.0.lock().ok().and_then(|s|s.as_ref().map(|s|s.status.lock().map(|v|active(&v)).unwrap_or(false))).unwrap_or(false) }
    pub fn saved(&self)->bool { self.0.lock().ok().and_then(|s|s.as_ref().map(|s|s.status.lock().map(|v|v["state"]=="saved").unwrap_or(false))).unwrap_or(false) }
    pub fn send(&self,line:&str)->Result<(),String>{
        let mut slot=self.0.lock().map_err(|e|e.to_string())?;
        let s=slot.as_mut().ok_or("No recording is active")?;
        if !s.status.lock().map_err(|e|e.to_string()).map(|v|active(&v))? {return Err("Recording has already ended".into());}
        writeln!(s.input,"{line}").and_then(|_|s.input.flush()).map_err(|e|e.to_string())
    }
}
#[tauri::command]
pub async fn native_sources(app:AppHandle)->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(move||{
        let out=command(&app)?.arg("sources").output().map_err(|e|e.to_string())?;
        let v:Value=serde_json::from_slice(&out.stdout).map_err(|_|format!("Native source detection failed ({}). Install the x64 Visual C++ runtime if needed.",out.status))?;
        if !out.status.success(){return Err(v["message"].as_str().unwrap_or("Source detection failed").into());} Ok(v)
    }).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn native_start(app:AppHandle,state:State<'_,NativeRecorder>,kind:String,id:String,quality:u32,fps:u32,cursor:bool,mic:bool,audio:bool,mic_gain:u32,audio_gain:u32)->Result<bool,String>{
    if state.is_active(){return Err("Recording already active".into());}
    if !matches!(kind.as_str(),"display"|"window")|| ![720,1080,1440,2160].contains(&quality)||![30,60].contains(&fps)||mic_gain>200||audio_gain>100{return Err("Invalid capture configuration".into());}
    let name=format!("M-Capture-{}.mp4",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs());
    let p=app.dialog().file().add_filter("MP4 video",&["mp4"]).set_file_name(name).blocking_save_file();
    let Some(p)=p else{return Ok(false)}; let mut path=p.into_path().map_err(|e|e.to_string())?;
    if path.extension().is_none(){path.set_extension("mp4");}
    if !path.extension().and_then(|e|e.to_str()).map(|e|e.eq_ignore_ascii_case("mp4")).unwrap_or(false){return Err("Choose an .mp4 file".into());}
    let mut slot=state.0.lock().map_err(|e|e.to_string())?;
    if slot.as_ref().map(|s|s.status.lock().map(|v|active(&v)).unwrap_or(false)).unwrap_or(false){return Err("Recording already active".into());}
    let mut child=command(&app)?.arg("record").arg(kind).arg(id).arg(&path).arg(quality.to_string()).arg(fps.to_string()).arg(if cursor{"1"}else{"0"}).arg(if mic{"1"}else{"0"}).arg(if audio{"1"}else{"0"}).arg(mic_gain.to_string()).arg(audio_gain.to_string()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e|e.to_string())?;
    let input=child.stdin.take().ok_or("Native recorder stdin unavailable")?;
    let output=child.stdout.take().ok_or("Native recorder stdout unavailable")?;
    let status=Arc::new(Mutex::new(json!({"state":"starting"})));
    let events=status.clone();
    std::thread::spawn(move||{
        for line in BufReader::new(output).lines().map_while(Result::ok){
            if let Ok(v)=serde_json::from_str::<Value>(&line){
                if let Ok(mut last)=events.lock(){if v["state"]=="warning" {last["warning"]=v["message"].clone();}else if v["state"]=="meters" { last["mic"]=v["mic"].clone(); last["audio"]=v["audio"].clone(); }else if v["state"].is_string(){*last=v;}}
            }
        }
        let exit=child.wait();
        if let Ok(mut last)=events.lock(){if active(&last){*last=json!({"state":"error","message":format!("Native recorder ended unexpectedly ({exit:?}). Check the destination for a partial MP4 and verify Windows media / VC++ dependencies.")});}}
    });
    *slot=Some(Session{input,status});Ok(true)
}
#[tauri::command]
pub fn native_status(state:State<'_,NativeRecorder>)->Value{
    state.0.lock().ok().and_then(|s|s.as_ref().and_then(|s|s.status.lock().ok().map(|v|v.clone()))).unwrap_or(json!({"state":"idle"}))
}
#[tauri::command]
pub fn native_control(state:State<'_,NativeRecorder>,action:String,mic_gain:Option<u32>,audio_gain:Option<u32>)->Result<(),String>{
    match action.as_str(){"pause"|"resume"|"stop"=>state.send(&action),"gain"=>{let m=mic_gain.unwrap_or(100);let a=audio_gain.unwrap_or(100);if m>200||a>100{return Err("Invalid gain".into());}state.send(&format!("gain {m} {a}"))},_=>Err("Unknown recorder action".into())}
}
