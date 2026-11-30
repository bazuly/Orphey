use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Arc;
use std::time::Duration;

use crate::error::Error;

use crate::load::fixed::{self};
use crate::load::ramp_up::{self};
use crate::load::utils::{summarize, Counters};
use crate::load::{peak, spike};
use crate::models::load::{LoadProfile, LoadProgress, LoadReport, LoadSpec};

use crate::repository::http::{self};

pub async fn run(
    spec: LoadSpec,
    on_progress: Arc<dyn Fn(LoadProgress) + Send + Sync>,
    stop: Arc<AtomicBool>,
) -> Result<LoadReport, Error> {
    let total_vu = spec.total_vu.clamp(1, 2000);
    let started = tokio::time::Instant::now();
    let counters: Arc<Counters> = Arc::new(Counters {
        sent: AtomicU64::new(0),
        ok: AtomicU64::new(0),
        failed: AtomicU64::new(0),
        inflight: AtomicU64::new(0),
    });

    let tick_counters = counters.clone();
    let tick = on_progress.clone();
    let ticker = StopTicker(tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(200));
        loop {
            interval.tick().await;
            tick(tick_counters.snapshot(total_vu as u64));
        }
    }));

    let client = http::create_client()?;
    let samples = match spec.profile.clone() {
        LoadProfile::Fixed { .. } => {
            fixed::run(&spec, &client, total_vu, counters.clone(), stop.clone()).await?
        }
        LoadProfile::RampUp {
            start,
            max,
            ramp_ms,
        } => {
            ramp_up::run(
                &spec,
                &client,
                total_vu,
                start,
                max,
                ramp_ms,
                counters.clone(),
                stop.clone(),
            )
            .await?
        }
        LoadProfile::Spike {
            base,
            spike,
            at_ms,
            for_ms,
        } => {
            spike::run(
                &spec,
                &client,
                total_vu,
                base,
                spike,
                at_ms,
                for_ms,
                counters.clone(),
                stop.clone(),
            )
            .await?
        }
        LoadProfile::Pike {
            start,
            max,
            ramp_up_ms,
            hold_ms,
            ramp_down_ms,
        } => {
            peak::run(
                &spec,
                &client,
                total_vu,
                start,
                max,
                ramp_up_ms,
                hold_ms,
                ramp_down_ms,
                counters.clone(),
                stop.clone(),
            )
            .await?
        }
    };
    ticker.abort();
    on_progress(counters.snapshot(total_vu as u64));
    let elapsed_ms = started.elapsed().as_millis() as u64;
    Ok(summarize(samples, elapsed_ms, spec.profile))
}

struct StopTicker(tokio::task::JoinHandle<()>);

impl StopTicker {
    fn abort(&self) {
        self.0.abort();
    }
}

// drop ticker, if app went wrong somwhere
// if ? appears for example, while create client::reqwest
impl Drop for StopTicker {
    fn drop(&mut self) {
        self.0.abort();
    }
}
