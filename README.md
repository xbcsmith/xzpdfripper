# xzpdfripper

A CLI tool for extracting text, tables, images, and metadata from PDF files,
with optional OCR support for scanned documents.

## Dependencies

### Tesseract and Leptonica

OCR support requires Tesseract and its image-processing dependency Leptonica.
These must be installed as system libraries before building or running the tool
with OCR enabled.

#### macOS

```bash
brew install tesseract leptonica
```

If the build cannot locate Leptonica via pkg-config, set the path explicitly:

```bash
export PKG_CONFIG_PATH="/usr/local/opt/leptonica/lib/pkgconfig:$PKG_CONFIG_PATH"
```

On Apple Silicon the prefix is `/opt/homebrew` instead of `/usr/local`:

```bash
export PKG_CONFIG_PATH="/opt/homebrew/opt/leptonica/lib/pkgconfig:$PKG_CONFIG_PATH"
```

#### Fedora

```bash
sudo dnf install tesseract tesseract-devel leptonica leptonica-devel
```

Install additional language packs as needed:

```bash
sudo dnf install tesseract-langpack-spa   # Spanish
sudo dnf install tesseract-langpack-fra   # French
sudo dnf install tesseract-langpack-deu   # German
```

#### Ubuntu/Debian

```bash
sudo apt-get install tesseract-ocr libleptonica-dev
```

### Verify Tesseract Installation

```bash
tesseract --version
```

See [docs/how-to/install_tesseract.md](docs/how-to/install_tesseract.md) for
full installation and troubleshooting details.

## Building

Rust 1.70 or later is required.

```bash
cargo build --release
```

## Usage

```bash
# Extract text from a PDF
xzpdfripper extract document.pdf

# Extract with OCR (requires Tesseract)
xzpdfripper extract scanned.pdf --ocr --format markdown

# Batch process a directory
xzpdfripper batch ./pdfs --output ./results --format markdown
```

See [docs/tutorials/getting_started.md](docs/tutorials/getting_started.md) for a
full walkthrough.
