//! Distribution helpers ported from `core/normal_distribution_stats.py`.

use crate::numpy::{mean, std};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DescribeDistribution {
    pub n: usize,
    pub mean: Option<f64>,
    pub std: Option<f64>,
    pub skewness: Option<f64>,
    pub kurtosis: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

pub fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let h = (sorted.len() - 1) as f64 * (q / 100.0);
    let lo = h.floor() as usize;
    let hi = h.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let frac = h - lo as f64;
        sorted[lo] + (sorted[hi] - sorted[lo]) * frac
    }
}

pub fn compute_bins(values: &[f64], cap_low: usize, cap_high: usize) -> usize {
    let mut arr: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let n = arr.len();
    if n < 2 {
        return cap_low;
    }
    arr.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let q25 = percentile(&arr, 25.0);
    let q75 = percentile(&arr, 75.0);
    let iqr = q75 - q25;
    let data_range = arr[n - 1] - arr[0];

    let bin_width = if iqr <= 0.0 {
        let s = std(&arr).unwrap_or(0.0);
        if s > 0.0 {
            3.5 * s / (n as f64).powf(1.0 / 3.0)
        } else {
            data_range / cap_low as f64
        }
    } else {
        2.0 * iqr / (n as f64).powf(1.0 / 3.0)
    };

    let bin_width = if bin_width <= 0.0 || !bin_width.is_finite() {
        if data_range > 0.0 {
            data_range / cap_low as f64
        } else {
            1.0
        }
    } else {
        bin_width
    };

    if data_range <= 0.0 {
        return cap_low;
    }
    let n_bins = (data_range / bin_width).ceil() as usize;
    n_bins.clamp(cap_low, cap_high)
}

pub fn normal_curve(x: &[f64], mu: f64, sigma: f64, n_total: usize, bin_width: f64) -> Vec<f64> {
    if sigma <= 0.0 || n_total == 0 || bin_width <= 0.0 {
        return vec![0.0; x.len()];
    }
    let coef = n_total as f64 * bin_width;
    x.iter()
        .map(|v| {
            let z = (v - mu) / sigma;
            coef * (-0.5 * z * z).exp() / (sigma * (2.0 * std::f64::consts::PI).sqrt())
        })
        .collect()
}

pub fn normal_pdf(x: &[f64], mu: f64, sigma: f64) -> Vec<f64> {
    if sigma <= 0.0 || !sigma.is_finite() {
        return vec![0.0; x.len()];
    }
    x.iter()
        .map(|v| {
            let z = (v - mu) / sigma;
            (-0.5 * z * z).exp() / (sigma * (2.0 * std::f64::consts::PI).sqrt())
        })
        .collect()
}

pub fn histogram_density(values: &[f64], edges: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let n_bins = edges.len().saturating_sub(1);
    if n_bins == 0 {
        return (Vec::new(), Vec::new());
    }
    let finite: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let mut counts = vec![0.0; n_bins];
    for v in &finite {
        for i in 0..n_bins {
            let in_bin =
                *v >= edges[i] && (*v < edges[i + 1] || (i == n_bins - 1 && *v == edges[i + 1]));
            if in_bin {
                counts[i] += 1.0;
                break;
            }
        }
    }
    let n = finite.len();
    let width = edges[1] - edges[0];
    if n == 0 || width <= 0.0 || !width.is_finite() {
        return (counts, vec![0.0; n_bins]);
    }
    let density = counts.iter().map(|c| c / (n as f64 * width)).collect();
    (counts, density)
}

pub fn describe_distribution(values: &[f64]) -> DescribeDistribution {
    let arr: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let n = arr.len();
    let mut out = DescribeDistribution {
        n,
        ..Default::default()
    };
    if n == 0 {
        return out;
    }

    let m = mean(&arr).unwrap_or(f64::NAN);
    let dev: Vec<f64> = arr.iter().map(|v| v - m).collect();
    let m2 = mean(&dev.iter().map(|d| d * d).collect::<Vec<_>>()).unwrap_or(0.0);

    out.mean = Some(m);
    out.std = Some(if m2 > 0.0 { m2.sqrt() } else { 0.0 });
    out.min = arr.iter().copied().reduce(f64::min);
    out.max = arr.iter().copied().reduce(f64::max);

    if n >= 3 && m2 > 0.0 {
        let m3 = mean(&dev.iter().map(|d| d * d * d).collect::<Vec<_>>()).unwrap_or(0.0);
        out.skewness = Some(m3 / m2.powf(1.5));
    }
    if n >= 4 && m2 > 0.0 {
        let m4 = mean(&dev.iter().map(|d| d * d * d * d).collect::<Vec<_>>()).unwrap_or(0.0);
        out.kurtosis = Some(m4 / (m2 * m2) - 3.0);
    }
    out
}

/// Returns `(kept_values, kept_original_indices, n_removed)`.
pub fn iqr_filter(values: &[f64], k: f64) -> (Vec<f64>, Vec<usize>, usize) {
    let finite: Vec<(usize, f64)> = values
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, v)| v.is_finite())
        .collect();
    let n_removed_nan = values.len() - finite.len();
    if finite.len() < 4 {
        return (
            finite.iter().map(|(_, v)| *v).collect(),
            finite.iter().map(|(i, _)| *i).collect(),
            n_removed_nan,
        );
    }
    let mut sorted: Vec<f64> = finite.iter().map(|(_, v)| *v).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let q25 = percentile(&sorted, 25.0);
    let q75 = percentile(&sorted, 75.0);
    let iqr = q75 - q25;
    if iqr <= 0.0 {
        return (
            finite.iter().map(|(_, v)| *v).collect(),
            finite.iter().map(|(i, _)| *i).collect(),
            n_removed_nan,
        );
    }
    let lo = q25 - k * iqr;
    let hi = q75 + k * iqr;
    let mut kept_values = Vec::new();
    let mut kept_indices = Vec::new();
    for (i, v) in &finite {
        if *v >= lo && *v <= hi {
            kept_values.push(*v);
            kept_indices.push(*i);
        }
    }
    let removed = n_removed_nan + (finite.len() - kept_values.len());
    (kept_values, kept_indices, removed)
}

pub fn pass_fail_pen_color(fail_ratio: f64) -> (&'static str, f64) {
    const PASS: &str = "#2E8B57";
    const FAIL: &str = "#DC143C";
    if fail_ratio <= 0.0 {
        (PASS, 1.0)
    } else if fail_ratio >= 1.0 {
        (FAIL, 2.0)
    } else {
        (FAIL, 1.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_linear_interpolation() {
        let v = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(percentile(&v, 25.0), 1.75);
        assert_eq!(percentile(&v, 50.0), 2.5);
        assert_eq!(percentile(&v, 75.0), 3.25);
    }

    #[test]
    fn fd_bins_are_capped() {
        let values: Vec<f64> = (0..100).map(|i| i as f64).collect();
        let bins = compute_bins(&values, 10, 150);
        assert!((10..=150).contains(&bins));
        assert_eq!(compute_bins(&[1.0, 1.0, 1.0], 10, 150), 10);
    }

    #[test]
    fn normal_pdf_peak() {
        let v = normal_pdf(&[0.0], 0.0, 1.0);
        assert!((v[0] - 0.398_942_280_401_432_7).abs() < 1e-15);
    }

    #[test]
    fn describe_matches_expected_moments() {
        let d = describe_distribution(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(d.n, 5);
        assert_eq!(d.mean, Some(3.0));
        assert!((d.std.unwrap() - 2f64.sqrt()).abs() < 1e-15);
        assert!(d.skewness.unwrap().abs() < 1e-15);
        assert!((d.kurtosis.unwrap() + 1.3).abs() < 1e-12);
    }

    #[test]
    fn iqr_filter_keeps_original_indices() {
        let values = [1.0, 2.0, 3.0, 4.0, 100.0];
        let (kept, idx, removed) = iqr_filter(&values, 1.5);
        assert_eq!(kept, vec![1.0, 2.0, 3.0, 4.0]);
        assert_eq!(idx, vec![0, 1, 2, 3]);
        assert_eq!(removed, 1);
    }
}
