//! REST API request models
//!
//! Defines request structures for PDF processing endpoints with OpenAPI documentation.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Extract text from a single PDF file
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::ExtractRequest;
///
/// let req = ExtractRequest {
///     file_name: "document.pdf".to_string(),
///     enable_ocr: false,
///     ocr_language: Some("eng".to_string()),
///     extract_images: false,
///     extract_tables: false,
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExtractRequest {
    /// Name of the file being uploaded
    pub file_name: String,

    /// Enable OCR for scanned PDFs
    #[serde(default)]
    pub enable_ocr: bool,

    /// OCR language code (eng, spa, fra, etc.)
    #[serde(default)]
    pub ocr_language: Option<String>,

    /// Extract images from the PDF
    #[serde(default)]
    pub extract_images: bool,

    /// Detect and extract tables
    #[serde(default)]
    pub extract_tables: bool,

    /// Enable AI categorization and analysis
    #[serde(default)]
    pub enable_ai: bool,
}

impl Default for ExtractRequest {
    fn default() -> Self {
        ExtractRequest {
            file_name: String::new(),
            enable_ocr: false,
            ocr_language: Some("eng".to_string()),
            extract_images: false,
            extract_tables: false,
            enable_ai: false,
        }
    }
}

/// Batch processing request for multiple PDFs
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::BatchRequest;
///
/// let req = BatchRequest {
///     pattern: "*.pdf".to_string(),
///     enable_ocr: false,
///     parallel_workers: 4,
///     continue_on_error: true,
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchRequest {
    /// Glob pattern to match PDF files
    pub pattern: String,

    /// Enable OCR for all files
    #[serde(default)]
    pub enable_ocr: bool,

    /// Number of parallel workers
    #[serde(default = "default_workers")]
    pub parallel_workers: usize,

    /// Continue processing on error
    #[serde(default)]
    pub continue_on_error: bool,

    /// Extract images from all files
    #[serde(default)]
    pub extract_images: bool,

    /// Extract tables from all files
    #[serde(default)]
    pub extract_tables: bool,
}

fn default_workers() -> usize {
    4
}

impl Default for BatchRequest {
    fn default() -> Self {
        BatchRequest {
            pattern: "*.pdf".to_string(),
            enable_ocr: false,
            parallel_workers: 4,
            continue_on_error: false,
            extract_images: false,
            extract_tables: false,
        }
    }
}

/// Configuration update request
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::ConfigUpdateRequest;
///
/// let req = ConfigUpdateRequest {
///     ocr_enabled: Some(true),
///     ollama_url: Some("http://localhost:11434".to_string()),
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
pub struct ConfigUpdateRequest {
    /// Enable/disable OCR
    pub ocr_enabled: Option<bool>,

    /// OCR language preference
    pub ocr_language: Option<String>,

    /// Ollama server URL
    pub ollama_url: Option<String>,

    /// Text generation model
    pub text_model: Option<String>,

    /// Vision model for image analysis
    pub vision_model: Option<String>,

    /// Enable table extraction
    pub table_extraction_enabled: Option<bool>,

    /// Minimum rows to consider as a table
    pub table_min_rows: Option<usize>,

    /// Minimum columns to consider as a table
    pub table_min_columns: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_request_default() {
        let req = ExtractRequest::default();
        assert_eq!(req.file_name, "");
        assert!(!req.enable_ocr);
        assert_eq!(req.ocr_language, Some("eng".to_string()));
    }

    #[test]
    fn test_extract_request_creation() {
        let req = ExtractRequest {
            file_name: "test.pdf".to_string(),
            enable_ocr: true,
            ocr_language: Some("spa".to_string()),
            extract_images: true,
            extract_tables: true,
            enable_ai: true,
        };
        assert_eq!(req.file_name, "test.pdf");
        assert!(req.enable_ocr);
        assert!(req.extract_images);
        assert!(req.extract_tables);
        assert!(req.enable_ai);
    }

    #[test]
    fn test_batch_request_default() {
        let req = BatchRequest::default();
        assert_eq!(req.pattern, "*.pdf");
        assert_eq!(req.parallel_workers, 4);
        assert!(!req.continue_on_error);
    }

    #[test]
    fn test_batch_request_workers() {
        let req = BatchRequest {
            pattern: "docs/*.pdf".to_string(),
            parallel_workers: 8,
            continue_on_error: true,
            ..Default::default()
        };
        assert_eq!(req.parallel_workers, 8);
        assert!(req.continue_on_error);
    }

    #[test]
    fn test_config_update_request_empty() {
        let req = ConfigUpdateRequest::default();
        assert!(req.ocr_enabled.is_none());
        assert!(req.ollama_url.is_none());
    }

    #[test]
    fn test_config_update_request_partial() {
        let req = ConfigUpdateRequest {
            ocr_enabled: Some(true),
            ollama_url: Some("http://localhost:11434".to_string()),
            ..Default::default()
        };
        assert_eq!(req.ocr_enabled, Some(true));
        assert_eq!(req.ollama_url, Some("http://localhost:11434".to_string()));
        assert!(req.text_model.is_none());
    }
}
