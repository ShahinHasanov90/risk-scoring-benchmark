use std::time::Instant;

use crate::generator::{generate_declarations, Declaration, GeneratorConfig};
use crate::scorer::RiskScorer;
use crate::stats::{compute_percentiles, OnlineStats};
use crate::workload::{generate_workload, WorkloadBatch, WorkloadProfile};
use serde::Serialize;

/// Results from a throughput benchmark.
#[derive(Debug, Clone, Serialize)]
pub struct ThroughputResult {
    pub records: usize,
    pub elapsed_secs: f64,
    pub throughput_ops_per_sec: f64,
}

/// Results from a latency benchmark.
#[derive(Debug, Clone, Serialize)]
pub struct LatencyResult {
    pub records: usize,
    pub p50_us: f64,
    pub p95_us: f64,
    pub p99_us: f64,
    pub mean_us: f64,
    pub min_us: f64,
    pub max_us: f64,
}

/// Results from a memory profiling benchmark.
#[derive(Debug, Clone, Serialize)]
pub struct MemoryResult {
    pub records: usize,
    pub declarations_bytes: usize,
    pub scores_bytes: usize,
    pub bytes_per_record: usize,
}

/// Results from a scaling benchmark.
#[derive(Debug, Clone, Serialize)]
pub struct ScalingResult {
    pub points: Vec<ScalingPoint>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScalingPoint {
    pub records: usize,
    pub elapsed_secs: f64,
    pub throughput_ops_per_sec: f64,
}

/// Combined benchmark results.
#[derive(Debug, Clone, Serialize)]
pub struct BenchmarkResults {
    pub throughput: ThroughputResult,
    pub latency: LatencyResult,
    pub memory: MemoryResult,
    pub scaling: ScalingResult,
    pub workload_profile: String,
    pub total_records: usize,
    pub anomaly_rate: f64,
}

/// Run the throughput benchmark: score N declarations and measure wall-clock time.
pub fn run_throughput_test(declarations: &[Declaration], scorer: &RiskScorer) -> ThroughputResult {
    let start = Instant::now();
    let _scores = scorer.score_batch(declarations);
    let elapsed = start.elapsed();

    let secs = elapsed.as_secs_f64();
    ThroughputResult {
        records: declarations.len(),
        elapsed_secs: secs,
        throughput_ops_per_sec: declarations.len() as f64 / secs,
    }
}

/// Run the latency benchmark: score each declaration individually and collect timings.
pub fn run_latency_test(declarations: &[Declaration], scorer: &RiskScorer) -> LatencyResult {
    let mut latencies_us = Vec::with_capacity(declarations.len());
    let mut stats = OnlineStats::new();

    for decl in declarations {
        let start = Instant::now();
        let _score = scorer.score(decl);
        let elapsed_us = start.elapsed().as_nanos() as f64 / 1_000.0;
        latencies_us.push(elapsed_us);
        stats.update(elapsed_us);
    }

    let pcts = compute_percentiles(&mut latencies_us, &[50.0, 95.0, 99.0]);

    LatencyResult {
        records: declarations.len(),
        p50_us: pcts[0],
        p95_us: pcts[1],
        p99_us: pcts[2],
        mean_us: stats.mean(),
        min_us: stats.min(),
        max_us: stats.max(),
    }
}

/// Run the memory profiling benchmark: estimate memory footprint.
pub fn run_memory_test(declarations: &[Declaration], scorer: &RiskScorer) -> MemoryResult {
    let decl_size = std::mem::size_of::<Declaration>() * declarations.len();
    let scores = scorer.score_batch(declarations);
    let score_size = std::mem::size_of_val(scores.as_slice());

    let bytes_per_record = if declarations.is_empty() {
        0
    } else {
        (decl_size + score_size) / declarations.len()
    };

    MemoryResult {
        records: declarations.len(),
        declarations_bytes: decl_size,
        scores_bytes: score_size,
        bytes_per_record,
    }
}

/// Run the scaling benchmark: measure throughput at 1K, 10K, 100K, 1M records.
pub fn run_scaling_test(anomaly_rate: f64, seed: Option<u64>) -> ScalingResult {
    let sizes = [1_000, 10_000, 100_000, 1_000_000];
    let scorer = RiskScorer::with_defaults();
    let mut points = Vec::new();

    for &n in &sizes {
        let config = GeneratorConfig {
            num_records: n,
            anomaly_rate,
            seed,
        };
        let decls = generate_declarations(&config);

        let start = Instant::now();
        let _scores = scorer.score_batch(&decls);
        let elapsed = start.elapsed().as_secs_f64();

        points.push(ScalingPoint {
            records: n,
            elapsed_secs: elapsed,
            throughput_ops_per_sec: n as f64 / elapsed,
        });
    }

    ScalingResult { points }
}

/// Run all benchmarks with the specified workload profile.
pub fn run_all_benchmarks(
    profile: WorkloadProfile,
    total_records: usize,
    anomaly_rate: f64,
    seed: Option<u64>,
) -> BenchmarkResults {
    let scorer = RiskScorer::with_defaults();
    let batches: Vec<WorkloadBatch> =
        generate_workload(profile, total_records, anomaly_rate, seed);

    // Flatten all batches for throughput/latency/memory tests
    let all_declarations: Vec<Declaration> = batches
        .into_iter()
        .flat_map(|b| b.declarations)
        .collect();

    let throughput = run_throughput_test(&all_declarations, &scorer);
    let latency = run_latency_test(&all_declarations, &scorer);
    let memory = run_memory_test(&all_declarations, &scorer);
    let scaling = run_scaling_test(anomaly_rate, seed);

    BenchmarkResults {
        throughput,
        latency,
        memory,
        scaling,
        workload_profile: profile.to_string(),
        total_records,
        anomaly_rate,
    }
}
