mod commands;

use std::sync::{atomic::AtomicBool, Arc};

use commands::AppState;
use orphey::backend::Backend;

use crate::commands::LoadStop;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let backend = Backend::open().expect("failed to open database");

    tauri::Builder::default()
        .manage(AppState(std::sync::Arc::new(std::sync::Mutex::new(
            backend,
        ))))
        .manage(LoadStop {
            stop: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::list_requests,
            commands::create_room,
            commands::delete_room,
            commands::set_room_base_url,
            commands::delete_request,
            commands::send_request,
            commands::run_load,
            commands::stop_load,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
