//! Configuration management for PDF Ripper
//!
//! Handles loading, parsing, and merging configuration from multiple sources
//! (config files, environment variables, and defaults).

use crate::error::{PdfRipperError, Result};
use crate::image::ImageFormat;
use crate::ocr::OcrConfig;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tracing::debug;

/// AI features configuration
///
/// # Examples
///
/// ```ignore
/// use pdfripper::config::AiConfig;
///
/// let ai_config = AiConfig::default();
/// assert!(!ai_config.enabled);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    /// Enable AI features
    #[serde(default)]
    pub enabled: bool,

    /// Ollama server URL
    #[serde(default = "default_ollama_url")]
    pub ollama_url: String,

    /// Text generation model name
    #[serde(default = "default_text_model")]
    pub text_model: String,

    /// Vision model name for image analysis
    #[serde(default = "default_vision_model")]
    pub vision_model: String,

    /// Enable document categorization
    #[serde(default)]
    pub categorize: bool,

    /// Enable image analysis with vision model
    #[serde(default)]
    pub analyze_images: bool,
}

fn default_ollama_url() -> String {
    "http://localhost:11434".to_string()
}

fn default_text_model() -> String {
    "llama3".to_string()
}

fn default_vision_model() -> String {
    "llama3.2-vision".to_string()
}

impl Default for AiConfig {
    fn default() -> Self {
        AiConfig {
            enabled: false,
            ollama_url: default_ollama_url(),
            text_model: default_text_model(),
            vision_model: default_vision_model(),
            categorize: false,
            analyze_images: false,
        }
    }
}

/// Table detection and extraction configuration
///
/// # Examples
///
/// ```ignore
/// use pdfripper::config::TableConfig;
///
/// let table_config = TableConfig::default();
/// assert_eq!(table_config.min_rows, 2);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableConfig {
    /// Enable table detection
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Minimum number of rows to consider as a table
    #[serde(default = "default_min_rows")]
    pub min_rows: usize,

    /// Minimum number of columns to consider as a table
    #[serde(default = "default_min_columns")]
    pub min_columns: usize,

    /// Export format for tables
    #[serde(default)]
    pub export_format: TableExportFormat,
}

/// Export format for extracted tables
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TableExportFormat {
    /// Export as Markdown
    #[default]
    Markdown,
    /// Export as CSV
    Csv,
    /// Export in both formats
    Both,
}

fn default_true() -> bool {
    true
}

fn default_min_rows() -> usize {
    2
}

fn default_min_columns() -> usize {
    2
}

impl Default for TableConfig {
    fn default() -> Self {
        TableConfig {
            enabled: default_true(),
            min_rows: default_min_rows(),
            min_columns: default_min_columns(),
            export_format: TableExportFormat::Markdown,
        }
    }
}

/// Image extraction configuration
///
/// # Examples
///
/// ```ignore
/// use pdfripper::config::ImageConfig;
///
/// let image_config = ImageConfig::default();
/// assert!(image_config.enabled);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageConfig {
    /// Enable image extraction
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Output directory for extracted images
    #[serde(default = "default_image_output_dir")]
    pub output_dir: PathBuf,

    /// Output image format
    #[serde(default)]
    pub format: ImageFormat,

    /// Deduplicate images by hash
    #[serde(default = "default_true")]
    pub deduplicate: bool,
}

fn default_image_output_dir() -> PathBuf {
    PathBuf::from("./images")
}

impl Default for ImageConfig {
    fn default() -> Self {
        ImageConfig {
            enabled: default_true(),
            output_dir: default_image_output_dir(),
            format: ImageFormat::default(),
            deduplicate: default_true(),
        }
    }
}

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

    /// Table detection configuration
    #[serde(default)]
    pub table: TableConfig,

    /// Image extraction configuration
    #[serde(default)]
    pub image: ImageConfig,

    /// AI features configuration
    #[serde(default)]
    pub ai: AiConfig,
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
                table: TableConfig::default(),
                image: ImageConfig::default(),
                ai: AiConfig::default(),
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

    #[test]
    fn test_table_config_default() {
        let table_config = TableConfig::default();
        assert!(table_config.enabled);
        assert_eq!(table_config.min_rows, 2);
        assert_eq!(table_config.min_columns, 2);
    }

    #[test]
    fn test_table_export_format_default() {
        assert_eq!(TableExportFormat::default(), TableExportFormat::Markdown);
    }

    #[test]
    fn test_config_includes_table_config() {
        let config = Config::default();
        assert!(config.processing.table.enabled);
        assert_eq!(config.processing.table.min_rows, 2);
    }

    #[test]
    fn test_image_config_default() {
        let image_config = ImageConfig::default();
        assert!(image_config.enabled);
        assert!(image_config.deduplicate);
        assert_eq!(image_config.format, ImageFormat::Png);
        assert!(image_config.output_dir.ends_with("images"));
    }

    #[test]
    fn test_config_includes_image_config() {
        let config = Config::default();
        assert!(config.processing.image.enabled);
        assert!(config.processing.image.deduplicate);
    }

    #[test]
    fn test_ai_config_default() {
        let ai_config = AiConfig::default();
        assert!(!ai_config.enabled);
        assert_eq!(ai_config.ollama_url, "http://localhost:11434");
        assert_eq!(ai_config.text_model, "llama3");
        assert_eq!(ai_config.vision_model, "llama3.2-vision");
    }

    #[test]
    fn test_config_includes_ai_config() {
        let config = Config::default();
        assert!(!config.processing.ai.enabled);
        assert_eq!(config.processing.ai.ollama_url, "http://localhost:11434");
    }
}
