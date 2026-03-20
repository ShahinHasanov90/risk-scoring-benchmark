use risk_scoring_benchmark::stats::*;

#[test]
fn test_online_stats_basic() {
    let mut stats = OnlineStats::new();
    for v in &[1.0, 2.0, 3.0, 4.0, 5.0] {
        stats.update(*v);
    }
    assert_eq!(stats.count(), 5);
    assert!((stats.mean() - 3.0).abs() < 1e-10);
    assert!((stats.variance() - 2.5).abs() < 1e-10);
    assert!((stats.min() - 1.0).abs() < 1e-10);
    assert!((stats.max() - 5.0).abs() < 1e-10);
}

#[test]
fn test_online_stats_single_value() {
    let mut stats = OnlineStats::new();
    stats.update(42.0);
    assert_eq!(stats.count(), 1);
    assert!((stats.mean() - 42.0).abs() < 1e-10);
    assert!((stats.variance() - 0.0).abs() < 1e-10);
}

#[test]
fn test_percentile_median() {
    let sorted = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let p50 = percentile(&sorted, 50.0);
    assert!((p50 - 3.0).abs() < 1e-10);
}

#[test]
fn test_percentile_extremes() {
    let sorted = vec![10.0, 20.0, 30.0, 40.0, 50.0];
    let p0 = percentile(&sorted, 0.0);
    let p100 = percentile(&sorted, 100.0);
    assert!((p0 - 10.0).abs() < 1e-10);
    assert!((p100 - 50.0).abs() < 1e-10);
}

#[test]
fn test_compute_percentiles_batch() {
    let mut values = vec![5.0, 1.0, 3.0, 2.0, 4.0, 10.0, 7.0, 8.0, 6.0, 9.0];
    let pcts = compute_percentiles(&mut values, &[50.0, 95.0, 99.0]);
    assert_eq!(pcts.len(), 3);
    // Median of 1..10 should be 5.5
    assert!((pcts[0] - 5.5).abs() < 1e-10);
    // p95 should be close to 9.55
    assert!(pcts[1] > 9.0);
    // p99 should be close to 10
    assert!(pcts[2] > 9.5);
}

#[test]
fn test_histogram_basic() {
    let mut hist = Histogram::new(0.0, 10.0, 5);
    for v in &[1.0, 2.0, 3.0, 5.0, 7.0, 9.0] {
        hist.record(*v);
    }
    assert_eq!(hist.total(), 6);
    assert_eq!(hist.buckets().len(), 5);
}

#[test]
fn test_histogram_out_of_range() {
    let mut hist = Histogram::new(0.0, 10.0, 5);
    hist.record(-1.0); // out of range
    hist.record(11.0); // out of range
    hist.record(5.0);  // in range
    assert_eq!(hist.total(), 1);
}

#[test]
fn test_histogram_entries() {
    let mut hist = Histogram::new(0.0, 10.0, 2);
    hist.record(2.0);
    hist.record(7.0);
    let entries = hist.entries();
    assert_eq!(entries.len(), 2);
    assert!((entries[0].0 - 0.0).abs() < 1e-10); // first bucket lo
    assert!((entries[0].1 - 5.0).abs() < 1e-10); // first bucket hi
    assert_eq!(entries[0].2, 1); // count
    assert_eq!(entries[1].2, 1); // count
}

#[test]
fn test_std_dev() {
    let mut stats = OnlineStats::new();
    for v in &[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0] {
        stats.update(*v);
    }
    // Sample std dev for this dataset is ~2.138
    assert!((stats.std_dev() - 2.138).abs() < 0.01);
}
