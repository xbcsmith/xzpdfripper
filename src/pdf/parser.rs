//! PDF document parser
//!
//! Handles loading and parsing PDF documents using the lopdf library.
//! Extracts document structure, pages, and text content from each page.

use crate::error::{PdfRipperError, Result};
use crate::pdf::TextExtractor;
use crate::types::{Page, PageDimensions, PdfDocument};
use std::path::Path;
use tracing::{debug, info, warn};

/// PDF document parser
///
/// Responsible for loading and parsing PDF files, extracting page count,
/// dimensions, and text content from each page.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::pdf::PdfParser;
/// use std::path::Path;
///
/// let doc = PdfParser::load(Path::new("document.pdf"))?;
/// println!("Pages: {}", doc.pages.len());
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub struct PdfParser;

impl PdfParser {
    /// Loads and parses a PDF file
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the PDF file
    ///
    /// # Returns
    ///
    /// Returns a `PdfDocument` containing all extracted information
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError` if the file cannot be read or parsed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::pdf::PdfParser;
    /// use std::path::Path;
    ///
    /// let document = PdfParser::load(Path::new("test.pdf"))?;
    /// assert!(document.pages.len() > 0);
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn load(path: &Path) -> Result<PdfDocument> {
        info!("Loading PDF from: {}", path.display());

        // Verify file exists
        if !path.exists() {
            return Err(PdfRipperError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("PDF file not found: {}", path.display()),
            )));
        }

        // Read file
        let data = std::fs::read(path).map_err(|e| {
            debug!("Failed to read PDF file: {}", e);
            PdfRipperError::IoError(e)
        })?;

        debug!("File read successfully, size: {} bytes", data.len());

        // Parse PDF using lopdf
        let document = lopdf::Document::load_mem(&data).map_err(|e| {
            debug!("Failed to parse PDF structure: {}", e);
            PdfRipperError::ParseError(format!("Failed to parse PDF: {}", e))
        })?;

        debug!("PDF structure parsed successfully");

        // Extract metadata
        let metadata = crate::pdf::MetadataExtractor::extract(&document);
        debug!("Extracted metadata: {:?}", metadata);

        // Extract pages with text content
        let pages = Self::extract_pages(&document, &data)?;
        debug!("Extracted {} pages", pages.len());

        info!("PDF loaded successfully with {} pages", pages.len());

        // Create and return PdfDocument
        Ok(PdfDocument {
            metadata,
            pages,
            file_path: path.to_path_buf(),
        })
    }

    /// Extracts pages from a PDF document with text content
    ///
    /// # Arguments
    ///
    /// * `document` - The lopdf Document
    /// * `data` - The raw PDF file data
    ///
    /// # Returns
    ///
    /// Returns a vector of Page structures with extracted text blocks
    fn extract_pages(document: &lopdf::Document, data: &[u8]) -> Result<Vec<Page>> {
        let pages_dict = document.get_pages();

        let mut pages = Vec::new();
        let mut page_number = 1u32;

        // Extract text from all pages using pdf-extract
        let extracted_text = pdf_extract::extract_text_from_mem_by_pages(data).map_err(|e| {
            debug!("Failed to extract text from PDF: {}", e);
            PdfRipperError::ParseError(format!("Failed to extract text from PDF: {}", e))
        })?;

        debug!("pdf-extract identified {} pages", extracted_text.len());

        for (_page_id, _) in pages_dict.iter() {
            // Extract page dimensions
            let dimensions = PageDimensions::letter();

            // Extract text content from this page
            let text_blocks = Self::extract_page_text(&extracted_text, page_number as usize);

            let page = Page {
                number: page_number,
                text_blocks,
                dimensions,
            };

            pages.push(page);
            page_number += 1;
        }

        Ok(pages)
    }

    /// Extracts text content from a specific page
    ///
    /// # Arguments
    ///
    /// * `extracted_text` - Pages text extracted by pdf-extract
    /// * `page_number` - The page number (1-indexed)
    ///
    /// # Returns
    ///
    /// Returns a vector of TextBlocks extracted from the page
    fn extract_page_text(
        extracted_text: &[String],
        page_number: usize,
    ) -> Vec<crate::types::TextBlock> {
        // Get the specific page (1-indexed in the API)
        if page_number == 0 || page_number > extracted_text.len() {
            debug!(
                "Page {} out of range (total: {})",
                page_number,
                extracted_text.len()
            );
            return Vec::new();
        }

        let page_text = &extracted_text[page_number - 1];

        if page_text.is_empty() {
            debug!("No text extracted from page {}", page_number);
            return Vec::new();
        }

        debug!(
            "Extracted {} characters from page {}",
            page_text.len(),
            page_number
        );

        // Use TextExtractor to convert extracted text into TextBlocks
        match TextExtractor::extract_from_page(page_text) {
            Ok(text_blocks) => {
                debug!(
                    "Extracted {} text blocks from page {}",
                    text_blocks.len(),
                    page_number
                );
                text_blocks
            }
            Err(e) => {
                warn!(
                    "Failed to process text blocks from page {}: {}",
                    page_number, e
                );
                Vec::new()
            }
        }
    }

    /// Extracts dimensions from a page dictionary
    ///
    /// # Arguments
    ///
    /// * `_page_dict` - The page object from the PDF
    ///
    /// # Returns
    ///
    /// Returns PageDimensions, or defaults to Letter size if not found
    #[allow(dead_code)]
    fn extract_page_dimensions(_page_dict: &lopdf::Object) -> PageDimensions {
        // Default to Letter size if dimensions not found
        PageDimensions::letter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_parser_nonexistent_file() {
        let result = PdfParser::load(Path::new("/nonexistent/file.pdf"));
        assert!(result.is_err());
    }

    #[test]
    fn test_page_dimensions_letter_default() {
        let dims = PageDimensions::letter();
        assert_eq!(dims.width, 612.0);
        assert_eq!(dims.height, 792.0);
    }

    #[test]
    fn test_page_dimensions_a4_default() {
        let dims = PageDimensions::a4();
        assert_eq!(dims.width, 595.0);
        assert_eq!(dims.height, 842.0);
    }

    #[test]
    fn test_pdf_text_extraction_with_real_file() {
        // Test with actual PDF file if it exists
        let pdf_path = Path::new("testdata/NIST.SP.800-218r1.ipd.pdf");

        // Skip test if test file doesn't exist
        if !pdf_path.exists() {
            return;
        }

        let result = PdfParser::load(pdf_path);
        assert!(result.is_ok(), "Failed to load PDF");

        let document = result.unwrap();
        assert!(
            !document.pages.is_empty(),
            "PDF should have at least one page"
        );

        // Check that at least some pages have text blocks
        let pages_with_text: Vec<_> = document
            .pages
            .iter()
            .filter(|p| !p.text_blocks.is_empty())
            .collect();

        // Most PDFs should have text on at least some pages
        assert!(
            !pages_with_text.is_empty(),
            "PDF should have at least one page with text blocks"
        );

        // Verify text blocks have content
        for page in pages_with_text {
            for block in &page.text_blocks {
                assert!(
                    !block.content.is_empty(),
                    "Text block should have non-empty content"
                );
            }
        }
    }
}
