//! Summaries of repeated measurements: median, spread and tail percentiles. Nothing is
//! averaged away: the minimum and maximum travel with every summary so outliers stay visible.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub n: usize,
    pub median: f64,
    pub min: f64,
    pub max: f64,
    /// Median absolute deviation, a spread measure that one outlier cannot inflate.
    pub mad: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Latency {
    pub samples: usize,
    pub p50_us: f64,
    pub p95_us: f64,
    pub p99_us: f64,
    pub max_us: f64,
}

/// Linear-interpolated percentile of sorted values (`q` between 0 and 1).
pub fn percentile(sorted: &[f64], q: f64) -> f64 {
    match sorted.len() {
        0 => 0.0,
        1 => sorted[0],
        n => {
            let position = q.clamp(0.0, 1.0) * (n - 1) as f64;
            let (low, high) = (position.floor() as usize, position.ceil() as usize);
            sorted[low] + (sorted[high] - sorted[low]) * (position - low as f64)
        }
    }
}

fn sorted(values: &[f64]) -> Vec<f64> {
    let mut values: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    values.sort_by(f64::total_cmp);
    values
}

pub fn summarize(values: &[f64]) -> Summary {
    let values = sorted(values);
    if values.is_empty() {
        return Summary::default();
    }
    let median = percentile(&values, 0.5);
    let deviations = sorted(&values.iter().map(|v| (v - median).abs()).collect::<Vec<_>>());
    Summary { n: values.len(), median, min: values[0], max: values[values.len() - 1], mad: percentile(&deviations, 0.5) }
}

/// Latency percentiles from per-operation durations in microseconds.
pub fn latency(micros: &[f64]) -> Latency {
    let values = sorted(micros);
    if values.is_empty() {
        return Latency::default();
    }
    Latency {
        samples: values.len(),
        p50_us: percentile(&values, 0.5),
        p95_us: percentile(&values, 0.95),
        p99_us: percentile(&values, 0.99),
        max_us: values[values.len() - 1],
    }
}

/// A small deterministic generator (xorshift64*): fixtures and access patterns must be the
/// same on every run and every machine.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.max(1))
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 { 0 } else { self.next() % bound }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_interpolate_and_summaries_keep_the_extremes() {
        let values = [5.0, 1.0, 3.0, 2.0, 4.0];
        let summary = summarize(&values);
        assert_eq!((summary.n, summary.median, summary.min, summary.max, summary.mad), (5, 3.0, 1.0, 5.0, 1.0));
        assert_eq!(percentile(&[10.0, 20.0], 0.5), 15.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
        let tail = latency(&(1..=100).map(f64::from).collect::<Vec<_>>());
        assert_eq!(tail.samples, 100);
        assert!((tail.p99_us - 99.01).abs() < 1e-9 && tail.max_us == 100.0);
        assert_eq!(summarize(&[f64::NAN]).n, 0);
    }

    #[test]
    fn the_generator_is_reproducible() {
        let (mut a, mut b) = (Rng::new(42), Rng::new(42));
        assert!((0..100).all(|_| a.next() == b.next()));
        assert!((0..100).all(|_| a.below(7) < 7));
    }
}
