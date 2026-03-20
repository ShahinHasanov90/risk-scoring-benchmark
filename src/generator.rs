use chrono::NaiveDate;
use rand::prelude::*;
use rand::distributions::WeightedIndex;
use serde::{Deserialize, Serialize};

/// A synthetic customs trade declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Declaration {
    pub id: u64,
    pub hs_code: String,
    pub origin_country: String,
    pub dest_country: String,
    pub declared_value_usd: f64,
    pub weight_kg: f64,
    pub quantity: u32,
    pub importer_id: String,
    pub exporter_id: String,
    pub declaration_date: String,
    pub is_first_time_importer: bool,
    pub is_anomaly: bool,
}

/// Configuration for the synthetic data generator.
#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    pub num_records: usize,
    pub anomaly_rate: f64,
    pub seed: Option<u64>,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            num_records: 10_000,
            anomaly_rate: 0.05,
            seed: None,
        }
    }
}

/// HS code chapters with realistic distribution weights.
const HS_CHAPTERS: &[(&str, u32)] = &[
    ("8471", 15), // Computers
    ("8517", 12), // Telephones
    ("6110", 10), // Knitted garments
    ("2710", 8),  // Petroleum oils
    ("8703", 7),  // Motor vehicles
    ("0201", 6),  // Bovine meat
    ("3004", 6),  // Medicaments
    ("7208", 5),  // Flat-rolled iron
    ("9403", 5),  // Furniture
    ("6204", 4),  // Women's suits
    ("8528", 4),  // Monitors
    ("3901", 3),  // Polymers of ethylene
    ("2204", 3),  // Wine
    ("0805", 3),  // Citrus fruit
    ("4011", 3),  // Rubber tyres
    ("6109", 3),  // T-shirts
    ("8541", 3),  // Semiconductor devices
];

const ORIGIN_COUNTRIES: &[(&str, u32)] = &[
    ("CN", 25),
    ("DE", 10),
    ("US", 10),
    ("JP", 8),
    ("KR", 7),
    ("IN", 6),
    ("TR", 6),
    ("IT", 5),
    ("VN", 5),
    ("TH", 4),
    ("MY", 4),
    ("ID", 3),
    ("BR", 3),
    ("MX", 2),
    ("RU", 2),
];

const DEST_COUNTRIES: &[(&str, u32)] = &[
    ("US", 18),
    ("DE", 10),
    ("GB", 9),
    ("FR", 7),
    ("NL", 6),
    ("JP", 5),
    ("AE", 5),
    ("AU", 4),
    ("CA", 4),
    ("SG", 4),
    ("AZ", 4),
    ("IT", 4),
    ("ES", 4),
    ("BE", 3),
    ("SE", 3),
    ("PL", 3),
    ("CH", 3),
    ("KR", 2),
    ("NO", 2),
];

/// High-risk trade routes (origin, destination).
const HIGH_RISK_ROUTES: &[(&str, &str)] = &[
    ("CN", "US"),
    ("RU", "AE"),
    ("VN", "US"),
    ("CN", "GB"),
    ("IN", "AE"),
    ("MY", "NL"),
    ("TH", "DE"),
];

/// Typical value ranges per HS chapter (min_usd, max_usd, typical_weight_kg).
fn commodity_profile(hs_code: &str) -> (f64, f64, f64) {
    match hs_code {
        "8471" => (500.0, 50_000.0, 5.0),
        "8517" => (100.0, 20_000.0, 2.0),
        "6110" => (5.0, 200.0, 0.5),
        "2710" => (10_000.0, 500_000.0, 20_000.0),
        "8703" => (5_000.0, 80_000.0, 1_500.0),
        "0201" => (2_000.0, 100_000.0, 5_000.0),
        "3004" => (100.0, 50_000.0, 10.0),
        "7208" => (5_000.0, 200_000.0, 10_000.0),
        "9403" => (50.0, 5_000.0, 30.0),
        "6204" => (10.0, 500.0, 0.8),
        "8528" => (200.0, 10_000.0, 8.0),
        "3901" => (1_000.0, 100_000.0, 5_000.0),
        "2204" => (500.0, 50_000.0, 1_000.0),
        "0805" => (200.0, 30_000.0, 5_000.0),
        "4011" => (500.0, 30_000.0, 500.0),
        "6109" => (3.0, 100.0, 0.3),
        "8541" => (1_000.0, 200_000.0, 2.0),
        _ => (100.0, 10_000.0, 10.0),
    }
}

pub fn is_high_risk_route(origin: &str, dest: &str) -> bool {
    HIGH_RISK_ROUTES
        .iter()
        .any(|&(o, d)| o == origin && d == dest)
}

/// Generates a batch of synthetic declarations.
pub fn generate_declarations(config: &GeneratorConfig) -> Vec<Declaration> {
    let mut rng: Box<dyn RngCore> = match config.seed {
        Some(seed) => Box::new(StdRng::seed_from_u64(seed)),
        None => Box::new(thread_rng()),
    };

    let hs_weights: Vec<u32> = HS_CHAPTERS.iter().map(|(_, w)| *w).collect();
    let hs_dist = WeightedIndex::new(&hs_weights).unwrap();

    let origin_weights: Vec<u32> = ORIGIN_COUNTRIES.iter().map(|(_, w)| *w).collect();
    let origin_dist = WeightedIndex::new(&origin_weights).unwrap();

    let dest_weights: Vec<u32> = DEST_COUNTRIES.iter().map(|(_, w)| *w).collect();
    let dest_dist = WeightedIndex::new(&dest_weights).unwrap();

    let num_importers = (config.num_records / 20).max(10);
    let num_exporters = (config.num_records / 15).max(10);

    let mut declarations = Vec::with_capacity(config.num_records);

    for i in 0..config.num_records {
        let hs_code = HS_CHAPTERS[hs_dist.sample(&mut rng)].0.to_string();
        let origin = ORIGIN_COUNTRIES[origin_dist.sample(&mut rng)].0.to_string();
        let dest = DEST_COUNTRIES[dest_dist.sample(&mut rng)].0.to_string();

        let (min_val, max_val, typical_weight) = commodity_profile(&hs_code);
        let is_anomaly = rng.gen::<f64>() < config.anomaly_rate;

        let declared_value_usd = if is_anomaly {
            // Anomalies: undervaluation or overvaluation
            if rng.gen::<bool>() {
                min_val * rng.gen_range(0.01..0.3) // severe undervaluation
            } else {
                max_val * rng.gen_range(2.0..10.0) // severe overvaluation
            }
        } else {
            rng.gen_range(min_val..max_val)
        };

        let weight_kg = if is_anomaly && rng.gen::<f64>() < 0.4 {
            // Weight anomaly
            typical_weight * rng.gen_range(0.01..0.1)
        } else {
            let factor = rng.gen_range(0.5..2.0);
            typical_weight * factor * rng.gen_range(1..100) as f64
        };

        let quantity = rng.gen_range(1..10_000u32);
        let importer_idx = rng.gen_range(0..num_importers);
        let exporter_idx = rng.gen_range(0..num_exporters);
        let is_first_time = importer_idx > (num_importers * 85 / 100);

        let day_offset = rng.gen_range(0..365);
        let date = NaiveDate::from_ymd_opt(2024, 1, 1)
            .unwrap()
            .checked_add_signed(chrono::Duration::days(day_offset))
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(2024, 12, 31).unwrap());

        declarations.push(Declaration {
            id: i as u64,
            hs_code,
            origin_country: origin,
            dest_country: dest,
            declared_value_usd,
            weight_kg,
            quantity,
            importer_id: format!("IMP-{:06}", importer_idx),
            exporter_id: format!("EXP-{:06}", exporter_idx),
            declaration_date: date.format("%Y-%m-%d").to_string(),
            is_first_time_importer: is_first_time,
            is_anomaly,
        });
    }

    declarations
}

/// Returns the number of unique HS codes used by the generator.
pub fn available_hs_codes() -> Vec<&'static str> {
    HS_CHAPTERS.iter().map(|(code, _)| *code).collect()
}

/// Returns the list of origin countries.
pub fn available_origins() -> Vec<&'static str> {
    ORIGIN_COUNTRIES.iter().map(|(code, _)| *code).collect()
}

/// Returns the list of destination countries.
pub fn available_destinations() -> Vec<&'static str> {
    DEST_COUNTRIES.iter().map(|(code, _)| *code).collect()
}
