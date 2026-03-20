mod benchmark;
mod generator;
mod report;
mod scorer;
mod stats;
mod workload;

use clap::Parser;
use std::fs;

use benchmark::run_all_benchmarks;
use report::{generate_report, ReportFormat};
use workload::WorkloadProfile;

#[derive(Parser, Debug)]
#[command(
    name = "risk-scoring-benchmark",
    about = "Performance benchmarking toolkit for customs risk scoring engines"
)]
struct Cli {
    /// Workload profile: burst, steady, ramp-up, mixed
    #[arg(short = 'w', long = "workload", default_value = "steady")]
    workload: String,

    /// Number of records to generate
    #[arg(short = 'n', long = "records", default_value_t = 10_000)]
    records: usize,

    /// Report format: markdown, json
    #[arg(short = 'f', long = "format", default_value = "markdown")]
    format: String,

    /// Output file path (default: stdout)
    #[arg(short = 'o', long = "output")]
    output: Option<String>,

    /// Anomaly injection rate 0.0-1.0
    #[arg(short = 'a', long = "anomaly-rate", default_value_t = 0.05)]
    anomaly_rate: f64,

    /// Random seed for reproducibility
    #[arg(short = 's', long = "seed")]
    seed: Option<u64>,
}

fn main() {
    let cli = Cli::parse();

    let profile = WorkloadProfile::from_str_loose(&cli.workload);
    let format = ReportFormat::from_str_loose(&cli.format);

    eprintln!(
        "Running {} benchmark with {} records (anomaly rate: {:.1}%)...",
        profile,
        cli.records,
        cli.anomaly_rate * 100.0
    );

    let results = run_all_benchmarks(profile, cli.records, cli.anomaly_rate, cli.seed);
    let report = generate_report(&results, format);

    match cli.output {
        Some(path) => {
            fs::write(&path, &report).expect("Failed to write report file");
            eprintln!("Report written to {}", path);
        }
        None => {
            println!("{}", report);
        }
    }
}
