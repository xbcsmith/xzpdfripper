//! LoRA JSONL fine-tuning data export module
//!
//! This module provides all types and utilities needed to extract text from
//! a [`PdfDocument`] and write it as JSONL fine-tuning data compatible with
//! common LLM training frameworks such as Axolotl, LLaMA-Factory, and Unsloth.
//!
//! # Overview
//!
//! The pipeline has three stages:
//!
//! 1. **Configure** — build a [`ChunkConfig`] specifying chunk size, overlap,
//!    training schema, and optional metadata settings.
//! 2. **Format** — call [`LoraFormatter::format`] to extract text from the
//!    document, split it into chunks, and map each chunk to a [`LoraRecord`].
//! 3. **Serialise** — call [`LoraFormatter::to_jsonl`] to serialise the
//!    records as newline-delimited JSON.
//!
//! # Supported Schemas
//!
//! | Schema              | JSON structure                                         |
//! |---------------------|--------------------------------------------------------|
//! | [`LoraSchema::Text`]    | `{"text": "..."}` — continued pre-training         |
//! | [`LoraSchema::Alpaca`]  | `{"instruction":"...","input":"...","output":""}` — instruction-following |
//! | [`LoraSchema::ShareGpt`]| `{"conversations":[...]}` — chat fine-tuning       |
//!
//! # Quick Start
//!
//! ```ignore
//! use pdfripper::lora::{ChunkConfig, LoraFormatter, LoraSchema};
//! use pdfripper::pdf::PdfParser;
//!
//! let doc = PdfParser::load("my_document.pdf")?;
//! let config = ChunkConfig {
//!     chunk_size: 1024,
//!     chunk_overlap: 100,
//!     schema: LoraSchema::Alpaca,
//!     ..ChunkConfig::default()
//! };
//! let records = LoraFormatter::format(&doc, &config);
//! let jsonl = LoraFormatter::to_jsonl(&records)?;
//! std::fs::write("output.jsonl", jsonl)?;
//! # Ok::<(), pdfripper::PdfRipperError>(())
//! ```

pub mod chunker;
pub mod formatter;
pub mod types;

pub use chunker::TextChunker;
pub use formatter::LoraFormatter;
pub use types::{ChunkConfig, Conversation, LoraRecord, LoraSchema};
