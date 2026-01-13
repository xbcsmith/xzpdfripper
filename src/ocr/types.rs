//! OCR types and data structures
//!
//! Defines types for OCR operations including page type detection,
//! OCR results, and confidence scores.

use crate::types::BoundingBox;
use serde::{Deserialize, Serialize};

/// Result of OCR recognition on an image
///
/// Contains extracted text and confidence information for quality assessment.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ocr::OcrResult;
///
/// let result = OcrResult {
///     text: "Hello World".to_string(),
///     confidence: 0.95,
///     bounding_boxes: vec![],
/// };
/// assert!(result.confidence > 0.9);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResult {
    /// Extracted text content
    pub text: String,

    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,

    /// Bounding boxes for recognized text regions
    pub bounding_boxes: Vec<BoundingBox>,
}

impl OcrResult {
    /// Creates a new OcrResult
    pub fn new(text: String, confidence: f32, bounding_boxes: Vec<BoundingBox>) -> Self {
        OcrResult {
            text,
            confidence,
            bounding_boxes,
        }
    }

    /// Checks if the result has acceptable confidence
    pub fn is_confident(&self, threshold: f32) -> bool {
        self.confidence >= threshold
    }

    /// Returns the number of recognized text regions
    pub fn region_count(&self) -> usize {
        self.bounding_boxes.len()
    }
}

/// Classification of PDF page type based on content analysis
///
/// Determines whether a page has native text, requires OCR, or is mixed.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ocr::PageType;
///
/// let page_type = PageType::Scanned;
/// assert_eq!(format!("{:?}", page_type), "Scanned");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageType {
    /// Page has extractable native text
    Native,

    /// Page is image-only and needs OCR
    Scanned,

    /// Page has both text and images (mixed content)
    Mixed,
}

impl PageType {
    /// Returns a human-readable description
    pub fn description(&self) -> &'static str {
        match self {
            PageType::Native => "Native text (no OCR needed)",
            PageType::Scanned => "Scanned image (OCR required)",
            PageType::Mixed => "Mixed content (text and images)",
        }
    }

    /// Determines if OCR is needed for this page type
    pub fn needs_ocr(&self) -> bool {
        matches!(self, PageType::Scanned | PageType::Mixed)
    }
}

/// Configuration for OCR processing
///
/// Controls OCR behavior including language, confidence thresholds, and DPI.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ocr::OcrConfig;
///
/// let config = OcrConfig {
///     enabled: true,
///     language: "eng".to_string(),
///     min_confidence: 0.7,
///     dpi: 300,
/// };
/// assert!(config.enabled);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrConfig {
    /// Enable or disable OCR processing
    #[serde(default)]
    pub enabled: bool,

    /// OCR language code (ISO 639-1 or Tesseract code)
    #[serde(default = "default_language")]
    pub language: String,

    /// Minimum confidence threshold for accepting OCR results
    #[serde(default = "default_confidence")]
    pub min_confidence: f32,

    /// DPI setting for PDF rendering before OCR
    #[serde(default = "default_dpi")]
    pub dpi: u32,
}

/// Default OCR language
fn default_language() -> String {
    "eng".to_string()
}

/// Default confidence threshold
fn default_confidence() -> f32 {
    0.7
}

/// Default DPI for PDF rendering
fn default_dpi() -> u32 {
    300
}

impl Default for OcrConfig {
    fn default() -> Self {
        OcrConfig {
            enabled: false,
            language: default_language(),
            min_confidence: default_confidence(),
            dpi: default_dpi(),
        }
    }
}

impl OcrConfig {
    /// Creates a new OcrConfig with specified language
    pub fn with_language(language: String) -> Self {
        OcrConfig {
            language,
            ..Default::default()
        }
    }

    /// Validates the OCR configuration
    pub fn validate(&self) -> crate::Result<()> {
        if self.min_confidence < 0.0 || self.min_confidence > 1.0 {
            return Err(crate::PdfRipperError::ConfigError(
                "min_confidence must be between 0.0 and 1.0".to_string(),
            ));
        }
        if self.dpi == 0 {
            return Err(crate::PdfRipperError::ConfigError(
                "dpi must be greater than 0".to_string(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ocr_result_creation() {
        let result = OcrResult::new("Test text".to_string(), 0.85, vec![]);
        assert_eq!(result.text, "Test text");
        assert_eq!(result.confidence, 0.85);
        assert_eq!(result.region_count(), 0);
    }

    #[test]
    fn test_ocr_result_is_confident() {
        let result = OcrResult::new("Test".to_string(), 0.85, vec![]);
        assert!(result.is_confident(0.80));
        assert!(!result.is_confident(0.90));
    }

    #[test]
    fn test_page_type_native() {
        assert_eq!(
            PageType::Native.description(),
            "Native text (no OCR needed)"
        );
        assert!(!PageType::Native.needs_ocr());
    }

    #[test]
    fn test_page_type_scanned() {
        assert_eq!(
            PageType::Scanned.description(),
            "Scanned image (OCR required)"
        );
        assert!(PageType::Scanned.needs_ocr());
    }

    #[test]
    fn test_page_type_mixed() {
        assert_eq!(
            PageType::Mixed.description(),
            "Mixed content (text and images)"
        );
        assert!(PageType::Mixed.needs_ocr());
    }

    #[test]
    fn test_ocr_config_default() {
        let config = OcrConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.language, "eng");
        assert_eq!(config.min_confidence, 0.7);
        assert_eq!(config.dpi, 300);
    }

    #[test]
    fn test_ocr_config_with_language() {
        let config = OcrConfig::with_language("spa".to_string());
        assert_eq!(config.language, "spa");
    }

    #[test]
    fn test_ocr_config_validation_valid() {
        let config = OcrConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_ocr_config_validation_invalid_confidence_high() {
        let config = OcrConfig {
            min_confidence: 1.5,
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_ocr_config_validation_invalid_confidence_negative() {
        let config = OcrConfig {
            min_confidence: -0.1,
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_ocr_config_validation_invalid_dpi() {
        let config = OcrConfig {
            dpi: 0,
            ..Default::default()
        };
        assert!(config.validate().is_err());
    }
}
