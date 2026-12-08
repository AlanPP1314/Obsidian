//! numpy-compatible mean/std.
//!
//! numpy's `add.reduce` uses pairwise summation with a block size of 128 and
//! eight accumulators for blocks up to 128. `np.std` then does a second pass
//! over squared deviations. Reproducing both steps is necessary for
//! bit-for-bit equality; a naive `iter().sum()` or Welford update differs in
//! the last bits.

use ft_domain::{ColumnData, SeriesStats};

const PW_BLOCK_SIZE: usize = 128;

pub fn pairwise_sum(values: &[f64]) -> f64 {
    fn rec(a: &[f64]) -> f64 {
        let n = a.len();
        if n < 8 {
            let mut res = 0.0;
            for v in a {
                res += *v;
            }
            return res;
        }
        if n <= PW_BLOCK_SIZE {
            let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
            let mut i = 8;
            while i + 8 <= n {
                for j in 0..8 {
                    r[j] += a[i + j];
                }
                i += 8;
            }
            let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
            while i < n {
                res += a[i];
                i += 1;
            }
            return res;
        }
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        rec(&a[..n2]) + rec(&a[n2..])
    }
    rec(values)
}

pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(pairwise_sum(values) / values.len() as f64)
    }
}

pub fn std(values: &[f64]) -> Option<f64> {
    let m = mean(values)?;
    let mut dev2 = Vec::with_capacity(values.len());
    for v in values {
        let d = *v - m;
        dev2.push(d * d);
    }
    Some((pairwise_sum(&dev2) / values.len() as f64).sqrt())
}

/// `compute_stats_for_column` semantics: NaN marks missing, total_count keeps
/// the original column length, and an all-missing column yields `None`.
pub fn compute_stats_for_values(values: &[f64]) -> SeriesStats {
    let total_count = values.len();
    let valid: Vec<f64> = values.iter().copied().filter(|v| !v.is_nan()).collect();
    if valid.is_empty() {
        return SeriesStats::empty(total_count);
    }
    SeriesStats {
        mean: mean(&valid),
        std: std(&valid),
        total_count,
    }
}

pub fn compute_stats_for_column(column: &ColumnData) -> SeriesStats {
    compute_stats_for_values(&column.to_f64())
}

/// Extension point for future fast/streaming kernels. The default kernel is
/// the numpy-compatible one; selecting a different kernel must be explicit.
pub trait StatKernel: Send + Sync {
    fn stats(&self, column: &ColumnData) -> SeriesStats;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NumpyCompatKernel;

impl StatKernel for NumpyCompatKernel {
    fn stats(&self, column: &ColumnData) -> SeriesStats {
        compute_stats_for_column(column)
    }
}

/// Streaming Welford kernel, provided for previews and future out-of-core
/// analysis. It is not used by default because it is not bit-identical.
#[derive(Clone, Copy, Debug, Default)]
pub struct StreamingKernel;

impl StatKernel for StreamingKernel {
    fn stats(&self, column: &ColumnData) -> SeriesStats {
        let values = column.to_f64();
        let total_count = values.len();
        let mut count = 0usize;
        let mut mean = 0.0f64;
        let mut m2 = 0.0f64;
        for v in values {
            if v.is_nan() {
                continue;
            }
            count += 1;
            let delta = v - mean;
            mean += delta / count as f64;
            m2 += delta * (v - mean);
        }
        if count == 0 {
            SeriesStats::empty(total_count)
        } else {
            SeriesStats {
                mean: Some(mean),
                std: Some((m2 / count as f64).sqrt()),
                total_count,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairwise_matches_naive_for_small_inputs() {
        for n in 0..20 {
            let values: Vec<f64> = (0..n).map(|i| (i as f64) * 0.25).collect();
            let naive: f64 = values.iter().sum();
            assert_eq!(pairwise_sum(&values), naive, "n={n}");
        }
    }

    #[test]
    fn mean_and_std_match_known_values() {
        let values = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(mean(&values), Some(2.5));
        let s = std(&values).unwrap();
        assert!((s - 1.118_033_988_749_895).abs() < 1e-15);
    }

    #[test]
    fn nan_is_missing_but_total_count_includes_it() {
        let stats = compute_stats_for_values(&[1.0, f64::NAN, 3.0]);
        assert_eq!(stats.mean, Some(2.0));
        assert_eq!(stats.std, Some(1.0));
        assert_eq!(stats.total_count, 3);
    }

    #[test]
    fn empty_and_all_nan() {
        assert_eq!(compute_stats_for_values(&[]).total_count, 0);
        let s = compute_stats_for_values(&[f64::NAN, f64::NAN]);
        assert_eq!(s.mean, None);
        assert_eq!(s.std, None);
        assert_eq!(s.total_count, 2);
    }
}
