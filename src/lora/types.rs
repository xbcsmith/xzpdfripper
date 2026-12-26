//! Core data types for LoRA JSONL fine-tuning data export
//!
//! This module defines all fundamental data structures used during JSONL
//! generation, including training schemas, record variants, conversation
//! turns, and chunking configuration.

use serde::Serialize;

/// Selects the JSONL training schema applied to each output record
///
/// Each variant produces a different JSON structure compatible with
/// common LLM fine-tuning frameworks such as Axolotl, LLaMA-Factory,
/// and Unsloth.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::lora::LoraSchema;
///
/// let schema = LoraSchema::Alpaca;
/// assert_eq!(schema, LoraSchema::Alpaca);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LoraSchema {
    /// Plain text record for continued pre-training.
    ///
    /// Produces `{"text": "..."}`.
    #[default]
    Text,

    /// Instruction-following record compatible with Alpaca-format training.
    ///
    /// Produces `{"instruction": "...", "input": "...", "output": ""}`.
    Alpaca,

    /// Conversational record compatible with ShareGPT / chat fine-tuning.
    ///
    /// Produces `{"conversations": [...]}`.
    ShareGpt,
}

/// A single fine-tuning record serialised as one line of JSONL output
///
/// The active variant is chosen by the [`LoraSchema`] field of
/// [`ChunkConfig`]. The optional `source` field is omitted from the JSON
/// output whenever it is `None`, keeping the records clean for frameworks
/// that do not expect it.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::lora::LoraRecord;
///
/// let record = LoraRecord::Text {
///     text: "hello world".to_string(),
///     source: None,
/// };
/// let json = serde_json::to_string(&record).unwrap();
/// assert_eq!(json, r#"{"text":"hello world"}"#);
/// ```
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum LoraRecord {
    /// Plain text pre-training record
    Text {
        /// The extracted text chunk
        text: String,
        /// Optional source filename stem embedded in the record
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },

    /// Alpaca instruction-following record
    Alpaca {
        /// Instruction prompt shown to the model
        instruction: String,
        /// Input context containing the text chunk
        input: String,
        /// Expected model output (empty string for PDF extraction)
        output: String,
        /// Optional source filename stem embedded in the record
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },

    /// ShareGPT-style conversational record
    ShareGpt {
        /// Ordered list of conversation turns
        conversations: Vec<Conversation>,
        /// Optional source filename stem embedded in the record
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    },
}

/// A single turn in a ShareGPT-style conversation
///
/// # Examples
///
/// ```ignore
/// use pdfripper::lora::Conversation;
///
/// let turn = Conversation {
///     from: "human".to_string(),
///     value: "What is Rust?".to_string(),
/// };
/// assert_eq!(turn.from, "human");
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct Conversation {
    /// Participant identifier: `"system"`, `"human"`, or `"gpt"`
    pub from: String,
    /// The text content of this turn
    pub value: String,
}

/// Configuration for text chunking and JSONL record generation
///
/// Controls how extracted PDF text is split into training records and which
/// schema is applied to each chunk. All fields have sensible defaults via
/// [`ChunkConfig::default`].
///
/// # Examples
///
/// ```ignore
/// use pdfripper::lora::{ChunkConfig, LoraSchema};
///
/// let config = ChunkConfig::default();
/// assert_eq!(config.chunk_size, 2048);
/// assert_eq!(config.chunk_overlap, 200);
/// assert_eq!(config.schema, LoraSchema::Text);
/// assert!(!config.include_source);
/// ```
#[derive(Debug, Clone)]
pub struct ChunkConfig {
    /// Maximum number of characters per chunk (default `2048`).
    ///
    /// Chunk ends are extended to the nearest whitespace boundary so the
    /// actual character count may slightly exceed this value.
    pub chunk_size: usize,

    /// Number of characters shared between consecutive chunks (default `200`).
    ///
    /// Must be strictly less than `chunk_size`; values equal to or greater
    /// than `chunk_size` are clamped to `chunk_size - 1`.
    pub chunk_overlap: usize,

    /// Training schema applied to each chunk (default [`LoraSchema::Text`])
    pub schema: LoraSchema,

    /// Instruction string used in [`LoraSchema::Alpaca`] records
    ///
    /// Default: `"Read and understand the following passage."`
    pub instruction: String,

    /// Optional system prompt prepended to [`LoraSchema::ShareGpt`] conversations
    pub system_prompt: Option<String>,

    /// When `true`, embeds the source filename stem as a `source` field in
    /// every record (default `false`)
    pub include_source: bool,
}

impl Default for ChunkConfig {
    /// Returns a `ChunkConfig` with production-ready defaults
    ///
    /// | Field            | Default                                        |
    /// |------------------|------------------------------------------------|
    /// | `chunk_size`     | `2048`                                         |
    /// | `chunk_overlap`  | `200`                                          |
    /// | `schema`         | `LoraSchema::Text`                             |
    /// | `instruction`    | `"Read and understand the following passage."` |
    /// | `system_prompt`  | `None`                                         |
    /// | `include_source` | `false`                                        |
    fn default() -> Self {
        ChunkConfig {
            chunk_size: 2048,
            chunk_overlap: 200,
            schema: LoraSchema::Text,
            instruction: "Read and understand the following passage.".to_string(),
            system_prompt: None,
            include_source: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- LoraSchema tests ---------------------------------------------------

    #[test]
    fn test_lora_schema_default_is_text() {
        assert_eq!(LoraSchema::default(), LoraSchema::Text);
    }

    #[test]
    fn test_lora_schema_equality() {
        assert_eq!(LoraSchema::Text, LoraSchema::Text);
        assert_eq!(LoraSchema::Alpaca, LoraSchema::Alpaca);
        assert_eq!(LoraSchema::ShareGpt, LoraSchema::ShareGpt);
        assert_ne!(LoraSchema::Text, LoraSchema::Alpaca);
        assert_ne!(LoraSchema::Alpaca, LoraSchema::ShareGpt);
    }

    #[test]
    fn test_lora_schema_clone() {
        let schema = LoraSchema::Alpaca;
        let cloned = schema.clone();
        assert_eq!(schema, cloned);
    }

    // --- LoraRecord::Text serialisation tests --------------------------------

    #[test]
    fn test_lora_record_text_serializes_correctly() {
        let record = LoraRecord::Text {
            text: "hello world".to_string(),
            source: None,
        };
        let json = serde_json::to_string(&record).unwrap();
        assert_eq!(json, r#"{"text":"hello world"}"#);
    }

    #[test]
    fn test_lora_record_text_without_source_omits_source_field() {
        let record = LoraRecord::Text {
            text: "content".to_string(),
            source: None,
        };
        let json = serde_json::to_string(&record).unwrap();
        assert!(
            !json.contains("source"),
            "source key must be absent: {}",
            json
        );
    }

    #[test]
    fn test_lora_record_text_with_source_includes_source_field() {
        let record = LoraRecord::Text {
            text: "content".to_string(),
            source: Some("my_document".to_string()),
        };
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["source"], "my_document");
    }

    // --- LoraRecord::Alpaca serialisation tests ------------------------------

    #[test]
    fn test_lora_record_alpaca_serializes_correctly() {
        let record = LoraRecord::Alpaca {
            instruction: "Summarize the text.".to_string(),
            input: "Some content here.".to_string(),
            output: String::new(),
            source: None,
        };
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["instruction"], "Summarize the text.");
        assert_eq!(value["input"], "Some content here.");
        assert_eq!(value["output"], "");
        assert!(
            value.get("source").is_none(),
            "source key must be absent when None"
        );
    }

    #[test]
    fn test_lora_record_alpaca_output_is_empty_string() {
        let record = LoraRecord::Alpaca {
            instruction: "Read.".to_string(),
            input: "text".to_string(),
            output: String::new(),
            source: None,
        };
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["output"], "");
    }

    #[test]
    fn test_lora_record_alpaca_with_source_includes_source_field() {
        let record = LoraRecord::Alpaca {
            instruction: "Read.".to_string(),
            input: "text".to_string(),
            output: String::new(),
            source: Some("chapter_one".to_string()),
        };
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["source"], "chapter_one");
    }

    // --- LoraRecord::ShareGpt serialisation tests ----------------------------

    #[test]
    fn test_lora_record_sharegpt_serializes_correctly() {
        let record = LoraRecord::ShareGpt {
            conversations: vec![
                Conversation {
                    from: "human".to_string(),
                    value: "Tell me about Rust.".to_string(),
                },
                Conversation {
                    from: "gpt".to_string(),
                    value: String::new(),
                },
            ],
            source: None,
        };
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(value["conversations"].is_array());
        let convs = value["conversations"].as_array().unwrap();
        assert_eq!(convs.len(), 2);
        assert_eq!(convs[0]["from"], "human");
        assert_eq!(convs[0]["value"], "Tell me about Rust.");
        assert_eq!(convs[1]["from"], "gpt");
        assert_eq!(convs[1]["value"], "");
        assert!(
            value.get("source").is_none(),
            "source key must be absent when None"
        );
    }

    #[test]
    fn test_lora_record_sharegpt_with_system_turn_serializes_correctly() {
        let record = LoraRecord::ShareGpt {
            conversations: vec![
                Conversation {
                    from: "system".to_string(),
                    value: "You are a helpful assistant.".to_string(),
                },
                Conversation {
                    from: "human".to_string(),
                    value: "Hello.".to_string(),
                },
                Conversation {
                    from: "gpt".to_string(),
                    value: String::new(),
                },
            ],
            source: None,
        };
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let convs = value["conversations"].as_array().unwrap();
        assert_eq!(convs.len(), 3);
        assert_eq!(convs[0]["from"], "system");
    }

    // --- Conversation serialisation tests ------------------------------------

    #[test]
    fn test_conversation_serializes_correctly() {
        let conv = Conversation {
            from: "human".to_string(),
            value: "Hello".to_string(),
        };
        let json = serde_json::to_string(&conv).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["from"], "human");
        assert_eq!(value["value"], "Hello");
    }

    #[test]
    fn test_conversation_clone() {
        let conv = Conversation {
            from: "gpt".to_string(),
            value: "response".to_string(),
        };
        let cloned = conv.clone();
        assert_eq!(cloned.from, "gpt");
        assert_eq!(cloned.value, "response");
    }

    // --- ChunkConfig default tests -------------------------------------------

    #[test]
    fn test_chunk_config_default_chunk_size() {
        assert_eq!(ChunkConfig::default().chunk_size, 2048);
    }

    #[test]
    fn test_chunk_config_default_chunk_overlap() {
        assert_eq!(ChunkConfig::default().chunk_overlap, 200);
    }

    #[test]
    fn test_chunk_config_default_schema_is_text() {
        assert_eq!(ChunkConfig::default().schema, LoraSchema::Text);
    }

    #[test]
    fn test_chunk_config_default_instruction() {
        assert_eq!(
            ChunkConfig::default().instruction,
            "Read and understand the following passage."
        );
    }

    #[test]
    fn test_chunk_config_default_system_prompt_is_none() {
        assert!(ChunkConfig::default().system_prompt.is_none());
    }

    #[test]
    fn test_chunk_config_default_include_source_is_false() {
        assert!(!ChunkConfig::default().include_source);
    }

    #[test]
    fn test_chunk_config_clone() {
        let config = ChunkConfig {
            chunk_size: 512,
            chunk_overlap: 50,
            schema: LoraSchema::Alpaca,
            instruction: "custom".to_string(),
            system_prompt: Some("sys".to_string()),
            include_source: true,
        };
        let cloned = config.clone();
        assert_eq!(cloned.chunk_size, 512);
        assert_eq!(cloned.chunk_overlap, 50);
        assert_eq!(cloned.schema, LoraSchema::Alpaca);
        assert_eq!(cloned.instruction, "custom");
        assert_eq!(cloned.system_prompt, Some("sys".to_string()));
        assert!(cloned.include_source);
    }
}
