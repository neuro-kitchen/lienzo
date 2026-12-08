//! The few statistics a figure draws itself (ggplot's `stat_summary`, the Q-Q plot, the
//! correlogram). Quantiles, densities and bandwidths are kitchen-math's (`stats::describe`); the
//! normal and t distributions are statrs'. lienzo runs no tests: a bracket's p-value comes with it.

use kitchen_math::stats::describe::mean_sd;
use statrs::distribution::{ContinuousCDF, Normal, StudentsT};

/// A group's mean with its spread: what error bars and summary points draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub n: usize,
    pub mean: f64,
    /// Sample standard deviation (NaN for one value).
    pub sd: f64,
    /// Standard error of the mean.
    pub sem: f64,
    /// Half the width of the mean's 95 % confidence interval (Student's t).
    pub ci95: f64,
}

/// The summary of `values` (finite values; NaN fields when empty).
pub fn summary(values: &[f64]) -> Summary {
    let n = values.len();
    let (mean, sd) = mean_sd(values);
    let sem = sd / (n as f64).sqrt();
    let ci95 = if n > 1 { t_quantile(0.975, (n - 1) as f64) * sem } else { f64::NAN };
    Summary { n, mean, sd, sem, ci95 }
}

/// The standard normal's `p` quantile.
pub fn z_quantile(p: f64) -> f64 {
    Normal::standard().inverse_cdf(p)
}

/// Student's t's `p` quantile with `df` degrees of freedom.
pub fn t_quantile(p: f64, df: f64) -> f64 {
    StudentsT::new(0.0, 1.0, df).map(|t| t.inverse_cdf(p)).unwrap_or(f64::NAN)
}

/// Pearson's r of `x` and `y` (paired values; `None` below three pairs or without spread).
pub fn pearson(x: &[f64], y: &[f64]) -> Option<f64> {
    let n = x.len().min(y.len());
    if n < 3 {
        return None;
    }
    let (mx, my) = (x[..n].iter().sum::<f64>() / n as f64, y[..n].iter().sum::<f64>() / n as f64);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (dx, dy) = (x[i] - mx, y[i] - my);
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    let r = sxy / (sxx * syy).sqrt();
    r.is_finite().then_some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summaries_match_scipy() {
        // scipy.stats.t.ppf(0.975, 4) * sem([1, 2, 3, 4, 5]) = 2.776445 * 0.707107
        let s = summary(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!((s.n, s.mean), (5, 3.0));
        assert!((s.sem - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12);
        assert!((s.ci95 - 1.963_243).abs() < 1e-5, "{}", s.ci95);
        assert!(summary(&[2.0]).ci95.is_nan());
        // scipy.stats.norm.ppf(0.975)
        assert!((z_quantile(0.975) - 1.959_964).abs() < 1e-6);
    }

    #[test]
    fn pearson_is_one_on_a_line() {
        assert!((pearson(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]).unwrap() - 1.0).abs() < 1e-12);
        assert!(pearson(&[1.0, 2.0], &[1.0, 2.0]).is_none());
        assert!(pearson(&[1.0, 1.0, 1.0], &[1.0, 2.0, 3.0]).is_none());
    }
}
