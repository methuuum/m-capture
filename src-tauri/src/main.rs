#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod preview;
mod native_recorder;
use native_recorder::NativeRecorder;
// Monitor coordinates are obtained from the operating system, not from arbitrary capture rectangles.
type Display = (String, i32, i32, u32, u32, bool);
#[tauri::command]
fn list_displays(window: tauri::WebviewWindow) -> Result<Vec<Display>, String> {
    let primary = window.primary_monitor().map_err(|e| e.to_string())?;
    let mut displays: Vec<Display> = window.available_monitors().map_err(|e| e.to_string())?.iter().map(|m| {
        let pos = m.position(); let size = m.size();
        let is_primary = primary.as_ref().map(|p| p.position() == pos).unwrap_or(false);
        (m.name().map(|n| n.to_string()).unwrap_or_else(|| "Display".into()), pos.x, pos.y, size.width, size.height, is_primary)
    }).collect();
    displays.sort_by_key(|d| (!d.5, d.1, d.2));
    Ok(displays)
}
#[tauri::command]
async fn desktop_preview(window: tauri::WebviewWindow, x: i32, y: i32, cursor: bool) -> Result<String, String> {
    let display = list_displays(window)?.into_iter().find(|d| d.1 == x && d.2 == y).ok_or("Display disconnected")?;
    tauri::async_runtime::spawn_blocking(move || preview::capture(display.1, display.2, display.3, display.4, cursor)).await.map_err(|e| e.to_string())?
}
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Default)]
struct ExitGuard { unsaved: AtomicBool, prompting: AtomicBool }
#[tauri::command]
fn set_exit_guard(state: State<'_, ExitGuard>, unsaved: bool) {
    state.unsaved.store(unsaved, Ordering::SeqCst);
}
fn request_exit(app: &AppHandle) {
    let state = app.state::<ExitGuard>();
    if app.state::<NativeRecorder>().is_active() {
        if state.prompting.swap(true, Ordering::SeqCst) { return; }
        let handle = app.clone();
        app.dialog().message("Stop and save the active recording before exiting? The app will close after finalization.")
            .title("Exit M Capture?").buttons(tauri_plugin_dialog::MessageDialogButtons::OkCancel).show(move |yes| {
                if !yes { handle.state::<ExitGuard>().prompting.store(false, Ordering::SeqCst); return; }
                let _ = handle.state::<NativeRecorder>().send("stop");
                std::thread::spawn(move || {
                    while handle.state::<NativeRecorder>().is_active() { std::thread::sleep(std::time::Duration::from_millis(200)); }
                    if handle.state::<NativeRecorder>().saved() { handle.exit(0); } else { handle.state::<ExitGuard>().prompting.store(false, Ordering::SeqCst); }
                });
            });
        return;
    }
    if !state.unsaved.load(Ordering::SeqCst) { app.exit(0); return; }
    if state.prompting.swap(true, Ordering::SeqCst) { return; }
    let handle = app.clone();
    app.dialog().message("A recording is in progress or has not been saved. Exit and discard it? Choose Cancel to return and save your recording.")
        .title("Exit M Capture?").buttons(tauri_plugin_dialog::MessageDialogButtons::OkCancel)
        .show(move |yes| { handle.state::<ExitGuard>().prompting.store(false, Ordering::SeqCst); if yes { handle.exit(0); } });
}
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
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
        "restore" => { window.set_min_size(Some(tauri::LogicalSize::new(680.,520.))).map_err(|e| e.to_string())?; window.set_size(tauri::LogicalSize::new(940.,600.)).map_err(|e| e.to_string())?; window.set_always_on_top(false) },
        _ => return Err("Unknown window action".into())
    }; result.map_err(|e| e.to_string())
}
#[tauri::command]
fn quit_app(app: AppHandle) { request_exit(&app); }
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
 let exit = tauri::menu::MenuItem::with_id(app,"exit","Exit M Capture",true,None::<&str>)?;
 let menu = tauri::menu::Menu::with_items(app,&[&show,&exit])?;
 let mut tray = tauri::tray::TrayIconBuilder::new().menu(&menu).tooltip("M Capture").on_menu_event(|app,event| { if event.id().as_ref()=="show" { if let Some(w)=app.get_webview_window("main") { let _=w.show(); let _=w.unminimize(); let _=w.set_focus(); } } else if event.id().as_ref()=="exit" { request_exit(app); } });
 if let Some(icon)=app.default_window_icon() { tray=tray.icon(icon.clone()); }
 tray.build(app)?; Ok(())
 })();
 if let Err(e) = tray_result { eprintln!("Tray initialization failed: {e}"); }
 if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); }
 Ok(())
 }).on_window_event(|w,e| { if let tauri::WindowEvent::CloseRequested {api,..}=e {api.prevent_close(); request_exit(w.app_handle());} }).manage(ExitGuard::default()).manage(NativeRecorder::default())
        .invoke_handler(tauri::generate_handler![window_action, install_update, quit_app, open_recording, desktop_preview, list_displays, set_exit_guard, native_recorder::native_sources, native_recorder::native_start, native_recorder::native_status, native_recorder::native_control])
        .run(tauri::generate_context!()).expect("M Capture failed to start");
}
