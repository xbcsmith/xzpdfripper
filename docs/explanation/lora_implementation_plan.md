# LoRA JSONL Fine-Tuning Data Export Implementation Plan

## Overview

Add a `jsonl` output format to pdfripper enabling extraction of PDF text as
structured fine-tuning data for large language model (LLM) training. The feature
introduces a dedicated `lora` module for text chunking and schema formatting,
extends the `OutputFormat` enum with a `Jsonl` variant, adds LoRA-specific CLI
arguments to both the `extract` and `batch` subcommands, and adds `LoraConfig`
to `ProcessingConfig`. Three training schemas are supported: `text` (continued
pre-training), `alpaca` (instruction-following), and `sharegpt` (chat
fine-tuning). No new crate dependencies are required as `serde_json` is already
present in `Cargo.toml`.

## Current State Analysis

### Existing Infrastructure

| Component            | Location                      | Relevance                                 |
| -------------------- | ----------------------------- | ----------------------------------------- |
| `OutputFormat` enum  | `src/cli/args.rs`             | Add `Jsonl` variant                       |
| `execute_extract`    | `src/cli/commands/extract.rs` | Add `Jsonl` match arm                     |
| `process_single_pdf` | `src/cli/commands/batch.rs`   | Add `Jsonl` arm and combined output       |
| `ProcessingConfig`   | `src/config.rs`               | Add `lora: LoraConfig` field              |
| `serde_json`         | `Cargo.toml`                  | Already present; no new dependency needed |

The project is through Phase 7. The existing pattern for adding output formats
is well established: add a variant to `OutputFormat`, add a match arm in
`execute_extract`, and add a match arm in `process_single_pdf`. The `OcrConfig`,
`TableConfig`, `ImageConfig`, and `AiConfig` structs in `src/config.rs` provide
a clear precedent for the `LoraConfig` struct.

### Identified Issues

- `OutputFormat` has no `Jsonl` variant. Adding it requires updating the enum,
  the `Display` impl, and both command match arms.
- Text chunking does not exist anywhere in the codebase. A `TextChunker` must be
  implemented from scratch in a new `src/lora/` module.
- Batch processing writes one output file per PDF. For building training
  datasets a combined JSONL across all PDFs is more useful, requiring a
  `--lora-combined-output` flag.
- No LoRA-specific types or JSONL serialization exist. The full `src/lora/`
  module must be created before any CLI wiring can be done.

## Implementation Phases

### Phase 1: Core LoRA Module

Phase 1 creates the `src/lora/` module with all data types, the text chunker,
and the JSONL formatter in isolation. No CLI or configuration changes are made
in this phase. This delivers a fully testable library layer that subsequent
phases build on.

#### 1.1 Foundation Work

Create the following new files:

- `src/lora/mod.rs` — module root and public exports
- `src/lora/types.rs` — `LoraSchema`, `LoraRecord`, `Conversation`,
  `ChunkConfig`
- `src/lora/chunker.rs` — `TextChunker`
- `src/lora/formatter.rs` — `LoraFormatter`

Add `pub mod lora;` to `src/lib.rs`.

**Types in `src/lora/types.rs`:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoraSchema {
    Text,
    Alpaca,
    ShareGpt,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum LoraRecord {
    Text { text: String },
    Alpaca {
        instruction: String,
        input: String,
        output: String,
    },
    ShareGpt {
        conversations: Vec<Conversation>,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Conversation {
    pub from: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct ChunkConfig {
    pub chunk_size: usize,
    pub chunk_overlap: usize,
    pub schema: LoraSchema,
    pub instruction: String,
    pub system_prompt: Option<String>,
    pub include_source: bool,
}
```

Default values for `ChunkConfig`:

| Field            | Default                                        |
| ---------------- | ---------------------------------------------- |
| `chunk_size`     | `2048`                                         |
| `chunk_overlap`  | `200`                                          |
| `schema`         | `LoraSchema::Text`                             |
| `instruction`    | `"Read and understand the following passage."` |
| `system_prompt`  | `None`                                         |
| `include_source` | `false`                                        |

#### 1.2 Text Chunking Implementation

`src/lora/chunker.rs` — `pub struct TextChunker`

Public API:

```rust
impl TextChunker {
    pub fn chunk(text: &str, config: &ChunkConfig) -> Vec<String>
}
```

Chunking algorithm:

1. Walk the input string by stepping `chunk_size - chunk_overlap` characters at
   a time.
2. For each step, take up to `chunk_size` characters.
3. Extend the slice end to the next whitespace boundary to avoid splitting a
   word mid-token.
4. Filter out empty or whitespace-only chunks before returning.

#### 1.3 JSONL Formatting Implementation

`src/lora/formatter.rs` — `pub struct LoraFormatter`

Public API:

```rust
impl LoraFormatter {
    pub fn format(
        doc: &PdfDocument,
        config: &ChunkConfig,
    ) -> Vec<LoraRecord>

    pub fn to_jsonl(records: &[LoraRecord]) -> Result<String>
}
```

`format` algorithm:

1. Concatenate all text blocks across all pages in page order, separating pages
   with a newline.
2. Call `TextChunker::chunk` to produce raw text chunks.
3. Map each chunk to a `LoraRecord` based on `config.schema`:
   - `LoraSchema::Text` produces `LoraRecord::Text { text: chunk }`
   - `LoraSchema::Alpaca` produces
     `LoraRecord::Alpaca { instruction, input: chunk, output: "".into() }`
   - `LoraSchema::ShareGpt` builds a `conversations` vec with an optional
     `system` turn, a `human` turn containing the chunk, and an empty `gpt`
     turn.
4. When `include_source` is `true`, embed `source` (filename stem) as a
   `metadata` key on the record.

`to_jsonl` algorithm:

1. For each record call `serde_json::to_string(record)?`.
2. Join all serialized lines with `\n`.
3. Append a trailing `\n`.

**Example output for each schema:**

`--lora-schema text`:

```json
{ "text": "The quick brown fox jumps over the lazy dog..." }
```

`--lora-schema alpaca`:

```json
{
  "instruction": "Read and understand the following passage.",
  "input": "The quick brown fox...",
  "output": ""
}
```

`--lora-schema sharegpt`:

```json
{
  "conversations": [
    { "from": "human", "value": "The quick brown fox..." },
    { "from": "gpt", "value": "" }
  ]
}
```

#### 1.4 Testing Requirements

All test function names follow the `test_{function}_{condition}_{expected}`
convention. Target coverage is greater than 80%.

`src/lora/chunker.rs` tests:

| Test Name                                              | Condition                       | Expected                                     |
| ------------------------------------------------------ | ------------------------------- | -------------------------------------------- |
| `test_chunk_basic_split`                               | Evenly divisible input          | Correct number of equal-size chunks          |
| `test_chunk_respects_word_boundary`                    | Word straddles boundary         | No mid-word cuts in output                   |
| `test_chunk_with_overlap`                              | `chunk_overlap > 0`             | Overlap region appears in consecutive chunks |
| `test_chunk_empty_input_returns_empty`                 | Empty string                    | Returns empty `Vec`                          |
| `test_chunk_smaller_than_chunk_size_returns_one_chunk` | Input shorter than `chunk_size` | Single chunk returned                        |

`src/lora/types.rs` tests:

| Test Name                                        | Condition              | Expected                                                   |
| ------------------------------------------------ | ---------------------- | ---------------------------------------------------------- |
| `test_lora_record_text_serializes_correctly`     | `LoraRecord::Text`     | Produces `{"text":"..."}`                                  |
| `test_lora_record_alpaca_serializes_correctly`   | `LoraRecord::Alpaca`   | Produces `{"instruction":"...","input":"...","output":""}` |
| `test_lora_record_sharegpt_serializes_correctly` | `LoraRecord::ShareGpt` | Produces `{"conversations":[...]}`                         |

`src/lora/formatter.rs` tests:

| Test Name                                      | Condition                 | Expected                                       |
| ---------------------------------------------- | ------------------------- | ---------------------------------------------- |
| `test_formatter_produces_one_record_per_chunk` | Multi-page document       | Record count equals chunk count                |
| `test_to_jsonl_newline_separated`              | Multiple records          | Each line parses as valid JSON                 |
| `test_to_jsonl_trailing_newline`               | Any non-empty records     | Output ends with `\n`                          |
| `test_formatter_alpaca_instruction_set`        | `LoraSchema::Alpaca`      | Instruction field matches `config.instruction` |
| `test_formatter_sharegpt_with_system_prompt`   | `system_prompt` is `Some` | First conversation turn is `from: "system"`    |

#### 1.5 Deliverables

- `src/lora/mod.rs`
- `src/lora/types.rs` with `LoraSchema`, `LoraRecord`, `Conversation`, and
  `ChunkConfig`
- `src/lora/chunker.rs` with `TextChunker`
- `src/lora/formatter.rs` with `LoraFormatter`
- `src/lib.rs` updated with `pub mod lora;`

#### 1.6 Success Criteria

- `cargo check --all-targets --all-features` passes with no errors
- `cargo clippy --all-targets --all-features -- -D warnings` is clean
- All Phase 1 unit tests pass
- `cargo fmt --all` produces no diffs

---

### Phase 2: Configuration Integration

Phase 2 adds `LoraConfig` to `ProcessingConfig` so chunking and schema settings
can be persisted in the TOML config file. This gives users a repeatable
alternative to specifying LoRA flags on every CLI invocation, following the
exact same pattern as `OcrConfig`, `TableConfig`, `ImageConfig`, and `AiConfig`.

#### 2.1 LoraConfig Types

Add to `src/config.rs`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LoraSchemaConfig {
    #[default]
    Text,
    Alpaca,
    ShareGpt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoraConfig {
    pub chunk_size: usize,
    pub chunk_overlap: usize,
    pub schema: LoraSchemaConfig,
    pub instruction: String,
    pub system_prompt: Option<String>,
    pub include_source: bool,
}
```

Default values for `LoraConfig` mirror the `ChunkConfig` defaults from Phase 1:

| Field            | Default                                        |
| ---------------- | ---------------------------------------------- |
| `chunk_size`     | `2048`                                         |
| `chunk_overlap`  | `200`                                          |
| `schema`         | `LoraSchemaConfig::Text`                       |
| `instruction`    | `"Read and understand the following passage."` |
| `system_prompt`  | `None`                                         |
| `include_source` | `false`                                        |

#### 2.2 ProcessingConfig Integration

Add `pub lora: LoraConfig` to `ProcessingConfig` in `src/config.rs` decorated
with `#[serde(default)]` so the field is optional in the config file and a
missing section does not cause a parse error.

TOML config file addition:

```toml
[processing.lora]
chunk_size = 2048
chunk_overlap = 200
schema = "text"
instruction = "Read and understand the following passage."
include_source = false
```

#### 2.3 Config-to-ChunkConfig Conversion

Add `pub fn to_chunk_config(&self) -> ChunkConfig` to `LoraConfig`. This method
maps `LoraSchemaConfig` to `LoraSchema` and copies all other fields. It is the
bridge between the config layer and the `lora` module, and is the single place
where CLI overrides are merged with config-file defaults in Phase 3.

#### 2.4 Testing Requirements

| Test Name                          | Condition                           | Expected                                    |
| ---------------------------------- | ----------------------------------- | ------------------------------------------- |
| `test_lora_config_default_values`  | `LoraConfig::default()`             | All fields match documented defaults        |
| `test_lora_config_to_chunk_config` | Call `to_chunk_config()`            | Returns equivalent `ChunkConfig`            |
| `test_config_includes_lora_config` | `Config::default()`                 | Contains `LoraConfig` with correct defaults |
| `test_lora_config_loads_from_toml` | Parse TOML with `[processing.lora]` | Fields parsed correctly                     |
| `test_lora_schema_config_default`  | `LoraSchemaConfig::default()`       | Returns `Text` variant                      |

#### 2.5 Deliverables

- `LoraSchemaConfig` enum added to `src/config.rs`
- `LoraConfig` struct added to `src/config.rs`
- `lora` field added to `ProcessingConfig` with `#[serde(default)]`
- `to_chunk_config` method on `LoraConfig`

#### 2.6 Success Criteria

- `cargo check --all-targets --all-features` passes
- All Phase 2 unit tests pass
- All Phase 1 tests continue to pass with no regressions
- Existing `Config::default()` and `Config::validate` tests pass

---

### Phase 3: CLI Integration and Command Handlers

Phase 3 wires the `lora` module into the CLI. It adds `Jsonl` to `OutputFormat`,
LoRA-specific flags to both subcommands, and implements the `Jsonl` match arms
in both command handlers. This is the integration phase that makes the feature
end-to-end functional.

#### 3.1 OutputFormat Extension

In `src/cli/args.rs` add to the `OutputFormat` enum:

```rust
/// JSONL format output (one JSON object per line, for LLM fine-tuning)
#[value(name = "jsonl")]
Jsonl,
```

Add the `"jsonl"` arm to `impl Display for OutputFormat`.

#### 3.2 Extract Subcommand Arguments

Add the following fields to the `Extract` variant in `src/cli/args.rs`. All are
optional and fall back to `config.processing.lora` defaults when not provided on
the command line.

| Arg                     | Type             | Default                                        |
| ----------------------- | ---------------- | ---------------------------------------------- |
| `--lora-schema`         | `LoraSchemaArg`  | `text`                                         |
| `--chunk-size`          | `usize`          | `2048`                                         |
| `--chunk-overlap`       | `usize`          | `200`                                          |
| `--lora-instruction`    | `String`         | `"Read and understand the following passage."` |
| `--lora-system`         | `Option<String>` | `None`                                         |
| `--lora-include-source` | flag             | `false`                                        |

Add `pub enum LoraSchemaArg { Text, Alpaca, ShareGpt }` to `src/cli/args.rs`
implementing `ValueEnum` and `Into<LoraSchema>`.

#### 3.3 Batch Subcommand Arguments

Add the same LoRA args from section 3.2 to the `Batch` variant, plus one
additional flag:

| Arg                      | Type | Default | Description                                                            |
| ------------------------ | ---- | ------- | ---------------------------------------------------------------------- |
| `--lora-combined-output` | flag | `false` | Write all records to a single `combined.jsonl` in the output directory |

When `--lora-combined-output` is set all records from every PDF in the batch are
appended to `{output_dir}/combined.jsonl` instead of writing individual per-PDF
files. This is the primary use case for building a single training corpus from a
directory of source PDFs.

#### 3.4 Extract Command Handler

In `src/cli/commands/extract.rs`, `execute_extract`:

1. Extend the function signature with the LoRA parameters from section 3.2.
2. Update the call site in `src/cli/commands/mod.rs` to pass the new arguments
   through.
3. Add the `OutputFormat::Jsonl` match arm:
   - Build a `ChunkConfig` by calling `config.processing.lora.to_chunk_config()`
     then apply any CLI overrides for `chunk_size`, `chunk_overlap`, `schema`,
     `instruction`, `system_prompt`, and `include_source`.
   - Call `LoraFormatter::format(&document, &chunk_config)`.
   - Call `LoraFormatter::to_jsonl(&records)?`.
   - Call `write_output(output.as_deref(), jsonl.as_bytes())`.

#### 3.5 Batch Command Handler

In `src/cli/commands/batch.rs`:

1. Extend `execute_batch` and `process_single_pdf` signatures with the LoRA args
   from section 3.3.
2. When `format == OutputFormat::Jsonl && combined_output == true`:
   - Open or append to `{output_dir}/combined.jsonl`.
   - Write all records from each PDF in iteration order.
3. When `format == OutputFormat::Jsonl && combined_output == false`:
   - Write `{stem}.jsonl` per PDF, consistent with the existing per-file
     behaviour used by the `text`, `json`, and `markdown` output formats.

#### 3.6 Library Exports

In `src/lib.rs` add re-exports for the new public surface:

```rust
pub use lora::{
    ChunkConfig, LoraFormatter, LoraRecord, LoraSchema, TextChunker,
};
```

#### 3.7 Testing Requirements

Unit tests in `src/cli/args.rs`:

| Test Name                                        | Expected                       |
| ------------------------------------------------ | ------------------------------ |
| `test_output_format_jsonl_display`               | Returns `"jsonl"`              |
| `test_output_format_jsonl_equality`              | `Jsonl == Jsonl`               |
| `test_lora_schema_arg_into_lora_schema_text`     | Maps to `LoraSchema::Text`     |
| `test_lora_schema_arg_into_lora_schema_alpaca`   | Maps to `LoraSchema::Alpaca`   |
| `test_lora_schema_arg_into_lora_schema_sharegpt` | Maps to `LoraSchema::ShareGpt` |

Integration tests in `tests/`:

| Test Name                                 | Condition                                   | Expected                                            |
| ----------------------------------------- | ------------------------------------------- | --------------------------------------------------- |
| `test_extract_jsonl_text_schema`          | `--format jsonl --lora-schema text`         | Valid JSONL; each line is `{"text":"..."}`          |
| `test_extract_jsonl_alpaca_schema`        | `--format jsonl --lora-schema alpaca`       | Each line has `instruction`, `input`, `output` keys |
| `test_extract_jsonl_sharegpt_schema`      | `--format jsonl --lora-schema sharegpt`     | Each line has `conversations` array                 |
| `test_extract_jsonl_chunk_size_respected` | `--chunk-size 100`                          | No chunk body exceeds 100 chars plus word boundary  |
| `test_batch_jsonl_combined_output`        | Multiple PDFs with `--lora-combined-output` | Single `combined.jsonl` with records from all PDFs  |
| `test_batch_jsonl_per_file_output`        | Multiple PDFs without combined flag         | One `.jsonl` file per PDF                           |

#### 3.8 Deliverables

- `Jsonl` variant in `OutputFormat` with `Display` support
- `LoraSchemaArg` enum in `src/cli/args.rs` with `ValueEnum` impl
- LoRA CLI args on both `Extract` and `Batch` variants
- `--lora-combined-output` flag on the `Batch` variant
- Working `--format jsonl` for both `extract` and `batch` subcommands
- `src/lib.rs` re-exports updated
- `docs/explanation/implementations.md` updated with a Phase entry covering all
  changes across Phases 1, 2, and 3

#### 3.9 Success Criteria

All four quality gates pass:

```bash
cargo fmt --all
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Test coverage is greater than 80% across all new code paths.

End-to-end validation commands and expected outcomes:

```bash
# Plain text pre-training chunks written to stdout
pdfripper extract sample.pdf --format jsonl

# Alpaca instruction-following records written to stdout
pdfripper extract sample.pdf --format jsonl --lora-schema alpaca

# ShareGPT chat records with a system prompt written to stdout
pdfripper extract sample.pdf \
  --format jsonl \
  --lora-schema sharegpt \
  --lora-system "You are a helpful assistant."

# All PDFs in a directory combined into a single training corpus
pdfripper batch ./pdfs \
  --output ./out \
  --format jsonl \
  --lora-combined-output
```

After Phase 3 completes, `docs/explanation/implementations.md` must contain a
new Phase entry with files changed, a summary, and testing notes covering all
changes across Phases 1, 2, and 3.
