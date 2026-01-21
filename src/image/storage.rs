//! Image storage and deduplication utilities
//!
//! Persists extracted images to disk with configurable naming patterns and
//! optional deduplication based on SHA-256 hashes.

use crate::error::{PdfRipperError, Result};
use crate::image::{ExtractedImage, ImageReference};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Stores extracted images on disk with optional deduplication
///
/// # Examples
///
/// ```ignore
/// use pdfripper::image::{ExtractedImage, ImageDimensions, ImageFormat, ImageStorage};
/// use pdfripper::types::BoundingBox;
/// use std::path::PathBuf;
///
/// let mut storage = ImageStorage::new(PathBuf::from("images"), "{page}_{id}".to_string());
/// let image = ExtractedImage::new(
///     "img1".to_string(),
///     ImageFormat::Png,
///     vec![0u8; 10],
///     ImageDimensions::new(10, 10),
///     BoundingBox::new(0.0, 0.0, 10.0, 10.0),
///     1,
///     "hash".to_string(),
/// );
/// let reference = storage.save(&image, true)?;
/// assert!(reference.path.ends_with("1_img1.png"));
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub struct ImageStorage {
    /// Output directory for image files
    output_dir: PathBuf,
    /// Filename pattern template
    naming_pattern: String,
    /// Track hashes for deduplication
    seen_hashes: HashSet<String>,
    /// Track hash to path for deduplication references
    hash_index: HashMap<String, PathBuf>,
}

impl ImageStorage {
    /// Creates a new ImageStorage instance
    ///
    /// # Arguments
    ///
    /// * `output_dir` - Directory to write images to
    /// * `naming_pattern` - Filename template (supports {page}, {id}, {hash})
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::image::ImageStorage;
    /// use std::path::PathBuf;
    ///
    /// let storage = ImageStorage::new(PathBuf::from("images"), "{page}_{id}".to_string());
    /// assert!(storage.output_dir().ends_with("images"));
    /// ```
    pub fn new(output_dir: PathBuf, naming_pattern: String) -> Self {
        ImageStorage {
            output_dir,
            naming_pattern,
            seen_hashes: HashSet::new(),
            hash_index: HashMap::new(),
        }
    }

    /// Returns the configured output directory
    pub fn output_dir(&self) -> &Path {
        &self.output_dir
    }

    /// Saves an extracted image to disk
    ///
    /// # Arguments
    ///
    /// * `image` - The extracted image to store
    /// * `deduplicate` - When true, identical hashes reuse existing files
    ///
    /// # Returns
    ///
    /// An ImageReference pointing to the stored image
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` if file operations fail
    pub fn save(&mut self, image: &ExtractedImage, deduplicate: bool) -> Result<ImageReference> {
        if deduplicate {
            if let Some(existing) = self.find_existing(&image.hash) {
                return Ok(existing);
            }
        }

        std::fs::create_dir_all(&self.output_dir).map_err(|e| {
            PdfRipperError::ImageError(format!("Failed to create image output directory: {}", e))
        })?;

        let filename = self.generate_filename(image);
        let path = self.output_dir.join(&filename);

        std::fs::write(&path, &image.data).map_err(|e| {
            PdfRipperError::ImageError(format!("Failed to write image file: {}", e))
        })?;

        if deduplicate {
            self.seen_hashes.insert(image.hash.clone());
            self.hash_index.insert(image.hash.clone(), path.clone());
        }

        Ok(ImageReference {
            path,
            alt_text: format!("Image from page {}", image.page_number),
        })
    }

    /// Generates a filename for an extracted image
    ///
    /// Pattern tokens:
    /// - `{page}`: page number
    /// - `{id}`: image id
    /// - `{hash}`: image hash
    ///
    /// If the pattern does not include `{hash}`, a short hash suffix is appended
    /// to reduce collisions.
    pub fn generate_filename(&self, image: &ExtractedImage) -> String {
        let mut name = self
            .naming_pattern
            .replace("{page}", &image.page_number.to_string())
            .replace("{id}", &sanitize_filename(&image.id))
            .replace("{hash}", &image.hash);

        if !self.naming_pattern.contains("{hash}") {
            let short = &image.hash.chars().take(8).collect::<String>();
            name.push('_');
            name.push_str(short);
        }

        name.push('.');
        name.push_str(image.format.extension());

        name
    }

    fn find_existing(&self, hash: &str) -> Option<ImageReference> {
        let path = self.hash_index.get(hash)?;
        Some(ImageReference {
            path: path.clone(),
            alt_text: "Duplicate image".to_string(),
        })
    }
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image::{ExtractedImage, ImageDimensions, ImageFormat};
    use crate::types::BoundingBox;

    fn make_image(hash: &str, format: ImageFormat) -> ExtractedImage {
        ExtractedImage::new(
            "img1".to_string(),
            format,
            vec![1, 2, 3, 4],
            ImageDimensions::new(2, 2),
            BoundingBox::new(0.0, 0.0, 2.0, 2.0),
            1,
            hash.to_string(),
        )
    }

    #[test]
    fn test_generate_filename_replaces_tokens() {
        let storage = ImageStorage::new(PathBuf::from("images"), "{page}_{id}".to_string());
        let image = make_image("abcd1234", ImageFormat::Png);
        let filename = storage.generate_filename(&image);
        assert!(filename.starts_with("1_img1_"));
        assert!(filename.ends_with(".png"));
    }

    #[test]
    fn test_generate_filename_with_hash_token() {
        let storage = ImageStorage::new(PathBuf::from("images"), "{page}_{hash}".to_string());
        let image = make_image("abcd1234ef", ImageFormat::Jpeg);
        let filename = storage.generate_filename(&image);
        assert!(filename.contains("abcd1234ef"));
        assert!(filename.ends_with(".jpg"));
    }

    #[test]
    fn test_sanitize_filename_replaces_invalid_chars() {
        let sanitized = sanitize_filename("bad/name:here");
        assert!(!sanitized.contains('/'));
        assert!(!sanitized.contains(':'));
    }

    #[test]
    fn test_save_deduplicate_returns_existing() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let mut storage = ImageStorage::new(temp_dir.path().to_path_buf(), "{id}".to_string());

        let image = make_image("hash1", ImageFormat::Png);
        let first = storage.save(&image, true).expect("save first");
        let second = storage.save(&image, true).expect("save second");

        assert_eq!(first.path, second.path);
    }

    #[test]
    fn test_save_writes_file() {
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let mut storage = ImageStorage::new(temp_dir.path().to_path_buf(), "{id}".to_string());

        let image = make_image("hash2", ImageFormat::Gif);
        let reference = storage.save(&image, false).expect("save");

        assert!(reference.path.exists());
    }
}
