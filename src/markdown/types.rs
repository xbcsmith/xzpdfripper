//! Markdown document types and structures
//!
//! Defines the core data structures for representing Markdown documents,
//! including document hierarchies, sections, and various content block types.

use serde::{Deserialize, Serialize};

/// A complete Markdown document with optional frontmatter
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::MarkdownDocument;
///
/// let doc = MarkdownDocument {
///     frontmatter: Some("---\ntitle: My Doc\n---\n".to_string()),
///     content: "# Heading\n\nParagraph text".to_string(),
/// };
/// assert!(!doc.content.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkdownDocument {
    /// Optional YAML frontmatter (including delimiters)
    pub frontmatter: Option<String>,

    /// Main Markdown content
    pub content: String,
}

impl MarkdownDocument {
    /// Creates a new MarkdownDocument
    pub fn new(frontmatter: Option<String>, content: String) -> Self {
        MarkdownDocument {
            frontmatter,
            content,
        }
    }

    /// Returns the full document (frontmatter + content)
    pub fn full_text(&self) -> String {
        match &self.frontmatter {
            Some(fm) => format!("{}{}", fm, self.content),
            None => self.content.clone(),
        }
    }

    /// Returns the document with frontmatter only (if present)
    pub fn with_frontmatter(&self) -> bool {
        self.frontmatter.is_some()
    }

    /// Calculates approximate word count of content (excluding frontmatter)
    pub fn word_count(&self) -> usize {
        self.content.split_whitespace().count()
    }

    /// Returns line count of content
    pub fn line_count(&self) -> usize {
        self.content.lines().count()
    }
}

/// Represents the hierarchical structure of a document
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::{DocumentStructure, Section};
///
/// let structure = DocumentStructure {
///     sections: vec![],
/// };
/// assert_eq!(structure.sections.len(), 0);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentStructure {
    /// Top-level sections in the document
    pub sections: Vec<Section>,
}

impl DocumentStructure {
    /// Creates a new DocumentStructure
    pub fn new(sections: Vec<Section>) -> Self {
        DocumentStructure { sections }
    }

    /// Returns the maximum nesting level in the document
    pub fn max_heading_level(&self) -> u8 {
        self.sections
            .iter()
            .map(|s| s.max_level())
            .max()
            .unwrap_or(1)
    }

    /// Returns the total number of sections (including nested)
    pub fn total_sections(&self) -> usize {
        self.sections.iter().map(|s| 1 + s.subsections.len()).sum()
    }
}

/// Represents a section in a document (can be nested)
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::{Section, ContentBlock};
///
/// let section = Section {
///     level: 1,
///     title: "Introduction".to_string(),
///     content: vec![],
///     subsections: vec![],
/// };
/// assert_eq!(section.level, 1);
/// assert_eq!(section.title, "Introduction");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    /// Heading level (1-6)
    pub level: u8,

    /// Section title
    pub title: String,

    /// Content blocks in this section
    pub content: Vec<ContentBlock>,

    /// Nested subsections
    pub subsections: Vec<Section>,
}

impl Section {
    /// Creates a new Section
    pub fn new(level: u8, title: String) -> Self {
        Section {
            level,
            title,
            content: Vec::new(),
            subsections: Vec::new(),
        }
    }

    /// Adds a content block to this section
    pub fn add_content(&mut self, block: ContentBlock) {
        self.content.push(block);
    }

    /// Adds a subsection
    pub fn add_subsection(&mut self, subsection: Section) {
        self.subsections.push(subsection);
    }

    /// Returns the maximum heading level in this section and its subsections
    pub fn max_level(&self) -> u8 {
        let mut max = self.level;
        for subsection in &self.subsections {
            max = max.max(subsection.max_level());
        }
        max
    }

    /// Returns total content blocks (including in subsections)
    pub fn total_blocks(&self) -> usize {
        let mut count = self.content.len();
        for subsection in &self.subsections {
            count += subsection.total_blocks();
        }
        count
    }

    /// Extracts all text content from this section and subsections
    pub fn extract_text(&self) -> String {
        let mut text = String::new();

        // Add heading
        text.push_str(&"#".repeat(self.level as usize));
        text.push(' ');
        text.push_str(&self.title);
        text.push('\n');

        // Add content
        for block in &self.content {
            text.push_str(&block.to_text());
            text.push('\n');
        }

        // Add subsections
        for subsection in &self.subsections {
            text.push_str(&subsection.extract_text());
            text.push('\n');
        }

        text
    }
}

/// Represents different types of content blocks in a document
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::ContentBlock;
///
/// let para = ContentBlock::Paragraph("This is a paragraph".to_string());
/// assert!(matches!(para, ContentBlock::Paragraph(_)));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContentBlock {
    /// A paragraph of text
    Paragraph(String),

    /// A heading
    Heading { level: u8, text: String },

    /// A list (ordered or unordered)
    List {
        /// Individual list items
        items: Vec<String>,

        /// True if ordered (numbered), false if unordered (bullets)
        ordered: bool,
    },

    /// A code block
    CodeBlock {
        /// Programming language identifier (optional)
        language: Option<String>,

        /// The code content
        code: String,
    },

    /// A blockquote
    Blockquote(String),

    /// Horizontal rule
    HorizontalRule,
}

impl ContentBlock {
    /// Converts the content block to plain text
    pub fn to_text(&self) -> String {
        match self {
            ContentBlock::Paragraph(text) => text.clone(),
            ContentBlock::Heading { level, text } => {
                format!("{} {}", "#".repeat(*level as usize), text)
            }
            ContentBlock::List { items, ordered } => {
                let mut result = String::new();
                for (idx, item) in items.iter().enumerate() {
                    if *ordered {
                        result.push_str(&format!("{}. {}\n", idx + 1, item));
                    } else {
                        result.push_str(&format!("- {}\n", item));
                    }
                }
                result
            }
            ContentBlock::CodeBlock { language, code } => {
                let lang_str = language.as_deref().unwrap_or("");
                format!("```{}\n{}\n```", lang_str, code)
            }
            ContentBlock::Blockquote(text) => format!("> {}", text),
            ContentBlock::HorizontalRule => "---".to_string(),
        }
    }

    /// Returns the approximate word count of this block
    pub fn word_count(&self) -> usize {
        match self {
            ContentBlock::Paragraph(text) => text.split_whitespace().count(),
            ContentBlock::Heading { text, .. } => text.split_whitespace().count(),
            ContentBlock::List { items, .. } => {
                items.iter().map(|i| i.split_whitespace().count()).sum()
            }
            ContentBlock::CodeBlock { code, .. } => code.split_whitespace().count(),
            ContentBlock::Blockquote(text) => text.split_whitespace().count(),
            ContentBlock::HorizontalRule => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_document_creation() {
        let doc = MarkdownDocument::new(None, "# Hello".to_string());
        assert_eq!(doc.content, "# Hello");
        assert!(doc.frontmatter.is_none());
    }

    #[test]
    fn test_markdown_document_full_text() {
        let fm = Some("---\ntitle: Test\n---\n".to_string());
        let content = "# Content".to_string();
        let doc = MarkdownDocument::new(fm, content);
        let full = doc.full_text();
        assert!(full.starts_with("---"));
        assert!(full.contains("# Content"));
    }

    #[test]
    fn test_markdown_document_word_count() {
        let doc = MarkdownDocument::new(None, "one two three four".to_string());
        assert_eq!(doc.word_count(), 4);
    }

    #[test]
    fn test_section_creation() {
        let section = Section::new(1, "Introduction".to_string());
        assert_eq!(section.level, 1);
        assert_eq!(section.title, "Introduction");
        assert_eq!(section.content.len(), 0);
    }

    #[test]
    fn test_section_add_content() {
        let mut section = Section::new(1, "Title".to_string());
        section.add_content(ContentBlock::Paragraph("Text".to_string()));
        assert_eq!(section.content.len(), 1);
    }

    #[test]
    fn test_section_add_subsection() {
        let mut parent = Section::new(1, "Parent".to_string());
        let child = Section::new(2, "Child".to_string());
        parent.add_subsection(child);
        assert_eq!(parent.subsections.len(), 1);
    }

    #[test]
    fn test_section_max_level() {
        let mut parent = Section::new(1, "P".to_string());
        let mut child = Section::new(2, "C".to_string());
        let grandchild = Section::new(3, "GC".to_string());
        child.add_subsection(grandchild);
        parent.add_subsection(child);
        assert_eq!(parent.max_level(), 3);
    }

    #[test]
    fn test_section_extract_text() {
        let mut section = Section::new(1, "Title".to_string());
        section.add_content(ContentBlock::Paragraph("Content".to_string()));
        let text = section.extract_text();
        assert!(text.contains("# Title"));
        assert!(text.contains("Content"));
    }

    #[test]
    fn test_content_block_paragraph() {
        let block = ContentBlock::Paragraph("Test paragraph".to_string());
        assert_eq!(block.to_text(), "Test paragraph");
    }

    #[test]
    fn test_content_block_heading() {
        let block = ContentBlock::Heading {
            level: 2,
            text: "Heading".to_string(),
        };
        assert_eq!(block.to_text(), "## Heading");
    }

    #[test]
    fn test_content_block_unordered_list() {
        let block = ContentBlock::List {
            items: vec!["one".to_string(), "two".to_string()],
            ordered: false,
        };
        let text = block.to_text();
        assert!(text.contains("- one"));
        assert!(text.contains("- two"));
    }

    #[test]
    fn test_content_block_ordered_list() {
        let block = ContentBlock::List {
            items: vec!["first".to_string(), "second".to_string()],
            ordered: true,
        };
        let text = block.to_text();
        assert!(text.contains("1. first"));
        assert!(text.contains("2. second"));
    }

    #[test]
    fn test_content_block_code() {
        let block = ContentBlock::CodeBlock {
            language: Some("rust".to_string()),
            code: "fn main() {}".to_string(),
        };
        let text = block.to_text();
        assert!(text.contains("```rust"));
        assert!(text.contains("fn main()"));
    }

    #[test]
    fn test_content_block_blockquote() {
        let block = ContentBlock::Blockquote("Quote text".to_string());
        assert_eq!(block.to_text(), "> Quote text");
    }

    #[test]
    fn test_content_block_word_count() {
        let block = ContentBlock::Paragraph("one two three".to_string());
        assert_eq!(block.word_count(), 3);
    }

    #[test]
    fn test_document_structure_max_heading_level() {
        let mut section = Section::new(1, "S1".to_string());
        let mut subsection = Section::new(2, "S2".to_string());
        let subsubsection = Section::new(3, "S3".to_string());
        subsection.add_subsection(subsubsection);
        section.add_subsection(subsection);

        let structure = DocumentStructure::new(vec![section]);
        assert_eq!(structure.max_heading_level(), 3);
    }

    #[test]
    fn test_document_structure_total_sections() {
        let section1 = Section::new(1, "S1".to_string());
        let section2 = Section::new(1, "S2".to_string());

        let structure = DocumentStructure::new(vec![section1, section2]);
        assert_eq!(structure.total_sections(), 2);
    }
}
