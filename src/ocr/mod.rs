//! OCR (Optical Character Recognition) module
//!
//! Provides capabilities for recognizing text in scanned PDFs and images using Tesseract OCR.
//! This module includes page type detection, PDF rendering, and OCR processing.
//!
//! # Features
//!
//! - Automatic detection of scanned vs. native text PDFs
//! - PDF page rendering to images at configurable DPI
//! - Multi-language OCR support
//! - Confidence-based text filtering
//! - Batch processing capabilities
//!
//! # Examples
//!
//! ```ignore
//! use pdfripper::ocr::{OcrEngine, OcrConfig, PageTypeDetector, PdfRenderer};
//!
//! // Detect page type
//! let detector = PageTypeDetector;
//! let page_type = detector.analyze(&page);
//!
//! // Render PDF to image
//! let renderer = PdfRenderer::new(300);
//! let image = renderer.render_page(Path::new("doc.pdf"), 0)?;
//!
//! // Run OCR
//! let config = OcrConfig::with_language("eng".to_string());
//! let engine = OcrEngine::new(config);
//! let result = engine.recognize(&image)?;
//! ```

pub mod detector;
pub mod engine;
pub mod renderer;
pub mod types;

pub use detector::PageTypeDetector;
pub use engine::OcrEngine;
pub use renderer::PdfRenderer;
pub use types::{OcrConfig, OcrResult, PageType};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ocr_module_exports() {
        // Verify all public types are accessible
        let _config = OcrConfig::default();
        let _page_type = PageType::Native;
    }
}
