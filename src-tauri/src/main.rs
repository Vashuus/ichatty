#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                match ichatty::app::start_server().await {
                    Ok(url) => {
                        if let Some(window) = handle.get_webview_window("main") {
                            let _ = window.navigate(url.parse().expect("valid server url"));
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to start IChatty server: {e}");
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
