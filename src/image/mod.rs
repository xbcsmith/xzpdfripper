//! Image extraction and processing module
//!
//! Provides data structures and utilities for extracting images from PDFs,
//! storing them to disk, and integrating references into Markdown output.

pub mod extractor;
pub mod processor;
pub mod storage;

pub use extractor::ImageExtractor;
pub use processor::ImageProcessor;
pub use storage::ImageStorage;

// Types declared in this module are already available as `pdfripper::image::...`,
// so no self re-export is needed here.

use crate::types::BoundingBox;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Image extraction result with metadata and binary data
///
/// # Examples
///
/// ```ignore
/// use pdfripper::image::{ExtractedImage, ImageDimensions, ImageFormat};
/// use pdfripper::types::BoundingBox;
///
/// let image = ExtractedImage {
///     id: "img-1".to_string(),
///     format: ImageFormat::Png,
///     data: vec![0u8; 10],
///     dimensions: ImageDimensions::new(640, 480),
///     position: BoundingBox::new(10.0, 20.0, 100.0, 80.0),
///     page_number: 1,
///     hash: "deadbeef".to_string(),
/// };
/// assert_eq!(image.page_number, 1);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedImage {
    /// Unique image identifier within the extraction process
    pub id: String,

    /// Image format (jpeg, png, gif)
    pub format: ImageFormat,

    /// Raw image bytes (encoded)
    pub data: Vec<u8>,

    /// Pixel dimensions of the image
    pub dimensions: ImageDimensions,

    /// Position on the page (in PDF points)
    pub position: BoundingBox,

    /// Page number where the image was found (1-indexed)
    pub page_number: u32,

    /// SHA-256 hash of image bytes for deduplication
    pub hash: String,
}

impl ExtractedImage {
    /// Creates a new ExtractedImage
    ///
    /// # Arguments
    ///
    /// * `id` - Unique identifier for the image
    /// * `format` - The image format
    /// * `data` - Encoded image bytes
    /// * `dimensions` - Image width/height in pixels
    /// * `position` - Position on the PDF page
    /// * `page_number` - 1-indexed page number
    /// * `hash` - SHA-256 hash of image data
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::image::{ExtractedImage, ImageDimensions, ImageFormat};
    /// use pdfripper::types::BoundingBox;
    ///
    /// let image = ExtractedImage::new(
    ///     "img-1".to_string(),
    ///     ImageFormat::Jpeg,
    ///     vec![1, 2, 3],
    ///     ImageDimensions::new(100, 80),
    ///     BoundingBox::new(0.0, 0.0, 50.0, 40.0),
    ///     2,
    ///     "hash".to_string(),
    /// );
    /// assert_eq!(image.page_number, 2);
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        format: ImageFormat,
        data: Vec<u8>,
        dimensions: ImageDimensions,
        position: BoundingBox,
        page_number: u32,
        hash: String,
    ) -> Self {
        ExtractedImage {
            id,
            format,
            data,
            dimensions,
            position,
            page_number,
            hash,
        }
    }
}

/// Image dimensions in pixels
///
/// # Examples
///
/// ```ignore
/// use pdfripper::image::ImageDimensions;
///
/// let dims = ImageDimensions::new(800, 600);
/// assert_eq!(dims.width, 800);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageDimensions {
    /// Image width in pixels
    pub width: u32,
    /// Image height in pixels
    pub height: u32,
}

impl ImageDimensions {
    /// Creates a new ImageDimensions
    ///
    /// # Arguments
    ///
    /// * `width` - Width in pixels
    /// * `height` - Height in pixels
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::image::ImageDimensions;
    ///
    /// let dims = ImageDimensions::new(320, 240);
    /// assert_eq!(dims.height, 240);
    /// ```
    pub fn new(width: u32, height: u32) -> Self {
        ImageDimensions { width, height }
    }

    /// Returns the pixel area (width * height)
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::image::ImageDimensions;
    ///
    /// let dims = ImageDimensions::new(10, 20);
    /// assert_eq!(dims.area(), 200);
    /// ```
    pub fn area(&self) -> u32 {
        self.width.saturating_mul(self.height)
    }
}

/// Supported image formats for extraction
///
/// # Examples
///
/// ```ignore
/// use pdfripper::image::ImageFormat;
///
/// let fmt = ImageFormat::Png;
/// assert_eq!(fmt.extension(), "png");
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    /// JPEG format
    Jpeg,
    /// PNG format
    #[default]
    Png,
    /// GIF format
    Gif,
}

impl ImageFormat {
    /// Returns the file extension for this format
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::image::ImageFormat;
    ///
    /// let ext = ImageFormat::Jpeg.extension();
    /// assert_eq!(ext, "jpg");
    /// ```
    pub fn extension(&self) -> &'static str {
        match self {
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Png => "png",
            ImageFormat::Gif => "gif",
        }
    }
}

/// Reference to a stored image for markdown or other outputs
///
/// # Examples
///
/// ```ignore
/// use pdfripper::image::ImageReference;
/// use std::path::PathBuf;
///
/// let reference = ImageReference {
///     path: PathBuf::from("images/p1_img1.png"),
///     alt_text: "Image from page 1".to_string(),
/// };
/// assert!(reference.path.ends_with("p1_img1.png"));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImageReference {
    /// Path to the stored image file
    pub path: PathBuf,
    /// Alt text to use in markdown references
    pub alt_text: String,
}
