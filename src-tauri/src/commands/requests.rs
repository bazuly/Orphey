use orphey::{
    models::request::{RequestDraft, ResponseSnapshot, SavedRequest},
    repository::http,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::{err_str, parse_uuid, AppState};
use orphey::auth::{apply_auth, RequestAuth};

#[tauri::command(rename_all = "snake_case")]
pub fn list_requests(state: State<AppState>, room_id: String) -> Result<Vec<SavedRequest>, String> {
    let backend = state.0.lock().expect("backend lock");
    let id = parse_uuid(&room_id, "room_id")?;
    backend.list_requests(id).map_err(err_str)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_request(state: State<AppState>, request_id: String) -> Result<(), String> {
    let backend = state.0.lock().expect("backend lock");
    let id = parse_uuid(&request_id, "request_id")?;
    backend.delete_request(id).map_err(err_str)
}

#[derive(Deserialize)]
pub struct SendRequestArgs {
    pub room_id: String,
    pub selected_id: Option<String>,
    pub name: String,
    pub base_url: String,
    pub draft: RequestDraft,
    pub auth: RequestAuth,
}

#[derive(Serialize)]
pub struct SendRequestResult {
    pub saved: SavedRequest,
    pub snapshot: ResponseSnapshot,
}

#[tauri::command(rename_all = "snake_case")]
pub async fn send_request(
    // Tauri передаёт
    // сюда временную ссылку на AppState, которая гарантированно жива,
    // пока выполняется этот вызов команды
    state: State<'_, AppState>,
    args: SendRequestArgs,
) -> Result<SendRequestResult, String> {
    let room_id = parse_uuid(&args.room_id, "room_id")?;
    let selected_id = match &args.selected_id {
        Some(raw) => Some(parse_uuid(raw, "selected_id")?),
        None => None,
    };
    // Сначала короткий лок, клон клиента, лок отпускается.
    // Потом HTTP. Потом снова лок только для сохранения.
    let client = {
        let backend = state.0.lock().expect("backend lock");
        backend.http_client()
    };

    // сначала отправляем запрос, до лока
    let snapshot = http::send(
        &client,
        apply_auth(args.draft.clone(), &args.auth),
        &args.base_url,
    )
    .await
    .map_err(err_str)?;

    // потом лочим поток, чтобы лок не ждал завершения запроса
    let backend = state.0.lock().expect("backend lock");
    let saved = backend
        .save_exchange(
            room_id,
            selected_id,
            &args.name,
            args.draft,
            snapshot.clone(),
        )
        .map_err(err_str)?;

    Ok(SendRequestResult { saved, snapshot })
}
