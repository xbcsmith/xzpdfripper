use thiserror::Error;

/// Comprehensive error type for PDF Ripper operations
///
/// This enum covers all error conditions that can occur during PDF processing,
/// text extraction, and configuration management.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::PdfRipperError;
///
/// let result: Result<String, PdfRipperError> = Err(PdfRipperError::ParseError(
///     "Invalid PDF structure".to_string()
/// ));
/// assert!(result.is_err());
/// ```
#[derive(Error, Debug)]
pub enum PdfRipperError {
    /// Failed to parse PDF document structure
    #[error("Failed to parse PDF: {0}")]
    ParseError(String),

    /// Invalid PDF format or corrupted structure
    #[error("Invalid PDF format: {0}")]
    InvalidFormat(String),

    /// PDF version is not supported
    #[error("Unsupported PDF version: {0}")]
    UnsupportedVersion(String),

    /// Text extraction from PDF failed
    #[error("Text extraction failed: {0}")]
    ExtractionError(String),

    /// IO error during file operations
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// Configuration file is invalid or missing
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// OCR processing failed
    #[error("OCR error: {0}")]
    OcrError(String),

    /// PDF rendering failed
    #[error("PDF rendering error: {0}")]
    RenderError(String),

    /// Table detection or extraction failed
    #[error("Table error: {0}")]
    TableError(String),

    /// Image extraction or processing failed
    #[error("Image error: {0}")]
    ImageError(String),

    /// AI/Ollama operation failed
    #[error("AI error: {0}")]
    AiError(String),

    /// Serialization/deserialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Generic error with context
    #[error("{0}")]
    Other(String),
}

/// Result type alias for PDF Ripper operations
///
/// Used throughout the library to propagate errors cleanly.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::Result;
///
/// fn load_pdf(path: &str) -> Result<String> {
///     // Implementation
///     Ok("PDF content".to_string())
/// }
/// ```
pub type Result<T> = std::result::Result<T, PdfRipperError>;

impl From<serde_json::error::Error> for PdfRipperError {
    fn from(err: serde_json::error::Error) -> Self {
        PdfRipperError::SerializationError(err.to_string())
    }
}

impl From<toml::de::Error> for PdfRipperError {
    fn from(err: toml::de::Error) -> Self {
        PdfRipperError::ConfigError(err.to_string())
    }
}

impl From<toml::ser::Error> for PdfRipperError {
    fn from(err: toml::ser::Error) -> Self {
        PdfRipperError::ConfigError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_displays_message() {
        let err = PdfRipperError::ParseError("test error".to_string());
        assert_eq!(err.to_string(), "Failed to parse PDF: test error");
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let pdf_err: PdfRipperError = io_err.into();
        assert!(pdf_err.to_string().contains("file not found"));
    }

    #[test]
    fn test_extraction_error_displays_message() {
        let err = PdfRipperError::ExtractionError("no text content".to_string());
        assert_eq!(err.to_string(), "Text extraction failed: no text content");
    }

    #[test]
    fn test_config_error_displays_message() {
        let err = PdfRipperError::ConfigError("invalid config".to_string());
        assert_eq!(err.to_string(), "Configuration error: invalid config");
    }

    #[test]
    fn test_invalid_format_error_displays_message() {
        let err = PdfRipperError::InvalidFormat("not a PDF".to_string());
        assert_eq!(err.to_string(), "Invalid PDF format: not a PDF");
    }

    #[test]
    fn test_ocr_error_displays_message() {
        let err = PdfRipperError::OcrError("recognition failed".to_string());
        assert_eq!(err.to_string(), "OCR error: recognition failed");
    }

    #[test]
    fn test_render_error_displays_message() {
        let err = PdfRipperError::RenderError("bitmap conversion failed".to_string());
        assert_eq!(
            err.to_string(),
            "PDF rendering error: bitmap conversion failed"
        );
    }

    #[test]
    fn test_table_error_displays_message() {
        let err = PdfRipperError::TableError("detection failed".to_string());
        assert_eq!(err.to_string(), "Table error: detection failed");
    }

    #[test]
    fn test_image_error_displays_message() {
        let err = PdfRipperError::ImageError("decode failed".to_string());
        assert_eq!(err.to_string(), "Image error: decode failed");
    }
}
