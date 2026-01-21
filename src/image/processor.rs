//! Image format conversion utilities
//!
//! Provides helpers for converting image bytes and `DynamicImage` instances
//! between supported formats for storage and downstream processing.

use crate::error::{PdfRipperError, Result};
use crate::image::ImageFormat;
use ::image as image_crate;
use image_crate::{DynamicImage, ImageFormat as CrateImageFormat};
use std::io::Cursor;

/// Image conversion helper
///
/// # Examples
///
/// ```ignore
/// use image::{DynamicImage, ImageBuffer, Rgb};
/// use pdfripper::image::{ImageFormat, ImageProcessor};
///
/// let buffer = ImageBuffer::from_pixel(2, 2, Rgb([255, 0, 0]));
/// let image = DynamicImage::ImageRgb8(buffer);
/// let png = ImageProcessor::convert_dynamic_image(&image, ImageFormat::Png)?;
/// assert!(!png.is_empty());
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub struct ImageProcessor;

impl ImageProcessor {
    /// Converts a dynamic image into the requested format
    ///
    /// # Arguments
    ///
    /// * `image` - The decoded image to encode
    /// * `format` - Output format
    ///
    /// # Returns
    ///
    /// Encoded image bytes in the target format
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` if encoding fails
    pub fn convert_dynamic_image(image: &DynamicImage, format: ImageFormat) -> Result<Vec<u8>> {
        let mut buffer = Vec::new();
        let mut cursor = Cursor::new(&mut buffer);
        let target_format = to_crate_format(format)?;

        image
            .write_to(&mut cursor, target_format)
            .map_err(|e| PdfRipperError::ImageError(format!("Failed to encode image: {}", e)))?;

        Ok(buffer)
    }

    /// Converts encoded image bytes to a different format
    ///
    /// # Arguments
    ///
    /// * `data` - Encoded source image bytes
    /// * `source_format` - Format of the input bytes
    /// * `target_format` - Desired output format
    ///
    /// # Returns
    ///
    /// Encoded bytes in the target format
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` if decoding or encoding fails
    pub fn convert_bytes(
        data: &[u8],
        source_format: ImageFormat,
        target_format: ImageFormat,
    ) -> Result<Vec<u8>> {
        let input_format = to_crate_format(source_format)?;
        let decoded = image_crate::load_from_memory_with_format(data, input_format)
            .map_err(|e| PdfRipperError::ImageError(format!("Failed to decode image: {}", e)))?;

        Self::convert_dynamic_image(&decoded, target_format)
    }

    /// Normalizes an image to PNG format
    ///
    /// # Arguments
    ///
    /// * `image` - The decoded image to encode
    ///
    /// # Returns
    ///
    /// PNG encoded bytes
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` if encoding fails
    pub fn normalize_to_png(image: &DynamicImage) -> Result<Vec<u8>> {
        Self::convert_dynamic_image(image, ImageFormat::Png)
    }

    /// Returns the `image` crate format for the given `ImageFormat`
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` if format is unsupported by the
    /// encoder.
    pub fn to_crate_format(format: ImageFormat) -> Result<CrateImageFormat> {
        to_crate_format(format)
    }
}

fn to_crate_format(format: ImageFormat) -> Result<CrateImageFormat> {
    match format {
        ImageFormat::Jpeg => Ok(CrateImageFormat::Jpeg),
        ImageFormat::Png => Ok(CrateImageFormat::Png),
        ImageFormat::Gif => Ok(CrateImageFormat::Gif),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image_crate::{ImageBuffer, Rgb};

    #[test]
    fn test_convert_dynamic_image_to_png() {
        let buffer = ImageBuffer::from_pixel(2, 2, Rgb([255, 0, 0]));
        let image = DynamicImage::ImageRgb8(buffer);
        let png = ImageProcessor::convert_dynamic_image(&image, ImageFormat::Png)
            .expect("PNG conversion failed");
        assert!(!png.is_empty());
    }

    #[test]
    fn test_convert_dynamic_image_to_jpeg() {
        let buffer = ImageBuffer::from_pixel(2, 2, Rgb([0, 255, 0]));
        let image = DynamicImage::ImageRgb8(buffer);
        let jpeg = ImageProcessor::convert_dynamic_image(&image, ImageFormat::Jpeg)
            .expect("JPEG conversion failed");
        assert!(!jpeg.is_empty());
    }

    #[test]
    fn test_convert_dynamic_image_to_gif() {
        let buffer = ImageBuffer::from_pixel(2, 2, Rgb([0, 0, 255]));
        let image = DynamicImage::ImageRgb8(buffer);
        let gif = ImageProcessor::convert_dynamic_image(&image, ImageFormat::Gif)
            .expect("GIF conversion failed");
        assert!(!gif.is_empty());
    }

    #[test]
    fn test_convert_bytes_round_trip() {
        let buffer = ImageBuffer::from_pixel(2, 2, Rgb([125, 125, 125]));
        let image = DynamicImage::ImageRgb8(buffer);
        let png = ImageProcessor::convert_dynamic_image(&image, ImageFormat::Png)
            .expect("PNG conversion failed");

        let jpeg = ImageProcessor::convert_bytes(&png, ImageFormat::Png, ImageFormat::Jpeg)
            .expect("PNG to JPEG conversion failed");
        assert!(!jpeg.is_empty());
    }

    #[test]
    fn test_to_crate_format_mapping() {
        let png = ImageProcessor::to_crate_format(ImageFormat::Png).unwrap();
        assert_eq!(png, CrateImageFormat::Png);
    }
}
