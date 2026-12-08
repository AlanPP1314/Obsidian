//! Small RFC4180-style CSV reader.
//!
//! `csv::Reader` is intentionally not used: the original parser is sensitive
//! to empty cells, trailing delimiters and decoder fallback, and a small
//! purpose-built reader makes those semantics explicit.

use std::path::Path;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CsvError {
    #[error("unterminated quoted field")]
    UnterminatedQuote,
    #[error("I/O error: {0}")]
    Io(String),
}

pub fn parse_csv(text: &str, delimiter: char) -> Result<Vec<Vec<String>>, CsvError> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.is_empty() {
            in_quotes = true;
        } else if c == delimiter {
            row.push(std::mem::take(&mut field));
        } else if c == '\n' {
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
        } else if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
        } else {
            field.push(c);
        }
    }

    if in_quotes {
        return Err(CsvError::UnterminatedQuote);
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

pub fn parse_csv_bytes(bytes: &[u8], delimiter: char) -> Result<Vec<Vec<String>>, CsvError> {
    let decoded = crate::encoding::decode_auto(bytes);
    parse_csv(&decoded.text, delimiter)
}

pub fn parse_csv_file(
    path: impl AsRef<Path>,
    delimiter: char,
) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = std::fs::read(path).map_err(|e| CsvError::Io(e.to_string()))?;
    parse_csv_bytes(&bytes, delimiter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_quotes_embedded_newlines_and_empty_cells() {
        let rows = parse_csv("a,b,c\n\"x,y\",,\"line1\nline2\"\n", ',').unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], vec!["a", "b", "c"]);
        assert_eq!(rows[1], vec!["x,y", "", "line1\nline2"]);
    }

    #[test]
    fn handles_crlf_and_trailing_delimiter() {
        let rows = parse_csv("a,b,\r\n1,2,\r\n", ',').unwrap();
        assert_eq!(rows[0], vec!["a", "b", ""]);
        assert_eq!(rows[1], vec!["1", "2", ""]);
    }

    #[test]
    fn rejects_unterminated_quote() {
        assert_eq!(parse_csv("a,\"b", ','), Err(CsvError::UnterminatedQuote));
    }
}
