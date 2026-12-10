pub mod auth;
pub mod bootstrap;
pub mod load;
pub mod requests;
pub mod rooms;

use std::sync::{Arc, Mutex};

use orphey::backend::Backend;
use orphey::error::Error;
use uuid::Uuid;

pub use load::LoadStop;

pub struct AppState(pub Arc<Mutex<Backend>>);

pub(crate) fn parse_uuid(raw: &str, label: &str) -> Result<Uuid, String> {
    Uuid::parse_str(raw).map_err(|err| format!("{label}: {err}"))
}

pub(crate) fn err_str(err: Error) -> String {
    err.to_string()
}
