//! REST API module for PDF Ripper
//!
//! Provides a complete REST API for PDF processing with OpenAPI documentation,
//! async job handling, and Swagger UI integration.
//!
//! # Features
//!
//! - **Versioned Endpoints**: `/api/v1/*` namespace for forward compatibility
//! - **OpenAPI Documentation**: Automatic OpenAPI spec generation
//! - **Swagger UI**: Interactive API documentation at `/docs`
//! - **Job Management**: Track async processing with job IDs and status
//! - **Health Checks**: Kubernetes-compatible health and readiness endpoints
//! - **Batch Processing**: Parallel PDF extraction with progress tracking
//! - **Configuration**: Runtime configuration updates via API
//!
//! # Example
//!
//! ```ignore
//! use pdfripper::api::v1::create_router;
//! use std::sync::Arc;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let config = Arc::new(pdfripper::Config::load(None)?);
//!     let router = create_router(config);
//!     let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
//!     axum::serve(listener, router).await?;
//!     Ok(())
//! }
//! ```

pub mod v1;

pub use v1::{
    create_router, ApiDoc, ApiState, BatchRequest, BatchResponse, ConfigResponse,
    ConfigUpdateRequest, ExtractRequest, ExtractResponse, HealthCheckResponse, JobStatusResponse,
    ReadinessResponse,
};

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// API error type
///
/// Represents errors that can occur in API operations.
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status code
    pub status: StatusCode,
    /// Error message
    pub message: String,
    /// Error code for programmatic handling
    pub code: String,
}

impl ApiError {
    /// Create a new API error
    pub fn new(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        ApiError {
            status,
            message: message.into(),
            code: code.into(),
        }
    }

    /// Bad request error (400)
    pub fn bad_request(message: impl Into<String>) -> Self {
        ApiError::new(StatusCode::BAD_REQUEST, "BAD_REQUEST", message)
    }

    /// Unauthorized error (401)
    pub fn unauthorized(message: impl Into<String>) -> Self {
        ApiError::new(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", message)
    }

    /// Not found error (404)
    pub fn not_found(message: impl Into<String>) -> Self {
        ApiError::new(StatusCode::NOT_FOUND, "NOT_FOUND", message)
    }

    /// Conflict error (409)
    pub fn conflict(message: impl Into<String>) -> Self {
        ApiError::new(StatusCode::CONFLICT, "CONFLICT", message)
    }

    /// Internal server error (500)
    pub fn internal_error(message: impl Into<String>) -> Self {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR", message)
    }

    /// Service unavailable error (503)
    pub fn unavailable(message: impl Into<String>) -> Self {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "SERVICE_UNAVAILABLE",
            message,
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({
            "error": {
                "code": self.code,
                "message": self.message,
                "status": self.status.as_u16(),
            }
        });

        (self.status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_error_bad_request() {
        let err = ApiError::bad_request("Invalid input");
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert_eq!(err.code, "BAD_REQUEST");
        assert_eq!(err.message, "Invalid input");
    }

    #[test]
    fn test_api_error_not_found() {
        let err = ApiError::not_found("Resource not found");
        assert_eq!(err.status, StatusCode::NOT_FOUND);
        assert_eq!(err.code, "NOT_FOUND");
    }

    #[test]
    fn test_api_error_internal() {
        let err = ApiError::internal_error("Server error");
        assert_eq!(err.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(err.code, "INTERNAL_ERROR");
    }

    #[test]
    fn test_api_error_unauthorized() {
        let err = ApiError::unauthorized("Authentication required");
        assert_eq!(err.status, StatusCode::UNAUTHORIZED);
        assert_eq!(err.code, "UNAUTHORIZED");
    }

    #[test]
    fn test_api_error_conflict() {
        let err = ApiError::conflict("Resource already exists");
        assert_eq!(err.status, StatusCode::CONFLICT);
        assert_eq!(err.code, "CONFLICT");
    }

    #[test]
    fn test_api_error_unavailable() {
        let err = ApiError::unavailable("Service temporarily unavailable");
        assert_eq!(err.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(err.code, "SERVICE_UNAVAILABLE");
    }
}
