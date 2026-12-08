//! Significance brackets labelled from their p-values. lienzo runs no tests: the analysis (garnish,
//! SciPy, statsmodels, R) gives each pair's p-value, and the bracket shows it as stars or exactly,
//! as ggsignif does with ggplot2.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::spec::Bracket;

/// How a bracket is labelled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BracketLabel {
    /// `ns`, `*` (p < 0.05), `**` (< 0.01), `***` (< 0.001), `****` (< 0.0001).
    #[default]
    Stars,
    /// `p = 0.0042`, or `p < 0.0001`.
    ExactP,
}

impl BracketLabel {
    /// The label of adjusted p-value `p`.
    pub fn label(self, p: f64) -> String {
        match self {
            Self::Stars => match p {
                p if p < 0.0001 => "****".into(),
                p if p < 0.001 => "***".into(),
                p if p < 0.01 => "**".into(),
                p if p < 0.05 => "*".into(),
                _ => "ns".into(),
            },
            Self::ExactP if p < 0.0001 => "p < 0.0001".into(),
            Self::ExactP => format!("p = {p:.4}"),
        }
    }
}

/// A bracket for each `(start, end, p)`: the two groups (as on the x axis) and the pair's p-value
/// (adjusted, when there were several comparisons), labelled by `label`.
pub fn brackets<S: Into<String>>(pairs: impl IntoIterator<Item = (S, S, f64)>, label: BracketLabel) -> Vec<Bracket> {
    pairs
        .into_iter()
        .map(|(start, end, p)| Bracket { start: start.into(), end: end.into(), label: label.label(p), y: None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(BracketLabel::Stars.label(0.03), "*");
        assert_eq!(BracketLabel::Stars.label(0.2), "ns");
        assert_eq!(BracketLabel::ExactP.label(0.00421), "p = 0.0042");
        assert_eq!(BracketLabel::ExactP.label(1e-6), "p < 0.0001");
    }

    #[test]
    fn brackets_show_their_p_values() {
        let b = brackets([("a", "b", 0.004), ("a", "c", 0.3)], BracketLabel::Stars);
        assert_eq!((b[0].start.as_str(), b[0].end.as_str(), b[0].label.as_str()), ("a", "b", "**"));
        assert_eq!(b[1].label, "ns");
    }
}
