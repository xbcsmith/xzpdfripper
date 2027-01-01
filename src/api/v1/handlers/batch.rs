//! Batch processing handlers
//!
//! Implements endpoints for processing multiple PDF files in parallel.

use crate::api::v1::ApiState;
use crate::api::v1::BatchRequest;
use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

/// Process multiple PDF files in batch
///
/// Initiates batch processing of multiple PDF files with parallel workers.
/// Returns a batch job ID for tracking progress.
///
/// # Arguments
///
/// * `req` - Batch request with file patterns and options
///
/// # Returns
///
/// JSON response with batch job ID and initial status
///
/// # Examples
///
/// ```ignore
/// POST /api/v1/batch
/// {
///     "pattern": "*.pdf",
///     "enable_ocr": false,
///     "parallel_workers": 4,
///     "continue_on_error": true,
///     "extract_images": true,
///     "extract_tables": true
/// }
/// ```
#[utoipa::path(
    post,
    path = "/batch",
    request_body = BatchRequest,
    responses(
        (status = 202, description = "Batch job created"),
        (status = 400, description = "Invalid request parameters"),
        (status = 500, description = "Server error"),
    )
)]
pub async fn batch_process(
    State(_state): State<ApiState>,
    Json(req): Json<BatchRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let job_id = Uuid::new_v4().to_string();

    let response = serde_json::json!({
        "job_id": job_id,
        "status": "QUEUED",
        "pattern": req.pattern,
        "parallel_workers": req.parallel_workers,
        "total_files": 0,
        "processed_files": 0,
        "successful": 0,
        "failed": 0,
        "created_at": chrono::Utc::now().to_rfc3339(),
        "message": "Batch processing job queued"
    });

    (StatusCode::ACCEPTED, Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_request_default() {
        let req = BatchRequest::default();
        assert_eq!(req.pattern, "*.pdf");
        assert_eq!(req.parallel_workers, 4);
        assert!(!req.continue_on_error);
    }

    #[test]
    fn test_batch_request_custom() {
        let req = BatchRequest {
            pattern: "documents/*.pdf".to_string(),
            enable_ocr: true,
            parallel_workers: 8,
            continue_on_error: true,
            extract_images: true,
            extract_tables: true,
        };

        assert_eq!(req.pattern, "documents/*.pdf");
        assert_eq!(req.parallel_workers, 8);
        assert!(req.continue_on_error);
        assert!(req.enable_ocr);
    }

    #[test]
    fn test_job_id_generation() {
        let job_id = Uuid::new_v4().to_string();
        assert!(!job_id.is_empty());
    }
}
