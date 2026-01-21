//! Table detection heuristics and algorithms
//!
//! Provides functionality to detect and locate tables within PDF pages
//! using position-based heuristics and grid analysis.

use super::TableDetectionConfig;
use crate::types::{BoundingBox, Page, TextBlock};
use tracing::debug;

/// Detects tables in PDF pages using position heuristics
///
/// Uses the positions and clustering of text blocks to identify
/// table-like structures with regular grid patterns.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::table::{TableDetector, TableDetectionConfig};
///
/// let config = TableDetectionConfig::default();
/// let detector = TableDetector::new(config);
/// ```
#[derive(Debug, Clone)]
pub struct TableDetector {
    config: TableDetectionConfig,
}

impl TableDetector {
    /// Creates a new TableDetector with the given configuration
    pub fn new(config: TableDetectionConfig) -> Self {
        TableDetector { config }
    }

    /// Finds all tables in a page
    ///
    /// Analyzes the positions of text blocks and identifies regions
    /// that form regular table structures.
    ///
    /// # Arguments
    ///
    /// * `page` - The PDF page to analyze
    ///
    /// # Returns
    ///
    /// A vector of TableRegion candidates found on the page
    pub fn find_tables(&self, page: &Page) -> Vec<TableRegion> {
        if page.text_blocks.is_empty() {
            return vec![];
        }

        debug!("Analyzing page {} for tables", page.number);

        // Step 1: Analyze grid structure
        let grid = self.analyze_grid(&page.text_blocks);

        if grid.rows.is_empty() || grid.columns.is_empty() {
            return vec![];
        }

        // Step 2: Find candidate regions
        let candidates = self.find_candidates(&grid, &page.text_blocks);

        // Step 3: Filter by validity criteria
        let valid_tables: Vec<TableRegion> = candidates
            .into_iter()
            .filter(|c| self.is_valid_table(c))
            .collect();

        debug!(
            "Found {} potential tables on page {}",
            valid_tables.len(),
            page.number
        );
        valid_tables
    }

    /// Analyzes grid structure from text blocks
    ///
    /// Clusters text blocks by X and Y coordinates to identify
    /// column and row alignments.
    fn analyze_grid(&self, blocks: &[TextBlock]) -> Grid {
        let columns = self.cluster_by_x(blocks);
        let rows = self.cluster_by_y(blocks);

        Grid { columns, rows }
    }

    /// Clusters text blocks by X coordinate (identifies columns)
    fn cluster_by_x(&self, blocks: &[TextBlock]) -> Vec<ColumnCluster> {
        let mut x_positions: Vec<f32> = blocks.iter().map(|b| b.position.x).collect();
        x_positions.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        x_positions.dedup_by(|a, b| (*a - *b).abs() < self.config.alignment_tolerance);

        x_positions
            .into_iter()
            .enumerate()
            .map(|(idx, x)| ColumnCluster { index: idx, x })
            .collect()
    }

    /// Clusters text blocks by Y coordinate (identifies rows)
    fn cluster_by_y(&self, blocks: &[TextBlock]) -> Vec<RowCluster> {
        let mut y_positions: Vec<f32> = blocks.iter().map(|b| b.position.y).collect();
        y_positions.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal)); // Descending
        y_positions.dedup_by(|a, b| (*a - *b).abs() < self.config.alignment_tolerance);

        y_positions
            .into_iter()
            .enumerate()
            .map(|(idx, y)| RowCluster { index: idx, y })
            .collect()
    }

    /// Finds candidate table regions from the grid
    fn find_candidates(&self, grid: &Grid, blocks: &[TextBlock]) -> Vec<TableRegion> {
        let mut candidates = Vec::new();

        if grid.columns.len() < self.config.min_columns || grid.rows.len() < self.config.min_rows {
            return candidates;
        }

        // Create a mapping of block positions to blocks
        let block_map = self.create_block_map(blocks, grid);

        // Try to find rectangular regions with consistent cell occupancy
        for start_col in 0..grid.columns.len() {
            for start_row in 0..grid.rows.len() {
                // Try different region sizes
                for end_col in (start_col + self.config.min_columns - 1)..grid.columns.len() {
                    for end_row in (start_row + self.config.min_rows - 1)..grid.rows.len() {
                        let region = TableRegion {
                            start_col,
                            end_col,
                            start_row,
                            end_row,
                            columns: end_col - start_col + 1,
                            rows: end_row - start_row + 1,
                            position: BoundingBox::new(0.0, 0.0, 0.0, 0.0), // Will be set later
                        };

                        // Check if this region is dense enough
                        let density = self.calculate_density(&region, &block_map);
                        if density > 0.5 {
                            candidates.push(region);
                        }
                    }
                }
            }
        }

        // Merge overlapping candidates (keep largest)
        self.merge_candidates(candidates)
    }

    /// Creates a 2D map of which cells contain blocks
    fn create_block_map(&self, blocks: &[TextBlock], grid: &Grid) -> Vec<Vec<bool>> {
        let mut map = vec![vec![false; grid.columns.len()]; grid.rows.len()];

        for block in blocks {
            let col = grid
                .columns
                .iter()
                .position(|c| (c.x - block.position.x).abs() < self.config.alignment_tolerance);
            let row = grid
                .rows
                .iter()
                .position(|r| (r.y - block.position.y).abs() < self.config.alignment_tolerance);

            if let (Some(c), Some(r)) = (col, row) {
                map[r][c] = true;
            }
        }

        map
    }

    /// Calculates cell density for a region
    fn calculate_density(&self, region: &TableRegion, block_map: &[Vec<bool>]) -> f32 {
        let mut filled = 0;
        let mut total = 0;

        for r in region.start_row..=region.end_row {
            for c in region.start_col..=region.end_col {
                if r < block_map.len() && c < block_map[r].len() {
                    total += 1;
                    if block_map[r][c] {
                        filled += 1;
                    }
                }
            }
        }

        if total == 0 {
            0.0
        } else {
            filled as f32 / total as f32
        }
    }

    /// Merges overlapping candidate regions
    fn merge_candidates(&self, candidates: Vec<TableRegion>) -> Vec<TableRegion> {
        if candidates.is_empty() {
            return candidates;
        }

        let mut merged = vec![];
        let mut used = vec![false; candidates.len()];

        for (i, candidate) in candidates.iter().enumerate() {
            if used[i] {
                continue;
            }

            let mut current = candidate.clone();

            // Merge with overlapping candidates
            for (j, other) in candidates.iter().enumerate() {
                if i != j && !used[j] && current.overlaps(other) {
                    current = current.merge(other);
                    used[j] = true;
                }
            }

            merged.push(current);
            used[i] = true;
        }

        merged
    }

    /// Validates if a region is a valid table
    fn is_valid_table(&self, region: &TableRegion) -> bool {
        // Check minimum dimensions
        if region.rows < self.config.min_rows || region.columns < self.config.min_columns {
            return false;
        }

        // Check aspect ratio (tables should not be too thin)
        let aspect_ratio = region.columns as f32 / region.rows as f32;
        if !(0.2..=5.0).contains(&aspect_ratio) {
            return false;
        }

        true
    }
}

/// Represents a grid structure identified in a page
#[derive(Debug, Clone)]
struct Grid {
    columns: Vec<ColumnCluster>,
    rows: Vec<RowCluster>,
}

/// Represents a column alignment in the grid
#[derive(Debug, Clone)]
struct ColumnCluster {
    #[allow(dead_code)]
    index: usize,
    x: f32,
}

/// Represents a row alignment in the grid
#[derive(Debug, Clone)]
struct RowCluster {
    #[allow(dead_code)]
    index: usize,
    y: f32,
}

/// Represents a potential table region
#[derive(Debug, Clone)]
pub struct TableRegion {
    /// Starting column index
    pub start_col: usize,
    /// Ending column index
    pub end_col: usize,
    /// Starting row index
    pub start_row: usize,
    /// Ending row index
    pub end_row: usize,
    /// Number of columns
    pub columns: usize,
    /// Number of rows
    pub rows: usize,
    /// Position on page
    pub position: BoundingBox,
}

impl TableRegion {
    /// Checks if this region overlaps with another
    fn overlaps(&self, other: &TableRegion) -> bool {
        self.start_col <= other.end_col
            && self.end_col >= other.start_col
            && self.start_row <= other.end_row
            && self.end_row >= other.start_row
    }

    /// Merges two overlapping regions
    fn merge(&self, other: &TableRegion) -> TableRegion {
        let start_col = self.start_col.min(other.start_col);
        let end_col = self.end_col.max(other.end_col);
        let start_row = self.start_row.min(other.start_row);
        let end_row = self.end_row.max(other.end_row);

        TableRegion {
            start_col,
            end_col,
            start_row,
            end_row,
            columns: end_col - start_col + 1,
            rows: end_row - start_row + 1,
            position: self.position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FontInfo;

    fn create_test_block(x: f32, y: f32, content: &str) -> TextBlock {
        TextBlock::new(
            content.to_string(),
            BoundingBox::new(x, y, 50.0, 12.0),
            FontInfo::default_font(),
        )
    }

    #[test]
    fn test_table_detector_creation() {
        let config = TableDetectionConfig::default();
        let detector = TableDetector::new(config);
        assert_eq!(detector.config.min_rows, 2);
    }

    #[test]
    fn test_detect_empty_page() {
        let config = TableDetectionConfig::default();
        let detector = TableDetector::new(config);
        let page = Page::new(1, crate::PageDimensions::letter());
        let tables = detector.find_tables(&page);
        assert!(tables.is_empty());
    }

    #[test]
    fn test_cluster_by_x() {
        let config = TableDetectionConfig::default();
        let detector = TableDetector::new(config);

        let blocks = vec![
            create_test_block(50.0, 100.0, "A"),
            create_test_block(150.0, 100.0, "B"),
            create_test_block(250.0, 100.0, "C"),
        ];

        let columns = detector.cluster_by_x(&blocks);
        assert_eq!(columns.len(), 3);
    }

    #[test]
    fn test_cluster_by_x_with_tolerance() {
        let config = TableDetectionConfig {
            alignment_tolerance: 10.0,
            ..Default::default()
        };
        let detector = TableDetector::new(config);

        let blocks = vec![
            create_test_block(50.0, 100.0, "A"),
            create_test_block(55.0, 100.0, "B"), // Within tolerance of 50
            create_test_block(150.0, 100.0, "C"),
        ];

        let columns = detector.cluster_by_x(&blocks);
        assert_eq!(columns.len(), 2);
    }

    #[test]
    fn test_cluster_by_y() {
        let config = TableDetectionConfig::default();
        let detector = TableDetector::new(config);

        let blocks = vec![
            create_test_block(50.0, 100.0, "A"),
            create_test_block(50.0, 150.0, "B"),
            create_test_block(50.0, 200.0, "C"),
        ];

        let rows = detector.cluster_by_y(&blocks);
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn test_table_region_overlap() {
        let region1 = TableRegion {
            start_col: 0,
            end_col: 2,
            start_row: 0,
            end_row: 2,
            columns: 3,
            rows: 3,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        let region2 = TableRegion {
            start_col: 1,
            end_col: 3,
            start_row: 1,
            end_row: 3,
            columns: 3,
            rows: 3,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        assert!(region1.overlaps(&region2));
    }

    #[test]
    fn test_table_region_no_overlap() {
        let region1 = TableRegion {
            start_col: 0,
            end_col: 1,
            start_row: 0,
            end_row: 1,
            columns: 2,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        let region2 = TableRegion {
            start_col: 3,
            end_col: 5,
            start_row: 3,
            end_row: 5,
            columns: 3,
            rows: 3,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        assert!(!region1.overlaps(&region2));
    }

    #[test]
    fn test_table_region_merge() {
        let region1 = TableRegion {
            start_col: 0,
            end_col: 1,
            start_row: 0,
            end_row: 1,
            columns: 2,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        let region2 = TableRegion {
            start_col: 1,
            end_col: 3,
            start_row: 1,
            end_row: 3,
            columns: 3,
            rows: 3,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        let merged = region1.merge(&region2);
        assert_eq!(merged.start_col, 0);
        assert_eq!(merged.end_col, 3);
        assert_eq!(merged.columns, 4);
    }

    #[test]
    fn test_is_valid_table_minimum_dimensions() {
        let config = TableDetectionConfig {
            min_rows: 2,
            min_columns: 2,
            ..Default::default()
        };
        let detector = TableDetector::new(config);

        let region = TableRegion {
            start_col: 0,
            end_col: 1,
            start_row: 0,
            end_row: 1,
            columns: 2,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        assert!(detector.is_valid_table(&region));
    }

    #[test]
    fn test_is_valid_table_too_small() {
        let config = TableDetectionConfig {
            min_rows: 3,
            min_columns: 3,
            ..Default::default()
        };
        let detector = TableDetector::new(config);

        let region = TableRegion {
            start_col: 0,
            end_col: 1,
            start_row: 0,
            end_row: 1,
            columns: 2,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        assert!(!detector.is_valid_table(&region));
    }

    #[test]
    fn test_is_valid_table_extreme_aspect_ratio() {
        let config = TableDetectionConfig {
            min_rows: 2,
            min_columns: 2,
            ..Default::default()
        };
        let detector = TableDetector::new(config);

        let region = TableRegion {
            start_col: 0,
            end_col: 100,
            start_row: 0,
            end_row: 1,
            columns: 101,
            rows: 2,
            position: BoundingBox::new(0.0, 0.0, 100.0, 100.0),
        };

        assert!(!detector.is_valid_table(&region));
    }
}
