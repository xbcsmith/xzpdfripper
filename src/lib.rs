//! PDF data extraction CLI library
//!
//! `pdfripper` provides utilities for extracting text, metadata, and structure
//! from PDF files with support for advanced features like OCR, table detection,
//! and AI-powered categorization.

pub mod ai;
pub mod api;
pub mod cli;
pub mod config;
pub mod error;
pub mod image;
pub mod lora;
pub mod markdown;
pub mod ocr;
pub mod pdf;
pub mod progress;
pub mod table;
pub mod templates;
pub mod types;
pub mod validator;

pub use ai::{
    AiConfig, Categorizer, DocumentCategory, ImageAnalysis, OllamaClient, VisionAnalyzer,
};
pub use api::{ApiDoc, ApiState, BatchRequest, ConfigUpdateRequest, ExtractRequest};
pub use error::{PdfRipperError, Result};
pub use lora::{ChunkConfig, Conversation, LoraFormatter, LoraRecord, LoraSchema, TextChunker};
pub use ocr::{OcrConfig, OcrEngine, OcrResult, PageType, PageTypeDetector, PdfRenderer};
pub use progress::{BatchStats, ProgressReporter, TimingInfo};
pub use table::{
    CellExtractor, CsvFormatter, MarkdownTableFormatter, Table, TableCell, TableRow, TextAlignment,
};
pub use templates::{OutputTemplate, TemplateValidator, TemplateVariables};
pub use types::{
    BoundingBox, DocumentMetadata, FontInfo, Page, PageDimensions, PdfDocument, TextBlock,
};
pub use validator::{ConfigValidator, HealthCheckReport};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
