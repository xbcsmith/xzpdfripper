//! Markdown conversion and document structure analysis
//!
//! This module provides utilities for converting PDF documents to Markdown format,
//! including structure detection, heading hierarchy analysis, and frontmatter generation.

pub mod converter;
pub mod structure;
pub mod types;

pub use converter::{MarkdownConfig, MarkdownConverter};
pub use structure::StructureAnalyzer;
pub use types::{ContentBlock, DocumentStructure, MarkdownDocument, Section};
