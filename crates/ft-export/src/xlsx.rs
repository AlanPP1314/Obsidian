//! XLSX writer built on `rust_xlsxwriter`.

use std::path::Path;

use rust_xlsxwriter::Workbook;

use crate::ExportError;

/// Write a single-sheet workbook with a bold header row.
pub fn write_rows_xlsx(
    path: impl AsRef<Path>,
    sheet: &str,
    headers: &[&str],
    rows: &[Vec<String>],
) -> Result<(), ExportError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet
        .set_name(sheet)
        .map_err(|err| ExportError::Xlsx(err.to_string()))?;
    for (col, header) in headers.iter().enumerate() {
        worksheet
            .write_string(0, col as u16, *header)
            .map_err(|err| ExportError::Xlsx(err.to_string()))?;
    }
    for (row_index, row) in rows.iter().enumerate() {
        for (col, cell) in row.iter().enumerate() {
            if let Ok(number) = cell.parse::<f64>() {
                if number.is_finite() {
                    worksheet
                        .write_number(row_index as u32 + 1, col as u16, number)
                        .map_err(|err| ExportError::Xlsx(err.to_string()))?;
                    continue;
                }
            }
            worksheet
                .write_string(row_index as u32 + 1, col as u16, cell)
                .map_err(|err| ExportError::Xlsx(err.to_string()))?;
        }
    }
    workbook
        .save(path)
        .map_err(|err| ExportError::Xlsx(err.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_workbook() {
        let path = std::env::temp_dir().join(format!("ft-export-xlsx-{}.xlsx", std::process::id()));
        let rows = vec![vec!["1.5".to_string(), "pass".to_string()]];
        write_rows_xlsx(&path, "Sheet1", &["value", "result"], &rows).unwrap();
        let len = std::fs::metadata(&path).unwrap().len();
        assert!(len > 0);
        let _ = std::fs::remove_file(path);
    }
}
