use criterion::{black_box, criterion_group, criterion_main, Criterion};
use risk_scoring_benchmark::generator::{generate_declarations, GeneratorConfig};
use risk_scoring_benchmark::scorer::RiskScorer;

fn bench_single_score(c: &mut Criterion) {
    let config = GeneratorConfig {
        num_records: 1,
        anomaly_rate: 0.05,
        seed: Some(42),
    };
    let decls = generate_declarations(&config);
    let scorer = RiskScorer::with_defaults();

    c.bench_function("single_score", |b| {
        b.iter(|| scorer.score(black_box(&decls[0])))
    });
}

fn bench_batch_1k(c: &mut Criterion) {
    let config = GeneratorConfig {
        num_records: 1_000,
        anomaly_rate: 0.05,
        seed: Some(42),
    };
    let decls = generate_declarations(&config);
    let scorer = RiskScorer::with_defaults();

    c.bench_function("batch_1k", |b| {
        b.iter(|| scorer.score_batch(black_box(&decls)))
    });
}

fn bench_batch_10k(c: &mut Criterion) {
    let config = GeneratorConfig {
        num_records: 10_000,
        anomaly_rate: 0.05,
        seed: Some(42),
    };
    let decls = generate_declarations(&config);
    let scorer = RiskScorer::with_defaults();

    c.bench_function("batch_10k", |b| {
        b.iter(|| scorer.score_batch(black_box(&decls)))
    });
}

fn bench_batch_100k(c: &mut Criterion) {
    let config = GeneratorConfig {
        num_records: 100_000,
        anomaly_rate: 0.05,
        seed: Some(42),
    };
    let decls = generate_declarations(&config);
    let scorer = RiskScorer::with_defaults();

    c.bench_function("batch_100k", |b| {
        b.iter(|| scorer.score_batch(black_box(&decls)))
    });
}

criterion_group!(
    benches,
    bench_single_score,
    bench_batch_1k,
    bench_batch_10k,
    bench_batch_100k
);
criterion_main!(benches);
