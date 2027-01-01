//! PDF image extraction utilities
//!
//! Extracts image XObjects from PDF pages using lopdf, converts supported
//! formats into usable bytes, and calculates hashes for deduplication.

use crate::error::{PdfRipperError, Result};
use crate::image::{ExtractedImage, ImageDimensions, ImageFormat};
use crate::types::BoundingBox;
use ::image as image_crate;
use image_crate::{DynamicImage, ImageBuffer, Luma, Rgb};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream};
use sha2::{Digest, Sha256};
use std::io::Cursor;
use std::path::Path;
use tracing::warn;

/// Extracts images from PDF pages
///
/// Scans page resources for image XObjects, extracts image data, and returns
/// normalized image payloads with hashes for deduplication.
///
/// # Examples
///
/// ```ignore
/// use lopdf::Document;
/// use pdfripper::image::ImageExtractor;
///
/// let doc = Document::load("input.pdf")?;
/// let pages = doc.get_pages();
/// for (page_number, page_id) in pages.into_iter().enumerate() {
///     let images = ImageExtractor::extract_from_page(&doc, page_id, page_number as u32 + 1)?;
///     println!("Found {} images", images.len());
/// }
/// # Ok::<(), pdfripper::PdfRipperError>(())
/// ```
pub struct ImageExtractor;

impl ImageExtractor {
    /// Extracts images from a PDF page
    ///
    /// # Arguments
    ///
    /// * `document` - lopdf document reference
    /// * `page_id` - Page object id
    /// * `page_number` - 1-indexed page number
    ///
    /// Returns
    ///
    /// A vector of extracted images. Images that fail to extract are logged
    /// as warnings and skipped, so the extraction continues with remaining
    /// images.
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` only if critical errors occur
    /// (e.g., unable to access page resources). Individual image extraction
    /// failures are logged and skipped.
    pub fn extract_from_page(
        document: &Document,
        page_id: ObjectId,
        page_number: u32,
    ) -> Result<Vec<ExtractedImage>> {
        let mut images = Vec::new();

        let (resource_dict, resource_ids) = document.get_page_resources(page_id);
        let mut resources = Vec::new();

        if let Some(dict) = resource_dict {
            resources.push(dict);
        }

        for resource_id in resource_ids {
            if let Ok(dict) = document.get_dictionary(resource_id) {
                resources.push(dict);
            }
        }

        for resource in resources {
            let xobject = match resource.get(b"XObject") {
                Ok(obj) => obj,
                Err(_) => continue,
            };

            let xobject_dict = match xobject {
                Object::Dictionary(dict) => Some(dict),
                Object::Reference(obj_id) => document.get_dictionary(*obj_id).ok(),
                _ => None,
            };

            let Some(xobject_dict) = xobject_dict else {
                continue;
            };

            for (name, obj) in xobject_dict.iter() {
                let stream = match obj {
                    Object::Stream(stream) => Some(stream),
                    Object::Reference(obj_id) => document
                        .get_object(*obj_id)
                        .ok()
                        .and_then(|o| o.as_stream().ok()),
                    _ => None,
                };

                let Some(stream) = stream else {
                    continue;
                };

                if !is_image_stream(stream) {
                    continue;
                }

                // Extract image but log and skip on error instead of failing entirely
                match extract_image_from_stream(stream, page_number, name) {
                    Ok(image) => {
                        images.push(image);
                    }
                    Err(e) => {
                        warn!(
                            page = page_number,
                            image_name = String::from_utf8_lossy(name).to_string(),
                            error = %e,
                            "Failed to extract image from page, skipping"
                        );
                    }
                }
            }
        }

        Ok(images)
    }

    fn extract_from_document(document: &Document) -> Result<Vec<ExtractedImage>> {
        let mut images = Vec::new();

        for (page_number, page_id) in document.get_pages() {
            let page_images = Self::extract_from_page(document, page_id, page_number)?;
            images.extend(page_images);
        }

        Ok(images)
    }

    /// Loads a PDF from disk and extracts images from all pages
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the PDF file
    ///
    /// # Returns
    ///
    /// Returns all extracted images from the document. Pages with image
    /// extraction errors are logged as warnings and those images are skipped.
    ///
    /// # Errors
    ///
    /// Returns `PdfRipperError::ImageError` if the PDF cannot be loaded
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::image::ImageExtractor;
    /// use std::path::Path;
    ///
    /// let images = ImageExtractor::extract_from_path(Path::new("input.pdf"))?;
    /// println!("Extracted {} images", images.len());
    /// # Ok::<(), pdfripper::PdfRipperError>(())
    /// ```
    pub fn extract_from_path(path: &Path) -> Result<Vec<ExtractedImage>> {
        let document = Document::load(path).map_err(|e| {
            PdfRipperError::ImageError(format!("Failed to load PDF for image extraction: {}", e))
        })?;

        Self::extract_from_document(&document)
    }
}

fn is_image_stream(stream: &Stream) -> bool {
    stream
        .dict
        .get(b"Subtype")
        .and_then(Object::as_name)
        .map(|name| name == b"Image")
        .unwrap_or(false)
}

fn extract_image_from_stream(
    stream: &Stream,
    page_number: u32,
    name: &[u8],
) -> Result<ExtractedImage> {
    let width = read_u32(&stream.dict, b"Width")?;
    let height = read_u32(&stream.dict, b"Height")?;
    let dimensions = ImageDimensions::new(width, height);

    let filter = first_filter_name(&stream.dict);
    let format = detect_format(filter.as_deref())?;
    let is_raw = filter.is_none();

    let data = match format {
        ImageFormat::Jpeg => stream.content.clone(),
        ImageFormat::Png => decode_to_png(stream, width, height, is_raw)?,
        ImageFormat::Gif => decode_to_gif(stream, width, height)?,
    };

    let hash = calculate_hash(&data);
    let id = format!("p{}_{}", page_number, String::from_utf8_lossy(name));

    Ok(ExtractedImage::new(
        id,
        format,
        data,
        dimensions,
        BoundingBox::new(0.0, 0.0, width as f32, height as f32),
        page_number,
        hash,
    ))
}

fn read_u32(dict: &Dictionary, key: &[u8]) -> Result<u32> {
    dict.get(key)
        .and_then(Object::as_i64)
        .map(|v| v.max(0) as u32)
        .map_err(|_| {
            PdfRipperError::ImageError(format!(
                "Missing or invalid image attribute: {}",
                String::from_utf8_lossy(key)
            ))
        })
}

fn read_bits_per_component(dict: &Dictionary) -> Result<u8> {
    match dict.get(b"BitsPerComponent") {
        Ok(value) => value
            .as_i64()
            .map(|v| v.max(0) as u8)
            .map_err(|_| PdfRipperError::ImageError("Invalid BitsPerComponent value".to_string())),
        Err(_) => Ok(8),
    }
}

fn first_filter_name(dict: &Dictionary) -> Option<Vec<u8>> {
    match dict.get(b"Filter") {
        Ok(Object::Name(name)) => Some(name.clone()),
        Ok(Object::Array(filters)) => filters
            .iter()
            .find_map(|obj| obj.as_name().ok().map(|n| n.to_vec())),
        _ => None,
    }
}

fn detect_format(filter: Option<&[u8]>) -> Result<ImageFormat> {
    match filter {
        Some(b"DCTDecode") => Ok(ImageFormat::Jpeg),
        Some(b"JPXDecode") => Err(PdfRipperError::ImageError(
            "Unsupported image filter: JPXDecode".to_string(),
        )),
        Some(b"ASCII85Decode") => Ok(ImageFormat::Png),
        Some(b"ASCIIHexDecode") => Ok(ImageFormat::Png),
        Some(b"FlateDecode") => Ok(ImageFormat::Png),
        Some(b"RunLengthDecode") => Ok(ImageFormat::Png),
        Some(b"LZWDecode") => Ok(ImageFormat::Gif),
        Some(name) => Err(PdfRipperError::ImageError(format!(
            "Unsupported image filter: {}",
            String::from_utf8_lossy(name)
        ))),
        None => Ok(ImageFormat::Png),
    }
}

fn decode_to_png(stream: &Stream, width: u32, height: u32, use_raw: bool) -> Result<Vec<u8>> {
    let raw = if use_raw {
        stream.content.clone()
    } else {
        stream.decompressed_content().map_err(|e| {
            PdfRipperError::ImageError(format!("Failed to decompress image stream: {}", e))
        })?
    };

    let bits_per_component = read_bits_per_component(&stream.dict)?;
    if bits_per_component != 8 {
        return Err(PdfRipperError::ImageError(format!(
            "Unsupported BitsPerComponent: {}",
            bits_per_component
        )));
    }

    let color_space = read_color_space(&stream.dict)?;
    let image = build_image(raw, width, height, &color_space)?;
    encode_image(image, image_crate::ImageFormat::Png)
}

fn decode_to_gif(stream: &Stream, width: u32, height: u32) -> Result<Vec<u8>> {
    let raw = stream.decompressed_content().map_err(|e| {
        PdfRipperError::ImageError(format!("Failed to decompress image stream: {}", e))
    })?;

    let bits_per_component = read_bits_per_component(&stream.dict)?;
    if bits_per_component != 8 {
        return Err(PdfRipperError::ImageError(format!(
            "Unsupported BitsPerComponent: {}",
            bits_per_component
        )));
    }

    let color_space = read_color_space(&stream.dict)?;
    let image = build_image(raw, width, height, &color_space)?;
    encode_image(image, image_crate::ImageFormat::Gif)
}

fn read_color_space(dict: &Dictionary) -> Result<Vec<u8>> {
    match dict.get(b"ColorSpace") {
        Ok(Object::Name(name)) => Ok(name.to_vec()),
        Ok(Object::Array(arr)) => arr
            .iter()
            .find_map(|obj| obj.as_name().ok().map(|n| n.to_vec()))
            .ok_or_else(|| PdfRipperError::ImageError("Unsupported ColorSpace array".to_string())),
        _ => Err(PdfRipperError::ImageError(
            "Missing or unsupported ColorSpace".to_string(),
        )),
    }
}

fn build_image(raw: Vec<u8>, width: u32, height: u32, color_space: &[u8]) -> Result<DynamicImage> {
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(channel_count(color_space)?);

    if raw.len() != expected {
        return Err(PdfRipperError::ImageError(format!(
            "Unexpected image data length: got {}, expected {}",
            raw.len(),
            expected
        )));
    }

    match color_space {
        b"DeviceGray" => {
            let buffer =
                ImageBuffer::<Luma<u8>, _>::from_raw(width, height, raw).ok_or_else(|| {
                    PdfRipperError::ImageError("Failed to build grayscale image".to_string())
                })?;
            Ok(DynamicImage::ImageLuma8(buffer))
        }
        b"DeviceRGB" => {
            let buffer =
                ImageBuffer::<Rgb<u8>, _>::from_raw(width, height, raw).ok_or_else(|| {
                    PdfRipperError::ImageError("Failed to build RGB image".to_string())
                })?;
            Ok(DynamicImage::ImageRgb8(buffer))
        }
        b"DeviceCMYK" => {
            let rgb = convert_cmyk_to_rgb(raw);
            let buffer =
                ImageBuffer::<Rgb<u8>, _>::from_raw(width, height, rgb).ok_or_else(|| {
                    PdfRipperError::ImageError("Failed to build CMYK image".to_string())
                })?;
            Ok(DynamicImage::ImageRgb8(buffer))
        }
        _ => Err(PdfRipperError::ImageError(format!(
            "Unsupported ColorSpace: {}",
            String::from_utf8_lossy(color_space)
        ))),
    }
}

fn channel_count(color_space: &[u8]) -> Result<usize> {
    match color_space {
        b"DeviceGray" => Ok(1),
        b"DeviceRGB" => Ok(3),
        b"DeviceCMYK" => Ok(4),
        _ => Err(PdfRipperError::ImageError(format!(
            "Unsupported ColorSpace: {}",
            String::from_utf8_lossy(color_space)
        ))),
    }
}

#[allow(clippy::chunks_exact_to_as_chunks)]
fn convert_cmyk_to_rgb(raw: Vec<u8>) -> Vec<u8> {
    raw.chunks_exact(4)
        .flat_map(|chunk| {
            let c = chunk[0] as u16;
            let m = chunk[1] as u16;
            let y = chunk[2] as u16;
            let k = chunk[3] as u16;

            let r = 255u16.saturating_sub(c + k).min(255) as u8;
            let g = 255u16.saturating_sub(m + k).min(255) as u8;
            let b = 255u16.saturating_sub(y + k).min(255) as u8;

            [r, g, b]
        })
        .collect()
}

fn encode_image(image: DynamicImage, format: image_crate::ImageFormat) -> Result<Vec<u8>> {
    let mut encoded = Vec::new();
    let mut cursor = Cursor::new(&mut encoded);

    image
        .write_to(&mut cursor, format)
        .map_err(|e| PdfRipperError::ImageError(format!("Failed to encode image: {}", e)))?;

    Ok(encoded)
}

fn calculate_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::Dictionary;
    use std::path::Path;

    #[test]
    fn test_extract_from_path_nonexistent() {
        let result = ImageExtractor::extract_from_path(Path::new("/nonexistent/file.pdf"));
        assert!(result.is_err());
    }

    #[test]
    fn test_calculate_hash_is_stable() {
        let first = calculate_hash(b"abc");
        let second = calculate_hash(b"abc");
        assert_eq!(first, second);
    }

    #[test]
    fn test_detect_format_dctdecode() {
        let format = detect_format(Some(b"DCTDecode")).unwrap();
        assert_eq!(format, ImageFormat::Jpeg);
    }

    #[test]
    fn test_detect_format_unknown() {
        let result = detect_format(Some(b"UnknownDecode"));
        assert!(result.is_err());
    }

    #[test]
    fn test_detect_format_none_defaults_to_png() {
        let format = detect_format(None).unwrap();
        assert_eq!(format, ImageFormat::Png);
    }

    #[test]
    fn test_detect_format_runlengthdecode() {
        let format = detect_format(Some(b"RunLengthDecode")).unwrap();
        assert_eq!(format, ImageFormat::Png);
    }

    #[test]
    fn test_detect_format_asciihexdecode() {
        let format = detect_format(Some(b"ASCIIHexDecode")).unwrap();
        assert_eq!(format, ImageFormat::Png);
    }

    #[test]
    fn test_read_bits_per_component_default_is_eight() {
        let dict = Dictionary::new();
        let bits = read_bits_per_component(&dict).unwrap();
        assert_eq!(bits, 8);
    }

    #[test]
    fn test_read_bits_per_component_invalid() {
        let mut dict = Dictionary::new();
        dict.set("BitsPerComponent", Object::Name(b"bad".to_vec()));
        let result = read_bits_per_component(&dict);
        assert!(result.is_err());
    }

    #[test]
    fn test_first_filter_name_with_array() {
        let mut dict = Dictionary::new();
        dict.set(
            "Filter",
            Object::Array(vec![Object::Name(b"FlateDecode".to_vec())]),
        );
        let filter = first_filter_name(&dict).unwrap();
        assert_eq!(filter, b"FlateDecode".to_vec());
    }

    #[test]
    fn test_read_color_space_device_rgb() {
        let mut dict = Dictionary::new();
        dict.set("ColorSpace", Object::Name(b"DeviceRGB".to_vec()));
        let cs = read_color_space(&dict).unwrap();
        assert_eq!(cs, b"DeviceRGB".to_vec());
    }

    #[test]
    fn test_build_image_invalid_length() {
        let result = build_image(vec![1, 2, 3], 2, 2, b"DeviceRGB");
        assert!(result.is_err());
    }

    #[test]
    fn test_convert_cmyk_to_rgb_output_length() {
        let raw = vec![0, 0, 0, 0, 0, 0, 0, 255];
        let rgb = convert_cmyk_to_rgb(raw);
        assert_eq!(rgb.len(), 6);
    }

    #[test]
    fn test_extract_image_from_stream_jpeg_uses_content() {
        let mut dict = Dictionary::new();
        dict.set("Width", 2);
        dict.set("Height", 1);
        dict.set("Filter", Object::Name(b"DCTDecode".to_vec()));
        let stream = Stream::new(dict, vec![1, 2, 3, 4]);

        let image = extract_image_from_stream(&stream, 1, b"Im1").unwrap();
        assert_eq!(image.format, ImageFormat::Jpeg);
        assert_eq!(image.data, vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_is_image_stream_true() {
        let mut dict = Dictionary::new();
        dict.set("Subtype", Object::Name(b"Image".to_vec()));
        let stream = Stream::new(dict, vec![]);
        assert!(is_image_stream(&stream));
    }

    #[test]
    fn test_is_image_stream_false() {
        let dict = Dictionary::new();
        let stream = Stream::new(dict, vec![]);
        assert!(!is_image_stream(&stream));
    }
}
