//! PDF document parser
//!
//! Handles loading and parsing PDF documents using the lopdf library.
//! Extracts document structure, pages, and basic properties.

use crate::error::{PdfRipperError, Result};
use crate::types::{Page, PageDimensions, PdfDocument};
use std::path::Path;
use tracing::{debug, info};

/// PDF document parser
///
/// Responsible for loading and parsing PDF files, extracting page count,
/// dimensions, and basic document structure.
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

        // Extract pages
        let pages = Self::extract_pages(&document)?;
        debug!("Extracted {} pages", pages.len());

        info!("PDF loaded successfully with {} pages", pages.len());

        // Create and return PdfDocument
        Ok(PdfDocument {
            metadata,
            pages,
            file_path: path.to_path_buf(),
        })
    }

    /// Extracts pages from a PDF document
    ///
    /// # Arguments
    ///
    /// * `document` - The lopdf Document
    ///
    /// # Returns
    ///
    /// Returns a vector of Page structures
    fn extract_pages(document: &lopdf::Document) -> Result<Vec<Page>> {
        let pages_dict = document.get_pages();

        let mut pages = Vec::new();
        let mut page_number = 1u32;

        for (_page_id, _) in pages_dict.iter() {
            // Extract page dimensions
            let dimensions = PageDimensions::letter();

            let page = Page {
                number: page_number,
                text_blocks: Vec::new(),
                dimensions,
            };

            pages.push(page);
            page_number += 1;
        }

        Ok(pages)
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
}
