//! Integration tests for PDF Ripper
//!
//! Tests the complete workflow of extracting PDFs and producing output.

use pdfripper::cli::args::OutputFormat;
use pdfripper::config::Config;

#[test]
fn test_config_load_default() {
    let config = Config::load(None).expect("Failed to load default config");
    assert_eq!(config.processing.max_pages, 1000);
    assert!(!config.processing.encoding_preference.is_empty());
}

#[test]
fn test_config_validate_success() {
    let config = Config::default();
    assert!(config.validate().is_ok());
}

#[test]
fn test_config_validate_fails_with_zero_pages() {
    let mut config = Config::default();
    config.processing.max_pages = 0;
    assert!(config.validate().is_err());
}

#[test]
fn test_output_format_text_display() {
    let format = OutputFormat::Text;
    assert_eq!(format.to_string(), "text");
}

#[test]
fn test_output_format_json_display() {
    let format = OutputFormat::Json;
    assert_eq!(format.to_string(), "json");
}

#[test]
fn test_extract_command_with_nonexistent_file() {
    use std::path::PathBuf;

    let nonexistent = PathBuf::from("/nonexistent/file.pdf");
    let config = Config::default();

    // This should fail gracefully
    let result =
        pdfripper::cli::commands::execute_extract(&nonexistent, None, OutputFormat::Text, &config);

    assert!(result.is_err());
}

#[test]
fn test_config_creation() {
    let config = Config::default();
    assert_eq!(config.processing.max_pages, 1000);
}

#[test]
fn test_processing_config_encoding_preference() {
    let config = Config::default();
    assert!(config
        .processing
        .encoding_preference
        .contains(&"UTF-8".to_string()));
}
