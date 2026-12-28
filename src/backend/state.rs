use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use tokio::runtime::Runtime;
use uuid::Uuid;

use crate::error::Error;
use crate::load::service::run;
use crate::models::load::{LoadProfile, LoadProgress, LoadReport, LoadSpec};
use crate::models::request::{RequestDraft, ResponseSnapshot, SavedRequest};
use crate::models::room::Room;
use crate::repository::db;
use crate::repository::http;
use crate::repository::requests::RequestRepository;
use crate::repository::rooms::RoomRepository;
use crate::service::requests::RequestService;
use crate::service::rooms::RoomService;
use crate::utils::create_client;

pub struct Backend {
    pub rooms_svc: RoomService,
    pub requests_svc: RequestService,
    rt: Runtime,
    http_client: reqwest::Client,
}

impl Backend {
    pub fn open() -> Result<Self, Error> {
        let conn = db::open()?;
        let rooms_svc = RoomService::new(Some(RoomRepository::new(conn.clone())));
        let requests_svc = RequestService::new(Some(RequestRepository::new(conn)));

        let rt = Runtime::new().map_err(|err| Error::Network(err.to_string()))?;
        let http_client = create_client()?;

        Ok(Self {
            rooms_svc,
            requests_svc,
            rt,
            http_client,
        })
    }

    pub fn http_client(&self) -> reqwest::Client {
        self.http_client.clone()
    }

    pub fn list_rooms(&self) -> Result<Vec<Room>, Error> {
        self.rooms_svc.list()
    }

    pub fn list_requests(&self, room_id: Uuid) -> Result<Vec<SavedRequest>, Error> {
        self.requests_svc.list(room_id)
    }

    pub fn create_room(&self, name: String, base_url: String) -> Result<Room, Error> {
        self.rooms_svc.create(name, base_url)
    }

    pub fn delete_room(&self, id: Uuid) -> Result<(), Error> {
        self.rooms_svc.delete(id)
    }

    pub fn set_room_base_url(&self, room_id: Uuid, base_url: String) -> Result<(), Error> {
        self.rooms_svc.set_base_url(room_id, base_url)
    }

    pub fn delete_request(&self, id: Uuid) -> Result<(), Error> {
        self.requests_svc.delete(id)
    }

    pub fn send_http(
        &self,
        draft: RequestDraft,
        base_url: &str,
    ) -> Result<ResponseSnapshot, Error> {
        self.rt
            .block_on(http::send(&self.http_client, draft, base_url))
    }

    pub fn save_exchange(
        &self,
        room_id: Uuid,
        selected_id: Option<Uuid>,
        name: &str,
        draft: RequestDraft,
        snapshot: ResponseSnapshot,
    ) -> Result<SavedRequest, Error> {
        let current = self.requests_svc.list(room_id)?;
        self.requests_svc
            .create(room_id, selected_id, name, draft, snapshot, &current)
    }

    pub fn run_load(
        draft: RequestDraft,
        base_url: &str,
        total_vu: usize,
        profile: LoadProfile,
        on_progress: std::sync::Arc<dyn Fn(LoadProgress) + Send + Sync>,
        stop: Arc<AtomicBool>,
    ) -> Result<LoadReport, Error> {
        let rt: Runtime = Runtime::new().map_err(|err| Error::Network(err.to_string()))?;
        rt.block_on(run(
            LoadSpec {
                draft,
                base_url: base_url.to_string(),
                total_vu,
                profile,
            },
            on_progress,
            stop,
        ))
    }
}
