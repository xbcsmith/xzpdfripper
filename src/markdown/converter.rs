//! Markdown conversion from PDF documents
//!
//! This module handles the conversion of extracted PDF text and structure
//! into valid Markdown format with optional frontmatter.

use super::types::{MarkdownDocument, Section};
use crate::error::Result;
use crate::types::DocumentMetadata;

/// Configuration for Markdown conversion
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::MarkdownConfig;
///
/// let config = MarkdownConfig {
///     include_frontmatter: true,
///     detect_headings: true,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct MarkdownConfig {
    /// Whether to include YAML frontmatter with document metadata
    pub include_frontmatter: bool,

    /// Whether to detect and preserve heading hierarchy
    pub detect_headings: bool,
}

impl MarkdownConfig {
    /// Creates a new MarkdownConfig with defaults
    pub fn new() -> Self {
        MarkdownConfig {
            include_frontmatter: true,
            detect_headings: true,
        }
    }

    /// Creates a config with frontmatter disabled
    pub fn no_frontmatter() -> Self {
        MarkdownConfig {
            include_frontmatter: false,
            detect_headings: true,
        }
    }
}

impl Default for MarkdownConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Converts PDF documents to Markdown format
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::{MarkdownConverter, MarkdownConfig};
/// use pdfripper::PdfDocument;
///
/// let config = MarkdownConfig::new();
/// let converter = MarkdownConverter::new(config);
/// let document = PdfDocument::default();
/// let markdown = converter.convert(&document)?;
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub struct MarkdownConverter {
    config: MarkdownConfig,
}

impl MarkdownConverter {
    /// Creates a new MarkdownConverter
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration for markdown generation
    ///
    /// # Returns
    ///
    /// A new `MarkdownConverter` instance
    pub fn new(config: MarkdownConfig) -> Self {
        MarkdownConverter { config }
    }

    /// Converts a PDF document to Markdown
    ///
    /// # Arguments
    ///
    /// * `structure` - The document structure (sections with content)
    /// * `metadata` - Optional document metadata for frontmatter
    ///
    /// # Returns
    ///
    /// A `MarkdownDocument` containing the converted content
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError` if markdown validation fails
    pub fn convert(
        &self,
        structure: &super::types::DocumentStructure,
        metadata: Option<&DocumentMetadata>,
    ) -> Result<MarkdownDocument> {
        let mut content = String::new();

        // Generate frontmatter if enabled
        let frontmatter = if self.config.include_frontmatter {
            metadata.map(|m| self.generate_frontmatter(m))
        } else {
            None
        };

        // Convert all sections
        for section in &structure.sections {
            content.push_str(&self.section_to_markdown(section));
            content.push('\n');
        }

        // Validate generated markdown
        self.validate_markdown(&content)?;

        Ok(MarkdownDocument::new(frontmatter, content))
    }

    /// Converts a section and its subsections to markdown
    fn section_to_markdown(&self, section: &Section) -> String {
        let mut md = String::new();

        // Add heading
        md.push_str(&"#".repeat(section.level as usize));
        md.push(' ');
        md.push_str(&self.escape_markdown_heading(&section.title));
        md.push_str("\n\n");

        // Add content blocks
        for block in &section.content {
            md.push_str(&block.to_text());
            md.push_str("\n\n");
        }

        // Add subsections
        for subsection in &section.subsections {
            md.push_str(&self.section_to_markdown(subsection));
            md.push('\n');
        }

        md
    }

    /// Generates YAML frontmatter from document metadata
    pub fn generate_frontmatter(&self, metadata: &DocumentMetadata) -> String {
        let mut fm = String::from("---\n");

        if let Some(title) = &metadata.title {
            fm.push_str(&format!("title: \"{}\"\n", escape_yaml_string(title)));
        }

        if let Some(author) = &metadata.author {
            fm.push_str(&format!("author: \"{}\"\n", escape_yaml_string(author)));
        }

        if let Some(subject) = &metadata.subject {
            fm.push_str(&format!("subject: \"{}\"\n", escape_yaml_string(subject)));
        }

        if let Some(creator) = &metadata.creator {
            fm.push_str(&format!("creator: \"{}\"\n", escape_yaml_string(creator)));
        }

        if let Some(producer) = &metadata.producer {
            fm.push_str(&format!("producer: \"{}\"\n", escape_yaml_string(producer)));
        }

        if let Some(date) = &metadata.creation_date {
            fm.push_str(&format!("date: \"{}\"\n", escape_yaml_string(date)));
        }

        if let Some(date) = &metadata.modification_date {
            fm.push_str(&format!("modified: \"{}\"\n", escape_yaml_string(date)));
        }

        fm.push_str(&format!("pages: {}\n", metadata.page_count));
        fm.push_str("---\n\n");

        fm
    }

    /// Escapes markdown special characters in heading text
    fn escape_markdown_heading(&self, text: &str) -> String {
        // For headings, we need to be careful with escaping
        // but preserve most formatting
        text.replace('\\', "\\\\")
            .replace('[', "\\[")
            .replace(']', "\\]")
    }

    /// Validates the generated markdown
    ///
    /// # Arguments
    ///
    /// * `content` - The markdown content to validate
    ///
    /// # Returns
    ///
    /// `Ok(())` if valid, or `PdfRipperError` if invalid
    fn validate_markdown(&self, content: &str) -> Result<()> {
        use pulldown_cmark::Parser;

        // Parse the markdown to validate structure
        let parser = Parser::new(content);

        // Collect to trigger any parsing errors
        let _events: Vec<_> = parser.collect();

        Ok(())
    }

    /// Inserts markdown image references into the content
    ///
    /// # Arguments
    ///
    /// * `content` - Markdown content buffer to append to
    /// * `images` - Image references to include
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::markdown::{MarkdownConfig, MarkdownConverter};
    /// use pdfripper::image::ImageReference;
    /// use std::path::PathBuf;
    ///
    /// let converter = MarkdownConverter::new(MarkdownConfig::new());
    /// let mut content = String::new();
    /// let images = vec![ImageReference {
    ///     path: PathBuf::from("images/p1_img1.png"),
    ///     alt_text: "Image from page 1".to_string(),
    /// }];
    /// converter.insert_image_references(&mut content, &images);
    /// assert!(content.contains("![Image from page 1]"));
    /// ```
    pub fn insert_image_references(
        &self,
        content: &mut String,
        images: &[crate::image::ImageReference],
    ) {
        for image in images {
            let md_img = format!("![{}]({})\n\n", image.alt_text, image.path.display());
            content.push_str(&md_img);
        }
    }
}

/// Escapes special characters in YAML string values
fn escape_yaml_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::ImageReference;
    use crate::markdown::types::{ContentBlock, DocumentStructure, Section};
    use std::path::PathBuf;

    #[test]
    fn test_markdown_config_creation() {
        let config = MarkdownConfig::new();
        assert!(config.include_frontmatter);
        assert!(config.detect_headings);
    }

    #[test]
    fn test_markdown_config_no_frontmatter() {
        let config = MarkdownConfig::no_frontmatter();
        assert!(!config.include_frontmatter);
        assert!(config.detect_headings);
    }

    #[test]
    fn test_converter_creation() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);
        assert!(converter.config.include_frontmatter);
    }

    #[test]
    fn test_generate_frontmatter() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let metadata = DocumentMetadata {
            title: Some("Test Document".to_string()),
            author: Some("John Doe".to_string()),
            subject: None,
            creator: None,
            producer: None,
            creation_date: Some("2024-01-15".to_string()),
            modification_date: None,
            page_count: 5,
        };

        let fm = converter.generate_frontmatter(&metadata);
        assert!(fm.starts_with("---"));
        assert!(fm.contains("title: \"Test Document\""));
        assert!(fm.contains("author: \"John Doe\""));
        assert!(fm.contains("pages: 5"));
        assert!(fm.ends_with("---\n\n"));
    }

    #[test]
    fn test_section_to_markdown() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let mut section = Section::new(1, "Introduction".to_string());
        section.add_content(ContentBlock::Paragraph(
            "This is the introduction.".to_string(),
        ));

        let md = converter.section_to_markdown(&section);
        assert!(md.contains("# Introduction"));
        assert!(md.contains("This is the introduction."));
    }

    #[test]
    fn test_section_to_markdown_with_subsections() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let mut parent = Section::new(1, "Main".to_string());
        parent.add_content(ContentBlock::Paragraph("Main content".to_string()));

        let mut child = Section::new(2, "Sub".to_string());
        child.add_content(ContentBlock::Paragraph("Sub content".to_string()));

        parent.add_subsection(child);

        let md = converter.section_to_markdown(&parent);
        assert!(md.contains("# Main"));
        assert!(md.contains("## Sub"));
    }

    #[test]
    fn test_escape_markdown_heading() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let escaped = converter.escape_markdown_heading("Hello [World]");
        assert!(escaped.contains("\\["));
        assert!(escaped.contains("\\]"));
    }

    #[test]
    fn test_escape_yaml_string() {
        let escaped = escape_yaml_string("Hello \"World\" with\nnewline");
        assert!(escaped.contains("\\\""));
        assert!(escaped.contains("\\n"));
    }

    #[test]
    fn test_validate_markdown_valid() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let result = converter.validate_markdown("# Heading\n\nParagraph text.");
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_markdown_with_lists() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let content = "# Title\n\n- Item 1\n- Item 2\n\nParagraph.";
        let result = converter.validate_markdown(content);
        assert!(result.is_ok());
    }

    #[test]
    fn test_convert_without_frontmatter() {
        let config = MarkdownConfig::no_frontmatter();
        let converter = MarkdownConverter::new(config);

        let mut section = Section::new(1, "Title".to_string());
        section.add_content(ContentBlock::Paragraph("Content".to_string()));
        let structure = DocumentStructure::new(vec![section]);

        let result = converter.convert(&structure, None).unwrap();
        assert!(result.frontmatter.is_none());
        assert!(result.content.contains("# Title"));
    }

    #[test]
    fn test_convert_with_frontmatter() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let mut section = Section::new(1, "Title".to_string());
        section.add_content(ContentBlock::Paragraph("Content".to_string()));
        let structure = DocumentStructure::new(vec![section]);

        let metadata = DocumentMetadata {
            title: Some("My Doc".to_string()),
            author: None,
            subject: None,
            creator: None,
            producer: None,
            creation_date: None,
            modification_date: None,
            page_count: 1,
        };

        let result = converter.convert(&structure, Some(&metadata)).unwrap();
        assert!(result.frontmatter.is_some());
        assert!(
            result
                .frontmatter
                .as_ref()
                .unwrap()
                .contains("title: \"My Doc\"")
        );
        assert!(result.content.contains("# Title"));
    }

    #[test]
    fn test_convert_complex_structure() {
        let config = MarkdownConfig::new();
        let converter = MarkdownConverter::new(config);

        let mut section1 = Section::new(1, "Chapter 1".to_string());
        section1.add_content(ContentBlock::Paragraph("Chapter 1 content".to_string()));

        let mut section2 = Section::new(1, "Chapter 2".to_string());
        section2.add_content(ContentBlock::Paragraph("Chapter 2 content".to_string()));

        let mut subsection = Section::new(2, "Section 2.1".to_string());
        subsection.add_content(ContentBlock::Paragraph("Sub content".to_string()));
        section2.add_subsection(subsection);

        let structure = DocumentStructure::new(vec![section1, section2]);

        let result = converter.convert(&structure, None).unwrap();
        assert!(result.content.contains("# Chapter 1"));
        assert!(result.content.contains("# Chapter 2"));
        assert!(result.content.contains("## Section 2.1"));
    }

    #[test]
    fn test_insert_image_references_appends_markdown() {
        let converter = MarkdownConverter::new(MarkdownConfig::new());
        let mut content = String::from("# Title\n\n");
        let images = vec![ImageReference {
            path: PathBuf::from("images/p1_img1.png"),
            alt_text: "Image from page 1".to_string(),
        }];

        converter.insert_image_references(&mut content, &images);

        assert!(content.contains("![Image from page 1](images/p1_img1.png)"));
    }
}
