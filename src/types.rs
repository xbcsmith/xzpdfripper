//! Core data types for PDF Ripper
//!
//! This module defines all the fundamental data structures used throughout
//! the PDF processing pipeline, including document structures, text blocks,
//! metadata, and layout information.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Represents a complete PDF document
///
/// Contains all extracted information from a PDF file including metadata,
/// pages, and file location.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::PdfDocument;
///
/// let doc = PdfDocument {
///     metadata: DocumentMetadata::default(),
///     pages: vec![],
///     file_path: std::path::PathBuf::from("document.pdf"),
/// };
/// assert_eq!(doc.pages.len(), 0);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfDocument {
    /// Document metadata (title, author, dates, etc.)
    pub metadata: DocumentMetadata,

    /// All pages in the document
    pub pages: Vec<Page>,

    /// Path to the source PDF file
    pub file_path: PathBuf,
}

impl PdfDocument {
    /// Creates a new PdfDocument
    pub fn new(metadata: DocumentMetadata, pages: Vec<Page>, file_path: PathBuf) -> Self {
        PdfDocument {
            metadata,
            pages,
            file_path,
        }
    }

    /// Returns the total number of pages
    pub fn page_count(&self) -> u32 {
        self.pages.len() as u32
    }
}

/// Represents a single page in a PDF document
///
/// Contains all text blocks and layout information for one page.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::Page;
///
/// let page = Page {
///     number: 1,
///     text_blocks: vec![],
///     dimensions: PageDimensions { width: 612.0, height: 792.0 },
/// };
/// assert_eq!(page.number, 1);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    /// Page number (1-indexed)
    pub number: u32,

    /// Text blocks on this page
    pub text_blocks: Vec<TextBlock>,

    /// Page dimensions
    pub dimensions: PageDimensions,
}

impl Page {
    /// Creates a new Page
    pub fn new(number: u32, dimensions: PageDimensions) -> Self {
        Page {
            number,
            text_blocks: Vec::new(),
            dimensions,
        }
    }

    /// Adds a text block to this page
    pub fn add_text_block(&mut self, block: TextBlock) {
        self.text_blocks.push(block);
    }

    /// Returns all text content concatenated
    pub fn extract_all_text(&self) -> String {
        self.text_blocks
            .iter()
            .map(|block| block.content.clone())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Represents a contiguous block of text on a page
///
/// Text blocks preserve position and font information from the original PDF.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::{TextBlock, BoundingBox, FontInfo};
///
/// let block = TextBlock {
///     content: "Hello World".to_string(),
///     position: BoundingBox { x: 100.0, y: 200.0, width: 80.0, height: 12.0 },
///     font_info: FontInfo {
///         name: "Helvetica".to_string(),
///         size: 12.0,
///         bold: false,
///         italic: false,
///     },
/// };
/// assert_eq!(block.content, "Hello World");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextBlock {
    /// The actual text content
    pub content: String,

    /// Position and size of the text block on the page
    pub position: BoundingBox,

    /// Font information
    pub font_info: FontInfo,
}

impl TextBlock {
    /// Creates a new TextBlock
    pub fn new(content: String, position: BoundingBox, font_info: FontInfo) -> Self {
        TextBlock {
            content,
            position,
            font_info,
        }
    }
}

/// Represents a rectangular bounding box with position and dimensions
///
/// Coordinates are in points (1/72 inch), with origin at bottom-left of page.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::BoundingBox;
///
/// let bbox = BoundingBox {
///     x: 50.0,
///     y: 100.0,
///     width: 200.0,
///     height: 30.0,
/// };
/// assert_eq!(bbox.area(), 6000.0);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BoundingBox {
    /// X coordinate (points)
    pub x: f32,

    /// Y coordinate (points)
    pub y: f32,

    /// Width (points)
    pub width: f32,

    /// Height (points)
    pub height: f32,
}

impl BoundingBox {
    /// Creates a new BoundingBox
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        BoundingBox {
            x,
            y,
            width,
            height,
        }
    }

    /// Calculates the area of the bounding box
    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    /// Checks if a point is inside this bounding box
    pub fn contains_point(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }

    /// Checks if this box overlaps with another
    pub fn overlaps(&self, other: &BoundingBox) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
}

/// Font information extracted from PDF
///
/// # Examples
///
/// ```ignore
/// use pdfripper::FontInfo;
///
/// let font = FontInfo {
///     name: "Times New Roman".to_string(),
///     size: 12.0,
///     bold: true,
///     italic: false,
/// };
/// assert_eq!(font.size, 12.0);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontInfo {
    /// Font name
    pub name: String,

    /// Font size in points
    pub size: f32,

    /// Whether the font is bold
    pub bold: bool,

    /// Whether the font is italic
    pub italic: bool,
}

impl FontInfo {
    /// Creates a new FontInfo
    pub fn new(name: String, size: f32, bold: bool, italic: bool) -> Self {
        FontInfo {
            name,
            size,
            bold,
            italic,
        }
    }

    /// Creates a default Helvetica 12pt font
    pub fn default_font() -> Self {
        FontInfo {
            name: "Helvetica".to_string(),
            size: 12.0,
            bold: false,
            italic: false,
        }
    }
}

/// Document metadata extracted from PDF properties
///
/// Contains standard PDF metadata fields. All fields are optional as not all
/// PDFs have complete metadata.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::DocumentMetadata;
///
/// let metadata = DocumentMetadata {
///     title: Some("My Document".to_string()),
///     author: Some("John Doe".to_string()),
///     subject: None,
///     creator: None,
///     producer: None,
///     creation_date: None,
///     modification_date: None,
///     page_count: 10,
/// };
/// assert_eq!(metadata.page_count, 10);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocumentMetadata {
    /// Document title
    pub title: Option<String>,

    /// Document author
    pub author: Option<String>,

    /// Document subject
    pub subject: Option<String>,

    /// Application that created the document
    pub creator: Option<String>,

    /// Application that produced the PDF
    pub producer: Option<String>,

    /// Document creation date (ISO 8601 format)
    pub creation_date: Option<String>,

    /// Document modification date (ISO 8601 format)
    pub modification_date: Option<String>,

    /// Total number of pages
    pub page_count: u32,
}

impl DocumentMetadata {
    /// Creates a new DocumentMetadata
    pub fn new(page_count: u32) -> Self {
        DocumentMetadata {
            title: None,
            author: None,
            subject: None,
            creator: None,
            producer: None,
            creation_date: None,
            modification_date: None,
            page_count,
        }
    }

    /// Checks if metadata has a title
    pub fn has_title(&self) -> bool {
        self.title.is_some()
    }

    /// Checks if metadata has an author
    pub fn has_author(&self) -> bool {
        self.author.is_some()
    }
}

/// Page dimensions in points (1/72 inch)
///
/// # Examples
///
/// ```ignore
/// use pdfripper::PageDimensions;
///
/// let dims = PageDimensions {
///     width: 612.0,  // 8.5 inches
///     height: 792.0, // 11 inches (Letter size)
/// };
/// assert_eq!(dims.width, 612.0);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PageDimensions {
    /// Width of the page in points
    pub width: f32,

    /// Height of the page in points
    pub height: f32,
}

impl PageDimensions {
    /// Creates a new PageDimensions
    pub fn new(width: f32, height: f32) -> Self {
        PageDimensions { width, height }
    }

    /// Standard Letter size (8.5" x 11")
    pub fn letter() -> Self {
        PageDimensions {
            width: 612.0,
            height: 792.0,
        }
    }

    /// Standard A4 size (210mm x 297mm)
    pub fn a4() -> Self {
        PageDimensions {
            width: 595.0,
            height: 842.0,
        }
    }

    /// Returns the aspect ratio (width/height)
    pub fn aspect_ratio(&self) -> f32 {
        self.width / self.height
    }

    /// Calculates the area in square points
    pub fn area(&self) -> f32 {
        self.width * self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_document_creation() {
        let metadata = DocumentMetadata::new(5);
        let doc = PdfDocument::new(metadata, vec![], PathBuf::from("test.pdf"));
        assert_eq!(doc.page_count(), 0);
        assert_eq!(doc.metadata.page_count, 5);
    }

    #[test]
    fn test_page_text_extraction() {
        let mut page = Page::new(1, PageDimensions::letter());
        let block = TextBlock::new(
            "Hello".to_string(),
            BoundingBox::new(0.0, 0.0, 50.0, 12.0),
            FontInfo::default_font(),
        );
        page.add_text_block(block);
        assert_eq!(page.extract_all_text(), "Hello");
    }

    #[test]
    fn test_bounding_box_area() {
        let bbox = BoundingBox::new(0.0, 0.0, 100.0, 50.0);
        assert_eq!(bbox.area(), 5000.0);
    }

    #[test]
    fn test_bounding_box_contains_point() {
        let bbox = BoundingBox::new(0.0, 0.0, 100.0, 100.0);
        assert!(bbox.contains_point(50.0, 50.0));
        assert!(!bbox.contains_point(150.0, 50.0));
    }

    #[test]
    fn test_bounding_box_overlap() {
        let box1 = BoundingBox::new(0.0, 0.0, 100.0, 100.0);
        let box2 = BoundingBox::new(50.0, 50.0, 100.0, 100.0);
        let box3 = BoundingBox::new(200.0, 200.0, 100.0, 100.0);
        assert!(box1.overlaps(&box2));
        assert!(!box1.overlaps(&box3));
    }

    #[test]
    fn test_page_dimensions_letter() {
        let letter = PageDimensions::letter();
        assert_eq!(letter.width, 612.0);
        assert_eq!(letter.height, 792.0);
    }

    #[test]
    fn test_page_dimensions_a4() {
        let a4 = PageDimensions::a4();
        assert!(a4.width < 612.0); // A4 is slightly narrower than Letter
    }

    #[test]
    fn test_page_dimensions_aspect_ratio() {
        let dims = PageDimensions::new(100.0, 50.0);
        assert_eq!(dims.aspect_ratio(), 2.0);
    }

    #[test]
    fn test_font_info_creation() {
        let font = FontInfo::new("Arial".to_string(), 14.0, true, false);
        assert_eq!(font.name, "Arial");
        assert_eq!(font.size, 14.0);
        assert!(font.bold);
        assert!(!font.italic);
    }

    #[test]
    fn test_document_metadata_has_title() {
        let mut metadata = DocumentMetadata::new(10);
        assert!(!metadata.has_title());
        metadata.title = Some("Test".to_string());
        assert!(metadata.has_title());
    }
}
