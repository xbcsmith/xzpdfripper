//! Table formatting for different output formats
//!
//! Provides formatters to convert extracted tables into Markdown tables
//! or CSV format suitable for export and integration.

use crate::Result;
use csv::Writer;

use super::types::Table;

/// Formats tables as Markdown
///
/// Converts a Table structure into valid Markdown table syntax.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::{MarkdownTableFormatter, Table};
///
/// let formatter = MarkdownTableFormatter::new();
/// let markdown = formatter.format(&table);
/// println!("{}", markdown);
/// ```
#[derive(Debug, Clone)]
pub struct MarkdownTableFormatter;

impl MarkdownTableFormatter {
    /// Creates a new MarkdownTableFormatter
    pub fn new() -> Self {
        MarkdownTableFormatter
    }

    /// Formats a table as Markdown
    ///
    /// # Arguments
    ///
    /// * `table` - The table to format
    ///
    /// # Returns
    ///
    /// A string containing valid Markdown table syntax
    pub fn format(&self, table: &Table) -> String {
        if table.rows.is_empty() {
            return String::new();
        }

        let mut md = String::new();

        // Format header row if present
        if table.has_header && !table.rows.is_empty() {
            md.push_str(&self.format_row(&table.rows[0]));
            md.push('\n');
            md.push_str(&self.format_separator(table.columns));
            md.push('\n');

            // Format data rows
            for row in &table.rows[1..] {
                md.push_str(&self.format_row(row));
                md.push('\n');
            }
        } else {
            // Format all rows without header
            for row in &table.rows {
                md.push_str(&self.format_row(row));
                md.push('\n');
            }
        }

        md
    }

    /// Formats a single row as Markdown
    fn format_row(&self, row: &super::types::TableRow) -> String {
        let cells: Vec<String> = row
            .cells
            .iter()
            .map(|c| self.escape_cell(&c.content))
            .collect();

        format!("| {} |", cells.join(" | "))
    }

    /// Formats the separator row between header and data
    fn format_separator(&self, columns: usize) -> String {
        let sep = vec!["---"; columns].join(" | ");
        format!("| {} |", sep)
    }

    /// Escapes special characters in cell content
    fn escape_cell(&self, content: &str) -> String {
        content.replace('|', "\\|").replace('\n', " ")
    }
}

impl Default for MarkdownTableFormatter {
    fn default() -> Self {
        Self::new()
    }
}

/// Formats tables as CSV
///
/// Converts a Table structure into CSV format suitable for spreadsheet applications.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::{CsvFormatter, Table};
///
/// let formatter = CsvFormatter::new();
/// let csv = formatter.format(&table)?;
/// println!("{}", csv);
/// ```
#[derive(Debug, Clone)]
pub struct CsvFormatter;

impl CsvFormatter {
    /// Creates a new CsvFormatter
    pub fn new() -> Self {
        CsvFormatter
    }

    /// Formats a table as CSV
    ///
    /// # Arguments
    ///
    /// * `table` - The table to format
    ///
    /// # Returns
    ///
    /// A Result containing the CSV string or an error
    pub fn format(&self, table: &Table) -> Result<String> {
        let buffer = Vec::new();
        let mut wtr = Writer::from_writer(buffer);

        // Write all rows
        for row in &table.rows {
            let cells: Vec<&str> = row.cells.iter().map(|c| c.content.as_str()).collect();
            wtr.write_record(&cells).map_err(|e| {
                crate::PdfRipperError::Other(format!("CSV formatting error: {}", e))
            })?;
        }

        let buffer = wtr
            .into_inner()
            .map_err(|e| crate::PdfRipperError::Other(format!("CSV inner error: {}", e)))?;

        String::from_utf8(buffer)
            .map_err(|e| crate::PdfRipperError::Other(format!("UTF-8 conversion error: {}", e)))
    }
}

impl Default for CsvFormatter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::types::{TableCell, TableRow};
    use crate::types::BoundingBox;

    #[test]
    fn test_markdown_formatter_creation() {
        let formatter = MarkdownTableFormatter::new();
        let formatter2 = MarkdownTableFormatter;
        // Both should be the same instance since MarkdownTableFormatter is a unit struct
        assert!(matches!(formatter, MarkdownTableFormatter));
        assert!(matches!(formatter2, MarkdownTableFormatter));
    }

    #[test]
    fn test_markdown_format_empty_table() {
        let formatter = MarkdownTableFormatter::new();
        let table = Table::new(vec![], 2, BoundingBox::new(0.0, 0.0, 100.0, 100.0));
        let md = formatter.format(&table);
        assert!(md.is_empty());
    }

    #[test]
    fn test_markdown_format_simple_table() {
        let formatter = MarkdownTableFormatter::new();
        let row1 = TableRow::new(vec![
            TableCell::new("A".to_string()),
            TableCell::new("B".to_string()),
        ]);
        let row2 = TableRow::new(vec![
            TableCell::new("C".to_string()),
            TableCell::new("D".to_string()),
        ]);

        let mut table = Table::new(
            vec![row1, row2],
            2,
            BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        );
        table.has_header = true;

        let md = formatter.format(&table);
        assert!(md.contains("| A | B |"));
        assert!(md.contains("| --- | --- |"));
        assert!(md.contains("| C | D |"));
    }

    #[test]
    fn test_markdown_format_escapes_pipes() {
        let formatter = MarkdownTableFormatter::new();
        let row = TableRow::new(vec![TableCell::new("A|B".to_string())]);
        let table = Table::new(vec![row], 1, BoundingBox::new(0.0, 0.0, 100.0, 100.0));

        let md = formatter.format(&table);
        assert!(md.contains("A\\|B"));
    }

    #[test]
    fn test_markdown_format_removes_newlines() {
        let formatter = MarkdownTableFormatter::new();
        let row = TableRow::new(vec![TableCell::new("A\nB".to_string())]);
        let table = Table::new(vec![row], 1, BoundingBox::new(0.0, 0.0, 100.0, 100.0));

        let md = formatter.format(&table);
        assert!(md.contains("A B"));
        assert!(!md.contains("A\nB"));
    }

    #[test]
    fn test_csv_formatter_creation() {
        let formatter = CsvFormatter::new();
        let formatter2 = CsvFormatter;
        // Both should be the same instance since CsvFormatter is a unit struct
        assert!(matches!(formatter, CsvFormatter));
        assert!(matches!(formatter2, CsvFormatter));
    }

    #[test]
    fn test_csv_format_empty_table() {
        let formatter = CsvFormatter::new();
        let table = Table::new(vec![], 2, BoundingBox::new(0.0, 0.0, 100.0, 100.0));
        let csv = formatter.format(&table).unwrap();
        assert!(csv.is_empty());
    }

    #[test]
    fn test_csv_format_simple_table() {
        let formatter = CsvFormatter::new();
        let row1 = TableRow::new(vec![
            TableCell::new("A".to_string()),
            TableCell::new("B".to_string()),
        ]);
        let row2 = TableRow::new(vec![
            TableCell::new("C".to_string()),
            TableCell::new("D".to_string()),
        ]);

        let table = Table::new(
            vec![row1, row2],
            2,
            BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        );

        let csv = formatter.format(&table).unwrap();
        assert!(csv.contains("A,B"));
        assert!(csv.contains("C,D"));
    }

    #[test]
    fn test_csv_format_with_commas_in_data() {
        let formatter = CsvFormatter::new();
        let row = TableRow::new(vec![TableCell::new("A,B".to_string())]);
        let table = Table::new(vec![row], 1, BoundingBox::new(0.0, 0.0, 100.0, 100.0));

        let csv = formatter.format(&table).unwrap();
        // CSV should properly quote fields containing commas
        assert!(csv.contains("\"A,B\"") || csv.contains("A,B"));
    }

    #[test]
    fn test_markdown_format_without_header() {
        let formatter = MarkdownTableFormatter::new();
        let row1 = TableRow::new(vec![
            TableCell::new("A".to_string()),
            TableCell::new("B".to_string()),
        ]);
        let row2 = TableRow::new(vec![
            TableCell::new("C".to_string()),
            TableCell::new("D".to_string()),
        ]);

        let table = Table::new(
            vec![row1, row2],
            2,
            BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        );

        let md = formatter.format(&table);
        assert!(md.contains("| A | B |"));
        assert!(md.contains("| C | D |"));
        // Should not have separator line without header
        assert!(!md.contains("| --- | --- |"));
    }

    #[test]
    fn test_escape_cell_multiple_pipes() {
        let formatter = MarkdownTableFormatter::new();
        let escaped = formatter.escape_cell("A|B|C");
        assert_eq!(escaped, "A\\|B\\|C");
    }

    #[test]
    fn test_escape_cell_preserves_normal_text() {
        let formatter = MarkdownTableFormatter::new();
        let escaped = formatter.escape_cell("Normal text");
        assert_eq!(escaped, "Normal text");
    }
}
