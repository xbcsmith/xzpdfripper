//! PDF data extraction CLI library
//!
//! `pdfripper` provides utilities for extracting text, metadata, and structure
//! from PDF files with support for advanced features like OCR, table detection,
//! and AI-powered categorization.

pub mod ai;
pub mod cli;
pub mod config;
pub mod error;
pub mod image;
pub mod markdown;
pub mod ocr;
pub mod pdf;
pub mod table;
pub mod types;

pub use ai::{
    AiConfig, Categorizer, DocumentCategory, ImageAnalysis, OllamaClient, VisionAnalyzer,
};
pub use error::{PdfRipperError, Result};
pub use ocr::{OcrConfig, OcrEngine, OcrResult, PageType, PageTypeDetector, PdfRenderer};
pub use table::{
    CellExtractor, CsvFormatter, MarkdownTableFormatter, Table, TableCell, TableRow, TextAlignment,
};
pub use types::{
    BoundingBox, DocumentMetadata, FontInfo, Page, PageDimensions, PdfDocument, TextBlock,
};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
