//! Cell extraction from table regions
//!
//! Provides functionality to extract individual cells from identified
//! table regions and structure them into rows and columns.

use crate::types::TextBlock;
use tracing::debug;

use super::detector::TableRegion;
use super::types::{CellSpan, Table, TableCell, TableRow, TextAlignment};

/// Extracts cells from table regions
///
/// Takes a table region and associated text blocks to extract
/// individual cell contents and properties.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::CellExtractor;
///
/// let extractor = CellExtractor::new();
/// ```
#[derive(Debug, Clone)]
pub struct CellExtractor;

impl CellExtractor {
    /// Creates a new CellExtractor
    pub fn new() -> Self {
        CellExtractor
    }

    /// Extracts a table from a region and text blocks
    ///
    /// # Arguments
    ///
    /// * `region` - The table region to extract from
    /// * `blocks` - Text blocks on the page
    ///
    /// # Returns
    ///
    /// A structured Table with rows and cells
    pub fn extract(&self, region: &TableRegion, blocks: &[TextBlock]) -> Result<Table, String> {
        debug!(
            "Extracting table region: cols={}, rows={}",
            region.columns, region.rows
        );

        // Create a grid to hold cell contents
        let mut grid: Vec<Vec<String>> = vec![vec![String::new(); region.columns]; region.rows];

        // Map blocks to cells
        for block in blocks {
            if let Some((row, col)) = self.find_cell_position(block, region) {
                if row < region.rows && col < region.columns {
                    if !grid[row][col].is_empty() {
                        grid[row][col].push(' ');
                    }
                    grid[row][col].push_str(&block.content);
                }
            }
        }

        // Convert grid to rows
        let mut rows = Vec::new();
        for row in grid.into_iter().take(region.rows) {
            let mut cells = Vec::new();
            for content_str in row.into_iter().take(region.columns) {
                let content = content_str.trim().to_string();
                let alignment = self.detect_alignment(&content);
                let cell = TableCell::with_span(content, CellSpan::new(1, 1), alignment);
                cells.push(cell);
            }
            rows.push(TableRow::new(cells));
        }

        // Detect header row
        let has_header = self.detect_header(&rows);

        let table = Table {
            rows,
            columns: region.columns,
            position: region.position,
            has_header,
        };

        debug!("Extracted table with {} rows", table.rows.len());
        Ok(table)
    }

    /// Finds the cell position for a text block
    fn find_cell_position(
        &self,
        block: &TextBlock,
        region: &TableRegion,
    ) -> Option<(usize, usize)> {
        // This is a simplified implementation
        // In a real system, you'd map coordinates more precisely
        let col = ((block.position.x - region.position.x)
            / (region.position.width / region.columns as f32)) as usize;
        let row = ((region.position.y + region.position.height - block.position.y)
            / (region.position.height / region.rows as f32)) as usize;

        if col < region.columns && row < region.rows {
            Some((row, col))
        } else {
            None
        }
    }

    /// Detects text alignment in a cell
    fn detect_alignment(&self, content: &str) -> TextAlignment {
        if content.is_empty() {
            return TextAlignment::Left;
        }

        // Simple heuristic: if content starts with spaces, it's likely centered or right-aligned
        if content.starts_with(' ') && content.ends_with(' ') {
            TextAlignment::Center
        } else if content.starts_with(' ') {
            TextAlignment::Right
        } else {
            TextAlignment::Left
        }
    }

    /// Detects if the first row is a header row
    ///
    /// A row is considered a header if:
    /// - It has shorter cell content (typically headers are brief)
    /// - Cells are similar in length
    fn detect_header(&self, rows: &[TableRow]) -> bool {
        if rows.is_empty() {
            return false;
        }

        let first_row = &rows[0];

        // Headers typically have:
        // 1. Shorter content
        // 2. Consistent length across cells
        let lengths: Vec<usize> = first_row
            .cells
            .iter()
            .map(|cell| cell.content.len())
            .collect();

        if lengths.is_empty() {
            return false;
        }

        let avg_length: f32 = lengths.iter().sum::<usize>() as f32 / lengths.len() as f32;

        // Check if all cells are relatively short (typical header behavior)
        let all_short = lengths.iter().all(|&len| len < 50);

        // Check variance is low (headers have consistent length)
        let variance = lengths
            .iter()
            .map(|&len| {
                let diff = len as f32 - avg_length;
                diff * diff
            })
            .sum::<f32>()
            / lengths.len() as f32;

        all_short && variance < 400.0
    }
}

impl Default for CellExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoundingBox, FontInfo};

    fn create_test_block(x: f32, y: f32, content: &str) -> TextBlock {
        TextBlock::new(
            content.to_string(),
            BoundingBox::new(x, y, 50.0, 12.0),
            FontInfo::default_font(),
        )
    }

    #[test]
    fn test_cell_extractor_creation() {
        let extractor = CellExtractor::new();
        let extractor2 = CellExtractor;
        // Both should be the same instance since CellExtractor is a unit struct
        assert!(matches!(extractor, CellExtractor));
        assert!(matches!(extractor2, CellExtractor));
    }

    #[test]
    fn test_extract_simple_table() {
        let extractor = CellExtractor::new();
        let region = TableRegion {
            start_col: 0,
            end_col: 1,
            start_row: 0,
            end_row: 1,
            columns: 2,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 200.0, 100.0),
        };

        let blocks = vec![
            create_test_block(0.0, 88.0, "A"),
            create_test_block(100.0, 88.0, "B"),
            create_test_block(0.0, 44.0, "C"),
            create_test_block(100.0, 44.0, "D"),
        ];

        let table = extractor.extract(&region, &blocks).unwrap();
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.columns, 2);
    }

    #[test]
    fn test_extract_empty_region() {
        let extractor = CellExtractor::new();
        let region = TableRegion {
            start_col: 0,
            end_col: 0,
            start_row: 0,
            end_row: 0,
            columns: 1,
            rows: 1,
            position: BoundingBox::new(0.0, 0.0, 100.0, 50.0),
        };

        let blocks = vec![];
        let table = extractor.extract(&region, &blocks).unwrap();
        assert_eq!(table.rows.len(), 1);
    }

    #[test]
    fn test_detect_alignment_left() {
        let extractor = CellExtractor::new();
        let align = extractor.detect_alignment("Normal text");
        assert_eq!(align, TextAlignment::Left);
    }

    #[test]
    fn test_detect_alignment_center() {
        let extractor = CellExtractor::new();
        let align = extractor.detect_alignment("  centered  ");
        assert_eq!(align, TextAlignment::Center);
    }

    #[test]
    fn test_detect_alignment_right() {
        let extractor = CellExtractor::new();
        let align = extractor.detect_alignment("  right");
        assert_eq!(align, TextAlignment::Right);
    }

    #[test]
    fn test_detect_alignment_empty() {
        let extractor = CellExtractor::new();
        let align = extractor.detect_alignment("");
        assert_eq!(align, TextAlignment::Left);
    }

    #[test]
    fn test_detect_header_short_content() {
        let extractor = CellExtractor::new();
        let row = TableRow::new(vec![
            TableCell::new("Col1".to_string()),
            TableCell::new("Col2".to_string()),
        ]);
        let rows = vec![row];
        assert!(extractor.detect_header(&rows));
    }

    #[test]
    fn test_detect_header_long_content() {
        let extractor = CellExtractor::new();
        let row = TableRow::new(vec![
            TableCell::new(
                "This is a very long cell content that should indicate not a header".to_string(),
            ),
            TableCell::new("Another very long content in cell".to_string()),
        ]);
        let rows = vec![row];
        assert!(!extractor.detect_header(&rows));
    }

    #[test]
    fn test_detect_header_empty_rows() {
        let extractor = CellExtractor::new();
        let rows: Vec<TableRow> = vec![];
        assert!(!extractor.detect_header(&rows));
    }

    #[test]
    fn test_table_has_header_after_extraction() {
        let extractor = CellExtractor::new();
        let region = TableRegion {
            start_col: 0,
            end_col: 1,
            start_row: 0,
            end_row: 1,
            columns: 2,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 200.0, 100.0),
        };

        let blocks = vec![
            create_test_block(0.0, 88.0, "H1"),
            create_test_block(100.0, 88.0, "H2"),
        ];

        let table = extractor.extract(&region, &blocks).unwrap();
        assert!(table.has_header);
    }
}
