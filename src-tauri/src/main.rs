#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{path::PathBuf, sync::Mutex};
use tauri::{AppHandle, State, ipc::{Request, InvokeBody}};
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
fn main() {
    tauri::Builder::default().plugin(tauri_plugin_dialog::init()).manage(Destination(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![choose_save_path, save_recording])
        .run(tauri::generate_context!()).expect("M Capture failed to start");
}
