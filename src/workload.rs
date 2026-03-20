use crate::generator::{generate_declarations, Declaration, GeneratorConfig};
use serde::{Deserialize, Serialize};

/// Workload profile type.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum WorkloadProfile {
    /// All records at once -- simulates peak load.
    Burst,
    /// Even distribution over time slices.
    Steady,
    /// Gradually increasing batch sizes.
    RampUp,
    /// Mix of burst and steady segments.
    Mixed,
}

impl std::fmt::Display for WorkloadProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkloadProfile::Burst => write!(f, "Burst"),
            WorkloadProfile::Steady => write!(f, "Steady"),
            WorkloadProfile::RampUp => write!(f, "Ramp-Up"),
            WorkloadProfile::Mixed => write!(f, "Mixed"),
        }
    }
}

impl WorkloadProfile {
    pub fn from_str_loose(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "burst" => Self::Burst,
            "steady" => Self::Steady,
            "ramp-up" | "rampup" | "ramp_up" => Self::RampUp,
            "mixed" => Self::Mixed,
            _ => Self::Steady,
        }
    }
}

/// A workload batch with metadata.
#[derive(Debug, Clone)]
pub struct WorkloadBatch {
    pub batch_index: usize,
    pub declarations: Vec<Declaration>,
    pub label: String,
}

/// Generates workload batches according to the given profile.
pub fn generate_workload(
    profile: WorkloadProfile,
    total_records: usize,
    anomaly_rate: f64,
    seed: Option<u64>,
) -> Vec<WorkloadBatch> {
    let config = GeneratorConfig {
        num_records: total_records,
        anomaly_rate,
        seed,
    };

    let all_declarations = generate_declarations(&config);

    match profile {
        WorkloadProfile::Burst => burst_workload(all_declarations),
        WorkloadProfile::Steady => steady_workload(all_declarations),
        WorkloadProfile::RampUp => ramp_up_workload(all_declarations),
        WorkloadProfile::Mixed => mixed_workload(all_declarations),
    }
}

fn burst_workload(declarations: Vec<Declaration>) -> Vec<WorkloadBatch> {
    vec![WorkloadBatch {
        batch_index: 0,
        declarations,
        label: "burst-full".to_string(),
    }]
}

fn steady_workload(declarations: Vec<Declaration>) -> Vec<WorkloadBatch> {
    let num_batches = 10;
    let batch_size = declarations.len() / num_batches;
    let mut batches = Vec::new();

    for (i, chunk) in declarations.chunks(batch_size).enumerate() {
        batches.push(WorkloadBatch {
            batch_index: i,
            declarations: chunk.to_vec(),
            label: format!("steady-{}", i),
        });
    }

    batches
}

fn ramp_up_workload(declarations: Vec<Declaration>) -> Vec<WorkloadBatch> {
    let total = declarations.len();
    // Batch sizes: 1%, 2%, 5%, 10%, 20%, 30%, 32% of total
    let percentages = [1, 2, 5, 10, 20, 30, 32];
    let mut batches = Vec::new();
    let mut offset = 0;

    for (i, pct) in percentages.iter().enumerate() {
        let size = (total * pct / 100).max(1);
        let end = (offset + size).min(total);
        if offset >= total {
            break;
        }
        batches.push(WorkloadBatch {
            batch_index: i,
            declarations: declarations[offset..end].to_vec(),
            label: format!("ramp-{}pct", pct),
        });
        offset = end;
    }

    // Remaining records in a final batch
    if offset < total {
        batches.push(WorkloadBatch {
            batch_index: batches.len(),
            declarations: declarations[offset..].to_vec(),
            label: "ramp-remainder".to_string(),
        });
    }

    batches
}

fn mixed_workload(declarations: Vec<Declaration>) -> Vec<WorkloadBatch> {
    let total = declarations.len();
    let mut batches = Vec::new();
    let mut offset = 0;

    // Steady phase: 4 equal batches of 10% each
    for i in 0..4 {
        let size = total / 10;
        let end = (offset + size).min(total);
        if offset >= total {
            break;
        }
        batches.push(WorkloadBatch {
            batch_index: i,
            declarations: declarations[offset..end].to_vec(),
            label: format!("mixed-steady-{}", i),
        });
        offset = end;
    }

    // Burst phase: 40% at once
    {
        let size = total * 40 / 100;
        let end = (offset + size).min(total);
        if offset < total {
            batches.push(WorkloadBatch {
                batch_index: batches.len(),
                declarations: declarations[offset..end].to_vec(),
                label: "mixed-burst".to_string(),
            });
            offset = end;
        }
    }

    // Trailing steady: remainder
    if offset < total {
        batches.push(WorkloadBatch {
            batch_index: batches.len(),
            declarations: declarations[offset..].to_vec(),
            label: "mixed-tail".to_string(),
        });
    }

    batches
}

/// Returns the total number of declarations across all batches.
pub fn workload_total(batches: &[WorkloadBatch]) -> usize {
    batches.iter().map(|b| b.declarations.len()).sum()
}
