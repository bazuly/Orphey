use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use orphey::backend::Backend;
use orphey::error::Error;
use orphey::models::load::{AuthKind, LoadProfile, LoadProgress, LoadReport};
use orphey::models::request::{RequestDraft, ResponseSnapshot, SavedRequest};
use orphey::models::room::Room;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

// TODO все поделить сделать один орекстратор в commands.rs

// auth block
#[derive(Deserialize, Clone)]
#[serde(tag = "scheme", rename_all = "lowercase")]
pub enum RequestAuth {
    None,
    Bearer { token: String },
}

pub fn apply_auth(mut draft: RequestDraft, auth: &RequestAuth) -> RequestDraft {
    let RequestAuth::Bearer { token } = auth else {
        return draft;
    };
    let token = token.trim();
    let token = token
        .strip_prefix("Bearer ")
        .or_else(|| token.strip_prefix("bearer "))
        .unwrap_or(token)
        .trim();
    if token.is_empty() {
        return draft;
    }
    let has_auth = draft
        .headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("authorization"));
    if has_auth {
        return draft;
    }
    draft
        .headers
        .push(("Authorization".into(), format!("Bearer {token}")));
    draft
}

pub struct AppState(pub Arc<Mutex<Backend>>);

fn parse_uuid(raw: &str, label: &str) -> Result<Uuid, String> {
    Uuid::parse_str(raw).map_err(|err| format!("{label}: {err}"))
}

fn err_str(err: Error) -> String {
    err.to_string()
}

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

#[tauri::command(rename_all = "snake_case")]
pub fn list_requests(state: State<AppState>, room_id: String) -> Result<Vec<SavedRequest>, String> {
    let backend = state.0.lock().expect("backend lock");
    let id = parse_uuid(&room_id, "room_id")?;
    backend.list_requests(id).map_err(err_str)
}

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
pub fn send_request(
    state: State<AppState>,
    args: SendRequestArgs,
) -> Result<SendRequestResult, String> {
    let backend = state.0.lock().expect("backend lock");
    let room_id = parse_uuid(&args.room_id, "room_id")?;
    let selected_id = match &args.selected_id {
        Some(raw) => Some(parse_uuid(raw, "selected_id")?),
        None => None,
    };

    let snapshot = backend
        .send_http(apply_auth(args.draft.clone(), &args.auth), &args.base_url)
        .map_err(err_str)?;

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

#[derive(Deserialize)]
pub struct LoadArgs {
    pub base_url: String,
    pub total_vu: usize,
    pub profile: LoadProfile,
    pub draft: RequestDraft,
    pub auth: RequestAuth,
}

pub struct LoadStop {
    pub stop: Arc<AtomicBool>,
    pub running: Arc<AtomicBool>,
}

struct Release {
    stop: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
}
impl Drop for Release {
    fn drop(&mut self) {
        self.stop.store(false, Ordering::Relaxed);
        self.running.store(false, Ordering::Relaxed);
    }
}

#[tauri::command(rename_all = "snake_case")]
pub async fn run_load(
    app: AppHandle,
    load: State<'_, LoadStop>,
    args: LoadArgs,
) -> Result<LoadReport, String> {
    if load.running.swap(true, Ordering::Relaxed) {
        return Err("A load test is already running".into());
    }
    let on_progress = Arc::new(move |progress: LoadProgress| {
        let _ = app.emit("load-progress", progress);
    });
    let stop = Arc::clone(&load.stop);
    let running = Arc::clone(&load.running);

    let report = tauri::async_runtime::spawn_blocking(move || -> Result<LoadReport, Error> {
        let _release = Release {
            stop: Arc::clone(&stop),
            running,
        };
        let mut report = Backend::run_load(
            apply_auth(args.draft, &args.auth),
            &args.base_url,
            args.total_vu,
            args.profile,
            on_progress,
            stop,
        )?;
        report.auth = match &args.auth {
            RequestAuth::None => AuthKind::None,
            RequestAuth::Bearer { .. } => AuthKind::Bearer,
        };
        Ok(report)
    })
    .await
    .map_err(|err| err.to_string())?;
    report.map_err(|err| err.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn stop_load(load: State<LoadStop>) {
    load.stop.store(true, Ordering::Relaxed);
}
