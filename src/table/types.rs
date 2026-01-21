//! Core data types for table detection and extraction
//!
//! Defines structures representing tables, rows, cells, and related metadata
//! extracted from PDF documents.

use crate::BoundingBox;
use serde::{Deserialize, Serialize};

/// Represents a complete table extracted from a PDF page
///
/// A table consists of rows and columns with optional header detection.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::{Table, TableRow, TableCell};
/// use pdfripper::BoundingBox;
///
/// let table = Table {
///     rows: vec![],
///     columns: 3,
///     position: BoundingBox::new(50.0, 100.0, 500.0, 200.0),
///     has_header: true,
/// };
/// assert_eq!(table.columns, 3);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Table {
    /// Rows in the table
    pub rows: Vec<TableRow>,

    /// Number of columns in the table
    pub columns: usize,

    /// Position and bounds of the table on the page
    pub position: BoundingBox,

    /// Whether the first row is a header
    pub has_header: bool,
}

impl Table {
    /// Creates a new Table
    pub fn new(rows: Vec<TableRow>, columns: usize, position: BoundingBox) -> Self {
        Table {
            rows,
            columns,
            position,
            has_header: false,
        }
    }

    /// Returns the number of rows in the table
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Returns the number of columns
    pub fn column_count(&self) -> usize {
        self.columns
    }

    /// Checks if table has minimum dimensions
    pub fn is_valid(&self, min_rows: usize, min_columns: usize) -> bool {
        self.rows.len() >= min_rows && self.columns >= min_columns
    }

    /// Returns all text content from the table
    pub fn extract_all_text(&self) -> String {
        self.rows
            .iter()
            .map(|row| {
                row.cells
                    .iter()
                    .map(|cell| cell.content.clone())
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Represents a single row in a table
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::{TableRow, TableCell};
///
/// let row = TableRow {
///     cells: vec![],
/// };
/// assert_eq!(row.cells.len(), 0);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRow {
    /// Cells in this row
    pub cells: Vec<TableCell>,
}

impl TableRow {
    /// Creates a new TableRow
    pub fn new(cells: Vec<TableCell>) -> Self {
        TableRow { cells }
    }

    /// Returns the number of cells in the row
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// Adds a cell to the row
    pub fn add_cell(&mut self, cell: TableCell) {
        self.cells.push(cell);
    }
}

/// Represents a single cell in a table
///
/// Cells can span multiple rows and columns.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::{TableCell, CellSpan, TextAlignment};
///
/// let cell = TableCell {
///     content: "Header".to_string(),
///     span: CellSpan { row_span: 1, col_span: 1 },
///     alignment: TextAlignment::Center,
/// };
/// assert_eq!(cell.content, "Header");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableCell {
    /// Text content of the cell
    pub content: String,

    /// Span information (row and column spanning)
    pub span: CellSpan,

    /// Text alignment within the cell
    pub alignment: TextAlignment,
}

impl TableCell {
    /// Creates a new TableCell with default span and left alignment
    pub fn new(content: String) -> Self {
        TableCell {
            content,
            span: CellSpan::default(),
            alignment: TextAlignment::Left,
        }
    }

    /// Creates a TableCell with custom span and alignment
    pub fn with_span(content: String, span: CellSpan, alignment: TextAlignment) -> Self {
        TableCell {
            content,
            span,
            alignment,
        }
    }

    /// Returns whether this cell spans multiple rows
    pub fn spans_rows(&self) -> bool {
        self.span.row_span > 1
    }

    /// Returns whether this cell spans multiple columns
    pub fn spans_columns(&self) -> bool {
        self.span.col_span > 1
    }
}

/// Represents cell spanning information
///
/// Defines how many rows and columns a cell spans in the table.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::CellSpan;
///
/// let span = CellSpan {
///     row_span: 2,
///     col_span: 1,
/// };
/// assert_eq!(span.row_span, 2);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CellSpan {
    /// Number of rows this cell spans
    pub row_span: usize,

    /// Number of columns this cell spans
    pub col_span: usize,
}

impl Default for CellSpan {
    fn default() -> Self {
        CellSpan {
            row_span: 1,
            col_span: 1,
        }
    }
}

impl CellSpan {
    /// Creates a new CellSpan
    pub fn new(row_span: usize, col_span: usize) -> Self {
        CellSpan { row_span, col_span }
    }

    /// Returns the total span area (rows * columns)
    pub fn area(&self) -> usize {
        self.row_span * self.col_span
    }
}

/// Text alignment in a table cell
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::TextAlignment;
///
/// let align = TextAlignment::Center;
/// match align {
///     TextAlignment::Left => println!("Left aligned"),
///     TextAlignment::Center => println!("Center aligned"),
///     TextAlignment::Right => println!("Right aligned"),
/// }
/// ```
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum TextAlignment {
    /// Left aligned text
    #[default]
    Left,

    /// Center aligned text
    Center,

    /// Right aligned text
    Right,
}

impl std::fmt::Display for TextAlignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TextAlignment::Left => write!(f, "left"),
            TextAlignment::Center => write!(f, "center"),
            TextAlignment::Right => write!(f, "right"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_creation() {
        let table = Table::new(vec![], 3, BoundingBox::new(0.0, 0.0, 500.0, 200.0));
        assert_eq!(table.columns, 3);
        assert_eq!(table.row_count(), 0);
        assert!(!table.has_header);
    }

    #[test]
    fn test_table_is_valid() {
        let mut table = Table::new(vec![], 3, BoundingBox::new(0.0, 0.0, 500.0, 200.0));
        assert!(!table.is_valid(2, 2));

        table.rows.push(TableRow::new(vec![]));
        table.rows.push(TableRow::new(vec![]));
        assert!(table.is_valid(2, 2));
    }

    #[test]
    fn test_table_extract_all_text() {
        let cell1 = TableCell::new("Header".to_string());
        let cell2 = TableCell::new("Data".to_string());
        let row1 = TableRow::new(vec![cell1, cell2]);
        let table = Table::new(vec![row1], 2, BoundingBox::new(0.0, 0.0, 100.0, 50.0));

        let text = table.extract_all_text();
        assert!(text.contains("Header"));
        assert!(text.contains("Data"));
    }

    #[test]
    fn test_table_row_creation() {
        let cell1 = TableCell::new("Cell 1".to_string());
        let cell2 = TableCell::new("Cell 2".to_string());
        let row = TableRow::new(vec![cell1, cell2]);

        assert_eq!(row.cell_count(), 2);
    }

    #[test]
    fn test_table_row_add_cell() {
        let mut row = TableRow::new(vec![]);
        row.add_cell(TableCell::new("Cell".to_string()));
        assert_eq!(row.cell_count(), 1);
    }

    #[test]
    fn test_table_cell_creation() {
        let cell = TableCell::new("Content".to_string());
        assert_eq!(cell.content, "Content");
        assert_eq!(cell.span.row_span, 1);
        assert_eq!(cell.span.col_span, 1);
        assert_eq!(cell.alignment, TextAlignment::Left);
    }

    #[test]
    fn test_table_cell_with_span() {
        let span = CellSpan::new(2, 3);
        let cell = TableCell::with_span("Merged".to_string(), span, TextAlignment::Center);

        assert!(cell.spans_rows());
        assert!(cell.spans_columns());
        assert_eq!(cell.alignment, TextAlignment::Center);
    }

    #[test]
    fn test_cell_span_area() {
        let span = CellSpan::new(2, 3);
        assert_eq!(span.area(), 6);
    }

    #[test]
    fn test_text_alignment_default() {
        let align = TextAlignment::default();
        assert_eq!(align, TextAlignment::Left);
    }

    #[test]
    fn test_text_alignment_display() {
        assert_eq!(TextAlignment::Left.to_string(), "left");
        assert_eq!(TextAlignment::Center.to_string(), "center");
        assert_eq!(TextAlignment::Right.to_string(), "right");
    }
}
