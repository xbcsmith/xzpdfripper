# OCR for Scanned Documents

This tutorial covers using PDF Ripper's Optical Character Recognition (OCR)
capabilities to extract text from scanned PDF documents where traditional text
extraction doesn't work.

## What is OCR?

OCR (Optical Character Recognition) converts images of text into selectable,
searchable text. This is essential for PDFs that are scanned images rather than
digital documents.

PDF Ripper uses Tesseract OCR, one of the most accurate open-source OCR engines
available.

## Prerequisites

### Installing Tesseract

Before using OCR features, install Tesseract OCR on your system.

#### macOS

```bash
brew install tesseract
```

#### Ubuntu/Debian

```bash
sudo apt-get update
sudo apt-get install tesseract-ocr
```

#### Windows

1. Download the installer from:
   https://github.com/UB-Mannheim/tesseract/wiki
2. Run the installer with default settings
3. Add to PATH if installation doesn't do this automatically

#### Verify Installation

```bash
tesseract --version
```

You should see version information and available languages.

## Basic OCR Usage

### Simple OCR Extraction

Extract text from a scanned PDF:

```bash
pdfripper extract scanned.pdf --ocr --output result.txt
```

### OCR to Markdown

For better-formatted output:

```bash
pdfripper extract scanned.pdf --ocr --format markdown --output result.md
```

## OCR Configuration

Configure OCR behavior in `pdfripper.toml`:

```toml
[processing.ocr]
enabled = true
language = "eng"
min_confidence = 0.7
dpi = 300
```

### Configuration Options

- **enabled**: Turn OCR processing on/off (default: false)
- **language**: OCR language code (default: "eng")
- **min_confidence**: Minimum confidence threshold 0.0-1.0 (default: 0.7)
- **dpi**: DPI for rendering PDF to image (default: 300)

## Language Support

Tesseract supports many languages. Common ones:

- eng: English
- spa: Spanish
- fra: French
- deu: German
- ita: Italian
- por: Portuguese
- rus: Russian
- jpn: Japanese
- zho: Chinese (Simplified)
- zho-tra: Chinese (Traditional)

### Using Different Languages

```bash
pdfripper extract spanish_doc.pdf \
  --ocr \
  --ocr-language spa \
  --output result.txt
```

### Multiple Languages

For documents with multiple languages, use the Tesseract format:

```bash
pdfripper extract multilingual.pdf \
  --ocr \
  --ocr-language eng+spa+fra \
  --output result.txt
```

## DPI Settings

DPI (dots per inch) affects OCR accuracy and processing speed.

### DPI Recommendations

- **150 DPI**: Fast, for low-quality documents
- **200 DPI**: Balanced performance and quality
- **300 DPI**: High quality (default, recommended)
- **600 DPI**: Very high quality, slower processing

### Performance vs Quality Trade-offs

Fast processing:

```bash
pdfripper extract document.pdf \
  --ocr \
  --ocr-dpi 150 \
  --output result.txt
```

High quality:

```bash
pdfripper extract document.pdf \
  --ocr \
  --ocr-dpi 600 \
  --output result.txt
```

## Confidence Threshold

Confidence threshold filters low-quality OCR results.

### Strict Mode (High Confidence)

Only include highly confident results:

```bash
pdfripper extract document.pdf \
  --ocr \
  --ocr-confidence 0.9 \
  --output result.txt
```

### Permissive Mode (Lower Confidence)

Include more results, even if less certain:

```bash
pdfripper extract document.pdf \
  --ocr \
  --ocr-confidence 0.5 \
  --output result.txt
```

## Batch OCR Processing

Process multiple scanned documents:

```bash
pdfripper batch ./scanned_docs \
  --output ./results \
  --ocr \
  --ocr-language eng \
  --format markdown
```

Monitor progress with a progress bar. Large batches may take time depending on
your system.

### Parallel Processing

Speed up batch OCR with multiple workers:

```bash
pdfripper batch ./scanned_docs \
  --output ./results \
  --ocr \
  --workers 4 \
  --format markdown
```

Number of workers depends on your CPU cores and available memory.

## Advanced Scenarios

### Combining OCR with Image Extraction

Extract images and OCR text from scanned documents:

```bash
pdfripper extract scanned.pdf \
  --ocr \
  --images \
  --image-dir ./images \
  --format markdown \
  --output result.md
```

This gives you both searchable text and original images.

### Post-Processing OCR Results

After OCR extraction, you can post-process results:

```bash
# Extract to text
pdfripper extract document.pdf --ocr --output raw.txt

# Clean up common OCR errors
sed -i 's/rn/m/g' raw.txt  # Fix common r/m confusion
sed -i 's/0/O/g' raw.txt   # Fix 0/O confusion
```

### Quality Assessment

Check OCR quality before full batch processing:

```bash
# Test on a single document
pdfripper extract sample.pdf \
  --ocr \
  --ocr-dpi 300 \
  --output test_output.txt

# Review output manually
cat test_output.txt

# Adjust settings if needed
```

## Troubleshooting

### Tesseract Command Not Found

If you get "Tesseract not found" error, install it using the instructions
above, or verify installation:

```bash
which tesseract
tesseract --version
```

On Windows, you may need to add Tesseract to your PATH.

### Poor OCR Quality

- Increase DPI:
  ```bash
  pdfripper extract document.pdf --ocr --ocr-dpi 600 --output result.txt
  ```

- Try a different language setting:
  ```bash
  pdfripper extract document.pdf \
    --ocr \
    --ocr-language eng+spa \
    --output result.txt
  ```

### Very Slow Processing

- Reduce DPI:
  ```bash
  pdfripper extract document.pdf --ocr --ocr-dpi 150 --output result.txt
  ```

- Limit pages:
  ```toml
  [processing]
  max_pages = 50
  ```

- Use single worker in batch mode:
  ```bash
  pdfripper batch ./docs --output ./out --ocr --workers 1
  ```

### Memory Issues with Large Documents

- Process in smaller batches
- Reduce DPI
- Limit number of pages
- Use single worker mode

### Garbled or Unreadable Output

This indicates the PDF may not be a simple image scan. Check:

1. Is the PDF actually a scanned image or does it have embedded text?
   ```bash
   pdfripper extract document.pdf --format json | head -20
   ```

2. Try without OCR first to see if text is extractable

3. If the document is heavily compressed or has unusual encoding, manual
   intervention may be needed

## Performance Tips

### Optimize for Speed

For large batches prioritize speed:

```bash
pdfripper batch ./documents \
  --output ./results \
  --ocr \
  --ocr-dpi 150 \
  --ocr-language eng \
  --workers 4 \
  --format text
```

### Optimize for Quality

For critical documents prioritize accuracy:

```bash
pdfripper batch ./documents \
  --output ./results \
  --ocr \
  --ocr-dpi 600 \
  --ocr-confidence 0.85 \
  --format markdown
```

## Example Workflows

### Digitize Paper Documents

```bash
# Scan documents with your scanner to PDF
# Then digitize them

pdfripper batch ./scanned_papers \
  --output ./digital_docs \
  --ocr \
  --ocr-language eng \
  --ocr-dpi 300 \
  --format markdown \
  --continue-on-error
```

### Extract Text from Historical Documents

```bash
pdfripper extract historical_document.pdf \
  --ocr \
  --ocr-dpi 600 \
  --format markdown \
  --output transcript.md
```

### Process Invoices and Receipts

```bash
pdfripper batch ./receipts \
  --output ./extracted \
  --ocr \
  --ocr-language eng \
  --format json
```

## Next Steps

- Learn about [Batch Processing](../how-to/batch_processing.md)
- Explore [Image Extraction](../how-to/image_extraction.md)
- Check [Configuration Reference](../reference/configuration.md)
- Review [OCR Fallback Strategy](../explanation/ocr_fallback.md)
