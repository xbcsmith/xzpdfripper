# Configuration Reference

Complete reference for PDF Ripper configuration options.

## Configuration File

PDF Ripper uses TOML format for configuration. Default location:
`~/.config/pdfripper/config.toml` or specify with `--config` flag.

## Configuration Structure

```toml
[processing]
max_pages = 1000
encoding_preference = ["UTF-8"]

[processing.ocr]
enabled = false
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
format = "png"
deduplicate = true

[processing.ai]
enabled = false
ollama_url = "http://localhost:11434"
text_model = "llama3"
vision_model = "llama3.2-vision"
categorize = false
analyze_images = false
```

## Processing Options

### [processing]

General processing configuration.

#### max_pages

**Type:** Integer
**Default:** 1000
**Description:** Maximum number of pages to process from a PDF

Useful for limiting memory usage on large documents.

```toml
[processing]
max_pages = 500
```

#### encoding_preference

**Type:** Array of strings
**Default:** ["UTF-8"]
**Description:** Preferred text encodings in priority order

Specify fallback encodings for text extraction.

```toml
[processing]
encoding_preference = ["UTF-8", "ISO-8859-1", "Windows-1252"]
```

## OCR Configuration

### [processing.ocr]

Optical Character Recognition settings for scanned documents.

#### enabled

**Type:** Boolean
**Default:** false
**Description:** Enable OCR processing

```toml
[processing.ocr]
enabled = true
```

#### language

**Type:** String
**Default:** "eng"
**Description:** Tesseract language code

Supported languages: eng, spa, fra, deu, ita, por, rus, jpn, zho, etc.

For multiple languages, use plus-separated codes:

```toml
[processing.ocr]
language = "eng+spa+fra"
```

#### min_confidence

**Type:** Float (0.0 to 1.0)
**Default:** 0.7
**Description:** Minimum confidence threshold for OCR results

Lower values include more results but with lower confidence. Higher values are
more conservative.

```toml
[processing.ocr]
min_confidence = 0.85  # Strict
# or
min_confidence = 0.5   # Permissive
```

#### dpi

**Type:** Integer
**Default:** 300
**Description:** DPI for rendering PDF pages to images for OCR

Higher DPI improves accuracy but slows processing.

- 150: Fast, low quality
- 200: Balanced
- 300: Good quality (recommended)
- 600: High quality, slow

```toml
[processing.ocr]
dpi = 300
```

## Table Detection Configuration

### [processing.table]

Table detection and extraction settings.

#### enabled

**Type:** Boolean
**Default:** true
**Description:** Enable table detection

```toml
[processing.table]
enabled = true
```

#### min_rows

**Type:** Integer
**Default:** 2
**Description:** Minimum number of rows to consider as a table

```toml
[processing.table]
min_rows = 2  # Detect minimal tables
# or
min_rows = 3  # More conservative
```

#### min_columns

**Type:** Integer
**Default:** 2
**Description:** Minimum number of columns to consider as a table

```toml
[processing.table]
min_columns = 2
```

#### export_format

**Type:** String
**Default:** "markdown"
**Description:** Format for exporting tables

- `markdown`: Markdown table format
- `csv`: CSV format
- `both`: Both formats

```toml
[processing.table]
export_format = "markdown"
```

## Image Extraction Configuration

### [processing.image]

Image extraction and processing settings.

#### enabled

**Type:** Boolean
**Default:** true
**Description:** Enable image extraction

```toml
[processing.image]
enabled = true
```

#### output_dir

**Type:** String
**Default:** "./images"
**Description:** Directory where extracted images are saved

```toml
[processing.image]
output_dir = "./extracted_images"
# or absolute path
output_dir = "/home/user/images"
```

#### format

**Type:** String
**Default:** "png"
**Description:** Output format for images

- `png`: PNG format (lossless)
- `jpeg`: JPEG format (lossy)
- `gif`: GIF format
- `bmp`: BMP format

```toml
[processing.image]
format = "png"  # Recommended for quality
# or
format = "jpeg"  # For smaller file size
```

#### deduplicate

**Type:** Boolean
**Default:** true
**Description:** Deduplicate images by hash

Prevents saving the same image multiple times if it appears on multiple pages.

```toml
[processing.image]
deduplicate = true
```

## AI/Ollama Configuration

### [processing.ai]

AI features and Ollama integration settings.

#### enabled

**Type:** Boolean
**Default:** false
**Description:** Enable AI features

Requires Ollama to be running.

```toml
[processing.ai]
enabled = true
```

#### ollama_url

**Type:** String
**Default:** "http://localhost:11434"
**Description:** Ollama server URL

```toml
[processing.ai]
ollama_url = "http://localhost:11434"
# or remote server
ollama_url = "http://192.168.1.100:11434"
```

#### text_model

**Type:** String
**Default:** "llama3"
**Description:** Model for text generation and analysis

Common models: llama3, mistral, neural-chat, etc.

```toml
[processing.ai]
text_model = "llama3"
```

#### vision_model

**Type:** String
**Default:** "llama3.2-vision"
**Description:** Model for image analysis

```toml
[processing.ai]
vision_model = "llama3.2-vision"
```

#### categorize

**Type:** Boolean
**Default:** false
**Description:** Enable automatic document categorization

```toml
[processing.ai]
categorize = true
```

#### analyze_images

**Type:** Boolean
**Default:** false
**Description:** Enable AI image analysis

```toml
[processing.ai]
analyze_images = true
```

## Complete Example Configuration

```toml
# PDF Ripper Configuration

[processing]
# Limit pages for large documents
max_pages = 1000
encoding_preference = ["UTF-8", "ISO-8859-1"]

# OCR for scanned documents
[processing.ocr]
enabled = false
language = "eng"
min_confidence = 0.7
dpi = 300

# Table detection
[processing.table]
enabled = true
min_rows = 2
min_columns = 2
export_format = "markdown"

# Image extraction
[processing.image]
enabled = true
output_dir = "./extracted_images"
format = "png"
deduplicate = true

# AI features
[processing.ai]
enabled = false
ollama_url = "http://localhost:11434"
text_model = "llama3"
vision_model = "llama3.2-vision"
categorize = false
analyze_images = false
```

## Configuration Precedence

Configuration is merged from multiple sources in this order (highest to lowest
priority):

1. Command-line arguments
2. Environment variables (`PDFRIPPER_*`)
3. Configuration file (specified with `--config`)
4. Default values

### Example

Default configuration:
```toml
[processing.ocr]
enabled = false
```

Command-line override:
```bash
pdfripper --config config.toml extract document.pdf --ocr
```

This enables OCR despite `enabled = false` in the config file.

## Validation

Validate your configuration:

```bash
pdfripper config validate
```

This checks:
- TOML syntax is valid
- All values are correct types
- Required external tools are available (if enabled)
- Output directories exist or can be created

## Environment Variables

Override configuration with environment variables:

- `PDFRIPPER_CONFIG`: Path to configuration file

## Tips and Best Practices

### Development Configuration

For development and testing:

```toml
[processing]
max_pages = 10  # Limit for fast testing

[processing.ocr]
enabled = false  # Disable unless needed

[processing.ai]
enabled = false  # Disable unless needed
```

### Production Configuration

For production use:

```toml
[processing]
max_pages = 1000

[processing.ocr]
enabled = true
dpi = 300
min_confidence = 0.8

[processing.image]
deduplicate = true
format = "png"

[processing.ai]
enabled = false  # Enable only when needed
```

### High-Performance Configuration

For batch processing performance:

```toml
[processing]
max_pages = 500  # Limit memory usage

[processing.ocr]
dpi = 150  # Lower DPI for speed

[processing.table]
min_rows = 3
min_columns = 3  # Reduce false positives

[processing.image]
enabled = false  # Disable unless needed
```

### High-Quality Configuration

For maximum accuracy:

```toml
[processing]
max_pages = 1000

[processing.ocr]
enabled = true
dpi = 600  # High quality
min_confidence = 0.9  # Strict filtering

[processing.image]
format = "png"  # Lossless
deduplicate = true

[processing.table]
min_rows = 2
min_columns = 2  # Catch all tables
```

## Troubleshooting

### Configuration not loading

Check file path and syntax:

```bash
pdfripper --config /path/to/config.toml config validate
```

### Invalid TOML syntax

TOML has strict syntax. Common errors:

```toml
# Wrong - missing value
max_pages =

# Wrong - wrong type
max_pages = "1000"

# Correct
max_pages = 1000
```

### Settings not taking effect

Remember the precedence order. Command-line args override config files:

```bash
# This enables OCR regardless of config file
pdfripper extract document.pdf --ocr
```

### External tools not found

When configuration validation fails for external tools:

```bash
# OCR not found
pdfripper config validate
# Install Tesseract (see Installation guide)

# Ollama not reachable
pdfripper config validate
# Start Ollama: ollama serve
```

## Related Documentation

- [CLI Reference](./cli.md) - Command-line usage
- [Getting Started](../tutorials/getting_started.md) - Basic usage
- [Installation Guide](../how-to/install_tesseract.md) - Tool installation
