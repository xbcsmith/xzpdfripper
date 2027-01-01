//! REST API v1 module
//!
//! Provides versioned REST API endpoints for PDF processing with OpenAPI documentation.

pub mod handlers;
pub mod requests;
pub mod responses;

pub use requests::*;
pub use responses::*;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use std::sync::Arc;
use utoipa::OpenApi;

use crate::config::Config;

/// API state shared across handlers
///
/// Contains application configuration and shared resources.
#[derive(Clone)]
pub struct ApiState {
    /// Application configuration
    pub config: Arc<Config>,

    /// Server start time for uptime calculation
    pub start_time: std::time::SystemTime,
}

/// OpenAPI documentation for v1 API
///
/// Defines all endpoints, schemas, and operations available in the REST API.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "PDF Ripper API",
        version = "0.1.0",
        description = "High-performance REST API for extracting data from PDF files",
        contact(name = "PDF Ripper Team")
    ),
    servers(
        (url = "http://localhost:3000/api/v1", description = "Local development server"),
    )
)]
pub struct ApiDoc;

/// Create the v1 API router with all endpoints
///
/// # Arguments
///
/// * `config` - Application configuration
///
/// # Returns
///
/// Axum `Router` configured with all v1 endpoints
///
/// # Examples
///
/// ```ignore
/// use pdfripper::api::v1::create_router;
/// use pdfripper::config::Config;
/// use std::sync::Arc;
///
/// let config = Arc::new(Config::load(None)?);
/// let router = create_router(config);
/// ```
pub fn create_router(config: Arc<Config>) -> Router {
    let state = ApiState {
        config,
        start_time: std::time::SystemTime::now(),
    };

    Router::new()
        // Health endpoints
        .route("/health", get(handlers::health::health_check))
        .route("/health/ready", get(handlers::health::readiness))
        // Extract endpoints
        .route("/extract", post(handlers::extract::extract_single))
        .route(
            "/jobs/:job_id",
            get(handlers::extract::get_job_status).post(handlers::extract::cancel_job),
        )
        // Batch endpoints
        .route("/batch", post(handlers::batch::batch_process))
        // Configuration endpoints
        .route(
            "/config",
            get(handlers::config::get_config).post(handlers::config::update_config),
        )
        // OpenAPI docs endpoint
        .route(
            "/openapi.json",
            get(|| async {
                axum::Json(serde_json::json!({
                    "openapi": "3.0.0",
                    "info": {
                        "title": "PDF Ripper API",
                        "version": "0.1.0",
                        "description": "High-performance REST API for extracting data from PDF files"
                    },
                    "servers": [
                        {
                            "url": "http://localhost:3000/api/v1",
                            "description": "Local development server"
                        }
                    ]
                }))
            }),
        )
        .with_state(state)
        .layer(DefaultBodyLimit::max(104857600)) // 100MB limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_state_creation() {
        let config = Arc::new(Config::default());
        let state = ApiState {
            config: config.clone(),
            start_time: std::time::SystemTime::now(),
        };
        assert!(Arc::strong_count(&state.config) > 0);
    }
}
