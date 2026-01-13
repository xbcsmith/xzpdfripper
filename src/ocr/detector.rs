//! Page type detection for PDF documents
//!
//! Analyzes PDF pages to determine if they contain native text, are scanned images,
//! or have mixed content, informing the decision to apply OCR.

use super::types::PageType;
use crate::types::Page;
use tracing::{debug, info};

/// Detects the type of content on a PDF page
///
/// Analyzes text content and layout to determine whether a page is native text,
/// scanned image, or mixed content.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ocr::PageTypeDetector;
/// use pdfripper::Page;
///
/// let detector = PageTypeDetector;
/// let page_type = detector.analyze(&page);
/// ```
pub struct PageTypeDetector;

impl PageTypeDetector {
    /// Analyzes a page and returns its type
    ///
    /// Uses heuristics based on text content volume to classify the page:
    /// - Native: >100 characters extracted
    /// - Scanned: <10 characters extracted
    /// - Mixed: 10-100 characters extracted
    ///
    /// # Arguments
    ///
    /// * `page` - The page to analyze
    ///
    /// # Returns
    ///
    /// Returns the detected PageType
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ocr::PageTypeDetector;
    /// use pdfripper::Page;
    ///
    /// let detector = PageTypeDetector;
    /// let page_type = detector.analyze(&page);
    /// match page_type {
    ///     PageType::Native => println!("Native text"),
    ///     PageType::Scanned => println!("Scanned image"),
    ///     PageType::Mixed => println!("Mixed content"),
    /// }
    /// ```
    pub fn analyze(page: &Page) -> PageType {
        // Calculate total text content length
        let text_length: usize = page.text_blocks.iter().map(|b| b.content.len()).sum();

        // Count non-empty text blocks
        let non_empty_blocks = page
            .text_blocks
            .iter()
            .filter(|b| !b.content.trim().is_empty())
            .count();

        debug!(
            "Page {} analysis: {} bytes, {} blocks",
            page.number, text_length, non_empty_blocks
        );

        // Classification logic
        let page_type = if text_length > 100 {
            // Substantial text suggests native format
            PageType::Native
        } else if text_length < 10 && non_empty_blocks < 2 {
            // Very little text and few blocks suggest scanned
            PageType::Scanned
        } else {
            // Between thresholds or multiple small blocks suggest mixed
            PageType::Mixed
        };

        info!(
            "Page {} detected as: {}",
            page.number,
            page_type.description()
        );

        page_type
    }

    /// Analyzes multiple pages and returns their types
    ///
    /// # Arguments
    ///
    /// * `pages` - Slice of pages to analyze
    ///
    /// # Returns
    ///
    /// Returns a vector of PageTypes corresponding to input pages
    pub fn analyze_batch(pages: &[Page]) -> Vec<PageType> {
        pages.iter().map(Self::analyze).collect()
    }

    /// Counts how many pages need OCR
    ///
    /// # Arguments
    ///
    /// * `pages` - Slice of pages to analyze
    ///
    /// # Returns
    ///
    /// Returns the count of pages that need OCR processing
    pub fn count_ocr_needed(pages: &[Page]) -> usize {
        Self::analyze_batch(pages)
            .iter()
            .filter(|pt| pt.needs_ocr())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoundingBox, FontInfo, PageDimensions, TextBlock};

    fn create_test_page(text_length: usize) -> Page {
        let mut page = Page::new(1, PageDimensions::letter());

        if text_length > 0 {
            let content = "a".repeat(text_length);
            let block = TextBlock::new(
                content,
                BoundingBox::new(0.0, 0.0, 100.0, 20.0),
                FontInfo::default_font(),
            );
            page.add_text_block(block);
        }

        page
    }

    #[test]
    fn test_detect_native_page() {
        let page = create_test_page(200);
        let page_type = PageTypeDetector::analyze(&page);
        assert_eq!(page_type, PageType::Native);
    }

    #[test]
    fn test_detect_scanned_page() {
        let page = create_test_page(5);
        let page_type = PageTypeDetector::analyze(&page);
        assert_eq!(page_type, PageType::Scanned);
    }

    #[test]
    fn test_detect_mixed_page() {
        let page = create_test_page(50);
        let page_type = PageTypeDetector::analyze(&page);
        assert_eq!(page_type, PageType::Mixed);
    }

    #[test]
    fn test_detect_empty_page() {
        let page = create_test_page(0);
        let page_type = PageTypeDetector::analyze(&page);
        assert_eq!(page_type, PageType::Scanned);
    }

    #[test]
    fn test_analyze_batch() {
        let pages = vec![
            create_test_page(200),
            create_test_page(5),
            create_test_page(50),
        ];
        let types = PageTypeDetector::analyze_batch(&pages);
        assert_eq!(types.len(), 3);
        assert_eq!(types[0], PageType::Native);
        assert_eq!(types[1], PageType::Scanned);
        assert_eq!(types[2], PageType::Mixed);
    }

    #[test]
    fn test_count_ocr_needed() {
        let pages = vec![
            create_test_page(200), // Native - no OCR
            create_test_page(5),   // Scanned - needs OCR
            create_test_page(50),  // Mixed - needs OCR
        ];
        let count = PageTypeDetector::count_ocr_needed(&pages);
        assert_eq!(count, 2);
    }
}
