use orphey::models::request::SavedRequest;
use orphey::models::room::Room;
use serde::Serialize;
use tauri::State;
use uuid::Uuid;

use super::{err_str, AppState};

#[derive(Serialize)]
pub struct Bootstrap {
    pub rooms: Vec<Room>,
    pub requests: Vec<SavedRequest>,
    pub current_room_id: String,
    pub error: Option<String>,
}

#[tauri::command(rename_all = "snake_case")]
pub fn bootstrap(state: State<AppState>) -> Bootstrap {
    let backend = state.0.lock().expect("backend lock");
    let mut error = None;

    let rooms = match backend.list_rooms() {
        Ok(rooms) => rooms,
        Err(err) => {
            error = Some(err_str(err));
            Vec::new()
        }
    };

    let current_room_id = rooms
        .first()
        .map(|r| r.id.to_string())
        .unwrap_or_else(|| Uuid::nil().to_string());

    let room_uuid = rooms.first().map(|r| r.id).unwrap_or_else(Uuid::nil);
    let requests = match backend.list_requests(room_uuid) {
        Ok(requests) => requests,
        Err(err) => {
            if error.is_none() {
                error = Some(err_str(err));
            }
            Vec::new()
        }
    };

    Bootstrap {
        rooms,
        requests,
        current_room_id,
        error,
    }
}
