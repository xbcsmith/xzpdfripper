//! Integration tests for PDF Ripper
//!
//! Tests the complete workflow of extracting PDFs and producing output.

use xzpdfripper::cli::args::OutputFormat;
use xzpdfripper::config::Config;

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
fn test_output_format_markdown_display() {
    let format = OutputFormat::Markdown;
    assert_eq!(format.to_string(), "markdown");
}

#[test]
fn test_extract_command_with_nonexistent_file() {
    use std::path::PathBuf;

    let nonexistent = PathBuf::from("/nonexistent/file.pdf");
    let config = Config::default();

    // This should fail gracefully
    let result = xzpdfripper::cli::commands::execute_extract(
        &nonexistent,
        None,
        OutputFormat::Text,
        false,
        true,
        false,
        "eng",
        300,
        0.7,
        false,
        std::path::Path::new("images"),
        true,
        &config,
    );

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
    assert!(
        config
            .processing
            .encoding_preference
            .contains(&"UTF-8".to_string())
    );
}

#[test]
fn test_markdown_document_creation() {
    use xzpdfripper::markdown::MarkdownDocument;

    let doc = MarkdownDocument::new(None, "# Test".to_string());
    assert_eq!(doc.word_count(), 2);
    assert_eq!(doc.line_count(), 1);
}

#[test]
fn test_markdown_document_with_frontmatter() {
    use xzpdfripper::markdown::MarkdownDocument;

    let fm = Some("---\ntitle: Test\n---\n".to_string());
    let doc = MarkdownDocument::new(fm, "# Content".to_string());

    let full = doc.full_text();
    assert!(full.starts_with("---"));
    assert!(full.contains("# Content"));
    assert!(doc.with_frontmatter());
}

#[test]
fn test_structure_analyzer_heading_detection() {
    use xzpdfripper::markdown::StructureAnalyzer;
    use xzpdfripper::types::{BoundingBox, FontInfo, TextBlock};

    // Large font should be detected as heading
    let heading = TextBlock::new(
        "Title".to_string(),
        BoundingBox::new(0.0, 0.0, 50.0, 25.0),
        FontInfo::new("Arial".to_string(), 24.0, false, false),
    );
    assert!(StructureAnalyzer::is_heading(&heading));

    // Small body text should not be heading
    let body = TextBlock::new(
        "This is body text that is reasonably long and should not be detected as a heading"
            .to_string(),
        BoundingBox::new(0.0, 0.0, 300.0, 12.0),
        FontInfo::new("Arial".to_string(), 10.0, false, false),
    );
    assert!(!StructureAnalyzer::is_heading(&body));
}

#[test]
fn test_markdown_converter_frontmatter_generation() {
    use xzpdfripper::markdown::{MarkdownConfig, MarkdownConverter};
    use xzpdfripper::types::DocumentMetadata;

    let config = MarkdownConfig::new();
    let converter = MarkdownConverter::new(config);

    let metadata = DocumentMetadata {
        title: Some("Test Document".to_string()),
        author: Some("Jane Doe".to_string()),
        subject: Some("Testing".to_string()),
        creator: None,
        producer: None,
        creation_date: Some("2024-01-20".to_string()),
        modification_date: None,
        page_count: 3,
    };

    let frontmatter = converter.generate_frontmatter(&metadata);
    assert!(frontmatter.starts_with("---"));
    assert!(frontmatter.contains("title:"));
    assert!(frontmatter.contains("author:"));
    assert!(frontmatter.contains("subject:"));
    assert!(frontmatter.contains("pages: 3"));
}

#[test]
fn test_content_block_rendering() {
    use xzpdfripper::markdown::ContentBlock;

    let paragraph = ContentBlock::Paragraph("Hello world".to_string());
    assert_eq!(paragraph.to_text(), "Hello world");

    let heading = ContentBlock::Heading {
        level: 2,
        text: "Section".to_string(),
    };
    assert_eq!(heading.to_text(), "## Section");

    let list = ContentBlock::List {
        items: vec!["one".to_string(), "two".to_string()],
        ordered: false,
    };
    let list_text = list.to_text();
    assert!(list_text.contains("- one"));
    assert!(list_text.contains("- two"));

    let code = ContentBlock::CodeBlock {
        language: Some("rust".to_string()),
        code: "fn main() {}".to_string(),
    };
    let code_text = code.to_text();
    assert!(code_text.contains("```rust"));
    assert!(code_text.contains("fn main()"));
}

#[test]
fn test_document_structure_section_nesting() {
    use xzpdfripper::markdown::{ContentBlock, DocumentStructure, Section};

    let mut main = Section::new(1, "Main Title".to_string());
    main.add_content(ContentBlock::Paragraph("Main content".to_string()));

    let mut subsection = Section::new(2, "Subsection".to_string());
    subsection.add_content(ContentBlock::Paragraph("Sub content".to_string()));

    main.add_subsection(subsection);

    let structure = DocumentStructure::new(vec![main]);
    assert_eq!(structure.max_heading_level(), 2);
    assert_eq!(structure.sections[0].subsections.len(), 1);
}
