use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, Mutex};

use tokio::task::JoinSet;
use tokio::time::Instant;

use crate::error::Error;
use crate::load::utils::{window_worker_loop, Counters};
use crate::models::load::{LoadSpec, Sample};

pub(super) async fn run(
    spec: &LoadSpec,
    client: &reqwest::Client,
    total_vu: usize,
    base: usize,
    spike: usize,
    at_ms: u64,
    for_ms: u64,
    counters: Arc<Counters>,
    stop: Arc<AtomicBool>,
) -> Result<Vec<Sample>, Error> {
    let spike = spike.clamp(1, 50);
    let base = base.clamp(1, spike);
    let at_ms = at_ms.min(60_000);
    let until_ms = at_ms.saturating_add(for_ms.min(60_000));

    let next = Arc::new(AtomicUsize::new(0));
    let done = Arc::new(AtomicBool::new(false));
    let samples = Arc::new(Mutex::new(Vec::with_capacity(total_vu)));
    let started = Instant::now();
    let mut tasks = JoinSet::new();

    for index in 0..spike {
        let (from_ms, until) = if index < base {
            (0, None)
        } else {
            (at_ms, Some(until_ms))
        };
        tasks.spawn(window_worker_loop(
            from_ms,
            until,
            total_vu,
            spec.draft.clone(),
            spec.base_url.clone(),
            client.clone(),
            next.clone(),
            done.clone(),
            samples.clone(),
            started,
            counters.clone(),
            stop.clone(),
        ));
    }

    while tasks.join_next().await.is_some() {}
    let ready = samples.lock().expect("lock error").clone();
    Ok(ready)
}
