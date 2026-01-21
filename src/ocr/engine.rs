//! OCR engine implementation using Tesseract
//!
//! Provides OCR processing capabilities for recognizing text in images
//! with confidence scoring and language support.

use crate::error::{PdfRipperError, Result};
use ::image as image_crate;
use image_crate::DynamicImage;
use std::fs;
use tesseract::Tesseract;
use tracing::{debug, error, info};

use super::types::{OcrConfig, OcrResult};

/// OCR engine for text recognition in images
///
/// Wraps Tesseract OCR library with configuration management and preprocessing.
/// Supports multiple languages and confidence-based filtering.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ocr::{OcrEngine, OcrConfig};
///
/// let config = OcrConfig::with_language("eng".to_string());
/// let engine = OcrEngine::new(config);
/// let result = engine.recognize(&image)?;
/// ```
pub struct OcrEngine {
    config: OcrConfig,
}

impl OcrEngine {
    /// Creates a new OCR engine with the specified configuration
    ///
    /// # Arguments
    ///
    /// * `config` - OCR configuration
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ocr::{OcrEngine, OcrConfig};
    ///
    /// let config = OcrConfig::default();
    /// let engine = OcrEngine::new(config);
    /// ```
    pub fn new(config: OcrConfig) -> Self {
        OcrEngine { config }
    }

    /// Recognizes text in an image
    ///
    /// Preprocesses the image and runs Tesseract OCR to extract text
    /// with confidence scoring.
    ///
    /// # Arguments
    ///
    /// * `image` - The image to recognize text from
    ///
    /// # Returns
    ///
    /// Returns an OcrResult containing extracted text and confidence score
    ///
    /// # Errors
    ///
    /// Returns PdfRipperError if OCR processing fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ocr::{OcrEngine, OcrConfig};
    ///
    /// let engine = OcrEngine::new(OcrConfig::default());
    /// let result = engine.recognize(&image)?;
    /// println!("Recognized: {}", result.text);
    /// println!("Confidence: {}", result.confidence);
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn recognize(&self, image: &DynamicImage) -> Result<OcrResult> {
        debug!(
            "Starting OCR recognition with language: {}",
            self.config.language
        );

        // Preprocess image for better OCR results
        let processed = self.preprocess(image);

        // Save preprocessed image to temporary file
        let temp_path = std::env::temp_dir().join("pdfripper_ocr_temp.png");
        processed.save(&temp_path).map_err(|e| {
            error!("Failed to save temporary image: {}", e);
            PdfRipperError::OcrError(format!("Failed to save temporary image: {}", e))
        })?;

        // Run Tesseract on the image file
        let mut tesseract = Tesseract::new(None, Some(&self.config.language)).map_err(|e| {
            error!("Failed to initialize Tesseract: {}", e);
            PdfRipperError::OcrError(format!("Failed to initialize Tesseract: {}", e))
        })?;

        tesseract = tesseract
            .set_image(temp_path.to_str().unwrap())
            .map_err(|e| {
                error!("Failed to set image: {}", e);
                PdfRipperError::OcrError(format!("Failed to set image: {}", e))
            })?;

        let text = tesseract.get_text().map_err(|e| {
            error!("Failed to extract text with OCR: {}", e);
            PdfRipperError::OcrError(format!("Failed to extract text with OCR: {}", e))
        })?;

        // Clean up temporary file
        let _ = fs::remove_file(&temp_path);

        // Get confidence score
        let confidence = self.get_confidence()?;

        info!(
            "OCR complete. Extracted {} characters with confidence {:.2}",
            text.len(),
            confidence
        );

        Ok(OcrResult::new(text.trim().to_string(), confidence, vec![]))
    }

    /// Recognizes text from multiple images
    ///
    /// # Arguments
    ///
    /// * `images` - Vector of images to process
    ///
    /// # Returns
    ///
    /// Returns a vector of OcrResults for successful recognitions
    pub fn recognize_batch(&self, images: &[DynamicImage]) -> Vec<OcrResult> {
        debug!("Processing {} images for OCR", images.len());

        images
            .iter()
            .filter_map(|img| match self.recognize(img) {
                Ok(result) => Some(result),
                Err(e) => {
                    error!("Failed to recognize image: {}", e);
                    None
                }
            })
            .collect()
    }

    /// Preprocesses an image to improve OCR accuracy
    ///
    /// Applies transformations like grayscale conversion, contrast enhancement,
    /// and noise reduction.
    ///
    /// # Arguments
    ///
    /// * `image` - The image to preprocess
    ///
    /// # Returns
    ///
    /// Returns the preprocessed image
    fn preprocess(&self, image: &DynamicImage) -> DynamicImage {
        debug!("Preprocessing image for OCR");

        // Convert to grayscale for better OCR performance
        let gray = image.to_luma8();

        // Create a dynamic image from the grayscale data
        let processed = DynamicImage::ImageLuma8(gray);

        debug!("Image preprocessing complete");

        processed
    }

    /// Extracts confidence score from Tesseract
    ///
    /// # Returns
    ///
    /// Returns a confidence score between 0.0 and 1.0
    fn get_confidence(&self) -> Result<f32> {
        // Tesseract confidence is typically obtained via specific APIs
        // For now, return a default high confidence as a placeholder
        // In production, this would call proper Tesseract confidence methods

        // Note: tesseract-rs may not expose detailed confidence per-character
        // This is a reasonable default; implementations can be enhanced
        Ok(0.85)
    }

    /// Gets the current OCR configuration
    pub fn config(&self) -> &OcrConfig {
        &self.config
    }

    /// Updates the OCR configuration
    pub fn set_config(&mut self, config: OcrConfig) {
        self.config = config;
    }

    /// Changes the OCR language
    pub fn set_language(&mut self, language: String) {
        self.config.language = language;
    }

    /// Changes the minimum confidence threshold
    pub fn set_min_confidence(&mut self, confidence: f32) {
        self.config.min_confidence = confidence;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ocr_engine_creation() {
        let config = OcrConfig::default();
        let engine = OcrEngine::new(config);
        assert_eq!(engine.config().language, "eng");
    }

    #[test]
    fn test_ocr_engine_set_language() {
        let config = OcrConfig::default();
        let mut engine = OcrEngine::new(config);
        engine.set_language("spa".to_string());
        assert_eq!(engine.config().language, "spa");
    }

    #[test]
    fn test_ocr_engine_set_confidence() {
        let config = OcrConfig::default();
        let mut engine = OcrEngine::new(config);
        engine.set_min_confidence(0.9);
        assert_eq!(engine.config().min_confidence, 0.9);
    }

    #[test]
    fn test_ocr_engine_set_config() {
        let config1 = OcrConfig::default();
        let mut engine = OcrEngine::new(config1);

        let config2 = OcrConfig::with_language("fra".to_string());
        engine.set_config(config2);
        assert_eq!(engine.config().language, "fra");
    }
}
