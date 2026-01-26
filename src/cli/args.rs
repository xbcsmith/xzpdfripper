//! CLI argument definitions using clap
//!
//! Defines all command-line arguments and subcommands for the PDF Ripper application.

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// PDF Ripper - Extract data from PDF files
///
/// A high-performance CLI tool for extracting text, metadata, and other
/// structured data from PDF documents.
///
/// # Examples
///
/// ```text
/// pdfripper extract input.pdf --output output.txt
/// pdfripper extract input.pdf --format json
/// pdfripper config show
/// ```
#[derive(Parser, Debug)]
#[command(name = "pdfripper")]
#[command(about = "Extract data from PDF files", long_about = None)]
#[command(version)]
#[command(author)]
pub struct Cli {
    /// The subcommand to execute
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging output
    ///
    /// When enabled, sets log level to DEBUG, showing detailed processing information.
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Path to configuration file
    ///
    /// Can also be set via PDFRIPPER_CONFIG environment variable.
    #[arg(short, long, global = true, env = "PDFRIPPER_CONFIG")]
    pub config: Option<PathBuf>,
}

/// Available subcommands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Extract text and metadata from a PDF file
    Extract {
        /// Input PDF file path
        #[arg(value_name = "INPUT")]
        input: PathBuf,

        /// Output file path (defaults to stdout)
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,

        /// Output format for extracted data
        #[arg(short, long, value_name = "FORMAT", default_value = "text")]
        format: OutputFormat,

        /// Include frontmatter in Markdown output
        #[arg(long)]
        frontmatter: bool,

        /// Detect and preserve heading structure
        #[arg(long, default_value = "true")]
        detect_headings: bool,

        /// Enable OCR for scanned PDFs
        #[arg(long)]
        ocr: bool,

        /// OCR language code (eng, spa, fra, etc.)
        #[arg(long, default_value = "eng")]
        ocr_language: String,

        /// OCR DPI for rendering (150-300 recommended)
        #[arg(long, default_value = "300")]
        ocr_dpi: u32,

        /// Minimum confidence threshold for OCR results (0.0-1.0)
        #[arg(long, default_value = "0.7")]
        ocr_confidence: f32,

        /// Extract images
        #[arg(long)]
        images: bool,

        /// Image output directory
        #[arg(long, default_value = "./images")]
        image_dir: PathBuf,

        /// Deduplicate images
        #[arg(long, default_value = "true")]
        deduplicate_images: bool,
    },

    /// Batch process multiple PDF files
    Batch {
        /// Input directory containing PDF files
        #[arg(value_name = "INPUT_DIR")]
        input: PathBuf,

        /// Output directory for results
        #[arg(short, long, value_name = "DIR")]
        output: PathBuf,

        /// File pattern to match (e.g., "*.pdf")
        #[arg(short, long, default_value = "*.pdf")]
        pattern: String,

        /// Continue processing on errors
        #[arg(long)]
        continue_on_error: bool,

        /// Output format for extracted data
        #[arg(short, long, value_name = "FORMAT", default_value = "text")]
        format: OutputFormat,

        /// Number of parallel workers
        #[arg(long, default_value = "4")]
        workers: usize,

        /// Enable OCR for scanned PDFs
        #[arg(long)]
        ocr: bool,

        /// OCR language code (eng, spa, fra, etc.)
        #[arg(long, default_value = "eng")]
        ocr_language: String,

        /// Extract images
        #[arg(long)]
        images: bool,

        /// Image output directory
        #[arg(long, default_value = "./images")]
        image_dir: PathBuf,
    },

    /// Manage configuration
    #[command(subcommand)]
    Config(ConfigCommand),
}

/// Configuration subcommands
#[derive(Subcommand, Debug)]
pub enum ConfigCommand {
    /// Show current configuration
    Show,

    /// Validate configuration file
    Validate,
}

/// Output format for extraction results
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    /// Plain text output (default)
    #[value(name = "text")]
    Text,

    /// JSON format output
    #[value(name = "json")]
    Json,

    /// Markdown format output
    #[value(name = "markdown")]
    Markdown,
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Text => write!(f, "text"),
            OutputFormat::Json => write!(f, "json"),
            OutputFormat::Markdown => write!(f, "markdown"),
        }
    }
}

// Re-export ConfigAction for backwards compatibility
pub use ConfigCommand as ConfigAction;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_display() {
        assert_eq!(OutputFormat::Text.to_string(), "text");
        assert_eq!(OutputFormat::Json.to_string(), "json");
        assert_eq!(OutputFormat::Markdown.to_string(), "markdown");
    }

    #[test]
    fn test_output_format_equality() {
        assert_eq!(OutputFormat::Text, OutputFormat::Text);
        assert_ne!(OutputFormat::Text, OutputFormat::Json);
        assert_ne!(OutputFormat::Json, OutputFormat::Markdown);
    }
}
