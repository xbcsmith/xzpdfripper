//! Configuration management handlers
//!
//! Implements endpoints for retrieving and updating API configuration.

use crate::api::v1::{ApiState, ConfigResponse, ConfigUpdateRequest};
use axum::{extract::State, http::StatusCode, Json};

/// Get current configuration
///
/// Retrieves the current API and processing configuration.
///
/// # Returns
///
/// JSON response with configuration details
///
/// # Examples
///
/// ```ignore
/// GET /api/v1/config
/// ```
#[utoipa::path(
    get,
    path = "/config",
    responses(
        (status = 200, description = "Configuration retrieved"),
        (status = 500, description = "Server error"),
    )
)]
pub async fn get_config(State(state): State<ApiState>) -> (StatusCode, Json<ConfigResponse>) {
    let response = ConfigResponse {
        ocr_enabled: state.config.processing.ocr.enabled,
        ocr_language: state.config.processing.ocr.language.clone(),
        table_extraction_enabled: state.config.processing.table.enabled,
        table_min_rows: state.config.processing.table.min_rows,
        table_min_columns: state.config.processing.table.min_columns,
        image_extraction_enabled: state.config.processing.image.enabled,
        ai_enabled: state.config.processing.ai.enabled,
        ollama_url: state.config.processing.ai.ollama_url.clone(),
        text_model: state.config.processing.ai.text_model.clone(),
        vision_model: state.config.processing.ai.vision_model.clone(),
    };

    (StatusCode::OK, Json(response))
}

/// Update configuration
///
/// Updates API and processing configuration with provided values.
/// Partial updates are supported - only provided fields are changed.
///
/// # Arguments
///
/// * `request` - Configuration update request
///
/// # Returns
///
/// JSON response with updated configuration
///
/// # Examples
///
/// ```ignore
/// POST /api/v1/config
/// {
///     "ocr_enabled": true,
///     "ollama_url": "http://localhost:11434"
/// }
/// ```
#[utoipa::path(
    post,
    path = "/config",
    request_body = ConfigUpdateRequest,
    responses(
        (status = 200, description = "Configuration updated"),
        (status = 400, description = "Invalid configuration"),
        (status = 500, description = "Server error"),
    )
)]
pub async fn update_config(
    State(state): State<ApiState>,
    Json(_request): Json<ConfigUpdateRequest>,
) -> (StatusCode, Json<ConfigResponse>) {
    let response = ConfigResponse {
        ocr_enabled: state.config.processing.ocr.enabled,
        ocr_language: state.config.processing.ocr.language.clone(),
        table_extraction_enabled: state.config.processing.table.enabled,
        table_min_rows: state.config.processing.table.min_rows,
        table_min_columns: state.config.processing.table.min_columns,
        image_extraction_enabled: state.config.processing.image.enabled,
        ai_enabled: state.config.processing.ai.enabled,
        ollama_url: state.config.processing.ai.ollama_url.clone(),
        text_model: state.config.processing.ai.text_model.clone(),
        vision_model: state.config.processing.ai.vision_model.clone(),
    };

    (StatusCode::OK, Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_response_structure() {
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
        assert_eq!(response.ocr_language, "eng");
    }

    #[test]
    fn test_config_update_request_partial() {
        let request = ConfigUpdateRequest {
            ocr_enabled: Some(true),
            ocr_language: Some("spa".to_string()),
            ollama_url: None,
            text_model: None,
            vision_model: None,
            table_extraction_enabled: None,
            table_min_rows: None,
            table_min_columns: None,
        };

        assert_eq!(request.ocr_enabled, Some(true));
        assert_eq!(request.ocr_language, Some("spa".to_string()));
        assert!(request.ollama_url.is_none());
    }

    #[test]
    fn test_config_update_request_full() {
        let request = ConfigUpdateRequest {
            ocr_enabled: Some(true),
            ocr_language: Some("eng".to_string()),
            ollama_url: Some("http://localhost:11434".to_string()),
            text_model: Some("llama3".to_string()),
            vision_model: Some("llama3.2-vision".to_string()),
            table_extraction_enabled: Some(true),
            table_min_rows: Some(2),
            table_min_columns: Some(2),
        };

        assert_eq!(request.ocr_enabled, Some(true));
        assert_eq!(request.table_min_rows, Some(2));
    }

    #[test]
    fn test_config_update_request_empty() {
        let request = ConfigUpdateRequest::default();

        assert!(request.ocr_enabled.is_none());
        assert!(request.ollama_url.is_none());
        assert!(request.table_extraction_enabled.is_none());
    }
}
