# Installing Tesseract OCR

Tesseract is an open-source OCR (Optical Character Recognition) engine that
`pdfripper` uses for recognizing text in scanned PDF documents. This guide
provides installation instructions for all major operating systems.

## macOS

### Using Homebrew (Recommended)

```bash
brew install tesseract
brew install tesseract-lang  # For additional languages
```

### Verify Installation

```bash
tesseract --version
```

### Install Additional Languages

```bash
# Spanish
brew install tesseract-lang-spa

# French
brew install tesseract-lang-fra

# German
brew install tesseract-lang-deu

# Chinese
brew install tesseract-lang-zho-simp
```

## Ubuntu/Debian

### Install Tesseract

```bash
sudo apt-get update
sudo apt-get install tesseract-ocr
```

### Install Language Packs

```bash
# English (often included)
sudo apt-get install tesseract-ocr-eng

# Spanish
sudo apt-get install tesseract-ocr-spa

# French
sudo apt-get install tesseract-ocr-fra

# German
sudo apt-get install tesseract-ocr-deu

# Chinese (Simplified)
sudo apt-get install tesseract-ocr-zho-simp
```

### Verify Installation

```bash
tesseract --version
```

## Windows

### Using Installer

1. Download the latest installer from
   [UB-Mannheim/tesseract](https://github.com/UB-Mannheim/tesseract/wiki)
2. Run the installer and follow the prompts
3. Note the installation directory (default: `C:\Program Files\Tesseract-OCR`)

### Using Chocolatey

```powershell
choco install tesseract
```

### Verify Installation

```powershell
tesseract --version
```

### Environment Variables

If tesseract is not in PATH, add it manually:

1. Open System Properties > Environment Variables
2. Add `C:\Program Files\Tesseract-OCR` to PATH
3. Restart your terminal/IDE

## Verifying the Installation

After installation, verify that tesseract is working:

```bash
# Extract text from an image
tesseract image.png output

# Specify language
tesseract -l spa image.png output

# List available languages
tesseract --list-langs
```

## Troubleshooting

### "tesseract: command not found"

Tesseract is not in your PATH. Add the installation directory to your PATH
environment variable.

### Build Fails with "lept.pc not found"

This happens when the Leptonica library (required by tesseract-ocr) is not
installed or not found by pkg-config.

**macOS:**

```bash
brew install leptonica
export PKG_CONFIG_PATH="/usr/local/opt/leptonica/lib/pkgconfig:$PKG_CONFIG_PATH"
```

**Ubuntu/Debian:**

```bash
sudo apt-get install libleptonica-dev
```

**Windows:**

Use the official tesseract installer from UB-Mannheim which includes all
dependencies.

### "language not available"

Ensure the language pack is installed. List available languages with:

```bash
tesseract --list-langs
```

## Performance Tips

- Use DPI 150-300 for best results. Higher DPI increases processing time.
- Grayscale images process faster than color
- Reduce image noise before OCR for better accuracy
- Use appropriate language codes for better recognition

## Language Codes

Common ISO 639-1 and Tesseract language codes:

| Language    | Code |
| ----------- | ---- |
| English     | eng  |
| Spanish     | spa  |
| French      | fra  |
| German      | deu  |
| Portuguese  | por  |
| Italian     | ita  |
| Russian     | rus  |
| Chinese (S) | zho  |
| Japanese    | jpn  |
| Korean      | kor  |

For a complete list, run:

```bash
tesseract --list-langs
```
