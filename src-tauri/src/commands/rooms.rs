use orphey::models::room::Room;
use serde::Deserialize;
use tauri::State;

use super::{err_str, parse_uuid, AppState};

#[derive(Deserialize)]
pub struct CreateRoomArgs {
    pub name: String,
    pub base_url: String,
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_room(state: State<AppState>, args: CreateRoomArgs) -> Result<Room, String> {
    let backend = state.0.lock().expect("backend lock");
    backend
        .create_room(args.name, args.base_url)
        .map_err(err_str)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_room(state: State<AppState>, room_id: String) -> Result<(), String> {
    let backend = state.0.lock().expect("backend lock");
    let id = parse_uuid(&room_id, "room_id")?;
    backend.delete_room(id).map_err(err_str)
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_room_base_url(
    state: State<AppState>,
    room_id: String,
    base_url: String,
) -> Result<(), String> {
    let backend = state.0.lock().expect("backend lock");
    let id = parse_uuid(&room_id, "room_id")?;
    backend.set_room_base_url(id, base_url).map_err(err_str)
}
