# PDF Data Extraction CLI Implementation Plan

## Overview

This plan outlines the development of a comprehensive PDF data extraction CLI tool in Rust that can:

- Extract raw text from native PDFs
- Perform OCR on scanned/image-based PDFs
- Extract and structure tables
- Extract and process images
- Convert PDF content to Markdown
- Use Ollama AI for content categorization and image analysis
- Provide a powerful command-line interface for all operations

The CLI-first approach allows for rapid development, testing, and validation of core functionality before building server infrastructure. All processing logic will be designed as a library to enable future REST API and client library development.

**Resolved Design Decisions:**

1. **Table Output**: Markdown tables primary format, CSV optional export
2. **Image Handling**: Save as separate files with Markdown references (not embedded)
3. **OCR Threshold**: Configurable confidence level, default 70%
4. **Ollama Models**: llama3.2-vision for images, llama3 for text/categorization
5. **Processing Mode**: CLI synchronous execution, async jobs deferred to API phase
6. **Table Detection**: Hybrid approach - heuristics first, AI validation for complex cases

## Current State Analysis

### Existing Infrastructure

- **Project**: Initialized Cargo project named `pdfripper`
- **Version**: 0.1.0 with Rust 2024 edition
- **Structure**: Basic `src/main.rs` with hello world
- **Test Data**: Three PDF files in `testdata/` directory:
  - NIST.SP.800-218r1.ipd.pdf
  - OWASP_CycloneDX-Authoritative-Guide-to-CBOM-en.pdf
  - pqc-migration-nist-sp-1800-38b-preliminary-draft.pdf
- **Documentation Standards**: AGENTS.md defines Diataxis framework and quality gates
- **Configuration**: No dependencies currently defined in Cargo.toml

### Identified Issues

- No core PDF processing capabilities
- No CLI framework
- No error handling infrastructure
- No configuration management
- No logging or observability
- No testing framework
- Missing AI integration framework
- No Markdown generation

## Implementation Phases

### Phase 1: Core PDF Processing Infrastructure & Basic CLI

**Priority**: Critical | **Duration**: 1-2 weeks

#### 1.1 Foundation Work

**Dependencies to Add:**

```toml
[dependencies]
lopdf = "0.32"                    # Low-level PDF parsing
pdf-extract = "0.7"               # Text extraction utilities
thiserror = "1.0"                 # Error handling
anyhow = "1.0"                    # Error context
tracing = "0.1"                   # Structured logging
tracing-subscriber = "0.3"        # Log output formatting
clap = { version = "4.5", features = ["derive", "env"] }  # CLI framework
```

**Module Structure:**

```
src/
├── lib.rs                        # Library root
├── main.rs                       # CLI entry point
├── error.rs                      # Centralized error types
├── config.rs                     # Configuration management
├── types.rs                      # Core data structures
├── pdf/
│   ├── mod.rs                   # PDF module root
│   ├── parser.rs                # PDF document parsing
│   ├── text.rs                  # Text extraction
│   └── metadata.rs              # Metadata extraction
└── cli/
    ├── mod.rs                   # CLI module root
    ├── args.rs                  # Argument definitions
    └── commands/
        └── extract.rs           # Extract command
```

**Core Types to Define:**

```rust
// src/types.rs
pub struct PdfDocument {
    pub metadata: DocumentMetadata,
    pub pages: Vec<Page>,
    pub file_path: PathBuf,
}

pub struct Page {
    pub number: u32,
    pub text_blocks: Vec<TextBlock>,
    pub dimensions: PageDimensions,
}

pub struct TextBlock {
    pub content: String,
    pub position: BoundingBox,
    pub font_info: FontInfo,
}

pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub struct FontInfo {
    pub name: String,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
}

pub struct DocumentMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<String>,
    pub modification_date: Option<String>,
    pub page_count: u32,
}

pub struct PageDimensions {
    pub width: f32,
    pub height: f32,
}
```

**Error Types:**

```rust
// src/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PdfRipperError {
    #[error("Failed to parse PDF: {0}")]
    ParseError(String),

    #[error("Invalid PDF format: {0}")]
    InvalidFormat(String),

    #[error("Unsupported PDF version: {0}")]
    UnsupportedVersion(String),

    #[error("Text extraction failed: {0}")]
    ExtractionError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

pub type Result<T> = std::result::Result<T, PdfRipperError>;
```

#### 1.2 PDF Processing Implementation

**Text Extraction Pipeline:**

1. **Parser** (`src/pdf/parser.rs`):

   ```rust
   pub struct PdfParser;

   impl PdfParser {
       pub fn load(path: &Path) -> Result<PdfDocument> {
           // Load PDF using lopdf
           // Parse document structure
           // Extract page information
           // Return PdfDocument
       }
   }
   ```

2. **Text Extractor** (`src/pdf/text.rs`):

   ```rust
   pub struct TextExtractor;

   impl TextExtractor {
       pub fn extract_from_page(page: &lopdf::Page) -> Result<Vec<TextBlock>> {
           // Extract text with position information
           // Parse font information
           // Group text into blocks
           // Return structured text blocks
       }

       pub fn extract_all_text(page: &lopdf::Page) -> Result<String> {
           // Extract just the text content
           // Preserve reading order
       }
   }
   ```

3. **Metadata Extractor** (`src/pdf/metadata.rs`):

   ```rust
   pub struct MetadataExtractor;

   impl MetadataExtractor {
       pub fn extract(document: &lopdf::Document) -> DocumentMetadata {
           // Extract standard metadata fields
           // Parse dates to RFC-3339 format
           // Handle missing fields gracefully
       }
   }
   ```

**Logging Implementation:**

```rust
// src/main.rs initialization
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn init_logging(verbose: bool) {
    let level = if verbose {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    };

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| format!("pdfripper={}", level))
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
}
```

#### 1.3 Basic CLI Implementation

**CLI Structure** (`src/cli/args.rs`):

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "pdfripper")]
#[command(about = "Extract data from PDF files", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Configuration file path
    #[arg(short, long, global = true, env = "PDFRIPPER_CONFIG")]
    pub config: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Extract text from PDF
    Extract {
        /// Input PDF file
        input: PathBuf,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format
        #[arg(short, long, default_value = "text")]
        format: OutputFormat,
    },

    /// Display configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Show current configuration
    Show,
    /// Validate configuration file
    Validate,
}
```

**Extract Command** (`src/cli/commands/extract.rs`):

```rust
pub fn execute(input: &Path, output: Option<&Path>, format: OutputFormat) -> Result<()> {
    tracing::info!("Processing PDF: {}", input.display());

    // Load PDF
    let document = PdfParser::load(input)?;
    tracing::info!("Loaded {} pages", document.pages.len());

    // Extract text from all pages
    let mut all_text = String::new();
    for (idx, page) in document.pages.iter().enumerate() {
        tracing::debug!("Processing page {}/{}", idx + 1, document.pages.len());
        let text = TextExtractor::extract_all_text(page)?;
        all_text.push_str(&text);
        all_text.push('\n');
    }

    // Output based on format
    match format {
        OutputFormat::Text => {
            write_output(output, all_text.as_bytes())?;
        }
        OutputFormat::Json => {
            let json = serde_json::json!({
                "metadata": document.metadata,
                "text": all_text,
            });
            write_output(output, json.to_string().as_bytes())?;
        }
    }

    tracing::info!("Extraction complete");
    Ok(())
}

fn write_output(path: Option<&Path>, content: &[u8]) -> Result<()> {
    match path {
        Some(p) => std::fs::write(p, content)?,
        None => std::io::stdout().write_all(content)?,
    }
    Ok(())
}
```

#### 1.4 Configuration Management

**Configuration Structure** (`src/config.rs`):

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub processing: ProcessingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingConfig {
    #[serde(default = "default_max_pages")]
    pub max_pages: usize,

    #[serde(default)]
    pub encoding_preference: Vec<String>,
}

fn default_max_pages() -> usize { 1000 }

impl Config {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        if let Some(p) = path {
            let content = std::fs::read_to_string(p)?;
            Ok(toml::from_str(&content)?)
        } else {
            Ok(Config::default())
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            processing: ProcessingConfig {
                max_pages: default_max_pages(),
                encoding_preference: vec!["UTF-8".to_string()],
            },
        }
    }
}
```

#### 1.5 Testing Requirements

**Unit Tests:**

- `tests/pdf_parser_tests.rs` - Test PDF loading and parsing
- `tests/text_extraction_tests.rs` - Test text extraction accuracy
- `tests/metadata_tests.rs` - Test metadata extraction
- Mock PDF structures for edge cases
- Test malformed PDF handling

**Integration Tests:**

- `tests/integration/cli_tests.rs` - Test CLI commands
- Test against real PDFs in `testdata/`
- Verify text extraction from NIST and OWASP documents
- Test various output formats
- Benchmark performance on large documents

**Test Utilities:**

```rust
// tests/common/mod.rs
pub fn test_pdf_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("testdata")
        .join(name)
}

pub fn assert_extraction_success(pdf_path: &Path) {
    let result = PdfParser::load(pdf_path);
    assert!(result.is_ok());
}
```

#### 1.6 Deliverables

- ✅ Working PDF parser loading documents
- ✅ Text extraction with position information
- ✅ Metadata extraction
- ✅ Error handling infrastructure
- ✅ Logging framework
- ✅ Basic CLI with extract command
- ✅ JSON and text output formats
- ✅ Configuration file support
- ✅ Unit tests achieving >80% coverage
- ✅ Integration tests with real PDFs

#### 1.7 Success Criteria

- Successfully parse all three test PDFs without errors
- Extract complete text from native text PDFs
- Preserve text order and structure
- CLI exits with proper status codes
- Process 100-page document in <5 seconds
- All tests passing with >80% coverage
- Zero compiler warnings
- Documentation for all public APIs
- CLI help text is clear and accurate

---

### Phase 2: Markdown Conversion

**Priority**: High | **Duration**: 1 week | **Depends On**: Phase 1

#### 2.1 Markdown Foundation

**Dependencies to Add:**

```toml
pulldown-cmark = "0.9"          # Markdown parsing/validation
html-escape = "0.2"             # HTML entity escaping
toml = "0.8"                    # TOML for frontmatter option
```

**Module Structure:**

```
src/markdown/
├── mod.rs                      # Module root
├── builder.rs                  # Markdown document builder
├── converter.rs                # PDF to Markdown converter
├── formatter.rs                # Text formatting utilities
└── structure.rs                # Document structure analysis
```

**New Types:**

```rust
pub struct MarkdownDocument {
    pub frontmatter: Option<String>,
    pub content: String,
}

pub struct DocumentStructure {
    pub sections: Vec<Section>,
}

pub struct Section {
    pub level: u8,
    pub title: String,
    pub content: Vec<ContentBlock>,
}

pub enum ContentBlock {
    Paragraph(String),
    Heading { level: u8, text: String },
    List { items: Vec<String>, ordered: bool },
    CodeBlock { language: Option<String>, code: String },
}
```

#### 2.2 Structure Detection Implementation

**Heading Detection** (`src/markdown/structure.rs`):

```rust
pub struct StructureAnalyzer;

impl StructureAnalyzer {
    pub fn analyze(document: &PdfDocument) -> DocumentStructure {
        let mut sections = Vec::new();

        for page in &document.pages {
            // Analyze text blocks for headings
            let headings = Self::detect_headings(&page.text_blocks);
            // Build section hierarchy
            // Group content under headings
        }

        DocumentStructure { sections }
    }

    fn detect_headings(blocks: &[TextBlock]) -> Vec<Heading> {
        blocks.iter()
            .filter(|block| Self::is_heading(block))
            .map(|block| Self::block_to_heading(block))
            .collect()
    }

    fn is_heading(block: &TextBlock) -> bool {
        // Font size significantly larger than body (>14pt)
        if block.font_info.size > 14.0 {
            return true;
        }

        // Bold text at line start, short length
        if block.font_info.bold && block.content.len() < 100 {
            return true;
        }

        // All caps text (heuristic for headers)
        if block.content.chars().all(|c| !c.is_lowercase())
            && block.content.len() < 80 {
            return true;
        }

        false
    }

    fn heading_level(block: &TextBlock) -> u8 {
        // Assign levels based on font size
        if block.font_info.size > 20.0 { 1 }
        else if block.font_info.size > 16.0 { 2 }
        else if block.font_info.size > 14.0 { 3 }
        else { 4 }
    }
}
```

#### 2.3 Markdown Conversion

**Converter Implementation** (`src/markdown/converter.rs`):

```rust
pub struct MarkdownConverter {
    config: MarkdownConfig,
}

impl MarkdownConverter {
    pub fn new(config: MarkdownConfig) -> Self {
        Self { config }
    }

    pub fn convert(&self, document: &PdfDocument) -> Result<MarkdownDocument> {
        let mut content = String::new();

        // Generate frontmatter if enabled
        let frontmatter = if self.config.include_frontmatter {
            Some(self.generate_frontmatter(&document.metadata))
        } else {
            None
        };

        // Analyze structure
        let structure = StructureAnalyzer::analyze(document);

        // Convert sections to Markdown
        for section in structure.sections {
            content.push_str(&self.section_to_markdown(&section));
            content.push('\n');
        }

        // Validate generated Markdown
        self.validate_markdown(&content)?;

        Ok(MarkdownDocument { frontmatter, content })
    }

    fn generate_frontmatter(&self, metadata: &DocumentMetadata) -> String {
        let mut fm = String::from("---\n");

        if let Some(title) = &metadata.title {
            fm.push_str(&format!("title: \"{}\"\n", title));
        }
        if let Some(author) = &metadata.author {
            fm.push_str(&format!("author: \"{}\"\n", author));
        }
        if let Some(date) = &metadata.creation_date {
            fm.push_str(&format!("date: \"{}\"\n", date));
        }

        fm.push_str("---\n\n");
        fm
    }

    fn section_to_markdown(&self, section: &Section) -> String {
        let mut md = String::new();

        // Add heading
        md.push_str(&"#".repeat(section.level as usize));
        md.push(' ');
        md.push_str(&section.title);
        md.push_str("\n\n");

        // Add content blocks
        for block in &section.content {
            md.push_str(&self.block_to_markdown(block));
            md.push('\n');
        }

        md
    }

    fn validate_markdown(&self, content: &str) -> Result<()> {
        use pulldown_cmark::Parser;

        let parser = Parser::new(content);
        let mut errors = Vec::new();

        for event in parser {
            // Check for parsing errors
            // Validate structure
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(PdfRipperError::MarkdownValidationError(errors))
        }
    }
}
```

#### 2.4 CLI Integration

**Updated Extract Command Options:**

```rust
Extract {
    /// Input PDF file
    input: PathBuf,

    /// Output file (defaults to stdout)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Output format
    #[arg(short, long, default_value = "text", value_enum)]
    format: OutputFormat,

    /// Include frontmatter in Markdown
    #[arg(long)]
    frontmatter: bool,

    /// Detect and preserve heading structure
    #[arg(long, default_value = "true")]
    detect_headings: bool,
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
    Markdown,
}
```

#### 2.5 Testing Requirements

**Unit Tests:**

- `tests/markdown/builder_tests.rs` - Test Markdown generation
- `tests/markdown/structure_tests.rs` - Test heading detection
- `tests/markdown/converter_tests.rs` - Test full conversion
- Test heading detection accuracy with synthetic data
- Test Markdown escaping

**Integration Tests:**

- Convert test PDFs to Markdown
- Validate generated Markdown parses correctly
- Visual inspection with Markdown renderer
- Compare against expected output

#### 2.6 Deliverables

- ✅ Document structure analysis
- ✅ Heading detection and hierarchy
- ✅ Markdown conversion from PDF
- ✅ Frontmatter generation
- ✅ Markdown validation
- ✅ CLI support for Markdown output
- ✅ Tests with >80% coverage

#### 2.7 Success Criteria

- Detect headings with >85% accuracy on test documents
- Generate valid Markdown that parses without errors
- Preserve document structure and reading order
- CLI can output to Markdown format
- Frontmatter includes all available metadata
- All tests passing

---

### Phase 3: OCR Integration

**Priority**: High | **Duration**: 1-2 weeks | **Depends On**: Phase 1

#### 3.1 OCR Foundation

**Dependencies to Add:**

```toml
tesseract-rs = "0.1"            # Tesseract OCR bindings
image = "0.24"                  # Image processing
pdfium-render = "0.8"           # PDF to image rendering
```

**System Dependencies Documentation:**

Create `docs/how-to/install-tesseract.md`:

````markdown
# Installing Tesseract OCR

## macOS

```bash
brew install tesseract
brew install tesseract-lang  # For additional languages
```
````

## Ubuntu/Debian

```bash
sudo apt-get install tesseract-ocr
sudo apt-get install tesseract-ocr-eng  # English
sudo apt-get install tesseract-ocr-spa  # Spanish
```

## Windows

Download installer from: https://github.com/UB-Mannheim/tesseract/wiki

```

**Module Structure:**

```

src/ocr/
├── mod.rs # Module root
├── engine.rs # Tesseract wrapper
├── detector.rs # Scanned PDF detection
└── renderer.rs # PDF to image conversion

````

**New Types:**

```rust
pub struct OcrEngine {
    config: OcrConfig,
}

pub struct OcrConfig {
    pub language: String,
    pub min_confidence: f32,
    pub dpi: u32,
}

pub struct OcrResult {
    pub text: String,
    pub confidence: f32,
    pub bounding_boxes: Vec<BoundingBox>,
}

pub enum PageType {
    Native,      // Has extractable text
    Scanned,     // Image-only, needs OCR
    Mixed,       // Has both text and images
}
````

#### 3.2 OCR Implementation

**Page Type Detection** (`src/ocr/detector.rs`):

```rust
pub struct PageTypeDetector;

impl PageTypeDetector {
    pub fn analyze(page: &Page) -> PageType {
        let text_length: usize = page.text_blocks.iter()
            .map(|b| b.content.len())
            .sum();

        // If substantial text exists, it's native or mixed
        if text_length > 100 {
            PageType::Native
        } else if text_length < 10 {
            // Very little text suggests scanned
            PageType::Scanned
        } else {
            // Small amount of text, might be mixed
            PageType::Mixed
        }
    }
}
```

**PDF Rendering** (`src/ocr/renderer.rs`):

```rust
pub struct PdfRenderer {
    dpi: u32,
}

impl PdfRenderer {
    pub fn new(dpi: u32) -> Self {
        Self { dpi }
    }

    pub fn render_page(&self, pdf_path: &Path, page_num: u32) -> Result<DynamicImage> {
        // Use pdfium-render to convert PDF page to image
        // Apply DPI setting
        // Return image for OCR processing
    }
}
```

**OCR Engine** (`src/ocr/engine.rs`):

```rust
use tesseract::Tesseract;

pub struct OcrEngine {
    config: OcrConfig,
}

impl OcrEngine {
    pub fn new(config: OcrConfig) -> Self {
        Self { config }
    }

    pub fn recognize(&self, image: &DynamicImage) -> Result<OcrResult> {
        // Preprocess image
        let processed = self.preprocess(image);

        // Run Tesseract
        let result = Tesseract::new(None, Some(&self.config.language))?
            .set_image_from_mem(processed.as_bytes())?
            .get_text()?;

        let confidence = self.get_confidence()?;

        Ok(OcrResult {
            text: result,
            confidence,
            bounding_boxes: vec![],
        })
    }

    fn preprocess(&self, image: &DynamicImage) -> DynamicImage {
        // Convert to grayscale
        let gray = image.to_luma8();

        // Enhance contrast
        // Reduce noise

        DynamicImage::ImageLuma8(gray)
    }
}
```

#### 3.3 CLI Integration

**Updated Configuration:**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingConfig {
    // ... existing fields

    #[serde(default)]
    pub ocr: OcrConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrConfig {
    #[serde(default)]
    pub enabled: bool,

    #[serde(default = "default_language")]
    pub language: String,

    #[serde(default = "default_confidence")]
    pub min_confidence: f32,

    #[serde(default = "default_dpi")]
    pub dpi: u32,
}

fn default_language() -> String { "eng".to_string() }
fn default_confidence() -> f32 { 0.7 }
fn default_dpi() -> u32 { 300 }
```

**CLI Options:**

```rust
Extract {
    // ... existing fields

    /// Enable OCR for scanned PDFs
    #[arg(long)]
    ocr: bool,

    /// OCR language code
    #[arg(long, default_value = "eng")]
    ocr_language: String,

    /// OCR DPI for rendering
    #[arg(long, default_value = "300")]
    ocr_dpi: u32,
}
```

#### 3.4 Testing Requirements

**Unit Tests:**

- `tests/ocr/detector_tests.rs` - Test page type detection
- `tests/ocr/engine_tests.rs` - Test OCR with test images
- Mock Tesseract for deterministic tests

**Integration Tests:**

- Create `testdata/scanned.pdf` - Scanned document
- Test OCR on real scanned pages
- Verify fallback mechanism
- Performance benchmarks

#### 3.5 Deliverables

- ✅ OCR engine integration
- ✅ Automatic scanned PDF detection
- ✅ PDF to image rendering
- ✅ Confidence-based text extraction
- ✅ Multi-language support
- ✅ CLI flags for OCR control
- ✅ Tests with scanned samples

#### 3.6 Success Criteria

- Detect scanned PDFs accurately
- Extract readable text from scanned documents
- OCR processes page in <10 seconds at 300 DPI
- Support at least 3 languages
- All tests passing with >80% coverage

---

### Phase 4: Table Detection and Extraction

**Priority**: High | **Duration**: 2-3 weeks | **Depends On**: Phase 1

#### 4.1 Table Detection Foundation

**Dependencies to Add:**

```toml
regex = "1.10"                  # Pattern matching
petgraph = "0.6"                # Graph algorithms for cell relationships
csv = "1.3"                     # CSV export
```

**Module Structure:**

```
src/table/
├── mod.rs                      # Module root
├── detector.rs                 # Table detection heuristics
├── extractor.rs                # Cell extraction
├── grid.rs                     # Grid layout analysis
└── formatter.rs                # Markdown/CSV formatting
```

**New Types:**

```rust
pub struct Table {
    pub rows: Vec<TableRow>,
    pub columns: usize,
    pub position: BoundingBox,
    pub has_header: bool,
}

pub struct TableRow {
    pub cells: Vec<TableCell>,
}

pub struct TableCell {
    pub content: String,
    pub span: CellSpan,
    pub alignment: TextAlignment,
}

pub struct CellSpan {
    pub row_span: usize,
    pub col_span: usize,
}

pub enum TextAlignment {
    Left,
    Center,
    Right,
}
```

#### 4.2 Table Detection Implementation

**Heuristic Detector** (`src/table/detector.rs`):

```rust
pub struct TableDetector {
    config: TableDetectionConfig,
}

impl TableDetector {
    pub fn find_tables(&self, page: &Page) -> Vec<TableRegion> {
        // Step 1: Analyze text block positions
        let grid = self.analyze_grid(&page.text_blocks);

        // Step 2: Find candidate regions with regular structure
        let candidates = self.find_candidates(&grid);

        // Step 3: Score and filter candidates
        candidates.into_iter()
            .filter(|c| self.is_valid_table(c))
            .collect()
    }

    fn analyze_grid(&self, blocks: &[TextBlock]) -> Grid {
        // Cluster blocks by X-coordinate (columns)
        let columns = self.cluster_by_x(blocks);

        // Cluster blocks by Y-coordinate (rows)
        let rows = self.cluster_by_y(blocks);

        Grid { columns, rows }
    }

    fn cluster_by_x(&self, blocks: &[TextBlock]) -> Vec<Column> {
        // Group blocks with similar X positions
        // Use tolerance for alignment detection
    }

    fn is_valid_table(&self, region: &TableRegion) -> bool {
        // Check minimum dimensions
        if region.rows < self.config.min_rows
            || region.columns < self.config.min_columns {
            return false;
        }

        // Check alignment consistency
        if !self.check_alignment(region) {
            return false;
        }

        // Check cell density
        self.check_density(region)
    }
}
```

**Cell Extraction** (`src/table/extractor.rs`):

```rust
pub struct CellExtractor;

impl CellExtractor {
    pub fn extract(&self, region: &TableRegion, blocks: &[TextBlock]) -> Table {
        let mut rows = Vec::new();

        for row_idx in 0..region.rows {
            let mut cells = Vec::new();

            for col_idx in 0..region.columns {
                let cell = self.extract_cell(row_idx, col_idx, blocks);
                cells.push(cell);
            }

            rows.push(TableRow { cells });
        }

        // Detect header row
        let has_header = self.detect_header(&rows);

        Table {
            rows,
            columns: region.columns,
            position: region.position.clone(),
            has_header,
        }
    }

    fn detect_header(&self, rows: &[TableRow]) -> bool {
        if rows.is_empty() {
            return false;
        }

        // Check if first row has different formatting
        // (bold text, different font size, etc.)
    }
}
```

#### 4.3 Table Formatting

**Markdown Formatter** (`src/table/formatter.rs`):

```rust
pub struct MarkdownTableFormatter;

impl MarkdownTableFormatter {
    pub fn format(table: &Table) -> String {
        let mut md = String::new();

        // Format header row
        if table.has_header && !table.rows.is_empty() {
            md.push_str(&self.format_row(&table.rows[0]));
            md.push('\n');
            md.push_str(&self.format_separator(table.columns));
            md.push('\n');

            // Format data rows
            for row in &table.rows[1..] {
                md.push_str(&self.format_row(row));
                md.push('\n');
            }
        } else {
            for row in &table.rows {
                md.push_str(&self.format_row(row));
                md.push('\n');
            }
        }

        md
    }

    fn format_row(&self, row: &TableRow) -> String {
        let cells: Vec<String> = row.cells.iter()
            .map(|c| self.escape_cell(&c.content))
            .collect();

        format!("| {} |", cells.join(" | "))
    }

    fn format_separator(&self, columns: usize) -> String {
        let sep = vec!["---"; columns].join(" | ");
        format!("| {} |", sep)
    }

    fn escape_cell(&self, content: &str) -> String {
        content.replace('|', "\\|")
            .replace('\n', " ")
    }
}

pub struct CsvFormatter;

impl CsvFormatter {
    pub fn format(table: &Table) -> Result<String> {
        let mut wtr = csv::Writer::from_writer(vec![]);

        for row in &table.rows {
            let cells: Vec<&str> = row.cells.iter()
                .map(|c| c.content.as_str())
                .collect();
            wtr.write_record(&cells)?;
        }

        Ok(String::from_utf8(wtr.into_inner()?)?)
    }
}
```

#### 4.4 CLI Integration

**Configuration:**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_min_rows")]
    pub min_rows: usize,

    #[serde(default = "default_min_columns")]
    pub min_columns: usize,

    #[serde(default)]
    pub export_format: TableFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TableFormat {
    Markdown,
    Csv,
    Both,
}

fn default_min_rows() -> usize { 2 }
fn default_min_columns() -> usize { 2 }
```

**CLI Options:**

```rust
Extract {
    // ... existing fields

    /// Extract tables
    #[arg(long)]
    tables: bool,

    /// Table output format
    #[arg(long, default_value = "markdown", value_enum)]
    table_format: TableFormat,

    /// Export tables to separate files
    #[arg(long)]
    export_tables: Option<PathBuf>,
}
```

#### 4.5 Testing Requirements

**Unit Tests:**

- `tests/table/detector_tests.rs` - Detection accuracy
- `tests/table/extractor_tests.rs` - Cell extraction
- `tests/table/formatter_tests.rs` - Output formatting
- Synthetic test cases with known structures

**Integration Tests:**

- Create `testdata/tables.pdf` - Various table formats
- Test on NIST/OWASP PDFs (contain real tables)
- Accuracy metrics: precision >90%, recall >85%

#### 4.6 Deliverables

- ✅ Table detection using position heuristics
- ✅ Cell extraction and grid structuring
- ✅ Markdown table formatting
- ✅ CSV export option
- ✅ CLI support for table extraction
- ✅ Tests with real PDFs

#### 4.7 Success Criteria

- Detect simple tables with >95% accuracy
- Detect complex tables with >85% accuracy
- Generate valid Markdown tables
- Process page with 5 tables in <2 seconds
- All tests passing with >80% coverage

---

### Phase 5: Image Extraction and Processing

**Priority**: Medium | **Duration**: 1-2 weeks | **Depends On**: Phase 1

#### 5.1 Image Processing Foundation

**Dependencies to Add:**

```toml
image = "0.24"                  # Already added if OCR phase done
sha2 = "0.10"                   # Hash for deduplication
```

**Module Structure:**

```
src/image/
├── mod.rs                      # Module root
├── extractor.rs                # Extract from PDF
├── processor.rs                # Format conversion
└── storage.rs                  # File storage and naming
```

**New Types:**

```rust
pub struct ExtractedImage {
    pub id: String,
    pub format: ImageFormat,
    pub data: Vec<u8>,
    pub dimensions: ImageDimensions,
    pub position: BoundingBox,
    pub page_number: u32,
    pub hash: String,
}

pub struct ImageDimensions {
    pub width: u32,
    pub height: u32,
}

pub enum ImageFormat {
    Jpeg,
    Png,
    Gif,
}

pub struct ImageReference {
    pub path: PathBuf,
    pub alt_text: String,
}
```

#### 5.2 Image Extraction

**Extractor** (`src/image/extractor.rs`):

```rust
use sha2::{Sha256, Digest};

pub struct ImageExtractor;

impl ImageExtractor {
    pub fn extract_from_page(page: &lopdf::Page, page_num: u32) -> Result<Vec<ExtractedImage>> {
        let mut images = Vec::new();

        // Iterate through page objects
        // Identify image objects
        // Extract image data
        // Calculate hash for deduplication

        Ok(images)
    }

    fn calculate_hash(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }
}
```

**Storage** (`src/image/storage.rs`):

```rust
pub struct ImageStorage {
    output_dir: PathBuf,
    naming_pattern: String,
    seen_hashes: HashSet<String>,
}

impl ImageStorage {
    pub fn new(output_dir: PathBuf, naming_pattern: String) -> Self {
        Self {
            output_dir,
            naming_pattern,
            seen_hashes: HashSet::new(),
        }
    }

    pub fn save(&mut self, image: &ExtractedImage, deduplicate: bool) -> Result<ImageReference> {
        // Check for duplicate
        if deduplicate && self.seen_hashes.contains(&image.hash) {
            return self.find_existing(&image.hash);
        }

        // Generate filename
        let filename = self.generate_filename(image);
        let path = self.output_dir.join(&filename);

        // Save image
        std::fs::write(&path, &image.data)?;

        // Track hash
        if deduplicate {
            self.seen_hashes.insert(image.hash.clone());
        }

        Ok(ImageReference {
            path,
            alt_text: format!("Image from page {}", image.page_number),
        })
    }

    fn generate_filename(&self, image: &ExtractedImage) -> String {
        // Pattern: {doc}_p{page}_img{id}.{ext}
        // Or: {hash}.{ext}
    }
}
```

#### 5.3 Markdown Integration

Update Markdown converter to include image references:

```rust
// In MarkdownConverter
fn insert_image_references(&self, content: &mut String, images: &[ImageReference]) {
    for img in images {
        let md_img = format!("![{}]({})\n\n", img.alt_text, img.path.display());
        content.push_str(&md_img);
    }
}
```

#### 5.4 CLI Integration

**Configuration:**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    pub output_dir: PathBuf,

    #[serde(default)]
    pub format: ImageFormat,

    #[serde(default = "default_true")]
    pub deduplicate: bool,
}
```

**CLI Options:**

```rust
Extract {
    // ... existing fields

    /// Extract images
    #[arg(long)]
    images: bool,

    /// Image output directory
    #[arg(long, default_value = "./images")]
    image_dir: PathBuf,

    /// Deduplicate images
    #[arg(long, default_value = "true")]
    deduplicate_images: bool,
}
```

#### 5.5 Testing Requirements

**Unit Tests:**

- `tests/image/extractor_tests.rs`
- `tests/image/storage_tests.rs`
- Test deduplication logic
- Test filename generation

**Integration Tests:**

- Create `testdata/images.pdf` - PDF with images
- Extract and verify images
- Test deduplication

#### 5.6 Deliverables

- ✅ Image extraction from PDFs
- ✅ Format support (JPEG, PNG, GIF)
- ✅ File storage with naming
- ✅ Deduplication
- ✅ Markdown integration
- ✅ CLI support

#### 5.7 Success Criteria

- Extract all images successfully
- Deduplicate identical images
- Generate valid file references
- Extract 100 images in <5 seconds
- All tests passing

---

### Phase 6: Ollama AI Integration

**Priority**: Medium | **Duration**: 2 weeks | **Depends On**: Phase 1, Phase 5

#### 6.1 Ollama Foundation

**Dependencies to Add:**

```toml
reqwest = { version = "0.11", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
base64 = "0.21"
```

**Module Structure:**

```
src/ai/
├── mod.rs                      # Module root
├── client.rs                   # Ollama HTTP client
├── categorizer.rs              # Document categorization
├── vision.rs                   # Image analysis
├── summarizer.rs               # Summarization
└── prompts.rs                  # Prompt templates
```

**New Types:**

```rust
pub struct OllamaClient {
    base_url: String,
    http_client: reqwest::Client,
}

pub struct GenerateRequest {
    pub model: String,
    pub prompt: String,
    pub images: Option<Vec<String>>,
    pub stream: bool,
}

pub struct GenerateResponse {
    pub response: String,
    pub done: bool,
}

pub struct DocumentCategory {
    pub primary: String,
    pub secondary: Vec<String>,
    pub confidence: f32,
}

pub struct ImageAnalysis {
    pub description: String,
    pub detected_objects: Vec<String>,
    pub text_content: Option<String>,
}
```

#### 6.2 Client Implementation

**HTTP Client** (`src/ai/client.rs`):

```rust
impl OllamaClient {
    pub fn new(base_url: String) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        Self { base_url, http_client }
    }

    pub async fn generate(&self, request: GenerateRequest) -> Result<GenerateResponse> {
        let url = format!("{}/api/generate", self.base_url);

        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json::<GenerateResponse>()
            .await?;

        Ok(response)
    }

    pub async fn check_available(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);
        self.http_client.get(&url).send().await.is_ok()
    }
}
```

#### 6.3 Document Categorization

**Categorizer** (`src/ai/categorizer.rs`):

```rust
pub struct Categorizer {
    client: OllamaClient,
    model: String,
}

impl Categorizer {
    pub async fn categorize(&self, document: &PdfDocument) -> Result<DocumentCategory> {
        // Extract features
        let title = document.metadata.title.as_deref().unwrap_or("Unknown");
        let excerpt = self.extract_excerpt(document);

        // Build prompt
        let prompt = format!(
            "Analyze this document and categorize it.\n\n\
             Title: {}\n\
             Excerpt: {}\n\n\
             Provide:\n\
             1. Primary category\n\
             2. Secondary categories (up to 5)\n\
             3. Confidence score (0.0-1.0)\n\n\
             Respond in JSON format.",
            title, excerpt
        );

        // Call Ollama
        let response = self.client.generate(GenerateRequest {
            model: self.model.clone(),
            prompt,
            images: None,
            stream: false,
        }).await?;

        // Parse response
        self.parse_category_response(&response.response)
    }
}
```

#### 6.4 Image Analysis

**Vision Analyzer** (`src/ai/vision.rs`):

```rust
pub struct VisionAnalyzer {
    client: OllamaClient,
    model: String,
}

impl VisionAnalyzer {
    pub async fn analyze_image(&self, image: &ExtractedImage) -> Result<ImageAnalysis> {
        // Encode image to base64
        let encoded = base64::encode(&image.data);

        let prompt = "Analyze this image and provide:\n\
                      1. Detailed description\n\
                      2. Detected objects\n\
                      3. Any visible text\n\
                      4. Image type\n\n\
                      Respond in JSON format.";

        let response = self.client.generate(GenerateRequest {
            model: self.model.clone(),
            prompt: prompt.to_string(),
            images: Some(vec![encoded]),
            stream: false,
        }).await?;

        self.parse_vision_response(&response.response)
    }
}
```

#### 6.5 CLI Integration

**Configuration:**

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    #[serde(default)]
    pub enabled: bool,

    #[serde(default = "default_ollama_url")]
    pub ollama_url: String,

    #[serde(default = "default_text_model")]
    pub text_model: String,

    #[serde(default = "default_vision_model")]
    pub vision_model: String,

    #[serde(default)]
    pub categorize: bool,

    #[serde(default)]
    pub analyze_images: bool,
}

fn default_ollama_url() -> String { "http://localhost:11434".to_string() }
fn default_text_model() -> String { "llama3".to_string() }
fn default_vision_model() -> String { "llama3.2-vision".to_string() }
```

**CLI Options:**

```rust
Extract {
    // ... existing fields

    /// Enable AI features
    #[arg(long)]
    ai: bool,

    /// Categorize document
    #[arg(long)]
    categorize: bool,

    /// Analyze images with AI
    #[arg(long)]
    analyze_images: bool,

    /// Ollama server URL
    #[arg(long, env = "OLLAMA_URL")]
    ollama_url: Option<String>,
}
```

#### 6.6 Testing Requirements

**Unit Tests:**

- `tests/ai/client_tests.rs` - Mock HTTP client
- `tests/ai/categorizer_tests.rs` - Test logic
- Mock Ollama responses

**Integration Tests:**

- Document in README: requires Ollama running
- Test with real Ollama instance
- Test error handling (offline, model not found)

#### 6.7 Deliverables

- ✅ Ollama HTTP client
- ✅ Document categorization
- ✅ Image analysis with vision models
- ✅ CLI integration
- ✅ Error handling for Ollama unavailable
- ✅ Tests (mocked)

#### 6.8 Success Criteria

- Connect to Ollama successfully
- Categorize documents
- Analyze images with vision model
- Handle Ollama offline gracefully
- All tests passing

---

### Phase 7: Advanced Features and Polish

**Priority**: Low | **Duration**: 1 week | **Depends On**: All previous phases

#### 7.1 Advanced CLI Features

**Batch Processing:**

```rust
/// Process multiple PDFs
Batch {
    /// Input directory or file pattern
    input: String,

    /// Output directory
    #[arg(short, long)]
    output: PathBuf,

    /// Continue on errors
    #[arg(long)]
    continue_on_error: bool,

    // ... other options
}
```

**Progress Reporting:**

```toml
indicatif = "0.17"              # Progress bars
```

```rust
use indicatif::{ProgressBar, ProgressStyle};

let pb = ProgressBar::new(document.pages.len() as u64);
pb.set_style(ProgressStyle::default_bar()
    .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}")?);

for (idx, page) in document.pages.iter().enumerate() {
    pb.set_position(idx as u64);
    pb.set_message(format!("Processing page {}", idx + 1));
    // ... process page
}

pb.finish_with_message("Complete");
```

#### 7.2 Configuration Validation

**Config Command Enhancement:**

```rust
pub fn validate_config(path: &Path) -> Result<()> {
    let config = Config::load(Some(path))?;

    // Validate paths exist
    if let Some(dir) = config.processing.image.output_dir.parent() {
        if !dir.exists() {
            eprintln!("Warning: Image output directory doesn't exist");
        }
    }

    // Check Tesseract if OCR enabled
    if config.processing.ocr.enabled {
        check_tesseract_installed()?;
    }

    // Check Ollama if AI enabled
    if config.processing.ai.enabled {
        check_ollama_available(&config.processing.ai.ollama_url).await?;
    }

    println!("Configuration is valid");
    Ok(())
}
```

#### 7.3 Output Templates

Support custom output templates:

```rust
pub struct OutputTemplate {
    pub format: String,
}

impl OutputTemplate {
    pub fn render(&self, document: &ProcessedDocument) -> Result<String> {
        // Support template variables:
        // {{title}}, {{author}}, {{text}}, {{tables}}, etc.
    }
}
```

#### 7.4 Comprehensive Documentation

Create complete documentation set following Diataxis:

**Tutorials:**

- `docs/tutorials/getting-started.md`
- `docs/tutorials/extracting-tables.md`
- `docs/tutorials/ocr-scanned-documents.md`

**How-To Guides:**

- `docs/how-to/install-tesseract.md`
- `docs/how-to/configure-ollama.md`
- `docs/how-to/batch-processing.md`

**Reference:**

- `docs/reference/cli.md` - Complete CLI reference
- `docs/reference/configuration.md` - Config file reference
- `docs/reference/library-api.md` - Library API docs

**Explanation:**

- `docs/explanation/architecture.md`
- `docs/explanation/table-detection.md`
- `docs/explanation/ocr-fallback.md`

#### 7.5 Deliverables

- ✅ Batch processing support
- ✅ Progress bars for long operations
- ✅ Config validation command
- ✅ Complete documentation
- ✅ Examples directory
- ✅ Performance optimizations

#### 7.6 Success Criteria

- Batch process directory of PDFs
- Clear progress indication
- Comprehensive documentation
- All edge cases handled
- Zero panics under normal use

---

### Phase 8: REST API and Server (Future Phase)

**Priority**: Future | **Duration**: 2-3 weeks | **Depends On**: Phase 1-7

This phase is deferred until CLI functionality is complete and tested.

**Scope:**

- Axum-based REST API
- Versioned endpoints (`/api/v1/*`)
- OpenAPI documentation with Swagger UI
- Async job processing for large files
- Health and readiness endpoints
- Docker containerization
- Kubernetes deployment manifests

**Dependencies:**

```toml
axum = "0.7"
tower = "0.4"
tower-http = { version = "0.5", features = ["trace", "cors"] }
utoipa = { version = "4.0", features = ["axum_extras"] }
utoipa-swagger-ui = { version = "6.0", features = ["axum"] }
ulid = "1.1"
```

See separate API implementation plan for details.

---

### Phase 9: Client Library (Future Phase)

**Priority**: Future | **Duration**: 1 week | **Depends On**: Phase 8

**Scope:**

- Standalone Rust client library
- Async API client
- Retry logic and error handling
- Examples and documentation

Can be extracted from main crate or built as separate crate in workspace.

---

## Cross-Cutting Concerns

### Error Handling Standards

**Error Type Hierarchy:**

```rust
#[derive(Error, Debug)]
pub enum PdfRipperError {
    #[error("PDF parsing error: {0}")]
    ParseError(String),

    #[error("Text extraction error: {0}")]
    ExtractionError(String),

    #[error("OCR error: {0}")]
    OcrError(String),

    #[error("Table detection error: {0}")]
    TableError(String),

    #[error("Image processing error: {0}")]
    ImageError(String),

    #[error("AI service error: {0}")]
    AiError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Markdown generation error: {0}")]
    MarkdownError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

**Error Handling Principles:**

- Use `thiserror` for custom error types
- Include context with `anyhow::Context`
- Log errors at appropriate levels
- Provide actionable error messages
- Exit with appropriate codes in CLI (0 = success, 1 = error, 2 = invalid usage)

### Security Considerations

**Input Validation:**

- Validate PDF file headers before processing
- Sanitize all file paths (prevent directory traversal)
- Limit file size (configurable, default 100MB)
- Validate configuration values
- Sanitize text output (prevent injection)

**Resource Limits:**

```rust
pub struct ResourceLimits {
    pub max_file_size: usize,      // Default: 100MB
    pub max_pages: usize,           // Default: 1000
    pub max_image_size: usize,      // Default: 50MB
    pub processing_timeout: Duration, // Default: 5 minutes
}
```

### Performance Optimization

**Parallelization:**

```toml
rayon = "1.8"                   # Data parallelism
```

```rust
use rayon::prelude::*;

// Process pages in parallel
let results: Vec<_> = document.pages
    .par_iter()
    .map(|page| process_page(page))
    .collect();
```

**Caching:**

- Cache parsed PDF structures
- Cache OCR results by page hash
- Optional: cache Ollama responses

**Memory Management:**

- Stream large files instead of loading entirely
- Release resources after processing each page
- Monitor memory usage

### Configuration File Example

Create `pdfripper.toml`:

```toml
[processing]
max_pages = 1000

[processing.ocr]
enabled = true
language = "eng"
min_confidence = 0.7
dpi = 300

[processing.table]
enabled = true
min_rows = 2
min_columns = 2
export_format = "markdown"

[processing.image]
enabled = true
output_dir = "./images"
deduplicate = true

[processing.ai]
enabled = false
ollama_url = "http://localhost:11434"
text_model = "llama3"
vision_model = "llama3.2-vision"
categorize = false
analyze_images = false

[processing.markdown]
include_frontmatter = true
detect_headings = true
```

## Testing Strategy

### Unit Tests (>80% coverage)

Each module requires comprehensive unit tests:

```
tests/
├── pdf/
│   ├── parser_tests.rs
│   ├── text_tests.rs
│   └── metadata_tests.rs
├── markdown/
│   ├── builder_tests.rs
│   ├── converter_tests.rs
│   └── structure_tests.rs
├── ocr/
│   ├── detector_tests.rs
│   └── engine_tests.rs
├── table/
│   ├── detector_tests.rs
│   ├── extractor_tests.rs
│   └── formatter_tests.rs
├── image/
│   ├── extractor_tests.rs
│   └── storage_tests.rs
└── ai/
    ├── client_tests.rs
    ├── categorizer_tests.rs
    └── vision_tests.rs
```

### Integration Tests

```
tests/integration/
├── cli_tests.rs                # CLI command testing
├── end_to_end_tests.rs         # Full workflow tests
└── common/
    └── mod.rs                  # Test utilities
```

**CLI Testing:**

```toml
[dev-dependencies]
assert_cmd = "2.0"              # CLI testing
predicates = "3.0"              # Assertions
tempfile = "3.8"                # Temporary files
```

```rust
use assert_cmd::Command;

#[test]
fn test_extract_command() {
    let mut cmd = Command::cargo_bin("pdfripper").unwrap();
    cmd.arg("extract")
        .arg("testdata/simple.pdf")
        .arg("--format").arg("text");

    cmd.assert().success();
}
```

### Performance Tests

Benchmark critical operations:

```toml
[dev-dependencies]
criterion = "0.5"               # Benchmarking
```

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_text_extraction(c: &mut Criterion) {
    let document = PdfParser::load("testdata/NIST.SP.800-218r1.ipd.pdf").unwrap();

    c.bench_function("extract_text_100_pages", |b| {
        b.iter(|| {
            for page in &document.pages {
                black_box(TextExtractor::extract_all_text(page));
            }
        });
    });
}

criterion_group!(benches, bench_text_extraction);
criterion_main!(benches);
```

### Manual Testing Checklist

- [ ] Extract from native PDF
- [ ] Extract from scanned PDF with OCR
- [ ] Extract tables from complex document
- [ ] Extract images and verify quality
- [ ] Categorize with Ollama (requires server)
- [ ] Batch process directory
- [ ] Handle malformed PDFs gracefully
- [ ] Test with various PDF versions
- [ ] Test with password-protected PDFs
- [ ] Verify Markdown output renders correctly

## Documentation Requirements

Following Diataxis Framework:

### 1. Tutorials (`docs/tutorials/`)

- `getting-started.md` - Install and first extraction
- `extracting-tables.md` - Work with tables
- `using-ocr.md` - Process scanned documents
- `ai-features.md` - Using Ollama integration

### 2. How-To Guides (`docs/how-to/`)

- `install-tesseract.md` - Platform-specific installation
- `configure-ollama.md` - Set up Ollama
- `batch-processing.md` - Process multiple files
- `custom-config.md` - Advanced configuration
- `troubleshooting.md` - Common issues

### 3. Reference (`docs/reference/`)

- `cli.md` - Complete CLI command reference
- `configuration.md` - Config file format
- `library-api.md` - Library API documentation
- `error-codes.md` - Error messages an
