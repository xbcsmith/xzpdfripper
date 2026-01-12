//! Document structure analysis for PDF content
//!
//! This module analyzes PDF text blocks to detect headings, paragraphs, and
//! other structural elements, building a hierarchical document representation.

use super::types::{ContentBlock, DocumentStructure, Section};
use crate::types::{Page, TextBlock};

/// Analyzes document structure and detects headings
///
/// # Examples
///
/// ```ignore
/// use pdfripper::markdown::StructureAnalyzer;
/// use pdfripper::PdfDocument;
///
/// let document = PdfDocument::default();
/// let structure = StructureAnalyzer::analyze(&document);
/// println!("Found {} sections", structure.sections.len());
/// ```
pub struct StructureAnalyzer;

impl StructureAnalyzer {
    /// Analyzes a PDF document and returns its structure
    ///
    /// # Arguments
    ///
    /// * `pages` - All pages from the PDF document
    ///
    /// # Returns
    ///
    /// A `DocumentStructure` representing the hierarchical document organization
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::markdown::StructureAnalyzer;
    ///
    /// let structure = StructureAnalyzer::analyze_pages(&pages);
    /// assert!(!structure.sections.is_empty());
    /// ```
    pub fn analyze_pages(pages: &[Page]) -> DocumentStructure {
        let mut sections = Vec::new();
        let mut current_section: Option<Section> = None;

        for page in pages {
            for block in &page.text_blocks {
                if Self::is_heading(block) {
                    let level = Self::heading_level(block);
                    let title = block.content.clone();

                    // Create new section
                    let mut new_section = Section::new(level, title);

                    // Handle nesting
                    if let Some(mut section) = current_section.take() {
                        if level > section.level {
                            // This is a subsection
                            new_section.level = level;
                            section.add_subsection(new_section);
                            current_section = Some(section);
                        } else {
                            // This is a sibling or parent level
                            sections.push(section);
                            current_section = Some(new_section);
                        }
                    } else {
                        current_section = Some(new_section);
                    }
                } else if let Some(ref mut section) = current_section {
                    // Add non-heading content to current section
                    let content_block = Self::detect_content_type(block);
                    section.add_content(content_block);
                }
            }
        }

        // Add final section if exists
        if let Some(section) = current_section {
            sections.push(section);
        }

        DocumentStructure::new(sections)
    }

    /// Detects if a text block represents a heading
    ///
    /// Uses heuristics based on font size, weight, and text characteristics.
    ///
    /// # Arguments
    ///
    /// * `block` - The text block to analyze
    ///
    /// # Returns
    ///
    /// `true` if the block is detected as a heading, `false` otherwise
    pub fn is_heading(block: &TextBlock) -> bool {
        // Font size significantly larger than body (>14pt) - strong indicator
        if block.font_info.size > 14.0 {
            return true;
        }

        // Bold text at line start, short length (typical for headers)
        if block.font_info.bold && block.content.len() < 100 {
            return true;
        }

        // All caps text with reasonable length (heuristic for headers)
        if block.content.len() > 3
            && block.content.len() < 80
            && block
                .content
                .chars()
                .all(|c| !c.is_lowercase() || !c.is_alphabetic())
        {
            return true;
        }

        false
    }

    /// Determines the heading level based on text block properties
    ///
    /// # Arguments
    ///
    /// * `block` - The text block to analyze
    ///
    /// # Returns
    ///
    /// A heading level 1-6
    pub fn heading_level(block: &TextBlock) -> u8 {
        let size = block.font_info.size;

        // Assign levels based on font size
        if size > 20.0 {
            1
        } else if size > 18.0 {
            2
        } else if size > 14.0 {
            3
        } else {
            4
        }
    }

    /// Detects the type of content block and returns appropriate ContentBlock variant
    ///
    /// # Arguments
    ///
    /// * `block` - The text block to analyze
    ///
    /// # Returns
    ///
    /// A `ContentBlock` representing the detected content type
    fn detect_content_type(block: &TextBlock) -> ContentBlock {
        // Check for code-like content (monospace, contains special chars)
        if block.font_info.name.to_lowercase().contains("mono")
            || block.font_info.name.to_lowercase().contains("courier")
        {
            return ContentBlock::CodeBlock {
                language: None,
                code: block.content.clone(),
            };
        }

        // Default to paragraph
        ContentBlock::Paragraph(block.content.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoundingBox, FontInfo, PageDimensions};

    #[test]
    fn test_is_heading_with_large_font() {
        let block = TextBlock::new(
            "Large Title".to_string(),
            BoundingBox::new(0.0, 0.0, 100.0, 20.0),
            FontInfo::new("Arial".to_string(), 24.0, false, false),
        );
        assert!(StructureAnalyzer::is_heading(&block));
    }

    #[test]
    fn test_is_heading_with_bold() {
        let block = TextBlock::new(
            "Bold Text".to_string(),
            BoundingBox::new(0.0, 0.0, 50.0, 12.0),
            FontInfo::new("Arial".to_string(), 12.0, true, false),
        );
        assert!(StructureAnalyzer::is_heading(&block));
    }

    #[test]
    fn test_is_not_heading_small_text() {
        let block = TextBlock::new(
            "Small text paragraph content that is reasonably long and would not be a heading"
                .to_string(),
            BoundingBox::new(0.0, 0.0, 200.0, 12.0),
            FontInfo::new("Arial".to_string(), 10.0, false, false),
        );
        assert!(!StructureAnalyzer::is_heading(&block));
    }

    #[test]
    fn test_heading_level_from_font_size() {
        let block1 = TextBlock::new(
            "Title".to_string(),
            BoundingBox::new(0.0, 0.0, 50.0, 25.0),
            FontInfo::new("Arial".to_string(), 28.0, false, false),
        );
        assert_eq!(StructureAnalyzer::heading_level(&block1), 1);

        let block2 = TextBlock::new(
            "Subtitle".to_string(),
            BoundingBox::new(0.0, 0.0, 60.0, 18.0),
            FontInfo::new("Arial".to_string(), 19.0, false, false),
        );
        assert_eq!(StructureAnalyzer::heading_level(&block2), 2);

        let block3 = TextBlock::new(
            "Section".to_string(),
            BoundingBox::new(0.0, 0.0, 50.0, 14.0),
            FontInfo::new("Arial".to_string(), 14.5, false, false),
        );
        assert_eq!(StructureAnalyzer::heading_level(&block3), 3);
    }

    #[test]
    fn test_analyze_pages_creates_structure() {
        let mut page = Page::new(1, PageDimensions::letter());

        // Add heading block
        page.add_text_block(TextBlock::new(
            "Main Title".to_string(),
            BoundingBox::new(0.0, 0.0, 100.0, 20.0),
            FontInfo::new("Arial".to_string(), 24.0, false, false),
        ));

        // Add content block
        page.add_text_block(TextBlock::new(
            "This is paragraph content.".to_string(),
            BoundingBox::new(0.0, 0.0, 300.0, 12.0),
            FontInfo::new("Arial".to_string(), 10.0, false, false),
        ));

        let structure = StructureAnalyzer::analyze_pages(&[page]);
        assert!(!structure.sections.is_empty());
        assert_eq!(structure.sections[0].title, "Main Title");
    }

    #[test]
    fn test_detect_content_type_paragraph() {
        let block = TextBlock::new(
            "Regular paragraph text".to_string(),
            BoundingBox::new(0.0, 0.0, 200.0, 12.0),
            FontInfo::new("Arial".to_string(), 10.0, false, false),
        );

        let content = StructureAnalyzer::detect_content_type(&block);
        match content {
            ContentBlock::Paragraph(text) => assert_eq!(text, "Regular paragraph text"),
            _ => panic!("Expected paragraph"),
        }
    }

    #[test]
    fn test_detect_content_type_code() {
        let block = TextBlock::new(
            "fn main() {}".to_string(),
            BoundingBox::new(0.0, 0.0, 100.0, 12.0),
            FontInfo::new("Courier New".to_string(), 10.0, false, false),
        );

        let content = StructureAnalyzer::detect_content_type(&block);
        match content {
            ContentBlock::CodeBlock { .. } => (),
            _ => panic!("Expected code block"),
        }
    }

    #[test]
    fn test_analyze_pages_with_subsections() {
        let mut page = Page::new(1, PageDimensions::letter());

        // Main heading (level 1)
        page.add_text_block(TextBlock::new(
            "Chapter".to_string(),
            BoundingBox::new(0.0, 700.0, 100.0, 25.0),
            FontInfo::new("Arial".to_string(), 24.0, false, false),
        ));

        // Subheading (level 2)
        page.add_text_block(TextBlock::new(
            "Section".to_string(),
            BoundingBox::new(0.0, 650.0, 80.0, 18.0),
            FontInfo::new("Arial".to_string(), 18.0, false, false),
        ));

        let structure = StructureAnalyzer::analyze_pages(&[page]);
        assert!(!structure.sections.is_empty());
        assert_eq!(structure.sections[0].title, "Chapter");
    }
}
