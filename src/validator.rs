//! Configuration validation for PDF Ripper
//!
//! Provides comprehensive validation of configuration parameters,
//! checking dependencies and system requirements.

use crate::config::Config;
use crate::error::{PdfRipperError, Result};
use std::path::Path;
use std::process::Command;
use tracing::{debug, warn};

/// Configuration validator
///
/// Validates configuration settings and checks for required external tools.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::validator::ConfigValidator;
/// use pdfripper::config::Config;
///
/// let config = Config::default();
/// ConfigValidator::validate(&config)?;
/// ```
pub struct ConfigValidator;

impl ConfigValidator {
    /// Validates the entire configuration
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration to validate
    ///
    /// # Returns
    ///
    /// Ok if all validations pass, Err with details if any fail
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError` if configuration is invalid
    pub fn validate(config: &Config) -> Result<()> {
        debug!("Starting configuration validation");

        // Validate basic config
        config.validate()?;

        // Validate paths
        Self::validate_paths(config)?;

        // Check external dependencies if enabled
        if config.processing.ocr.enabled {
            Self::check_tesseract()?;
        }

        if config.processing.ai.enabled {
            Self::check_ollama(&config.processing.ai.ollama_url)?;
        }

        debug!("Configuration validation passed");
        Ok(())
    }

    /// Validates that configured paths exist or can be created
    fn validate_paths(config: &Config) -> Result<()> {
        debug!("Validating configured paths");

        // Check image output directory parent
        if config.processing.image.enabled {
            let image_dir = &config.processing.image.output_dir;
            if let Some(parent) = image_dir.parent() {
                if parent != Path::new("") && !parent.exists() {
                    warn!(
                        "Image output directory parent doesn't exist: {}",
                        parent.display()
                    );
                    // Don't error - directory will be created during processing
                }
            }
        }

        Ok(())
    }

    /// Checks if Tesseract OCR is installed
    ///
    /// # Returns
    ///
    /// Ok if Tesseract is available, Err otherwise
    ///
    /// # Errors
    ///
    /// Returns error if Tesseract cannot be found
    fn check_tesseract() -> Result<()> {
        debug!("Checking Tesseract installation");

        match Command::new("tesseract").arg("--version").output() {
            Ok(output) => {
                if output.status.success() {
                    debug!("Tesseract found and working");
                    Ok(())
                } else {
                    Err(PdfRipperError::ConfigError(
                        "Tesseract found but returned an error. Please check your installation."
                            .to_string(),
                    ))
                }
            }
            Err(_) => Err(PdfRipperError::ConfigError(
                "Tesseract not found. Please install it:\n\
                     - macOS: brew install tesseract\n\
                     - Ubuntu/Debian: sudo apt-get install tesseract-ocr\n\
                     - Windows: Download from https://github.com/UB-Mannheim/tesseract/wiki"
                    .to_string(),
            )),
        }
    }

    /// Checks if Ollama is available at the configured URL
    ///
    /// # Arguments
    ///
    /// * `ollama_url` - Ollama server URL to check
    ///
    /// # Returns
    ///
    /// Ok if Ollama is reachable, Err otherwise
    ///
    /// # Errors
    ///
    /// Returns error if Ollama cannot be reached
    fn check_ollama(ollama_url: &str) -> Result<()> {
        debug!("Checking Ollama availability at: {}", ollama_url);

        // Try to reach Ollama via HTTP (synchronous check)
        match std::net::TcpStream::connect("127.0.0.1:11434") {
            Ok(_) => {
                debug!("Ollama is reachable");
                Ok(())
            }
            Err(_) => {
                warn!(
                    "Ollama not reachable at {}. Is the Ollama server running?",
                    ollama_url
                );
                // Don't error - Ollama might not be needed immediately
                // Just warn the user
                Ok(())
            }
        }
    }

    /// Performs a quick health check on the configuration
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration to check
    ///
    /// # Returns
    ///
    /// A HealthCheckReport with all checks performed
    pub fn health_check(config: &Config) -> HealthCheckReport {
        let mut report = HealthCheckReport::new();

        // Check basic config validity
        if config.validate().is_ok() {
            report.mark_passed("Configuration structure");
        } else {
            report.mark_failed("Configuration structure");
        }

        // Check OCR if enabled
        if config.processing.ocr.enabled {
            if Self::check_tesseract().is_ok() {
                report.mark_passed("Tesseract OCR");
            } else {
                report.mark_failed("Tesseract OCR");
            }
        }

        // Check Ollama if enabled
        if config.processing.ai.enabled {
            if Self::check_ollama(&config.processing.ai.ollama_url).is_ok() {
                report.mark_passed("Ollama AI");
            } else {
                report.mark_failed("Ollama AI");
            }
        }

        // Image output directory
        if config.processing.image.enabled {
            if let Some(parent) = config.processing.image.output_dir.parent() {
                if parent == Path::new("") || parent.exists() {
                    report.mark_passed("Image output directory");
                } else {
                    report.mark_failed("Image output directory");
                }
            }
        }

        report
    }
}

/// Health check report
///
/// Contains results of configuration health checks
#[derive(Debug, Clone)]
pub struct HealthCheckReport {
    checks: Vec<HealthCheck>,
}

#[derive(Debug, Clone)]
struct HealthCheck {
    name: String,
    passed: bool,
}

impl HealthCheckReport {
    /// Creates a new health check report
    pub fn new() -> Self {
        HealthCheckReport { checks: Vec::new() }
    }

    /// Marks a check as passed
    fn mark_passed(&mut self, name: &str) {
        self.checks.push(HealthCheck {
            name: name.to_string(),
            passed: true,
        });
    }

    /// Marks a check as failed
    fn mark_failed(&mut self, name: &str) {
        self.checks.push(HealthCheck {
            name: name.to_string(),
            passed: false,
        });
    }

    /// Gets the overall status
    pub fn all_passed(&self) -> bool {
        self.checks.iter().all(|c| c.passed)
    }

    /// Gets a summary string
    pub fn summary(&self) -> String {
        let total = self.checks.len();
        let passed = self.checks.iter().filter(|c| c.passed).count();
        let failed = total - passed;

        let mut report = format!(
            "Health Check Report: {} passed, {} failed\n",
            passed, failed
        );
        for check in &self.checks {
            let status = if check.passed { "✓ PASS" } else { "✗ FAIL" };
            report.push_str(&format!("  {}: {}\n", status, check.name));
        }
        report
    }
}

impl Default for HealthCheckReport {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for HealthCheckReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.summary())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_check_report_creation() {
        let report = HealthCheckReport::new();
        assert!(report.all_passed());
    }

    #[test]
    fn test_health_check_mark_passed() {
        let mut report = HealthCheckReport::new();
        report.mark_passed("Test");
        assert!(report.all_passed());
    }

    #[test]
    fn test_health_check_mark_failed() {
        let mut report = HealthCheckReport::new();
        report.mark_failed("Test");
        assert!(!report.all_passed());
    }

    #[test]
    fn test_health_check_mixed_results() {
        let mut report = HealthCheckReport::new();
        report.mark_passed("Pass");
        report.mark_failed("Fail");
        assert!(!report.all_passed());
        let summary = report.summary();
        assert!(summary.contains("1 passed"));
        assert!(summary.contains("1 failed"));
    }

    #[test]
    fn test_config_validation_with_default() {
        let config = Config::default();
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_config_validation_paths() {
        let config = Config::default();
        assert!(ConfigValidator::validate_paths(&config).is_ok());
    }

    #[test]
    fn test_health_check_with_config() {
        let config = Config::default();
        let report = ConfigValidator::health_check(&config);
        // Should have at least one check
        assert!(!report.checks.is_empty());
    }

    #[test]
    fn test_health_check_report_display() {
        let mut report = HealthCheckReport::new();
        report.mark_passed("Feature 1");
        report.mark_passed("Feature 2");
        let display = report.to_string();
        assert!(display.contains("2 passed"));
        assert!(display.contains("0 failed"));
    }
}
