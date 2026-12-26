//! JSONL formatting for LoRA fine-tuning data export
//!
//! Provides [`LoraFormatter`], which converts a [`PdfDocument`] into a list
//! of [`LoraRecord`] values and serialises those records as JSONL — one JSON
//! object per line — ready for consumption by LLM fine-tuning frameworks such
//! as Axolotl, LLaMA-Factory, and Unsloth.

use crate::error::Result;
use crate::lora::chunker::TextChunker;
use crate::lora::types::{ChunkConfig, Conversation, LoraRecord, LoraSchema};
use crate::types::PdfDocument;

/// Converts a [`PdfDocument`] into JSONL fine-tuning records
///
/// `LoraFormatter` is a stateless helper. Both methods are associated
/// functions that take their inputs directly, so no instance needs to be
/// constructed.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::lora::{ChunkConfig, LoraFormatter, LoraSchema};
///
/// // Assume `doc` is a PdfDocument produced by PdfParser::load.
/// let config = ChunkConfig {
///     chunk_size: 512,
///     chunk_overlap: 50,
///     schema: LoraSchema::Alpaca,
///     ..ChunkConfig::default()
/// };
/// let records = LoraFormatter::format(&doc, &config);
/// let jsonl   = LoraFormatter::to_jsonl(&records)?;
/// println!("{jsonl}");
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub struct LoraFormatter;

impl LoraFormatter {
    /// Extracts text from `doc` and maps each chunk to a [`LoraRecord`]
    ///
    /// The algorithm:
    ///
    /// 1. Concatenates all text blocks from every page in page order,
    ///    separating pages with a newline character.
    /// 2. Calls [`TextChunker::chunk`] to split the full text into
    ///    fixed-size, word-boundary-aligned pieces.
    /// 3. Maps each chunk to the appropriate [`LoraRecord`] variant based on
    ///    `config.schema`.
    /// 4. When `config.include_source` is `true`, embeds the filename stem of
    ///    `doc.file_path` as the `source` field in every record.
    ///
    /// # Arguments
    ///
    /// * `doc`    - The parsed PDF document to extract text from
    /// * `config` - Chunking and schema configuration
    ///
    /// # Returns
    ///
    /// A [`Vec<LoraRecord>`] containing one record per text chunk, in source
    /// order. Returns an empty `Vec` when the document contains no text.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::lora::{ChunkConfig, LoraFormatter, LoraRecord, LoraSchema};
    ///
    /// let records = LoraFormatter::format(&doc, &ChunkConfig::default());
    /// for record in &records {
    ///     if let LoraRecord::Text { text, .. } = record {
    ///         println!("{text}");
    ///     }
    /// }
    /// ```
    pub fn format(doc: &PdfDocument, config: &ChunkConfig) -> Vec<LoraRecord> {
        // Step 1 — collect full document text, pages separated by newlines.
        let full_text: String = doc
            .pages
            .iter()
            .map(|page| {
                page.text_blocks
                    .iter()
                    .map(|block| block.content.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("\n");

        // Step 2 — chunk the text.
        let chunks = TextChunker::chunk(&full_text, config);

        // Resolve the optional source field once so we do not repeat the path
        // lookup for every chunk.
        let source: Option<String> = if config.include_source {
            doc.file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
        } else {
            None
        };

        // Step 3 — map each chunk to the requested schema.
        chunks
            .into_iter()
            .map(|chunk| Self::chunk_to_record(chunk, config, source.clone()))
            .collect()
    }

    /// Serialises a slice of [`LoraRecord`] values to JSONL format
    ///
    /// Each record is serialised to a compact JSON string and records are
    /// joined with newline characters. A trailing newline is always appended
    /// so that the output is a valid JSONL file when written directly to disk.
    ///
    /// # Arguments
    ///
    /// * `records` - The records to serialise
    ///
    /// # Returns
    ///
    /// A [`String`] containing one JSON object per line followed by a
    /// trailing newline. Returns an empty string when `records` is empty.
    ///
    /// # Errors
    ///
    /// Returns [`crate::error::PdfRipperError::SerializationError`] if any
    /// record cannot be serialised to JSON (in practice this should never
    /// occur for the well-typed records produced by [`LoraFormatter::format`]).
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::lora::{LoraFormatter, LoraRecord};
    ///
    /// let records = vec![
    ///     LoraRecord::Text { text: "hello".to_string(), source: None },
    ///     LoraRecord::Text { text: "world".to_string(), source: None },
    /// ];
    /// let jsonl = LoraFormatter::to_jsonl(&records)?;
    /// assert!(jsonl.ends_with('\n'));
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn to_jsonl(records: &[LoraRecord]) -> Result<String> {
        if records.is_empty() {
            return Ok(String::new());
        }

        let lines: std::result::Result<Vec<String>, serde_json::Error> =
            records.iter().map(serde_json::to_string).collect();

        let mut output = lines?.join("\n");
        output.push('\n');
        Ok(output)
    }

    // -------------------------------------------------------------------------
    // Private helpers
    // -------------------------------------------------------------------------

    /// Maps a single text chunk to the [`LoraRecord`] variant requested by
    /// `config.schema`, attaching the optional source metadata.
    fn chunk_to_record(chunk: String, config: &ChunkConfig, source: Option<String>) -> LoraRecord {
        match config.schema {
            LoraSchema::Text => LoraRecord::Text {
                text: chunk,
                source,
            },

            LoraSchema::Alpaca => LoraRecord::Alpaca {
                instruction: config.instruction.clone(),
                input: chunk,
                output: String::new(),
                source,
            },

            LoraSchema::ShareGpt => {
                let mut conversations: Vec<Conversation> = Vec::new();

                // Prepend an optional system turn.
                if let Some(ref system_text) = config.system_prompt {
                    conversations.push(Conversation {
                        from: "system".to_string(),
                        value: system_text.clone(),
                    });
                }

                // Human turn carries the text chunk.
                conversations.push(Conversation {
                    from: "human".to_string(),
                    value: chunk,
                });

                // Empty GPT turn — the fine-tuning target for completion tasks.
                conversations.push(Conversation {
                    from: "gpt".to_string(),
                    value: String::new(),
                });

                LoraRecord::ShareGpt {
                    conversations,
                    source,
                }
            }
        }
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BoundingBox, DocumentMetadata, FontInfo, Page, PageDimensions, TextBlock};
    use std::path::PathBuf;

    // -------------------------------------------------------------------------
    // Test helper: builds a minimal PdfDocument from a list of page strings.
    // -------------------------------------------------------------------------

    fn make_test_doc(pages: Vec<&str>) -> PdfDocument {
        let mut pdf_pages: Vec<Page> = Vec::new();

        for (i, text) in pages.iter().enumerate() {
            let mut page = Page::new((i + 1) as u32, PageDimensions::letter());
            page.add_text_block(TextBlock::new(
                text.to_string(),
                BoundingBox::new(0.0, 0.0, 500.0, 12.0),
                FontInfo::default_font(),
            ));
            pdf_pages.push(page);
        }

        PdfDocument::new(
            DocumentMetadata::new(pages.len() as u32),
            pdf_pages,
            PathBuf::from("test_document.pdf"),
        )
    }

    fn make_test_doc_named(pages: Vec<&str>, filename: &str) -> PdfDocument {
        let mut pdf_pages: Vec<Page> = Vec::new();

        for (i, text) in pages.iter().enumerate() {
            let mut page = Page::new((i + 1) as u32, PageDimensions::letter());
            page.add_text_block(TextBlock::new(
                text.to_string(),
                BoundingBox::new(0.0, 0.0, 500.0, 12.0),
                FontInfo::default_font(),
            ));
            pdf_pages.push(page);
        }

        PdfDocument::new(
            DocumentMetadata::new(pages.len() as u32),
            pdf_pages,
            PathBuf::from(filename),
        )
    }

    // =========================================================================
    // LoraFormatter::format tests
    // =========================================================================

    // -------------------------------------------------------------------------
    // test_formatter_produces_one_record_per_chunk
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_produces_one_record_per_chunk() {
        // The number of records returned must equal the number of chunks that
        // TextChunker would produce for the same text and configuration.
        let doc = make_test_doc(vec!["first page content here", "second page content here"]);
        let config = ChunkConfig {
            chunk_size: 12,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        // Reproduce the text the formatter will build so we can compare.
        let full_text = "first page content here\nsecond page content here";
        let expected_chunk_count = TextChunker::chunk(full_text, &config).len();

        let records = LoraFormatter::format(&doc, &config);
        assert_eq!(
            records.len(),
            expected_chunk_count,
            "Record count must equal chunk count"
        );
    }

    // -------------------------------------------------------------------------
    // test_formatter_empty_document_returns_empty_vec
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_empty_document_returns_empty_vec() {
        let doc = make_test_doc(vec![]);
        let config = ChunkConfig::default();
        let records = LoraFormatter::format(&doc, &config);
        assert!(
            records.is_empty(),
            "An empty document must produce zero records"
        );
    }

    // -------------------------------------------------------------------------
    // test_formatter_text_schema_produces_text_records
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_text_schema_produces_text_records() {
        let doc = make_test_doc(vec![
            "some interesting content about Rust programming language",
        ]);
        let config = ChunkConfig {
            schema: LoraSchema::Text,
            chunk_size: 2048,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };
        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty());

        for record in &records {
            assert!(
                matches!(record, LoraRecord::Text { .. }),
                "Expected LoraRecord::Text, got a different variant"
            );
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_alpaca_instruction_set
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_alpaca_instruction_set() {
        let doc = make_test_doc(vec!["some text content for alpaca training records here"]);
        let custom_instruction = "Please analyse the following text carefully.";
        let config = ChunkConfig {
            schema: LoraSchema::Alpaca,
            instruction: custom_instruction.to_string(),
            chunk_size: 2048,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty(), "Expected at least one record");

        for record in &records {
            match record {
                LoraRecord::Alpaca { instruction, .. } => {
                    assert_eq!(
                        instruction, custom_instruction,
                        "Instruction field must match config.instruction"
                    );
                }
                _ => panic!("Expected LoraRecord::Alpaca, got a different variant"),
            }
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_alpaca_input_contains_chunk_text
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_alpaca_input_contains_chunk_text() {
        let doc = make_test_doc(vec!["hello world content"]);
        let config = ChunkConfig {
            schema: LoraSchema::Alpaca,
            chunk_size: 2048,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty());

        for record in &records {
            if let LoraRecord::Alpaca { input, output, .. } = record {
                assert!(!input.is_empty(), "input field must not be empty");
                assert!(output.is_empty(), "output field must be an empty string");
            }
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_sharegpt_with_system_prompt
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_sharegpt_with_system_prompt() {
        let doc = make_test_doc(vec!["some document content for sharegpt records"]);
        let system = "You are a helpful assistant.";
        let config = ChunkConfig {
            schema: LoraSchema::ShareGpt,
            system_prompt: Some(system.to_string()),
            chunk_size: 2048,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty(), "Expected at least one record");

        for record in &records {
            match record {
                LoraRecord::ShareGpt { conversations, .. } => {
                    assert!(
                        conversations.len() >= 3,
                        "ShareGpt record with system prompt must have at least 3 turns"
                    );
                    assert_eq!(
                        conversations[0].from, "system",
                        "First turn must be the system turn"
                    );
                    assert_eq!(
                        conversations[0].value, system,
                        "System turn value must match config.system_prompt"
                    );
                    assert_eq!(
                        conversations[1].from, "human",
                        "Second turn must be the human turn"
                    );
                    assert_eq!(
                        conversations[2].from, "gpt",
                        "Third turn must be the gpt turn"
                    );
                    assert!(
                        conversations[2].value.is_empty(),
                        "GPT turn must be an empty string"
                    );
                }
                _ => panic!("Expected LoraRecord::ShareGpt"),
            }
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_sharegpt_without_system_prompt_has_two_turns
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_sharegpt_without_system_prompt_has_two_turns() {
        let doc = make_test_doc(vec!["content without system prompt"]);
        let config = ChunkConfig {
            schema: LoraSchema::ShareGpt,
            system_prompt: None,
            chunk_size: 2048,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty());

        for record in &records {
            if let LoraRecord::ShareGpt { conversations, .. } = record {
                assert_eq!(
                    conversations.len(),
                    2,
                    "ShareGpt record without system prompt must have exactly 2 turns"
                );
                assert_eq!(conversations[0].from, "human");
                assert_eq!(conversations[1].from, "gpt");
            }
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_include_source_embeds_filename_stem
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_include_source_embeds_filename_stem() {
        let doc = make_test_doc_named(vec!["some page text content"], "my_report.pdf");
        let config = ChunkConfig {
            include_source: true,
            chunk_size: 2048,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty());

        for record in &records {
            if let LoraRecord::Text { source, .. } = record {
                assert_eq!(
                    source.as_deref(),
                    Some("my_report"),
                    "source must be the filename stem without extension"
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_exclude_source_omits_source_field
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_exclude_source_omits_source_field() {
        let doc = make_test_doc(vec!["some page text content"]);
        let config = ChunkConfig {
            include_source: false,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert!(!records.is_empty());

        // Serialise and verify the JSON contains no "source" key.
        for record in &records {
            let json = serde_json::to_string(record).unwrap();
            assert!(
                !json.contains("\"source\""),
                "source key must be absent when include_source is false: {json}"
            );
        }
    }

    // -------------------------------------------------------------------------
    // test_formatter_multipage_text_separated_by_newline
    // -------------------------------------------------------------------------

    #[test]
    fn test_formatter_multipage_text_separated_by_newline() {
        // With a large chunk_size the entire document fits in one record.
        // We verify that both pages' content appears in that record.
        let doc = make_test_doc(vec!["alpha page", "beta page"]);
        let config = ChunkConfig {
            chunk_size: 4096,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };

        let records = LoraFormatter::format(&doc, &config);
        assert_eq!(records.len(), 1, "Both pages should fit in a single chunk");

        if let LoraRecord::Text { text, .. } = &records[0] {
            assert!(
                text.contains("alpha page"),
                "Combined text must contain first-page content"
            );
            assert!(
                text.contains("beta page"),
                "Combined text must contain second-page content"
            );
        }
    }

    // =========================================================================
    // LoraFormatter::to_jsonl tests
    // =========================================================================

    // -------------------------------------------------------------------------
    // test_to_jsonl_newline_separated
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_newline_separated() {
        let records = vec![
            LoraRecord::Text {
                text: "first chunk".to_string(),
                source: None,
            },
            LoraRecord::Text {
                text: "second chunk".to_string(),
                source: None,
            },
            LoraRecord::Text {
                text: "third chunk".to_string(),
                source: None,
            },
        ];

        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();

        // Strip the trailing newline before splitting so we get exactly 3 lines.
        let lines: Vec<&str> = jsonl.trim_end_matches('\n').split('\n').collect();
        assert_eq!(lines.len(), 3, "Expected one line per record");

        for line in &lines {
            let result: serde_json::Result<serde_json::Value> = serde_json::from_str(line);
            assert!(
                result.is_ok(),
                "Every line must be valid JSON, but '{line}' failed to parse"
            );
        }
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_trailing_newline
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_trailing_newline() {
        let records = vec![LoraRecord::Text {
            text: "hello world".to_string(),
            source: None,
        }];

        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();
        assert!(
            jsonl.ends_with('\n'),
            "JSONL output must end with a trailing newline"
        );
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_empty_records_returns_empty_string
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_empty_records_returns_empty_string() {
        let jsonl = LoraFormatter::to_jsonl(&[]).unwrap();
        assert!(
            jsonl.is_empty(),
            "Empty record slice must produce an empty string, got: '{jsonl}'"
        );
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_single_record_produces_one_line
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_single_record_produces_one_line() {
        let records = vec![LoraRecord::Alpaca {
            instruction: "Summarize.".to_string(),
            input: "Some text.".to_string(),
            output: String::new(),
            source: None,
        }];

        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();
        let lines: Vec<&str> = jsonl.trim_end_matches('\n').split('\n').collect();
        assert_eq!(
            lines.len(),
            1,
            "A single record must produce exactly one line"
        );
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_produces_valid_jsonl_for_all_schemas
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_produces_valid_jsonl_for_all_schemas() {
        let records = vec![
            LoraRecord::Text {
                text: "plain text chunk".to_string(),
                source: None,
            },
            LoraRecord::Alpaca {
                instruction: "Read.".to_string(),
                input: "alpaca chunk".to_string(),
                output: String::new(),
                source: None,
            },
            LoraRecord::ShareGpt {
                conversations: vec![
                    Conversation {
                        from: "human".to_string(),
                        value: "sharegpt chunk".to_string(),
                    },
                    Conversation {
                        from: "gpt".to_string(),
                        value: String::new(),
                    },
                ],
                source: None,
            },
        ];

        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();
        let lines: Vec<&str> = jsonl.trim_end_matches('\n').split('\n').collect();
        assert_eq!(lines.len(), 3);

        for line in &lines {
            let value: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("Line failed JSON parsing: {e}\nLine: {line}"));
            assert!(value.is_object(), "Each JSONL line must be a JSON object");
        }
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_text_record_has_correct_key
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_text_record_has_correct_key() {
        let records = vec![LoraRecord::Text {
            text: "content".to_string(),
            source: None,
        }];
        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();
        let value: serde_json::Value = serde_json::from_str(jsonl.trim_end_matches('\n')).unwrap();
        assert_eq!(value["text"], "content");
        assert!(value.get("source").is_none());
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_alpaca_record_has_correct_keys
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_alpaca_record_has_correct_keys() {
        let records = vec![LoraRecord::Alpaca {
            instruction: "inst".to_string(),
            input: "inp".to_string(),
            output: String::new(),
            source: None,
        }];
        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();
        let value: serde_json::Value = serde_json::from_str(jsonl.trim_end_matches('\n')).unwrap();
        assert_eq!(value["instruction"], "inst");
        assert_eq!(value["input"], "inp");
        assert_eq!(value["output"], "");
    }

    // -------------------------------------------------------------------------
    // test_to_jsonl_sharegpt_record_has_correct_keys
    // -------------------------------------------------------------------------

    #[test]
    fn test_to_jsonl_sharegpt_record_has_correct_keys() {
        let records = vec![LoraRecord::ShareGpt {
            conversations: vec![
                Conversation {
                    from: "human".to_string(),
                    value: "hi".to_string(),
                },
                Conversation {
                    from: "gpt".to_string(),
                    value: String::new(),
                },
            ],
            source: None,
        }];
        let jsonl = LoraFormatter::to_jsonl(&records).unwrap();
        let value: serde_json::Value = serde_json::from_str(jsonl.trim_end_matches('\n')).unwrap();
        assert!(value["conversations"].is_array());
        let convs = value["conversations"].as_array().unwrap();
        assert_eq!(convs[0]["from"], "human");
        assert_eq!(convs[0]["value"], "hi");
    }
}
