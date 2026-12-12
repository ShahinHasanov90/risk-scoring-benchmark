# Risk Scoring Benchmark

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Criterion](https://img.shields.io/badge/bench-Criterion-blue.svg)](https://github.com/bheisler/criterion.rs)
[![License](https://img.shields.io/badge/license-Apache%202.0-green.svg)](LICENSE)

## Overview

Performance benchmarking framework for customs risk scoring engines. Measures throughput, latency percentiles (p50/p95/p99), memory usage, and scaling characteristics. Generates synthetic trade declaration workloads and produces detailed benchmark reports.

## Features

- **Synthetic Workload Generation** -- Configurable distributions with anomaly injection, realistic HS codes, countries, and trade values
- **Reference Risk Scorer** -- Rule-based scoring engine covering price deviation, weight anomaly, first-time entity detection, and route risk assessment
- **Comprehensive Benchmarking** -- Throughput tests, latency profiling, a memory footprint estimate (`size_of`-based: inline struct sizes, heap allocations not counted), and scaling analysis from 1K to 1M records
- **Workload Profiles** -- Burst, steady-state, ramp-up, and mixed workload patterns
- **Statistical Analysis** -- Online mean/variance computation, percentile estimation, and histogram generation
- **Report Generation** -- Markdown and JSON output with latency percentiles, throughput metrics, and comparison tables

## Quick Start

```bash
# Build the project
make build

# Run all tests
make test

# Run criterion benchmarks
make bench

# Generate a benchmark report
make report

# Run via CLI
cargo run -- --workload steady --records 10000 --format markdown
```

## CLI Usage

```
risk-scoring-benchmark [OPTIONS]

OPTIONS:
    -w, --workload <PROFILE>    Workload profile: burst, steady, ramp-up, mixed [default: steady]
    -n, --records <COUNT>       Number of records to generate [default: 10000]
    -f, --format <FORMAT>       Report format: markdown, json [default: markdown]
    -o, --output <FILE>         Output file path [default: stdout]
    -a, --anomaly-rate <RATE>   Anomaly injection rate 0.0-1.0 [default: 0.05]
    -s, --seed <SEED>           Random seed for reproducibility
```

## Project Structure

```
src/
  main.rs         -- CLI entry point
  generator.rs    -- Synthetic declaration generator
  scorer.rs       -- Reference risk scoring engine
  benchmark.rs    -- Benchmark runner (throughput, latency, scaling)
  report.rs       -- Report generator (Markdown/JSON)
  workload.rs     -- Workload profile definitions
  stats.rs        -- Statistical utilities
benches/
  scoring_bench.rs -- Criterion micro-benchmarks
tests/
  generator_test.rs -- Generator validation tests
  scorer_test.rs    -- Scorer correctness tests
  stats_test.rs     -- Statistics accuracy tests
```

## Benchmark Results

Results not yet reproduced. Earlier figures in this section were removed because they had no recorded hardware, compiler or run details and could not be re-measured.

To measure on your machine:

```bash
cargo bench                       # Criterion micro-benchmarks (benches/scoring_bench.rs)
make report                       # CLI report: steady workload, 10K records
```

Numbers will be published here once measured, together with the hardware (CPU model, cores), Rust version, build profile, input size and number of runs.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
