//! Extract command implementation
//!
//! Handles PDF text and metadata extraction with various output formats.

use crate::cli::args::OutputFormat;
use crate::config::Config;
use crate::error::Result;
use crate::pdf::PdfParser;
use std::io::Write;
use std::path::Path;
use tracing::{debug, info};

/// Executes the extract command
///
/// Loads a PDF, extracts text and metadata, and outputs in the specified format.
///
/// # Arguments
///
/// * `input` - Path to the input PDF file
/// * `output` - Optional path to output file (defaults to stdout)
/// * `format` - Output format (text or JSON)
/// * `config` - Application configuration
///
/// # Returns
///
/// Returns `Result<()>` indicating success or failure
///
/// # Errors
///
/// Returns `PdfRipperError` if:
/// - PDF file cannot be read
/// - PDF parsing fails
/// - Output file cannot be written
///
/// # Examples
///
/// ```ignore
/// use pdfripper::cli::args::OutputFormat;
/// use pdfripper::config::Config;
/// use pdfripper::cli::commands::execute_extract;
/// use std::path::Path;
///
/// let config = Config::default();
/// execute_extract(Path::new("input.pdf"), None, OutputFormat::Text, &config)?;
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub fn execute_extract(
    input: &Path,
    output: Option<&Path>,
    format: OutputFormat,
    _config: &Config,
) -> Result<()> {
    info!("Starting extraction from: {}", input.display());

    // Load and parse the PDF
    debug!("Loading PDF document");
    let document = PdfParser::load(input)?;

    info!(
        "Successfully loaded PDF with {} pages",
        document.pages.len()
    );

    // Extract text from all pages
    debug!("Extracting text from all pages");
    let mut all_text = String::new();
    for (idx, page) in document.pages.iter().enumerate() {
        debug!("Processing page {}/{}", idx + 1, document.pages.len());

        // Extract text from text blocks
        let page_text = page
            .text_blocks
            .iter()
            .map(|block| block.content.clone())
            .collect::<Vec<_>>()
            .join(" ");

        if !page_text.is_empty() {
            all_text.push_str(&page_text);
            all_text.push('\n');
        }
    }

    debug!("Extraction complete, {} bytes of text", all_text.len());

    // Format and output results
    let output_content = match format {
        OutputFormat::Text => all_text,
        OutputFormat::Json => {
            debug!("Formatting output as JSON");
            let json = serde_json::json!({
                "metadata": {
                    "title": document.metadata.title,
                    "author": document.metadata.author,
                    "subject": document.metadata.subject,
                    "creator": document.metadata.creator,
                    "producer": document.metadata.producer,
                    "creation_date": document.metadata.creation_date,
                    "modification_date": document.metadata.modification_date,
                    "page_count": document.metadata.page_count,
                },
                "pages": document.pages.len(),
                "text": all_text,
            });
            serde_json::to_string_pretty(&json).unwrap_or_default()
        }
    };

    // Write output
    debug!("Writing output");
    write_output(output, output_content.as_bytes())?;

    info!("Extraction completed successfully");
    Ok(())
}

/// Writes output to file or stdout
///
/// # Arguments
///
/// * `path` - Optional path to output file
/// * `content` - The content to write
///
/// # Returns
///
/// Returns `Result<()>` indicating success or failure
///
/// # Errors
///
/// Returns `PdfRipperError` if output cannot be written
fn write_output(path: Option<&Path>, content: &[u8]) -> Result<()> {
    match path {
        Some(p) => {
            debug!("Writing output to file: {}", p.display());
            std::fs::write(p, content)?;
            info!("Output written to: {}", p.display());
        }
        None => {
            debug!("Writing output to stdout");
            std::io::stdout().write_all(content)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_output_to_stdout() {
        let result = write_output(None, b"test content");
        assert!(result.is_ok());
    }

    #[test]
    fn test_output_format_selection() {
        let text_format = OutputFormat::Text;
        let json_format = OutputFormat::Json;
        assert_eq!(text_format.to_string(), "text");
        assert_eq!(json_format.to_string(), "json");
    }
}
