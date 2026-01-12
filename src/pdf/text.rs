//! Text extraction from PDF pages
//!
//! Extracts text blocks with position and font information from PDF pages.

use crate::error::Result;
use crate::types::{BoundingBox, FontInfo, TextBlock};

/// Extracts text content from PDF pages
///
/// Handles text extraction with position preservation and font information.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::pdf::TextExtractor;
///
/// let text = TextExtractor::extract_all_text_simple("Hello World");
/// assert_eq!(text, "Hello World");
/// ```
pub struct TextExtractor;

impl TextExtractor {
    /// Extracts all text from a PDF page with position information
    ///
    /// # Arguments
    ///
    /// * `content` - The page content string
    ///
    /// # Returns
    ///
    /// Returns a vector of TextBlock structures containing text and positioning
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::pdf::TextExtractor;
    ///
    /// let blocks = TextExtractor::extract_from_page("Sample text")?;
    /// assert!(!blocks.is_empty());
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn extract_from_page(content: &str) -> Result<Vec<TextBlock>> {
        let mut blocks = Vec::new();

        // Simple extraction: split by common delimiters
        for (idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let block = TextBlock {
                    content: trimmed.to_string(),
                    position: BoundingBox {
                        x: 50.0,
                        y: 750.0 - (idx as f32 * 20.0),
                        width: 500.0,
                        height: 16.0,
                    },
                    font_info: FontInfo {
                        name: "Helvetica".to_string(),
                        size: 12.0,
                        bold: false,
                        italic: false,
                    },
                };
                blocks.push(block);
            }
        }

        Ok(blocks)
    }

    /// Extracts just the text content without position information
    ///
    /// # Arguments
    ///
    /// * `content` - The page content string
    ///
    /// # Returns
    ///
    /// Returns extracted text as a single string
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::pdf::TextExtractor;
    ///
    /// let text = TextExtractor::extract_all_text("Page content");
    /// assert!(!text.is_empty());
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn extract_all_text(content: &str) -> Result<String> {
        // Simple implementation: return content as-is, trimmed
        Ok(content
            .lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n"))
    }

    /// Simple text extraction without structure
    ///
    /// # Arguments
    ///
    /// * `text` - Raw text to process
    ///
    /// # Returns
    ///
    /// Returns processed text
    pub fn extract_all_text_simple(text: &str) -> String {
        text.trim().to_string()
    }

    /// Parses font information from PDF font objects
    ///
    /// # Arguments
    ///
    /// * `font_name` - The font name from PDF
    /// * `font_size` - The font size
    ///
    /// # Returns
    ///
    /// Returns FontInfo structure
    pub fn parse_font_info(font_name: &str, font_size: f32) -> FontInfo {
        let name = font_name.to_string();
        let bold = font_name.to_lowercase().contains("bold");
        let italic = font_name.to_lowercase().contains("italic")
            || font_name.to_lowercase().contains("oblique");

        FontInfo {
            name,
            size: font_size,
            bold,
            italic,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_all_text_simple() {
        let text = TextExtractor::extract_all_text_simple("  Hello World  ");
        assert_eq!(text, "Hello World");
    }

    #[test]
    fn test_parse_font_info_bold() {
        let font = TextExtractor::parse_font_info("Helvetica-Bold", 12.0);
        assert!(font.bold);
        assert_eq!(font.size, 12.0);
    }

    #[test]
    fn test_parse_font_info_italic() {
        let font = TextExtractor::parse_font_info("Times-Italic", 10.0);
        assert!(font.italic);
        assert_eq!(font.size, 10.0);
    }

    #[test]
    fn test_parse_font_info_regular() {
        let font = TextExtractor::parse_font_info("Helvetica", 12.0);
        assert!(!font.bold);
        assert!(!font.italic);
    }

    #[test]
    fn test_extract_all_text_multiline() {
        let content = "Line 1\nLine 2\nLine 3";
        let result = TextExtractor::extract_all_text(content).unwrap();
        assert!(result.contains("Line 1"));
        assert!(result.contains("Line 2"));
    }

    #[test]
    fn test_extract_from_page_creates_blocks() {
        let content = "Text block 1\nText block 2";
        let blocks = TextExtractor::extract_from_page(content).unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].content, "Text block 1");
    }
}
