//! RFC 4180 style row writer.

use std::path::Path;

use crate::ExportError;

/// Write `headers` followed by `rows` to a UTF-8 CSV file.
pub fn write_rows_csv(
    path: impl AsRef<Path>,
    headers: &[&str],
    rows: &[Vec<String>],
) -> Result<(), ExportError> {
    let mut text = String::new();
    text.push_str(
        &headers
            .iter()
            .map(|h| escape(h))
            .collect::<Vec<_>>()
            .join(","),
    );
    text.push('\n');
    for row in rows {
        text.push_str(
            &row.iter()
                .map(|cell| escape(cell))
                .collect::<Vec<_>>()
                .join(","),
        );
        text.push('\n');
    }
    std::fs::write(path, text)?;
    Ok(())
}

fn escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_escapes_rows() {
        let path = std::env::temp_dir().join(format!("ft-export-csv-{}.csv", std::process::id()));
        let rows = vec![
            vec!["a,b".to_string(), "c\"d".to_string()],
            vec!["1".to_string(), "2".to_string()],
        ];
        write_rows_csv(&path, &["x", "y"], &rows).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "x,y\n\"a,b\",\"c\"\"d\"\n1,2\n");
        let _ = std::fs::remove_file(path);
    }
}
