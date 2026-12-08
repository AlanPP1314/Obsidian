//! Process-capability calculations with the original boundary behaviour.

use ft_domain::{CapabilityStats, StatValue};

use crate::numpy::{mean, std};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OneRowStats {
    pub mean: Option<f64>,
    pub std: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub cp: StatValue,
    pub cpk: Option<f64>,
    pub qty: usize,
    pub out_of_spec_count: Option<usize>,
}

pub fn compute_one_row_stats(values: &[f64], lsl: Option<f64>, usl: Option<f64>) -> OneRowStats {
    let finite: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if finite.is_empty() {
        return OneRowStats {
            cp: StatValue::Undefined,
            ..Default::default()
        };
    }

    let m = mean(&finite).unwrap_or(f64::NAN);
    let s = std(&finite).unwrap_or(f64::NAN);
    let mn = finite.iter().copied().fold(f64::INFINITY, f64::min);
    let mx = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    let mut cp = StatValue::Undefined;
    let mut cpk = None;
    let mut out = None;
    if let (Some(lsl), Some(usl)) = (lsl, usl) {
        if s > 0.0 {
            cp = StatValue::from_f64((usl - lsl) / (6.0 * s));
            let cpu = (usl - m) / (3.0 * s);
            let cpl = (m - lsl) / (3.0 * s);
            cpk = Some(cpu.min(cpl));
        } else {
            cp = StatValue::PosInf;
            cpk = None;
        }
        out = Some(finite.iter().filter(|v| **v < lsl || **v > usl).count());
    }

    OneRowStats {
        mean: Some(m),
        std: Some(s),
        min: Some(mn),
        max: Some(mx),
        cp,
        cpk,
        qty: finite.len(),
        out_of_spec_count: out,
    }
}

pub fn compute_capability(values: &[f64], lsl: f64, usl: f64) -> CapabilityStats {
    let r = compute_one_row_stats(values, Some(lsl), Some(usl));
    CapabilityStats {
        cp: r.cp,
        cpk: r.cpk,
        cpu: r
            .std
            .filter(|s| *s > 0.0)
            .map(|s| (usl - r.mean.unwrap_or(f64::NAN)) / (3.0 * s)),
        cpl: r
            .std
            .filter(|s| *s > 0.0)
            .map(|s| (r.mean.unwrap_or(f64::NAN) - lsl) / (3.0 * s)),
        out_of_spec_count: r.out_of_spec_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpk_matches_manual_formula() {
        let values = [1.0, 2.0, 3.0, 4.0, 5.0];
        let r = compute_one_row_stats(&values, Some(0.0), Some(6.0));
        assert_eq!(r.mean, Some(3.0));
        assert_eq!(r.std, Some(2f64.sqrt()));
        let expected = (6.0f64 - 3.0) / (3.0 * 2f64.sqrt());
        assert!((r.cpk.unwrap() - expected).abs() < 1e-15);
        assert_eq!(r.out_of_spec_count, Some(0));
    }

    #[test]
    fn zero_variance_yields_infinite_cp_and_no_cpk() {
        let r = compute_one_row_stats(&[2.0, 2.0], Some(0.0), Some(4.0));
        assert_eq!(r.cp, StatValue::PosInf);
        assert_eq!(r.cpk, None);
    }

    #[test]
    fn empty_after_finite_filter() {
        let r = compute_one_row_stats(&[f64::NAN], Some(0.0), Some(1.0));
        assert_eq!(r.qty, 0);
        assert_eq!(r.cp, StatValue::Undefined);
        assert_eq!(r.cpk, None);
    }
}
