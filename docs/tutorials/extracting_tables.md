# Extracting Tables from PDFs

This tutorial covers how to use PDF Ripper to detect and extract tables from
PDF documents. Tables are automatically detected, formatted, and exported in
your preferred format.

## Overview

PDF Ripper includes intelligent table detection that:

- Automatically identifies table structures in PDF documents
- Detects headers and data rows
- Handles merged cells and variable column widths
- Exports to multiple formats (Markdown, CSV, JSON)
- Configures detection sensitivity per your needs

## Basic Table Extraction

Extract text with table detection enabled (default):

```bash
pdfripper extract document.pdf --format markdown --output result.md
```

Tables will be formatted as Markdown tables in the output.

## Configuration

Configure table detection in `pdfripper.toml`:

```toml
[processing.table]
enabled = true
min_rows = 2
min_columns = 2
export_format = "markdown"
```

### Configuration Options

- **enabled**: Turn table detection on/off (default: true)
- **min_rows**: Minimum rows to consider as a table (default: 2)
- **min_columns**: Minimum columns to consider as a table (default: 2)
- **export_format**: Output format - "markdown", "csv", or "both"

## Export Formats

### Markdown Tables

Best for documentation and readable output:

```bash
pdfripper extract document.pdf \
  --format markdown \
  --output tables.md
```

Output looks like:

```text
| Header 1 | Header 2 | Header 3 |
|----------|----------|----------|
| Data 1   | Data 2   | Data 3   |
| Data 4   | Data 5   | Data 6   |
```

### CSV Export

For spreadsheet applications and data analysis:

```toml
[processing.table]
export_format = "csv"
```

This creates CSV-formatted tables suitable for Excel, Google Sheets, or data
analysis tools.

### Both Formats

Export tables in both Markdown and CSV:

```toml
[processing.table]
export_format = "both"
```

Tables appear in Markdown format in the main output, with CSV files also
generated.

## Sensitivity Tuning

### Detecting Minimal Tables

To detect smaller tables (2x2 minimum):

```toml
[processing.table]
min_rows = 2
min_columns = 2
```

### Stricter Detection

To only detect obvious, well-formed tables:

```toml
[processing.table]
min_rows = 3
min_columns = 3
```

This reduces false positives in documents with many aligned text elements.

## Batch Processing with Tables

Extract tables from multiple PDFs:

```bash
pdfripper batch ./documents \
  --output ./results \
  --format markdown
```

All tables are detected and formatted consistently across all files.

## Advanced Scenarios

### Extract Tables Only

While PDF Ripper doesn't have a "tables only" mode, you can focus on the table
content by using the JSON format and post-processing:

```bash
pdfripper extract document.pdf --format json > output.json
# Then parse JSON to extract table data
```

### Handle Complex Tables

For documents with complex table structures:

1. Lower detection sensitivity:

```toml
[processing.table]
min_rows = 2
min_columns = 2
```

2. Review detected tables in output
3. Adjust configuration as needed for your documents

### Combine with OCR

For scanned documents with tables:

```bash
pdfripper extract scanned.pdf \
  --ocr \
  --ocr-dpi 300 \
  --format markdown \
  --output result.md
```

OCR processes image content, then table detection identifies structured data.

## Example: Invoice Extraction

Extract structured data from invoices with tables:

```bash
pdfripper extract invoice.pdf \
  --format json \
  --output invoice_data.json
```

Use jq to extract table data:

```bash
jq '.tables' invoice_data.json
```

## Example: Financial Reports

Process financial reports with multiple tables:

```bash
pdfripper batch ./financial_reports \
  --output ./extracted \
  --format markdown \
  --workers 4
```

Each report's tables are formatted consistently for analysis.

## Troubleshooting

### Tables not being detected

Check configuration:

```bash
pdfripper config validate
```

Verify settings:

```toml
[processing.table]
enabled = true
min_rows = 2
min_columns = 2
```

### Too many false positives

Increase detection threshold:

```toml
[processing.table]
min_rows = 4
min_columns = 4
```

### Table content looks scrambled

This may indicate a complex PDF structure. Try:

1. Converting to a different format first
2. Increasing OCR DPI if using OCR
3. Using CSV format which handles spacing better

### Merged cells not handled correctly

PDF Ripper handles basic cell spans. For complex merged cells:

1. Review CSV output which preserves spacing
2. Consider manual post-processing
3. File an issue with a sample document

## Performance Tips

### Large Documents with Many Tables

Limit pages processed:

```toml
[processing]
max_pages = 100
```

Use parallel workers for batch processing:

```bash
pdfripper batch ./docs --output ./out --workers 8
```

### Memory Usage

For very large documents:

```bash
pdfripper batch ./docs \
  --output ./out \
  --workers 1 \
  --continue-on-error
```

Single worker reduces memory footprint.

## Next Steps

- Explore [OCR integration](./ocr_scanned_documents.md) for scanned documents
- Learn about [Batch Processing](../how-to/batch_processing.md)
- Check [Configuration Reference](../reference/configuration.md) for all options
- Review [Table Detection Architecture](../explanation/table_detection.md)
