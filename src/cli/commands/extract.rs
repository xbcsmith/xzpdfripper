//! Extract command implementation
//!
//! Handles PDF text and metadata extraction with various output formats,
//! including text, JSON, and Markdown.

use crate::cli::args::OutputFormat;
use crate::config::Config;
use crate::error::Result;
use crate::markdown::{MarkdownConfig, MarkdownConverter, StructureAnalyzer};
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
/// * `format` - Output format (text, JSON, or Markdown)
/// * `frontmatter` - Whether to include frontmatter in Markdown
/// * `detect_headings` - Whether to detect heading structure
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
/// execute_extract(
///     Path::new("input.pdf"),
///     None,
///     OutputFormat::Markdown,
///     true,
///     true,
///     false,
///     "eng",
///     300,
///     0.7,
///     &config
/// )?;
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
#[allow(clippy::too_many_arguments)]
pub fn execute_extract(
    input: &Path,
    output: Option<&Path>,
    format: OutputFormat,
    frontmatter: bool,
    detect_headings: bool,
    _ocr_enabled: bool,
    _ocr_language: &str,
    _ocr_dpi: u32,
    _ocr_confidence: f32,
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

    // Format and output results based on format type
    let output_content = match format {
        OutputFormat::Text => {
            debug!("Extracting text in plain text format");
            extract_plain_text(&document)?
        }
        OutputFormat::Json => {
            debug!("Formatting output as JSON");
            extract_json(&document)?
        }
        OutputFormat::Markdown => {
            debug!("Converting to Markdown format");
            extract_markdown(&document, frontmatter, detect_headings)?
        }
    };

    debug!(
        "Extraction complete, {} bytes of output",
        output_content.len()
    );

    // Write output
    debug!("Writing output");
    write_output(output, output_content.as_bytes())?;

    info!("Extraction completed successfully");
    Ok(())
}

/// Extracts text in plain text format
fn extract_plain_text(document: &crate::types::PdfDocument) -> Result<String> {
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

    Ok(all_text)
}

/// Extracts content as JSON
fn extract_json(document: &crate::types::PdfDocument) -> Result<String> {
    // Extract all text
    let mut all_text = String::new();
    for page in &document.pages {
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

    Ok(serde_json::to_string_pretty(&json).unwrap_or_default())
}

/// Extracts content as Markdown
fn extract_markdown(
    document: &crate::types::PdfDocument,
    include_frontmatter: bool,
    detect_headings: bool,
) -> Result<String> {
    // Analyze document structure
    let structure = StructureAnalyzer::analyze_pages(&document.pages);

    // Create markdown converter
    let config = MarkdownConfig {
        include_frontmatter,
        detect_headings,
    };
    let converter = MarkdownConverter::new(config);

    // Convert to markdown
    let markdown = converter.convert(&structure, Some(&document.metadata))?;

    // Return full markdown (frontmatter + content)
    Ok(markdown.full_text())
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
        let md_format = OutputFormat::Markdown;
        assert_eq!(text_format.to_string(), "text");
        assert_eq!(json_format.to_string(), "json");
        assert_eq!(md_format.to_string(), "markdown");
    }
}
