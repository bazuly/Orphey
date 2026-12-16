use std::sync::atomic::AtomicU64;

use orphey::load::utils::{note, percentile, summarize, window, Counters};
use orphey::models::load::{AuthKind, LoadProfile, Sample};

fn counters(_inflight: u64) -> Counters {
    Counters {
        sent: AtomicU64::new(0),
        ok: AtomicU64::new(0),
        failed: AtomicU64::new(0),
        inflight: AtomicU64::new(0),
    }
}

fn sample(status: Option<u16>, elapsed_ms: u64, error: Option<&str>) -> Sample {
    Sample {
        status,
        elapsed_ms,
        error: error.map(str::to_string),
    }
}

#[test]
fn percentile_picks_the_rounded_index() {
    assert_eq!(percentile(&[], 0.95), 0);

    let sorted = [10, 20, 30, 40, 50];
    assert_eq!(percentile(&sorted, 0.0), 10);
    assert_eq!(percentile(&sorted, 0.5), 30);
    assert_eq!(percentile(&sorted, 0.95), 50);
    assert_eq!(percentile(&sorted, 1.0), 50);
}

#[test]
fn note_counts_success_and_failure() {
    let counters = counters(4);
    note(&counters, &sample(Some(200), 10, None));
    note(&counters, &sample(Some(299), 10, None));
    note(&counters, &sample(Some(300), 10, None));
    note(&counters, &sample(None, 10, Some("Timeout error")));

    let progress = counters.snapshot(4);
    assert_eq!(progress.sent, 4);
    assert_eq!(progress.ok, 2);
    assert_eq!(progress.failed, 2);
}

#[test]
fn summarize_builds_the_report_from_samples() {
    let samples = vec![
        sample(Some(200), 10, None),
        sample(Some(201), 30, None),
        sample(Some(500), 20, Some("boom")),
        sample(None, 40, Some("boom")),
        sample(None, 50, Some("other")),
    ];

    let report = summarize(samples, 2_000, LoadProfile::Fixed { concurrency: 1 });

    assert_eq!(report.auth, AuthKind::None);
    assert_eq!(report.total_vu, 5);
    assert_eq!(report.counted_ok, 2);
    assert_eq!(report.counted_failed, 3);
    assert_eq!(report.elapsed_ms, 2_000);
    assert_eq!(report.rps, 2.5);
    assert_eq!(report.min_ms, 10);
    assert_eq!(report.avg_ms, 30);
    assert_eq!(report.p95_ms, 50);
    assert_eq!(report.p99_ms, 50);
    assert_eq!(report.statuses, vec![(200, 1), (201, 1), (500, 1)]);
    assert_eq!(report.errors, vec!["boom".to_string(), "other".to_string()]);
}

#[test]
fn summarize_keeps_the_first_eight_distinct_errors() {
    let samples: Vec<_> = (0..9)
        .map(|index| sample(None, 1, Some(&format!("err-{index}"))))
        .collect();

    let report = summarize(samples, 1_000, LoadProfile::Fixed { concurrency: 1 });

    assert_eq!(report.errors.len(), 8);
    assert_eq!(report.errors[0], "err-0");
    assert_eq!(report.errors[7], "err-7");
    assert_eq!(report.counted_failed, 9);
}

#[test]
fn summarize_of_no_samples_is_zero() {
    let report = summarize(vec![], 0, LoadProfile::Fixed { concurrency: 1 });

    assert_eq!(report.total_vu, 0);
    assert_eq!(report.counted_ok, 0);
    assert_eq!(report.counted_failed, 0);
    assert_eq!(report.rps, 0.0);
    assert_eq!(report.min_ms, 0);
    assert_eq!(report.avg_ms, 0);
    assert_eq!(report.p95_ms, 0);
    assert_eq!(report.auth, AuthKind::None);
    assert!(report.statuses.is_empty());
    assert!(report.errors.is_empty());
}

#[test]
fn window_schedules_a_user_inside_the_peak() {
    assert_eq!(window(0, 2, 6, 1_000, 2_000, 1_000), (0, None));
    assert_eq!(window(4, 4, 4, 1_000, 2_000, 1_000), (0, None));

    assert_eq!(window(2, 2, 6, 1_000, 2_000, 1_000), (0, Some(4_000)));
    assert_eq!(window(4, 2, 6, 1_000, 2_000, 1_000), (500, Some(3_500)));
    assert_eq!(window(6, 2, 6, 1_000, 2_000, 1_000), (1_000, Some(3_000)));
}
