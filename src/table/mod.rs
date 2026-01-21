//! Table detection and extraction module
//!
//! This module provides functionality for detecting tables in PDF documents,
//! extracting table content, and formatting tables in various output formats
//! (Markdown, CSV).

pub mod detector;
pub mod extractor;
pub mod formatter;
pub mod types;

pub use detector::TableDetector;
pub use extractor::CellExtractor;
pub use formatter::{CsvFormatter, MarkdownTableFormatter};
pub use types::{CellSpan, Table, TableCell, TableRow, TextAlignment};

/// Configuration for table detection
#[derive(Debug, Clone)]
pub struct TableDetectionConfig {
    /// Minimum number of rows to consider as a table
    pub min_rows: usize,
    /// Minimum number of columns to consider as a table
    pub min_columns: usize,
    /// Tolerance for alignment detection (in points)
    pub alignment_tolerance: f32,
    /// Minimum cell width (in points)
    pub min_cell_width: f32,
    /// Minimum cell height (in points)
    pub min_cell_height: f32,
}

impl Default for TableDetectionConfig {
    fn default() -> Self {
        TableDetectionConfig {
            min_rows: 2,
            min_columns: 2,
            alignment_tolerance: 5.0,
            min_cell_width: 10.0,
            min_cell_height: 8.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_detection_config_default() {
        let config = TableDetectionConfig::default();
        assert_eq!(config.min_rows, 2);
        assert_eq!(config.min_columns, 2);
        assert_eq!(config.alignment_tolerance, 5.0);
    }
}
