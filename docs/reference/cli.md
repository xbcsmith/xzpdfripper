# CLI Reference

Complete reference for PDF Ripper command-line interface.

## Global Options

These options work with all commands:

```bash
pdfripper [GLOBAL_OPTIONS] <COMMAND> [COMMAND_OPTIONS]
```

### Options

- `--verbose, -v`: Enable verbose logging output (DEBUG level)
- `--config, -c <FILE>`: Path to configuration file
  - Can also be set via `PDFRIPPER_CONFIG` environment variable
- `--help`: Show help information
- `--version`: Show version information

## Commands

### extract

Extract text and metadata from a PDF file.

#### Usage

```bash
pdfripper extract <INPUT> [OPTIONS]
```

#### Arguments

- `<INPUT>`: Path to input PDF file (required)

#### Options

- `--output, -o <FILE>`: Output file path (defaults to stdout)
- `--format, -f <FORMAT>`: Output format (default: text)
  - `text`: Plain text format
  - `json`: JSON format with metadata
  - `markdown`: Markdown format
- `--frontmatter`: Include YAML frontmatter in Markdown output
- `--detect-headings <BOOL>`: Detect and preserve heading structure (default: true)
- `--ocr`: Enable OCR for scanned PDFs
- `--ocr-language <CODE>`: OCR language code (default: eng)
- `--ocr-dpi <DPI>`: DPI for OCR rendering (default: 300)
- `--ocr-confidence <THRESHOLD>`: Confidence threshold 0.0-1.0 (default: 0.7)
- `--images`: Extract images from the PDF
- `--image-dir <DIR>`: Image output directory (default: ./images)
- `--deduplicate-images <BOOL>`: Deduplicate images by hash (default: true)

#### Examples

Extract text to stdout:

```bash
pdfripper extract document.pdf
```

Extract to JSON file:

```bash
pdfripper extract document.pdf --format json --output output.json
```

Extract with OCR:

```bash
pdfripper extract scanned.pdf --ocr --format markdown --output result.md
```

Extract with images:

```bash
pdfripper extract document.pdf --images --image-dir ./extracted_images
```

Extract with all features:

```bash
pdfripper extract document.pdf \
  --format markdown \
  --ocr \
  --ocr-language eng \
  --ocr-dpi 300 \
  --images \
  --image-dir ./images \
  --detect-headings \
  --frontmatter \
  --output result.md
```

### batch

Process multiple PDF files with progress reporting.

#### Usage

```bash
pdfripper batch <INPUT_DIR> [OPTIONS]
```

#### Arguments

- `<INPUT_DIR>`: Directory containing PDF files (required)

#### Options

- `--output, -o <DIR>`: Output directory for results (required)
- `--pattern, -p <PATTERN>`: File pattern to match (default: "*.pdf")
- `--format, -f <FORMAT>`: Output format (default: text)
  - `text`: Plain text
  - `json`: JSON format
  - `markdown`: Markdown format
- `--workers <NUM>`: Number of parallel workers (default: 4)
- `--continue-on-error`: Continue processing on errors
- `--ocr`: Enable OCR for scanned PDFs
- `--ocr-language <CODE>`: OCR language code (default: eng)
- `--images`: Extract images from PDFs
- `--image-dir <DIR>`: Image output directory (default: ./images)

#### Examples

Basic batch processing:

```bash
pdfripper batch ./input_pdfs --output ./results
```

Batch with Markdown format:

```bash
pdfripper batch ./input_pdfs --output ./results --format markdown
```

Batch with parallel processing:

```bash
pdfripper batch ./input_pdfs --output ./results --workers 8
```

Batch with error recovery:

```bash
pdfripper batch ./input_pdfs \
  --output ./results \
  --format markdown \
  --continue-on-error \
  --workers 4
```

Batch with OCR:

```bash
pdfripper batch ./scanned_docs \
  --output ./results \
  --ocr \
  --ocr-language eng \
  --format markdown
```

### config show

Display current configuration.

#### Usage

```bash
pdfripper config show
```

Shows the effective configuration including:

- Processing limits
- OCR settings
- Table detection parameters
- Image extraction settings
- AI/Ollama configuration

#### Examples

```bash
pdfripper config show
```

Load from specific file:

```bash
pdfripper --config custom.toml config show
```

### config validate

Validate configuration and check dependencies.

#### Usage

```bash
pdfripper config validate
```

Performs comprehensive validation:

- Checks configuration syntax
- Verifies paths exist or can be created
- Checks Tesseract installation (if OCR enabled)
- Checks Ollama availability (if AI enabled)
- Generates health check report

#### Examples

```bash
pdfripper config validate
```

Validate custom configuration:

```bash
pdfripper --config pdfripper.toml config validate
```

## Environment Variables

- `PDFRIPPER_CONFIG`: Path to configuration file (overrides --config)
- `RUST_LOG`: Log level filter
  - `debug`: Most verbose
  - `info`: Standard
  - `warn`: Warnings only
  - `error`: Errors only

#### Examples

```bash
# Enable debug logging
RUST_LOG=debug pdfripper extract document.pdf

# Use custom config
PDFRIPPER_CONFIG=/etc/pdfripper.toml pdfripper extract document.pdf
```

## Exit Codes

- `0`: Success
- `1`: General error (invalid arguments, I/O error, etc.)
- `2`: Configuration error
- `3`: Processing error (OCR, extraction, etc.)

## Output Formats

### Text Format

Plain text output suitable for further processing:

```text
This is extracted text content
from the PDF document.
```

### JSON Format

Structured data with metadata:

```json
{
  "title": "Document Title",
  "author": "Author Name",
  "pages": 10,
  "content": "Extracted text content...",
  "metadata": {
    "subject": "Subject",
    "creator": "Application Name"
  }
}
```

### Markdown Format

Formatted with structure and optional frontmatter:

```markdown
---
title: Document Title
author: Author Name
pages: 10
---

# Document Title

**Author:** Author Name
**Pages:** 10

## Content

Extracted text content...
```

## Common Workflows

### Extract all PDFs in a directory to Markdown

```bash
pdfripper batch . --output ./markdown_docs --format markdown
```

### Process scanned documents with OCR

```bash
pdfripper batch ./scanned_docs \
  --output ./results \
  --ocr \
  --ocr-language eng \
  --format markdown
```

### Extract tables from financial reports

```bash
pdfripper batch ./reports \
  --output ./extracted_tables \
  --format markdown
```

### Convert PDF to searchable Markdown with images

```bash
pdfripper extract document.pdf \
  --format markdown \
  --images \
  --image-dir ./images \
  --output document.md
```

### Batch process with error recovery and logging

```bash
RUST_LOG=info pdfripper batch ./documents \
  --output ./results \
  --format markdown \
  --continue-on-error \
  --workers 4 \
  --verbose
```

## Tips and Tricks

### Process with pattern matching

```bash
# Process only invoices
pdfripper batch ./documents \
  --output ./results \
  --pattern "*invoice*.pdf"
```

### Parallel processing for speed

```bash
# Use as many workers as CPU cores
pdfripper batch ./documents \
  --output ./results \
  --workers 16
```

### Preview configuration before batch processing

```bash
# Check configuration validity
pdfripper config validate

# Then run batch
pdfripper batch ./documents --output ./results
```

### Process with verbose output for debugging

```bash
pdfripper --verbose batch ./documents --output ./results
```

## Troubleshooting

### Command not found

Ensure PDF Ripper is in your PATH:

```bash
# Try full path
/path/to/pdfripper extract document.pdf

# Or add to PATH
export PATH=$PATH:/path/to/pdfripper
```

### Invalid arguments

Check command syntax:

```bash
pdfripper --help                    # General help
pdfripper extract --help             # extract command help
pdfripper batch --help              # batch command help
pdfripper config --help             # config command help
```

### Configuration not loading

Verify configuration file path:

```bash
# Check file exists
ls -la pdfripper.toml

# Validate syntax
pdfripper --config pdfripper.toml config validate

# Show effective config
pdfripper --config pdfripper.toml config show
```

### Processing errors

Enable verbose output:

```bash
pdfripper --verbose extract document.pdf
```

Check dependencies (especially for OCR):

```bash
pdfripper config validate
```
