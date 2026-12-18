use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use orphey::auth::{apply_auth, RequestAuth};
use orphey::backend::Backend;
use orphey::error::Error;
use orphey::models::load::{LoadProfile, LoadProgress, LoadReport};
use orphey::models::request::RequestDraft;
use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};

// use super::auth::{apply_auth, RequestAuth};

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
        report.auth = args.auth.kind();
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
