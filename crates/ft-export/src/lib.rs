//! Tabular and vector export backends.
//!
//! The UI and CLI share these writers so a figure exported from the desktop
//! app matches the one produced in batch.

pub mod csv;
pub mod svg;
pub mod xlsx;

pub use csv::write_rows_csv;
pub use svg::write_scatter_svg;
pub use xlsx::write_rows_xlsx;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("xlsx error: {0}")]
    Xlsx(String),
    #[error("csv error: {0}")]
    Csv(String),
    #[error("viz error: {0}")]
    Viz(#[from] ft_viz::VizError),
    #[error("{0}")]
    Message(String),
}
