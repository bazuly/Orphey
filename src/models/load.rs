use serde::{Deserialize, Serialize};

use crate::models::request::RequestDraft;

#[derive(Debug, Clone)]
pub struct LoadSpec {
    pub draft: RequestDraft,
    pub base_url: String,
    pub total_vu: usize,
    pub profile: LoadProfile,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoadProgress {
    pub total: u64,
    pub sent: u64,
    pub ok: u64,
    pub failed: u64,
    pub inflight: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LoadProfile {
    Fixed {
        concurrency: usize,
    },
    RampUp {
        start: usize,
        max: usize,
        ramp_ms: u64,
    },
    Spike {
        base: usize,
        spike: usize,
        at_ms: u64,
        for_ms: u64,
    },
    Pike {
        start: usize,
        max: usize,
        ramp_up_ms: u64,
        hold_ms: u64,
        ramp_down_ms: u64,
    },
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AuthKind {
    None,
    Bearer,
    Basic,
    ApiKey,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoadReport {
    pub profile: LoadProfile,
    pub auth: AuthKind,
    pub total_vu: u64,
    pub counted_ok: u64,
    pub counted_failed: u64,
    pub elapsed_ms: u64,
    pub rps: f64,
    pub min_ms: u64,
    pub avg_ms: u64,
    pub p95_ms: u64,
    pub p99_ms: u64,
    pub statuses: Vec<(u16, u64)>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Sample {
    pub status: Option<u16>,
    pub elapsed_ms: u64,
    pub error: Option<String>,
}
