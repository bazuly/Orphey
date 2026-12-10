pub mod commands;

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
            commands::bootstrap::bootstrap,
            commands::requests::list_requests,
            commands::rooms::create_room,
            commands::rooms::delete_room,
            commands::rooms::set_room_base_url,
            commands::requests::delete_request,
            commands::requests::send_request,
            commands::load::run_load,
            commands::load::stop_load,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
