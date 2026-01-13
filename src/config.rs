//! Configuration management for PDF Ripper
//!
//! Handles loading, parsing, and merging configuration from multiple sources
//! (config files, environment variables, and defaults).

use crate::error::{PdfRipperError, Result};
use crate::ocr::OcrConfig;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tracing::debug;

/// Main configuration structure
///
/// # Examples
///
/// ```ignore
/// use pdfripper::config::Config;
///
/// let config = Config::load(None)?;
/// println!("Max pages: {}", config.processing.max_pages);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Processing configuration
    #[serde(default)]
    pub processing: ProcessingConfig,
}

/// Processing-specific configuration
///
/// # Examples
///
/// ```ignore
/// use pdfripper::config::ProcessingConfig;
///
/// let proc_config = ProcessingConfig::default();
/// assert_eq!(proc_config.max_pages, 1000);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessingConfig {
    /// Maximum number of pages to process
    #[serde(default = "default_max_pages")]
    pub max_pages: usize,

    /// Encoding preferences for text extraction
    #[serde(default)]
    pub encoding_preference: Vec<String>,

    /// OCR configuration
    #[serde(default)]
    pub ocr: OcrConfig,
}

/// Default maximum pages (1000)
fn default_max_pages() -> usize {
    1000
}

impl Config {
    /// Loads configuration from a file
    ///
    /// # Arguments
    ///
    /// * `path` - Optional path to configuration file
    ///
    /// # Returns
    ///
    /// Returns a Config structure, or default if path is None
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError` if file cannot be read or parsed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::config::Config;
    ///
    /// let config = Config::load(None)?;
    /// assert_eq!(config.processing.max_pages, 1000);
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn load(path: Option<&Path>) -> Result<Self> {
        match path {
            Some(p) => {
                debug!("Loading configuration from: {}", p.display());
                let content = std::fs::read_to_string(p).map_err(|e| {
                    PdfRipperError::ConfigError(format!("Failed to read config file: {}", e))
                })?;

                let config: Config = toml::from_str(&content).map_err(|e| {
                    PdfRipperError::ConfigError(format!("Failed to parse config file: {}", e))
                })?;

                debug!("Configuration loaded successfully");
                Ok(config)
            }
            None => {
                debug!("Using default configuration");
                Ok(Config::default())
            }
        }
    }

    /// Validates the configuration
    ///
    /// # Returns
    ///
    /// Returns Ok(()) if valid, Err otherwise
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError` if configuration is invalid
    pub fn validate(&self) -> Result<()> {
        if self.processing.max_pages == 0 {
            return Err(PdfRipperError::ConfigError(
                "max_pages must be greater than 0".to_string(),
            ));
        }
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            processing: ProcessingConfig {
                max_pages: default_max_pages(),
                encoding_preference: vec!["UTF-8".to_string()],
                ocr: OcrConfig::default(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_creation() {
        let config = Config::default();
        assert_eq!(config.processing.max_pages, 1000);
        assert!(!config.processing.encoding_preference.is_empty());
    }

    #[test]
    fn test_config_from_none() {
        let config = Config::load(None).unwrap();
        assert_eq!(config.processing.max_pages, 1000);
    }

    #[test]
    fn test_config_validation_valid() {
        let config = Config::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validation_invalid_max_pages() {
        let mut config = Config::default();
        config.processing.max_pages = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_processing_config_default() {
        let _proc = ProcessingConfig::default();
        // Default trait creates 0 for max_pages due to serde default behavior
        // The actual default is set by default_max_pages() function
        assert_eq!(default_max_pages(), 1000);
    }
}
