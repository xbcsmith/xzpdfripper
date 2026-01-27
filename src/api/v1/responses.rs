//! REST API response models
//!
//! Defines response structures for all API endpoints with OpenAPI documentation.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Generic API response wrapper
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::ApiResponse;
///
/// let response = ApiResponse {
///     success: true,
///     data: Some("extracted text".to_string()),
///     error: None,
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse {
    /// Whether the request was successful
    pub success: bool,

    /// Response data (if successful)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,

    /// Error message (if failed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,

    /// Request processing time in milliseconds
    pub processing_time_ms: u64,
}

impl ApiResponse {
    /// Create a successful response
    pub fn success(data: String, processing_time_ms: u64) -> Self {
        ApiResponse {
            success: true,
            data: Some(data),
            error: None,
            processing_time_ms,
        }
    }

    /// Create an error response
    pub fn error(error: String, processing_time_ms: u64) -> Self {
        ApiResponse {
            success: false,
            data: None,
            error: Some(error),
            processing_time_ms,
        }
    }
}

/// Extract response containing extracted text and metadata
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::ExtractResponse;
///
/// let response = ExtractResponse {
///     text: "Extracted text content".to_string(),
///     page_count: 10,
///     has_metadata: true,
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ExtractResponse {
    /// Extracted text content
    pub text: String,

    /// Total pages processed
    pub page_count: u32,

    /// Whether document has metadata
    pub has_metadata: bool,

    /// Number of images extracted (if enabled)
    #[serde(default)]
    pub image_count: u32,

    /// Number of tables detected (if enabled)
    #[serde(default)]
    pub table_count: u32,
}

/// Batch processing response
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::BatchResponse;
///
/// let response = BatchResponse {
///     job_id: "batch123".to_string(),
///     status: "PROCESSING".to_string(),
///     total_files: 10,
///     successful: 9,
///     failed: 1,
///     job_ids: vec![],
///     batch_time_ms: 5000,
///     results: None,
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchResponse {
    /// Batch job identifier
    pub job_id: String,

    /// Processing status
    pub status: String,

    /// Total files processed
    pub total_files: usize,

    /// Number of successful extractions
    pub successful: usize,

    /// Number of failed extractions
    pub failed: usize,

    /// Array of individual job IDs
    pub job_ids: Vec<String>,

    /// Processing time in milliseconds
    pub batch_time_ms: u64,

    /// List of per-file results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<BatchFileResult>>,
}

/// Individual file result in batch processing
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchFileResult {
    /// File path or name
    pub file: String,

    /// Processing status (success, error)
    pub status: String,

    /// Error message if failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,

    /// Pages extracted
    pub pages: Option<u32>,

    /// Processing time in milliseconds
    pub time_ms: u64,
}

/// Batch processing statistics
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct BatchStats {
    /// Total elapsed time in seconds
    pub total_seconds: f32,

    /// Average time per file in seconds
    pub average_time_per_file: f32,

    /// Success rate percentage
    pub success_rate: f32,

    /// Files processed per second
    pub files_per_second: f32,
}

/// Health check response
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::HealthCheckResponse;
///
/// let response = HealthCheckResponse {
///     status: "healthy".to_string(),
///     version: "0.1.0".to_string(),
///     components: Default::default(),
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthCheckResponse {
    /// Overall health status
    pub status: String,

    /// API version
    pub version: String,

    /// Component health statuses
    pub components: std::collections::HashMap<String, String>,

    /// Uptime in seconds
    pub uptime_seconds: u64,
}

/// Readiness check response
///
/// Indicates whether the server is ready to accept requests.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ReadinessResponse {
    /// Whether the server is ready
    pub ready: bool,

    /// Reason if not ready
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Job status response
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::JobStatusResponse;
///
/// let response = JobStatusResponse {
///     job_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".to_string(),
///     status: "PROCESSING".to_string(),
///     progress: None,
///     error: None,
///     result: None,
///     created_at: "2024-01-01T00:00:00Z".to_string(),
///     updated_at: "2024-01-01T00:01:00Z".to_string(),
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JobStatusResponse {
    /// Unique job identifier
    pub job_id: String,

    /// Current job status
    pub status: String,

    /// Job progress information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<JobProgressResponse>,

    /// Result once job completes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,

    /// Error message if job failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,

    /// When job was created (ISO 8601)
    pub created_at: String,

    /// When job was last updated (ISO 8601)
    pub updated_at: String,
}

/// Job progress details
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct JobProgressResponse {
    /// Current progress count
    pub current: u32,

    /// Total items to process
    pub total: u32,

    /// Percentage complete
    pub percentage: f32,

    /// Estimated remaining time in seconds
    pub estimated_remaining_seconds: Option<u32>,
}

/// Configuration response
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::ConfigResponse;
///
/// let response = ConfigResponse {
///     ocr_enabled: false,
///     ocr_language: "eng".to_string(),
///     table_extraction_enabled: true,
///     table_min_rows: 2,
///     table_min_columns: 2,
///     image_extraction_enabled: false,
///     ai_enabled: false,
///     ollama_url: "http://localhost:11434".to_string(),
///     text_model: "llama3".to_string(),
///     vision_model: "llama3.2-vision".to_string(),
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConfigResponse {
    /// OCR feature enabled
    pub ocr_enabled: bool,

    /// OCR language preference
    #[serde(default)]
    pub ocr_language: String,

    /// Table extraction enabled
    pub table_extraction_enabled: bool,

    /// Minimum rows for table detection
    pub table_min_rows: usize,

    /// Minimum columns for table detection
    pub table_min_columns: usize,

    /// Image extraction enabled
    pub image_extraction_enabled: bool,

    /// AI features enabled
    pub ai_enabled: bool,

    /// Ollama server URL
    #[serde(default)]
    pub ollama_url: String,

    /// Text generation model
    #[serde(default)]
    pub text_model: String,

    /// Vision model for image analysis
    #[serde(default)]
    pub vision_model: String,
}

/// Validation result response
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ValidationResponse {
    /// Whether configuration is valid
    pub valid: bool,

    /// Validation errors
    #[serde(default)]
    pub errors: Vec<String>,

    /// Validation warnings
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// API error response
///
/// Returned for all error conditions.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    /// HTTP status code
    pub status: u16,

    /// Error message
    pub message: String,

    /// Error code
    pub error_code: String,

    /// Request ID for tracking
    pub request_id: String,

    /// Additional error details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<std::collections::HashMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response_success() {
        let response = ApiResponse::success("data".to_string(), 100);
        assert!(response.success);
        assert_eq!(response.data, Some("data".to_string()));
        assert!(response.error.is_none());
        assert_eq!(response.processing_time_ms, 100);
    }

    #[test]
    fn test_api_response_error() {
        let response = ApiResponse::error("something failed".to_string(), 50);
        assert!(!response.success);
        assert!(response.data.is_none());
        assert_eq!(response.error, Some("something failed".to_string()));
        assert_eq!(response.processing_time_ms, 50);
    }

    #[test]
    fn test_extract_response() {
        let response = ExtractResponse {
            text: "Test content".to_string(),
            page_count: 5,
            has_metadata: true,
            image_count: 2,
            table_count: 1,
        };
        assert_eq!(response.page_count, 5);
        assert_eq!(response.image_count, 2);
        assert_eq!(response.table_count, 1);
    }

    #[test]
    fn test_batch_response() {
        let response = BatchResponse {
            job_id: "batch123".to_string(),
            status: "COMPLETED".to_string(),
            total_files: 10,
            successful: 9,
            failed: 1,
            job_ids: vec![],
            batch_time_ms: 5000,
            results: None,
        };
        assert_eq!(response.total_files, 10);
        assert_eq!(response.successful, 9);
        assert_eq!(response.failed, 1);
    }

    #[test]
    fn test_health_response() {
        let response = HealthCheckResponse {
            status: "healthy".to_string(),
            version: "0.1.0".to_string(),
            components: Default::default(),
            uptime_seconds: 3600,
        };
        assert_eq!(response.status, "healthy");
        assert_eq!(response.uptime_seconds, 3600);
    }

    #[test]
    fn test_readiness_response_ready() {
        let response = ReadinessResponse {
            ready: true,
            reason: None,
        };
        assert!(response.ready);
        assert!(response.reason.is_none());
    }

    #[test]
    fn test_readiness_response_not_ready() {
        let response = ReadinessResponse {
            ready: false,
            reason: Some("Service initializing".to_string()),
        };
        assert!(!response.ready);
        assert_eq!(response.reason, Some("Service initializing".to_string()));
    }

    #[test]
    fn test_job_response() {
        let response = JobStatusResponse {
            job_id: "01ARZ3NDEKTSV4RRFFQ69G5FAV".to_string(),
            status: "PROCESSING".to_string(),
            progress: Some(JobProgressResponse {
                current: 5,
                total: 10,
                percentage: 50.0,
                estimated_remaining_seconds: Some(30),
            }),
            result: None,
            error: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:01:00Z".to_string(),
        };
        assert_eq!(response.status, "PROCESSING");
        assert!(response.progress.is_some());
        let progress = response.progress.unwrap();
        assert_eq!(progress.percentage, 50.0);
    }

    #[test]
    fn test_config_response() {
        let response = ConfigResponse {
            ocr_enabled: true,
            ocr_language: "eng".to_string(),
            table_extraction_enabled: true,
            table_min_rows: 2,
            table_min_columns: 2,
            image_extraction_enabled: true,
            ai_enabled: false,
            ollama_url: "http://localhost:11434".to_string(),
            text_model: "llama3".to_string(),
            vision_model: "llama3.2-vision".to_string(),
        };
        assert!(response.ocr_enabled);
        assert!(response.table_extraction_enabled);
        assert!(!response.ai_enabled);
    }

    #[test]
    fn test_validation_response_valid() {
        let response = ValidationResponse {
            valid: true,
            errors: vec![],
            warnings: vec![],
        };
        assert!(response.valid);
        assert!(response.errors.is_empty());
    }

    #[test]
    fn test_validation_response_invalid() {
        let response = ValidationResponse {
            valid: false,
            errors: vec!["Invalid config".to_string()],
            warnings: vec!["Missing OCR".to_string()],
        };
        assert!(!response.valid);
        assert_eq!(response.errors.len(), 1);
        assert_eq!(response.warnings.len(), 1);
    }

    #[test]
    fn test_error_response() {
        let response = ErrorResponse {
            status: 400,
            message: "Bad request".to_string(),
            error_code: "INVALID_REQUEST".to_string(),
            request_id: "req123".to_string(),
            details: None,
        };
        assert_eq!(response.status, 400);
        assert_eq!(response.error_code, "INVALID_REQUEST");
    }
}
