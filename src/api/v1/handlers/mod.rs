//! HTTP request handlers for REST API endpoints
//!
//! Provides handler functions for all API endpoints organized by functionality.

pub mod batch;
pub mod config;
pub mod extract;
pub mod health;

pub use batch::batch_process;
pub use config::{get_config, update_config};
pub use extract::{cancel_job, extract_single, get_job_status};
pub use health::{health_check, readiness};
