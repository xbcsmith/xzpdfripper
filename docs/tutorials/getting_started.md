# Getting Started with PDF Ripper

Welcome to PDF Ripper! This tutorial will guide you through basic usage of the
tool to extract text and metadata from PDF files.

## Installation

PDF Ripper is a command-line tool written in Rust. To install it, you'll need
Rust installed on your system.

### Prerequisites

- Rust 1.70 or later
- For OCR support: Tesseract OCR (optional)
- For AI features: Ollama (optional)

### Building from Source

```bash
git clone https://github.com/BC-Smith_sasinst/pdfripper
cd pdfripper
cargo build --release
```

The executable will be available at `target/release/pdfripper`.

## Basic Usage

### Extract Text from a PDF

The simplest command extracts text from a PDF and displays it:

```bash
pdfripper extract document.pdf
```

This outputs the extracted text to your terminal.

### Save to a File

To save the extracted text to a file:

```bash
pdfripper extract document.pdf --output output.txt
```

### Change Output Format

PDF Ripper supports multiple output formats:

```bash
# Plain text (default)
pdfripper extract document.pdf --format text --output output.txt

# JSON format with metadata
pdfripper extract document.pdf --format json --output output.json

# Markdown format
pdfripper extract document.pdf --format markdown --output output.md
```

## Viewing Extracted Metadata

To see what metadata is extracted from a PDF:

```bash
pdfripper extract document.pdf --format json | grep -A 5 '"title"'
```

Or use jq for better JSON parsing:

```bash
pdfripper extract document.pdf --format json | jq '.title'
```

## Configuration

PDF Ripper uses configuration files for advanced features. Create a
`pdfripper.toml` file:

```toml
[processing]
max_pages = 1000

[processing.ocr]
enabled = false
language = "eng"
min_confidence = 0.7
dpi = 300

[processing.image]
enabled = true
output_dir = "./images"
deduplicate = true

[processing.table]
enabled = true
min_rows = 2
min_columns = 2
export_format = "markdown"
```

To use a configuration file:

```bash
pdfripper --config pdfripper.toml extract document.pdf
```

## Validating Configuration

Before running large batch operations, validate your configuration:

```bash
pdfripper config validate
```

This checks that:

- Configuration syntax is valid
- Required external tools are installed (if enabled)
- Output directories are accessible
- Ollama server is reachable (if AI features enabled)

## Enabling OCR for Scanned Documents

If your PDF contains scanned images instead of selectable text, enable OCR:

```bash
pdfripper extract scanned_document.pdf --ocr --format markdown
```

OCR-specific options:

```bash
pdfripper extract scanned.pdf \
  --ocr \
  --ocr-language eng \
  --ocr-dpi 300 \
  --format markdown
```

Supported languages: eng (English), spa (Spanish), fra (French), deu (German),
and many more. See Tesseract documentation for the full list.

## Extracting Images

Extract images from PDFs:

```bash
pdfripper extract document.pdf --images --image-dir ./extracted_images
```

This saves all images found in the PDF to the specified directory. Images are
automatically deduplicated by hash to avoid saving duplicates.

## Batch Processing

Process multiple PDFs in a directory:

```bash
pdfripper batch ./input_pdfs --output ./output --format markdown
```

This processes all PDF files in `./input_pdfs` and saves results to
`./output`. Progress is displayed with a progress bar.

Options for batch processing:

```bash
pdfripper batch ./input_pdfs \
  --output ./output \
  --format markdown \
  --ocr \
  --images \
  --image-dir ./images \
  --workers 4 \
  --continue-on-error
```

- `--workers`: Number of parallel processing threads (default: 4)
- `--continue-on-error`: Continue processing remaining files if one fails
- `--pattern`: File pattern to match (default: "*.pdf")

## Verbose Output

For debugging, enable verbose logging:

```bash
pdfripper --verbose extract document.pdf
```

This shows detailed processing information including:

- Configuration loading
- PDF parsing steps
- Text extraction details
- Performance metrics

## Common Patterns

### Extract all PDFs in current directory

```bash
pdfripper batch . --output ./results --format markdown
```

### Convert PDF to searchable markdown

```bash
pdfripper extract document.pdf \
  --format markdown \
  --detect-headings \
  --frontmatter \
  --output document.md
```

### Process scanned document and extract images

```bash
pdfripper extract scanned.pdf \
  --ocr \
  --ocr-language eng \
  --images \
  --image-dir ./images \
  --format markdown \
  --output extracted.md
```

### Batch process with OCR and error recovery

```bash
pdfripper batch ./scanned_docs \
  --output ./results \
  --ocr \
  --format markdown \
  --continue-on-error \
  --verbose
```

## Troubleshooting

### "Tesseract not found" error

Install Tesseract OCR:

- macOS: `brew install tesseract`
- Ubuntu/Debian: `sudo apt-get install tesseract-ocr`
- Windows: Download from
  https://github.com/UB-Mannheim/tesseract/wiki

### "Ollama not reachable" warning

If you want to use AI features, start Ollama:

```bash
ollama serve
```

Or disable AI features in configuration:

```toml
[processing.ai]
enabled = false
```

### Performance issues with large PDFs

Adjust configuration:

```toml
[processing]
max_pages = 100  # Limit pages processed

[processing.ocr]
dpi = 150  # Lower DPI for faster OCR (150-200)
```

### Out of memory with batch processing

Reduce parallel workers:

```bash
pdfripper batch ./docs --output ./out --workers 1
```

## Next Steps

- Read the [How-To Guides](../how-to/) for specific tasks
- Check [Configuration Reference](../reference/configuration.md) for all options
- Explore [Library API](../reference/library-api.md) if using as a Rust library
- Review [Architecture Guide](../explanation/architecture.md) for technical details

Happy extracting!
```

Now let me create the other tutorial files:
