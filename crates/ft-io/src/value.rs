//! Cell classification and numeric conversion.
//!
//! These rules are deliberately character-for-character compatible with
//! `PandasTestReportParser._parse_value_pandas` and
//! `columnar_store.legacy_numeric_value`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellKind {
    Null,
    Int,
    Decimal,
    Float,
    Bool,
    Str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParsedCell {
    Null,
    Int(i64),
    Decimal(f64, usize),
    Float(f64),
    Bool(bool),
    Text(String),
}

impl ParsedCell {
    pub fn kind(&self) -> CellKind {
        match self {
            Self::Null => CellKind::Null,
            Self::Int(_) => CellKind::Int,
            Self::Decimal(_, _) => CellKind::Decimal,
            Self::Float(_) => CellKind::Float,
            Self::Bool(_) => CellKind::Bool,
            Self::Text(_) => CellKind::Str,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Null => None,
            Self::Int(v) => Some(*v as f64),
            Self::Decimal(v, _) | Self::Float(v) => Some(*v),
            Self::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
            Self::Text(text) => legacy_numeric_value(text),
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(s) => Some(s),
            _ => None,
        }
    }
}

const NULL_WORDS: &[&str] = &[
    "SKIPPED", "SKIP", "NA", "N/A", "NULL", "NONE", "-", "--", "---",
];
const TRUE_WORDS: &[&str] = &["PASS", "TRUE", "OK", "YES"];
const FALSE_WORDS: &[&str] = &["FAIL", "FALSE", "NG", "NO"];

pub fn is_null_word(s: &str) -> bool {
    NULL_WORDS.contains(&s.to_ascii_uppercase().as_str())
}

pub fn classify_cell(text: Option<&str>) -> ParsedCell {
    let Some(text) = text else {
        return ParsedCell::Null;
    };
    let s = text.trim();
    if s.is_empty() {
        return ParsedCell::Null;
    }

    let upper = s.to_ascii_uppercase();
    if NULL_WORDS.contains(&upper.as_str()) {
        return ParsedCell::Null;
    }
    if TRUE_WORDS.contains(&upper.as_str()) {
        return ParsedCell::Bool(true);
    }
    if FALSE_WORDS.contains(&upper.as_str()) {
        return ParsedCell::Bool(false);
    }

    // Integer, including an optional sign.
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    if !body.is_empty() && body.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(v) = s.parse::<i64>() {
            return ParsedCell::Int(v);
        }
    }

    // Fixed-point decimal: a dot with digits on both sides (or no integer part)
    // and no exponent.
    if s.contains('.') && !s.to_ascii_lowercase().contains('e') {
        let (head, tail) = s.split_once('.').unwrap_or((s, ""));
        let head_ok = head.is_empty()
            || head == "+"
            || head == "-"
            || head
                .strip_prefix(['+', '-'])
                .unwrap_or(head)
                .chars()
                .all(|c| c.is_ascii_digit());
        if head_ok && !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(v) = s.parse::<f64>() {
                return ParsedCell::Decimal(v, tail.len());
            }
        }
    }

    if let Ok(v) = s.parse::<f64>() {
        return ParsedCell::Float(v);
    }
    ParsedCell::Text(s.to_string())
}

/// Python `_safe_numeric_value` string branch.
pub fn legacy_numeric_value(text: &str) -> Option<f64> {
    let s = text.trim();
    if matches!(s, "Skipped" | "-" | "" | "NA" | "N/A" | "None" | "null") {
        return None;
    }
    if s.contains('%') {
        return s.replace('%', "").parse::<f64>().ok();
    }
    let cleaned = s.replace(',', "");
    if cleaned.contains('.') {
        cleaned.parse::<f64>().ok()
    } else {
        cleaned
            .parse::<i64>()
            .map(|v| v as f64)
            .or_else(|_| cleaned.parse::<f64>())
            .ok()
    }
}

/// Measurement conversion used by the analysis pipeline: numeric cells,
/// booleans as 1/0, and legacy string conversions (`12.5%`, `1,234`).
pub fn parse_measurement(text: Option<&str>) -> Option<f64> {
    classify_cell(text).as_f64()
}

pub fn is_pass_token(text: &str) -> bool {
    matches!(
        text.trim().to_ascii_lowercase().as_str(),
        "pass" | "p" | "ok" | "true" | "1" | "yes"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_like_python() {
        assert_eq!(classify_cell(None), ParsedCell::Null);
        assert_eq!(classify_cell(Some("  ")), ParsedCell::Null);
        assert_eq!(classify_cell(Some("Skipped")), ParsedCell::Null);
        assert_eq!(classify_cell(Some("-12")), ParsedCell::Int(-12));
        assert_eq!(classify_cell(Some("0.008")), ParsedCell::Decimal(0.008, 3));
        assert_eq!(classify_cell(Some("1e-3")), ParsedCell::Float(0.001));
        assert_eq!(classify_cell(Some("PASS")), ParsedCell::Bool(true));
        assert_eq!(classify_cell(Some("4B")), ParsedCell::Text("4B".into()));
    }

    #[test]
    fn legacy_numeric_rules() {
        assert_eq!(legacy_numeric_value("12.5%"), Some(12.5));
        assert_eq!(legacy_numeric_value("1,234"), Some(1234.0));
        assert_eq!(legacy_numeric_value("4B"), None);
        assert_eq!(legacy_numeric_value("Skipped"), None);
        assert_eq!(parse_measurement(Some("FAIL")), Some(0.0));
        assert_eq!(parse_measurement(Some("1,234")), Some(1234.0));
    }
}
