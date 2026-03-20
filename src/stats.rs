use serde::Serialize;

/// Online statistics accumulator using Welford's algorithm.
#[derive(Debug, Clone, Serialize)]
pub struct OnlineStats {
    count: u64,
    mean: f64,
    m2: f64,
    min: f64,
    max: f64,
}

impl OnlineStats {
    pub fn new() -> Self {
        Self {
            count: 0,
            mean: 0.0,
            m2: 0.0,
            min: f64::MAX,
            max: f64::MIN,
        }
    }

    pub fn update(&mut self, value: f64) {
        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / self.count as f64;
        let delta2 = value - self.mean;
        self.m2 += delta * delta2;

        if value < self.min {
            self.min = value;
        }
        if value > self.max {
            self.max = value;
        }
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn mean(&self) -> f64 {
        self.mean
    }

    pub fn variance(&self) -> f64 {
        if self.count < 2 {
            0.0
        } else {
            self.m2 / (self.count - 1) as f64
        }
    }

    pub fn std_dev(&self) -> f64 {
        self.variance().sqrt()
    }

    pub fn min(&self) -> f64 {
        self.min
    }

    pub fn max(&self) -> f64 {
        self.max
    }
}

impl Default for OnlineStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Histogram with fixed-width buckets.
#[derive(Debug, Clone, Serialize)]
pub struct Histogram {
    buckets: Vec<u64>,
    min: f64,
    max: f64,
    bucket_width: f64,
}

impl Histogram {
    pub fn new(min: f64, max: f64, num_buckets: usize) -> Self {
        assert!(max > min, "max must be greater than min");
        assert!(num_buckets > 0, "must have at least one bucket");
        let bucket_width = (max - min) / num_buckets as f64;
        Self {
            buckets: vec![0; num_buckets],
            min,
            max,
            bucket_width,
        }
    }

    pub fn record(&mut self, value: f64) {
        if value < self.min || value > self.max {
            return;
        }
        let idx = ((value - self.min) / self.bucket_width) as usize;
        let idx = idx.min(self.buckets.len() - 1);
        self.buckets[idx] += 1;
    }

    pub fn buckets(&self) -> &[u64] {
        &self.buckets
    }

    pub fn bucket_width(&self) -> f64 {
        self.bucket_width
    }

    pub fn total(&self) -> u64 {
        self.buckets.iter().sum()
    }

    /// Returns the bucket boundaries and counts.
    pub fn entries(&self) -> Vec<(f64, f64, u64)> {
        self.buckets
            .iter()
            .enumerate()
            .map(|(i, &count)| {
                let lo = self.min + i as f64 * self.bucket_width;
                let hi = lo + self.bucket_width;
                (lo, hi, count)
            })
            .collect()
    }
}

/// Computes percentiles from a sorted slice of values.
/// `percentile` should be in range 0.0..=100.0
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    assert!(!sorted.is_empty(), "cannot compute percentile of empty slice");
    assert!(
        (0.0..=100.0).contains(&p),
        "percentile must be in [0, 100]"
    );

    if sorted.len() == 1 {
        return sorted[0];
    }

    let rank = (p / 100.0) * (sorted.len() - 1) as f64;
    let lower = rank.floor() as usize;
    let upper = rank.ceil() as usize;
    let frac = rank - lower as f64;

    if lower == upper {
        sorted[lower]
    } else {
        sorted[lower] * (1.0 - frac) + sorted[upper] * frac
    }
}

/// Convenience function: sort values and compute multiple percentiles at once.
pub fn compute_percentiles(values: &mut [f64], percentiles: &[f64]) -> Vec<f64> {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    percentiles.iter().map(|&p| percentile(values, p)).collect()
}
