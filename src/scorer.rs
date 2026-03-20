use serde::{Deserialize, Serialize};

use crate::generator::{is_high_risk_route, Declaration};

/// Risk score result for a single declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskScore {
    pub declaration_id: u64,
    pub total_score: f64,
    pub price_deviation_score: f64,
    pub weight_anomaly_score: f64,
    pub first_time_entity_score: f64,
    pub route_risk_score: f64,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskLevel::Low => write!(f, "Low"),
            RiskLevel::Medium => write!(f, "Medium"),
            RiskLevel::High => write!(f, "High"),
            RiskLevel::Critical => write!(f, "Critical"),
        }
    }
}

/// Scorer configuration with tunable weights.
#[derive(Debug, Clone)]
pub struct ScorerConfig {
    pub price_weight: f64,
    pub weight_anomaly_weight: f64,
    pub first_time_weight: f64,
    pub route_risk_weight: f64,
    pub high_threshold: f64,
    pub critical_threshold: f64,
    pub medium_threshold: f64,
}

impl Default for ScorerConfig {
    fn default() -> Self {
        Self {
            price_weight: 0.35,
            weight_anomaly_weight: 0.25,
            first_time_weight: 0.15,
            route_risk_weight: 0.25,
            high_threshold: 0.7,
            critical_threshold: 0.9,
            medium_threshold: 0.4,
        }
    }
}

/// Reference risk scoring engine.
pub struct RiskScorer {
    config: ScorerConfig,
}

impl RiskScorer {
    pub fn new(config: ScorerConfig) -> Self {
        Self { config }
    }

    pub fn with_defaults() -> Self {
        Self::new(ScorerConfig::default())
    }

    /// Score a single declaration.
    pub fn score(&self, decl: &Declaration) -> RiskScore {
        let price_score = self.price_deviation_score(decl);
        let weight_score = self.weight_anomaly_score(decl);
        let first_time_score = self.first_time_entity_score(decl);
        let route_score = self.route_risk_score(decl);

        let total = price_score * self.config.price_weight
            + weight_score * self.config.weight_anomaly_weight
            + first_time_score * self.config.first_time_weight
            + route_score * self.config.route_risk_weight;

        let total = total.clamp(0.0, 1.0);

        let risk_level = if total >= self.config.critical_threshold {
            RiskLevel::Critical
        } else if total >= self.config.high_threshold {
            RiskLevel::High
        } else if total >= self.config.medium_threshold {
            RiskLevel::Medium
        } else {
            RiskLevel::Low
        };

        RiskScore {
            declaration_id: decl.id,
            total_score: total,
            price_deviation_score: price_score,
            weight_anomaly_score: weight_score,
            first_time_entity_score: first_time_score,
            route_risk_score: route_score,
            risk_level,
        }
    }

    /// Score a batch of declarations.
    pub fn score_batch(&self, declarations: &[Declaration]) -> Vec<RiskScore> {
        declarations.iter().map(|d| self.score(d)).collect()
    }

    /// Price deviation scoring.
    ///
    /// Computes how far the declared value per kg deviates from the expected
    /// range for the commodity. Returns a score in [0.0, 1.0].
    fn price_deviation_score(&self, decl: &Declaration) -> f64 {
        let value_per_kg = if decl.weight_kg > 0.0 {
            decl.declared_value_usd / decl.weight_kg
        } else {
            return 1.0; // missing weight is suspicious
        };

        let (expected_low, expected_high) = expected_price_per_kg(&decl.hs_code);

        if value_per_kg < expected_low {
            let deviation = (expected_low - value_per_kg) / expected_low;
            (deviation * 2.0).min(1.0)
        } else if value_per_kg > expected_high {
            let deviation = (value_per_kg - expected_high) / expected_high;
            (deviation * 1.5).min(1.0)
        } else {
            0.0
        }
    }

    /// Weight anomaly scoring.
    ///
    /// Flags declarations where weight-to-quantity ratio is unusual.
    fn weight_anomaly_score(&self, decl: &Declaration) -> f64 {
        if decl.quantity == 0 {
            return 0.8;
        }

        let weight_per_unit = decl.weight_kg / decl.quantity as f64;

        // Very light or very heavy per unit is suspicious
        if weight_per_unit < 0.001 {
            0.9
        } else if weight_per_unit > 10_000.0 {
            0.7
        } else if weight_per_unit < 0.01 {
            0.5
        } else if weight_per_unit > 5_000.0 {
            0.4
        } else {
            0.0
        }
    }

    /// First-time entity scoring.
    fn first_time_entity_score(&self, decl: &Declaration) -> f64 {
        if decl.is_first_time_importer {
            0.6
        } else {
            0.0
        }
    }

    /// Route risk scoring.
    fn route_risk_score(&self, decl: &Declaration) -> f64 {
        if is_high_risk_route(&decl.origin_country, &decl.dest_country) {
            0.7
        } else {
            0.0
        }
    }
}

/// Expected price-per-kg ranges for commodity chapters.
fn expected_price_per_kg(hs_code: &str) -> (f64, f64) {
    match hs_code {
        "8471" => (50.0, 5_000.0),   // Computers
        "8517" => (30.0, 8_000.0),   // Telephones
        "6110" => (5.0, 200.0),      // Knitted garments
        "2710" => (0.3, 2.0),        // Petroleum
        "8703" => (2.0, 30.0),       // Motor vehicles
        "0201" => (2.0, 20.0),       // Bovine meat
        "3004" => (10.0, 5_000.0),   // Medicaments
        "7208" => (0.3, 3.0),        // Flat-rolled iron
        "9403" => (1.0, 100.0),      // Furniture
        "6204" => (5.0, 300.0),      // Women's suits
        "8528" => (15.0, 500.0),     // Monitors
        "3901" => (0.5, 5.0),        // Polymers
        "2204" => (1.0, 50.0),       // Wine
        "0805" => (0.2, 3.0),        // Citrus fruit
        "4011" => (1.0, 30.0),       // Rubber tyres
        "6109" => (5.0, 200.0),      // T-shirts
        "8541" => (100.0, 50_000.0), // Semiconductors
        _ => (1.0, 1_000.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_declaration() -> Declaration {
        Declaration {
            id: 1,
            hs_code: "8471".to_string(),
            origin_country: "CN".to_string(),
            dest_country: "US".to_string(),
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
    fn test_normal_declaration_low_risk() {
        let scorer = RiskScorer::with_defaults();
        let decl = make_declaration();
        let result = scorer.score(&decl);
        assert!(result.total_score < 0.7, "Normal declaration should not be high risk");
    }
}
