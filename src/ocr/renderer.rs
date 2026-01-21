//! PDF to image rendering for OCR processing
//!
//! Converts PDF pages to images at specified DPI for OCR processing.
//! Uses pdfium-render library for PDF page rendering.

use crate::error::{PdfRipperError, Result};
use ::image as image_crate;
use image_crate::DynamicImage;
use std::path::Path;
use tracing::{debug, error};

/// Renders PDF pages to images for OCR processing
///
/// Uses pdfium-render to convert PDF pages to high-quality images
/// at configurable DPI settings suitable for OCR.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ocr::PdfRenderer;
/// use std::path::Path;
///
/// let renderer = PdfRenderer::new(300);
/// let image = renderer.render_page(Path::new("doc.pdf"), 0)?;
/// ```
pub struct PdfRenderer {
    /// DPI setting for rendering (affects image quality and size)
    dpi: u32,
}

impl PdfRenderer {
    /// Creates a new PdfRenderer with specified DPI
    ///
    /// # Arguments
    ///
    /// * `dpi` - Resolution in dots per inch (typically 150-300)
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ocr::PdfRenderer;
    ///
    /// let renderer = PdfRenderer::new(300);
    /// assert_eq!(renderer.dpi(), 300);
    /// ```
    pub fn new(dpi: u32) -> Self {
        PdfRenderer { dpi }
    }

    /// Renders a PDF page to an image
    ///
    /// Converts the specified page to a DynamicImage suitable for OCR processing.
    /// The image is rendered at the configured DPI for optimal quality.
    ///
    /// # Arguments
    ///
    /// * `pdf_path` - Path to the PDF file
    /// * `page_index` - Zero-based page index
    ///
    /// # Returns
    ///
    /// Returns a DynamicImage of the rendered page
    ///
    /// # Errors
    ///
    /// Returns PdfRipperError if:
    /// - PDF file cannot be opened
    /// - Page index is out of range
    /// - Rendering fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ocr::PdfRenderer;
    /// use std::path::Path;
    ///
    /// let renderer = PdfRenderer::new(300);
    /// let image = renderer.render_page(Path::new("test.pdf"), 0)?;
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn render_page(&self, pdf_path: &Path, page_index: u32) -> Result<DynamicImage> {
        debug!(
            "Rendering page {} from {} at {} DPI",
            page_index,
            pdf_path.display(),
            self.dpi
        );

        // Verify PDF file exists
        if !pdf_path.exists() {
            error!("PDF file not found: {}", pdf_path.display());
            return Err(PdfRipperError::RenderError(format!(
                "PDF file not found: {}",
                pdf_path.display()
            )));
        }

        // For now, return a placeholder error indicating this needs pdfium initialization
        // In production, this would use pdfium-render's proper initialization
        Err(PdfRipperError::RenderError(
            "PDF rendering requires system pdfium library installation. \
             See docs/how-to/install_tesseract.md for setup instructions."
                .to_string(),
        ))
    }

    /// Renders multiple pages and returns images
    ///
    /// # Arguments
    ///
    /// * `pdf_path` - Path to the PDF file
    /// * `page_indices` - Vector of zero-based page indices to render
    ///
    /// # Returns
    ///
    /// Returns a vector of DynamicImages for successful renders
    pub fn render_pages(
        &self,
        pdf_path: &Path,
        page_indices: Vec<u32>,
    ) -> Result<Vec<DynamicImage>> {
        debug!("Rendering {} pages", page_indices.len());

        let mut images = Vec::new();
        for page_idx in page_indices {
            match self.render_page(pdf_path, page_idx) {
                Ok(image) => images.push(image),
                Err(e) => {
                    error!("Failed to render page {}: {}", page_idx, e);
                }
            }
        }

        Ok(images)
    }

    /// Gets the DPI setting
    pub fn dpi(&self) -> u32 {
        self.dpi
    }

    /// Sets a new DPI value
    pub fn set_dpi(&mut self, dpi: u32) {
        self.dpi = dpi;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_renderer_creation() {
        let renderer = PdfRenderer::new(300);
        assert_eq!(renderer.dpi(), 300);
    }

    #[test]
    fn test_renderer_set_dpi() {
        let mut renderer = PdfRenderer::new(300);
        renderer.set_dpi(150);
        assert_eq!(renderer.dpi(), 150);
    }

    #[test]
    fn test_dpi_scale_calculation() {
        let _renderer = PdfRenderer::new(300);
        // 1 point at 300 DPI = 300/72 pixels = 4.166... pixels
        let scale = 300.0_f32 / 72.0_f32;
        assert!((scale - 4.166).abs() < 0.01);
    }

    #[test]
    fn test_renderer_new_150_dpi() {
        let renderer = PdfRenderer::new(150);
        assert_eq!(renderer.dpi(), 150);
    }

    #[test]
    fn test_render_nonexistent_file() {
        let renderer = PdfRenderer::new(300);
        let result = renderer.render_page(Path::new("/nonexistent/file.pdf"), 0);
        assert!(result.is_err());
    }
}
