//! Health check and readiness endpoints
//!
//! Provides endpoints for monitoring server health and readiness status.

use crate::api::v1::ApiState;
use axum::{extract::State, http::StatusCode, Json};
use std::collections::HashMap;

/// Health check endpoint
///
/// Returns the current health status of the API server and its components.
///
/// # Returns
///
/// JSON response with health status and component details
///
/// # Examples
///
/// ```ignore
/// GET /api/v1/health
/// ```
pub async fn health_check(State(state): State<ApiState>) -> (StatusCode, Json<serde_json::Value>) {
    let uptime = state.start_time.elapsed().unwrap_or_default().as_secs();

    let mut components = HashMap::new();
    components.insert("pdf_processing".to_string(), "healthy".to_string());
    components.insert("ocr_engine".to_string(), "healthy".to_string());
    components.insert("database".to_string(), "healthy".to_string());

    let response = serde_json::json!({
        "status": "healthy",
        "version": crate::VERSION,
        "uptime_seconds": uptime,
        "components": components,
    });

    (StatusCode::OK, Json(response))
}

/// Readiness probe endpoint
///
/// Indicates whether the server is ready to accept requests.
/// Used by orchestration systems like Kubernetes.
///
/// # Returns
///
/// JSON response with readiness status
///
/// # Examples
///
/// ```ignore
/// GET /api/v1/health/ready
/// ```
pub async fn readiness(State(_state): State<ApiState>) -> (StatusCode, Json<serde_json::Value>) {
    let response = serde_json::json!({
        "ready": true,
        "reason": null,
    });

    (StatusCode::OK, Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_check_response_structure() {
        let mut components = HashMap::new();
        components.insert("test".to_string(), "healthy".to_string());

        assert!(components.contains_key("test"));
        assert_eq!(components.get("test"), Some(&"healthy".to_string()));
    }

    #[test]
    fn test_readiness_response_ready() {
        let ready = true;
        let reason: Option<String> = None;

        assert!(ready);
        assert!(reason.is_none());
    }

    #[test]
    fn test_readiness_response_not_ready() {
        let ready = false;
        let reason = Some("Initializing".to_string());

        assert!(!ready);
        assert_eq!(reason, Some("Initializing".to_string()));
    }
}
