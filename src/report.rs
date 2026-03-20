use crate::benchmark::BenchmarkResults;
use serde_json;
use tabled::{Table, Tabled};

#[derive(Tabled)]
struct MetricRow {
    #[tabled(rename = "Metric")]
    metric: String,
    #[tabled(rename = "Value")]
    value: String,
}

#[derive(Tabled)]
struct ScalingRow {
    #[tabled(rename = "Records")]
    records: String,
    #[tabled(rename = "Elapsed (s)")]
    elapsed: String,
    #[tabled(rename = "Throughput (ops/s)")]
    throughput: String,
}

/// Output format for the report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReportFormat {
    Markdown,
    Json,
}

impl ReportFormat {
    pub fn from_str_loose(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => Self::Json,
            _ => Self::Markdown,
        }
    }
}

/// Generate a benchmark report in the requested format.
pub fn generate_report(results: &BenchmarkResults, format: ReportFormat) -> String {
    match format {
        ReportFormat::Markdown => generate_markdown(results),
        ReportFormat::Json => generate_json(results),
    }
}

fn generate_markdown(results: &BenchmarkResults) -> String {
    let mut out = String::new();

    out.push_str("# Risk Scoring Benchmark Report\n\n");
    out.push_str(&format!(
        "**Workload Profile:** {}  \n",
        results.workload_profile
    ));
    out.push_str(&format!(
        "**Total Records:** {}  \n",
        format_number(results.total_records)
    ));
    out.push_str(&format!(
        "**Anomaly Rate:** {:.1}%  \n\n",
        results.anomaly_rate * 100.0
    ));

    // Throughput table
    out.push_str("## Throughput\n\n");
    let throughput_rows = vec![
        MetricRow {
            metric: "Records Processed".to_string(),
            value: format_number(results.throughput.records),
        },
        MetricRow {
            metric: "Elapsed Time".to_string(),
            value: format!("{:.4} s", results.throughput.elapsed_secs),
        },
        MetricRow {
            metric: "Throughput".to_string(),
            value: format!("{:.0} ops/s", results.throughput.throughput_ops_per_sec),
        },
    ];
    out.push_str(&Table::new(throughput_rows).to_string());
    out.push_str("\n\n");

    // Latency table
    out.push_str("## Latency\n\n");
    let latency_rows = vec![
        MetricRow {
            metric: "p50".to_string(),
            value: format!("{:.2} us", results.latency.p50_us),
        },
        MetricRow {
            metric: "p95".to_string(),
            value: format!("{:.2} us", results.latency.p95_us),
        },
        MetricRow {
            metric: "p99".to_string(),
            value: format!("{:.2} us", results.latency.p99_us),
        },
        MetricRow {
            metric: "Mean".to_string(),
            value: format!("{:.2} us", results.latency.mean_us),
        },
        MetricRow {
            metric: "Min".to_string(),
            value: format!("{:.2} us", results.latency.min_us),
        },
        MetricRow {
            metric: "Max".to_string(),
            value: format!("{:.2} us", results.latency.max_us),
        },
    ];
    out.push_str(&Table::new(latency_rows).to_string());
    out.push_str("\n\n");

    // Memory table
    out.push_str("## Memory Usage\n\n");
    let memory_rows = vec![
        MetricRow {
            metric: "Declarations".to_string(),
            value: format_bytes(results.memory.declarations_bytes),
        },
        MetricRow {
            metric: "Scores".to_string(),
            value: format_bytes(results.memory.scores_bytes),
        },
        MetricRow {
            metric: "Per Record".to_string(),
            value: format!("{} B", results.memory.bytes_per_record),
        },
    ];
    out.push_str(&Table::new(memory_rows).to_string());
    out.push_str("\n\n");

    // Scaling table
    out.push_str("## Scaling Characteristics\n\n");
    let scaling_rows: Vec<ScalingRow> = results
        .scaling
        .points
        .iter()
        .map(|p| ScalingRow {
            records: format_number(p.records),
            elapsed: format!("{:.4}", p.elapsed_secs),
            throughput: format!("{:.0}", p.throughput_ops_per_sec),
        })
        .collect();
    out.push_str(&Table::new(scaling_rows).to_string());
    out.push('\n');

    out
}

fn generate_json(results: &BenchmarkResults) -> String {
    serde_json::to_string_pretty(results).unwrap_or_else(|e| format!("{{\"error\": \"{}\"}}", e))
}

fn format_number(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn format_bytes(bytes: usize) -> String {
    if bytes >= 1_073_741_824 {
        format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
    } else if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1_024 {
        format!("{:.1} KB", bytes as f64 / 1_024.0)
    } else {
        format!("{} B", bytes)
    }
}
