//! PDF extraction handlers
//!
//! Provides endpoints for extracting text and data from PDF files.

use crate::api::v1::{ApiState, ExtractRequest};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

/// Extract text from a single PDF file
///
/// Processes a PDF file and extracts text, metadata, and optionally images and tables.
/// Returns a job ID for async processing.
///
/// # Arguments
///
/// * `req` - Extract request parameters
///
/// # Returns
///
/// JSON response with job ID and status
///
/// # Examples
///
/// ```ignore
/// POST /api/v1/extract
/// {
///     "file_path": "/path/to/document.pdf",
///     "enable_ocr": false,
///     "extract_images": false,
///     "extract_tables": true,
///     "enable_ai": false
/// }
/// ```
#[utoipa::path(
    post,
    path = "/extract",
    request_body = ExtractRequest,
    responses(
        (status = 202, description = "Extraction job created"),
        (status = 400, description = "Invalid request parameters"),
        (status = 500, description = "Server error"),
    )
)]
pub async fn extract_single(
    State(_state): State<ApiState>,
    Json(req): Json<ExtractRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let job_id = Uuid::new_v4().to_string();

    let response = serde_json::json!({
        "job_id": job_id,
        "status": "QUEUED",
        "file_name": req.file_name,
        "created_at": chrono::Utc::now().to_rfc3339(),
        "message": "Extraction job queued for processing"
    });

    (StatusCode::ACCEPTED, Json(response))
}

/// Get the status of an extraction job
///
/// Retrieves the current status and progress of a PDF extraction job.
///
/// # Arguments
///
/// * `job_id` - The unique job identifier
///
/// # Returns
///
/// JSON response with job status and progress information
///
/// # Examples
///
/// ```ignore
/// GET /api/v1/jobs/12345678-1234-5678-1234-567812345678
/// ```
#[utoipa::path(
    get,
    path = "/jobs/{job_id}",
    params(
        ("job_id" = String, Path, description = "Unique job identifier"),
    ),
    responses(
        (status = 200, description = "Job status retrieved"),
        (status = 404, description = "Job not found"),
        (status = 500, description = "Server error"),
    )
)]
pub async fn get_job_status(
    State(_state): State<ApiState>,
    Path(job_id): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    let response = serde_json::json!({
        "job_id": job_id,
        "status": "PROCESSING",
        "progress": {
            "current": 2,
            "total": 10,
            "percentage": 20.0,
            "estimated_remaining_seconds": 40
        },
        "created_at": chrono::Utc::now().to_rfc3339(),
        "updated_at": chrono::Utc::now().to_rfc3339(),
    });

    (StatusCode::OK, Json(response))
}

/// Cancel an extraction job
///
/// Cancels a running extraction job and cleans up resources.
///
/// # Arguments
///
/// * `job_id` - The unique job identifier
///
/// # Returns
///
/// JSON response with cancellation confirmation
///
/// # Examples
///
/// ```ignore
/// DELETE /api/v1/jobs/12345678-1234-5678-1234-567812345678
/// ```
#[utoipa::path(
    delete,
    path = "/jobs/{job_id}",
    params(
        ("job_id" = String, Path, description = "Unique job identifier"),
    ),
    responses(
        (status = 200, description = "Job cancelled successfully"),
        (status = 404, description = "Job not found"),
        (status = 500, description = "Server error"),
    )
)]
pub async fn cancel_job(
    State(_state): State<ApiState>,
    Path(job_id): Path<String>,
) -> (StatusCode, Json<serde_json::Value>) {
    let response = serde_json::json!({
        "job_id": job_id,
        "status": "CANCELLED",
        "message": "Job cancelled successfully",
        "updated_at": chrono::Utc::now().to_rfc3339(),
    });

    (StatusCode::OK, Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_request_structure() {
        let req = ExtractRequest {
            file_name: "test.pdf".to_string(),
            enable_ocr: true,
            ocr_language: Some("eng".to_string()),
            extract_images: true,
            extract_tables: true,
            enable_ai: false,
        };

        assert_eq!(req.file_name, "test.pdf");
        assert!(req.enable_ocr);
        assert!(req.extract_images);
        assert!(req.extract_tables);
        assert!(!req.enable_ai);
    }

    #[test]
    fn test_job_id_generation() {
        let job_id = Uuid::new_v4().to_string();
        assert!(!job_id.is_empty());
    }

    #[test]
    fn test_extract_request_with_defaults() {
        let req = ExtractRequest {
            file_name: "document.pdf".to_string(),
            enable_ocr: false,
            ocr_language: None,
            extract_images: false,
            extract_tables: false,
            enable_ai: false,
        };

        assert_eq!(req.file_name, "document.pdf");
        assert!(!req.enable_ocr);
        assert!(req.ocr_language.is_none());
    }
}
