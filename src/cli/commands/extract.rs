//! Extract command implementation
//!
//! Handles PDF text and metadata extraction with various output formats,
//! including text, JSON, and Markdown.

use crate::cli::args::OutputFormat;
use crate::config::Config;
use crate::error::{PdfRipperError, Result};
use crate::image::{ImageExtractor, ImageFormat, ImageProcessor, ImageReference, ImageStorage};
use crate::markdown::{MarkdownConfig, MarkdownConverter, StructureAnalyzer};
use crate::pdf::PdfParser;
use lopdf::Document;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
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
/// * `images` - Whether to extract images
/// * `image_dir` - Output directory for extracted images
/// * `deduplicate_images` - Whether to deduplicate images by hash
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
///     false,
///     Path::new("images"),
///     true,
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
    images: bool,
    image_dir: &Path,
    deduplicate_images: bool,
    config: &Config,
) -> Result<()> {
    info!("Starting extraction from: {}", input.display());

    // Load and parse the PDF
    debug!("Loading PDF document");
    let document = PdfParser::load(input)?;

    info!(
        "Successfully loaded PDF with {} pages",
        document.pages.len()
    );

    let image_settings = resolve_image_settings(images, image_dir, deduplicate_images, config);

    let image_references = if let Some(settings) = image_settings {
        debug!("Extracting images from PDF");
        extract_and_store_images(input, &settings)?
    } else {
        Vec::new()
    };

    // Format and output results based on format type
    let mut output_content = match format {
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

    if matches!(format, OutputFormat::Markdown) && !image_references.is_empty() {
        let converter = MarkdownConverter::new(MarkdownConfig {
            include_frontmatter: frontmatter,
            detect_headings,
        });
        converter.insert_image_references(&mut output_content, &image_references);
    }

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

struct ImageExtractionSettings {
    output_dir: PathBuf,
    deduplicate: bool,
    target_format: ImageFormat,
}

fn resolve_image_settings(
    images: bool,
    image_dir: &Path,
    deduplicate_images: bool,
    config: &Config,
) -> Option<ImageExtractionSettings> {
    if images {
        Some(ImageExtractionSettings {
            output_dir: image_dir.to_path_buf(),
            deduplicate: deduplicate_images,
            target_format: config.processing.image.format,
        })
    } else if config.processing.image.enabled {
        Some(ImageExtractionSettings {
            output_dir: config.processing.image.output_dir.clone(),
            deduplicate: config.processing.image.deduplicate,
            target_format: config.processing.image.format,
        })
    } else {
        None
    }
}

fn extract_and_store_images(
    input: &Path,
    settings: &ImageExtractionSettings,
) -> Result<Vec<ImageReference>> {
    let document = Document::load(input).map_err(|e| {
        PdfRipperError::ExtractionError(format!("Failed to load PDF for image extraction: {}", e))
    })?;

    let mut storage = ImageStorage::new(settings.output_dir.clone(), "{page}_{id}".to_string());
    let mut references = Vec::new();

    for (page_number, page_id) in document.get_pages() {
        let images = ImageExtractor::extract_from_page(&document, page_id, page_number)?;
        for image in images {
            let normalized = normalize_image_format(image, settings.target_format)?;
            let reference = storage.save(&normalized, settings.deduplicate)?;
            references.push(reference);
        }
    }

    Ok(references)
}

fn normalize_image_format(
    mut image: crate::image::ExtractedImage,
    target_format: ImageFormat,
) -> Result<crate::image::ExtractedImage> {
    if image.format == target_format {
        return Ok(image);
    }

    let data = ImageProcessor::convert_bytes(&image.data, image.format, target_format)?;
    let hash = calculate_hash(&data);

    image.data = data;
    image.format = target_format;
    image.hash = hash;

    Ok(image)
}

fn calculate_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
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
