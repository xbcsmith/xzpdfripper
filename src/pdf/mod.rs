//! PDF processing components
//!
//! This module contains all PDF-related functionality including parsing,
//! text extraction, and metadata extraction.

pub mod metadata;
pub mod parser;
pub mod text;

pub use metadata::MetadataExtractor;
pub use parser::PdfParser;
pub use text::TextExtractor;
