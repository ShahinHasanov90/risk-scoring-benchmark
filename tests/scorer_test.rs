use risk_scoring_benchmark::generator::Declaration;
use risk_scoring_benchmark::scorer::{RiskLevel, RiskScorer, ScorerConfig};

fn make_normal_declaration() -> Declaration {
    Declaration {
        id: 1,
        hs_code: "8471".to_string(),
        origin_country: "DE".to_string(),
        dest_country: "FR".to_string(),
        declared_value_usd: 10_000.0,
        weight_kg: 50.0,
        quantity: 10,
        importer_id: "IMP-000001".to_string(),
        exporter_id: "EXP-000001".to_string(),
        declaration_date: "2024-06-15".to_string(),
        is_first_time_importer: false,
        is_anomaly: false,
    }
}

#[test]
fn test_normal_declaration_scores_low() {
    let scorer = RiskScorer::with_defaults();
    let decl = make_normal_declaration();
    let result = scorer.score(&decl);
    assert_eq!(result.risk_level, RiskLevel::Low);
    assert!(result.total_score < 0.4);
}

#[test]
fn test_undervalued_declaration_scores_high() {
    let scorer = RiskScorer::with_defaults();
    let mut decl = make_normal_declaration();
    decl.declared_value_usd = 1.0; // extremely undervalued
    let result = scorer.score(&decl);
    assert!(
        result.price_deviation_score > 0.5,
        "Undervalued declaration should have high price deviation score"
    );
}

#[test]
fn test_first_time_importer_adds_risk() {
    let scorer = RiskScorer::with_defaults();
    let mut decl = make_normal_declaration();
    decl.is_first_time_importer = true;
    let result = scorer.score(&decl);
    assert!(
        result.first_time_entity_score > 0.0,
        "First-time importer should contribute to risk"
    );
}

#[test]
fn test_high_risk_route_adds_risk() {
    let scorer = RiskScorer::with_defaults();
    let mut decl = make_normal_declaration();
    decl.origin_country = "CN".to_string();
    decl.dest_country = "US".to_string();
    let result = scorer.score(&decl);
    assert!(
        result.route_risk_score > 0.0,
        "CN->US route should be flagged as risky"
    );
}

#[test]
fn test_weight_anomaly_very_light() {
    let scorer = RiskScorer::with_defaults();
    let mut decl = make_normal_declaration();
    decl.weight_kg = 0.001;
    decl.quantity = 1000;
    let result = scorer.score(&decl);
    assert!(
        result.weight_anomaly_score > 0.0,
        "Very light per-unit weight should flag anomaly"
    );
}

#[test]
fn test_batch_scoring_count() {
    let scorer = RiskScorer::with_defaults();
    let decls: Vec<Declaration> = (0..100)
        .map(|i| {
            let mut d = make_normal_declaration();
            d.id = i;
            d
        })
        .collect();
    let scores = scorer.score_batch(&decls);
    assert_eq!(scores.len(), 100);
}

#[test]
fn test_score_is_bounded() {
    let scorer = RiskScorer::with_defaults();
    let config = risk_scoring_benchmark::generator::GeneratorConfig {
        num_records: 1_000,
        anomaly_rate: 0.3,
        seed: Some(42),
    };
    let decls = risk_scoring_benchmark::generator::generate_declarations(&config);
    let scores = scorer.score_batch(&decls);
    for s in &scores {
        assert!(s.total_score >= 0.0 && s.total_score <= 1.0,
            "Score {} out of bounds", s.total_score);
    }
}

#[test]
fn test_custom_config_weights() {
    let config = ScorerConfig {
        price_weight: 1.0,
        weight_anomaly_weight: 0.0,
        first_time_weight: 0.0,
        route_risk_weight: 0.0,
        high_threshold: 0.7,
        critical_threshold: 0.9,
        medium_threshold: 0.4,
    };
    let scorer = RiskScorer::new(config);
    let mut decl = make_normal_declaration();
    decl.is_first_time_importer = true;
    decl.origin_country = "CN".to_string();
    decl.dest_country = "US".to_string();
    let result = scorer.score(&decl);
    // With only price weight, first-time and route should not affect total
    assert_eq!(result.first_time_entity_score, 0.6);
    assert!(result.route_risk_score > 0.0);
    // But total should only reflect price deviation
    assert!(
        (result.total_score - result.price_deviation_score).abs() < 0.001,
        "With only price weight, total should equal price deviation score"
    );
}
