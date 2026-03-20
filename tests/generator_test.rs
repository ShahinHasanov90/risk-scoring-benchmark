use risk_scoring_benchmark::generator::*;

#[test]
fn test_generates_correct_count() {
    let config = GeneratorConfig {
        num_records: 500,
        anomaly_rate: 0.05,
        seed: Some(42),
    };
    let decls = generate_declarations(&config);
    assert_eq!(decls.len(), 500);
}

#[test]
fn test_deterministic_with_seed() {
    let config = GeneratorConfig {
        num_records: 100,
        anomaly_rate: 0.05,
        seed: Some(123),
    };
    let decls1 = generate_declarations(&config);
    let decls2 = generate_declarations(&config);

    for (a, b) in decls1.iter().zip(decls2.iter()) {
        assert_eq!(a.hs_code, b.hs_code);
        assert_eq!(a.origin_country, b.origin_country);
        assert_eq!(a.declared_value_usd, b.declared_value_usd);
    }
}

#[test]
fn test_ids_are_sequential() {
    let config = GeneratorConfig {
        num_records: 50,
        anomaly_rate: 0.0,
        seed: Some(1),
    };
    let decls = generate_declarations(&config);
    for (i, decl) in decls.iter().enumerate() {
        assert_eq!(decl.id, i as u64);
    }
}

#[test]
fn test_anomaly_rate_zero() {
    let config = GeneratorConfig {
        num_records: 1_000,
        anomaly_rate: 0.0,
        seed: Some(99),
    };
    let decls = generate_declarations(&config);
    let anomaly_count = decls.iter().filter(|d| d.is_anomaly).count();
    assert_eq!(anomaly_count, 0, "Zero anomaly rate should produce no anomalies");
}

#[test]
fn test_anomaly_rate_high() {
    let config = GeneratorConfig {
        num_records: 10_000,
        anomaly_rate: 0.5,
        seed: Some(77),
    };
    let decls = generate_declarations(&config);
    let anomaly_count = decls.iter().filter(|d| d.is_anomaly).count();
    // With 50% rate and 10K records, expect roughly 5000 +/- some variance
    assert!(
        anomaly_count > 4_000 && anomaly_count < 6_000,
        "Expected ~5000 anomalies, got {}",
        anomaly_count
    );
}

#[test]
fn test_hs_codes_are_valid() {
    let valid_codes = available_hs_codes();
    let config = GeneratorConfig {
        num_records: 500,
        anomaly_rate: 0.05,
        seed: Some(55),
    };
    let decls = generate_declarations(&config);
    for decl in &decls {
        assert!(
            valid_codes.contains(&decl.hs_code.as_str()),
            "Invalid HS code: {}",
            decl.hs_code
        );
    }
}

#[test]
fn test_values_are_positive() {
    let config = GeneratorConfig {
        num_records: 1_000,
        anomaly_rate: 0.1,
        seed: Some(33),
    };
    let decls = generate_declarations(&config);
    for decl in &decls {
        assert!(decl.declared_value_usd > 0.0, "Value must be positive");
        assert!(decl.weight_kg > 0.0, "Weight must be positive");
        assert!(decl.quantity > 0, "Quantity must be positive");
    }
}

#[test]
fn test_available_origins_not_empty() {
    let origins = available_origins();
    assert!(!origins.is_empty());
    assert!(origins.contains(&"CN"));
}

#[test]
fn test_available_destinations_not_empty() {
    let dests = available_destinations();
    assert!(!dests.is_empty());
    assert!(dests.contains(&"US"));
}
