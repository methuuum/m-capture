#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{path::PathBuf, sync::Mutex};
mod preview;
#[tauri::command]
async fn desktop_preview() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(preview::capture).await.map_err(|e| e.to_string())?
}
use tauri::{AppHandle, Manager, State, ipc::{Request, InvokeBody}};
use tauri_plugin_dialog::DialogExt;
struct Destination(Mutex<Option<PathBuf>>);
#[tauri::command]
async fn choose_save_path(app: AppHandle, state: State<'_, Destination>, name: String) -> Result<Option<String>, String> {
    let picked = app.dialog().file().set_file_name(name).blocking_save_file();
    let path = match picked { Some(p) => Some(p.into_path().map_err(|e| e.to_string())?), None => None };
    *state.0.lock().map_err(|e| e.to_string())? = path.clone();
    Ok(path.map(|p| p.to_string_lossy().into_owned()))
}
#[tauri::command]
fn save_recording(request: Request<'_>, state: State<'_, Destination>) -> Result<(), String> {
    let bytes = match request.body() { InvokeBody::Raw(b) => b, _ => return Err("Expected binary recording".into()) };
    let path = state.0.lock().map_err(|e| e.to_string())?.take().ok_or("Choose a save location first")?;
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<String, String> {
    use tauri_plugin_updater::UpdaterExt;
    if option_env!("UPDATER_PUBLIC_KEY").unwrap_or("").is_empty() { return Err("Signed updater not configured. Download the installer from GitHub Releases.".into()); }
    let updater = app.updater().map_err(|e| e.to_string())?;
    if let Some(update) = updater.check().await.map_err(|e| e.to_string())? {
        update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
        Ok("Update installed".into())
    } else { Ok("Already up to date".into()) }
}
#[tauri::command]
fn window_action(window: tauri::WebviewWindow, action: String) -> Result<(), String> {
    let result = match action.as_str() {
        "compact" => { window.unmaximize().map_err(|e| e.to_string())?; window.set_min_size(Some(tauri::LogicalSize::new(340., 180.))).map_err(|e| e.to_string())?; window.set_size(tauri::LogicalSize::new(440., 230.)).map_err(|e| e.to_string())?; window.set_always_on_top(true) },
        "restore" => { window.set_min_size(Some(tauri::LogicalSize::new(680.,480.))).map_err(|e| e.to_string())?; window.set_size(tauri::LogicalSize::new(940.,600.)).map_err(|e| e.to_string())?; window.set_always_on_top(false) },
        _ => return Err("Unknown window action".into())
    }; result.map_err(|e| e.to_string())
}
#[tauri::command]
fn quit_app(app: AppHandle) { app.exit(0); }
#[tauri::command]
fn open_recording(path: String) -> Result<(),String> {
 let p=std::path::Path::new(&path);
 if !p.is_file() || !matches!(p.extension().and_then(|e| e.to_str()),Some("mp4"|"webm")) {return Err("Recording not found".into());}
 std::process::Command::new("explorer.exe").arg(p).spawn().map_err(|e|e.to_string())?; Ok(())
}
fn main() {
    let mut builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());
    if !option_env!("UPDATER_PUBLIC_KEY").unwrap_or("").is_empty() { builder = builder.plugin(tauri_plugin_updater::Builder::new().build()); }
    builder.setup(|app| {
 let tray_result = (|| -> tauri::Result<()> {
 let show = tauri::menu::MenuItem::with_id(app,"show","Open M Capture",true,None::<&str>)?;
 let menu = tauri::menu::Menu::with_items(app,&[&show])?;
 let mut tray = tauri::tray::TrayIconBuilder::new().menu(&menu).tooltip("M Capture").on_menu_event(|app,event| { if event.id().as_ref()=="show" { if let Some(w)=app.get_webview_window("main") { let _=w.show(); let _=w.unminimize(); let _=w.set_focus(); } } });
 if let Some(icon)=app.default_window_icon() { tray=tray.icon(icon.clone()); }
 tray.build(app)?; Ok(())
 })();
 if let Err(e) = tray_result { eprintln!("Tray initialization failed: {e}"); }
 if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); }
 Ok(())
 }).on_window_event(|w,e| { if let tauri::WindowEvent::CloseRequested {api,..}=e {api.prevent_close(); let _=w.minimize();} }).manage(Destination(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![choose_save_path, save_recording, window_action, install_update, quit_app, open_recording, desktop_preview])
        .run(tauri::generate_context!()).expect("M Capture failed to start");
}
