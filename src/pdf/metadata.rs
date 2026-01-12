//! Metadata extraction from PDF documents
//!
//! Extracts document metadata such as title, author, creation date, etc.

use crate::types::DocumentMetadata;
use std::collections::BTreeMap;
use tracing::debug;

/// Extracts metadata from PDF documents
///
/// # Examples
///
/// ```ignore
/// use pdfripper::pdf::MetadataExtractor;
///
/// let metadata = MetadataExtractor::extract(&document);
/// println!("Title: {:?}", metadata.title);
/// ```
pub struct MetadataExtractor;

impl MetadataExtractor {
    /// Extracts metadata from a PDF document
    ///
    /// # Arguments
    ///
    /// * `document` - The lopdf Document
    ///
    /// # Returns
    ///
    /// Returns a DocumentMetadata structure with extracted information
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::pdf::MetadataExtractor;
    ///
    /// let metadata = MetadataExtractor::extract(&pdf_document);
    /// assert!(metadata.page_count > 0);
    /// ```
    pub fn extract(document: &lopdf::Document) -> DocumentMetadata {
        let mut metadata = DocumentMetadata::default();

        // Try to extract page count
        let pages: BTreeMap<u32, (u32, u16)> = document.get_pages();
        metadata.page_count = pages.len() as u32;
        debug!("Extracted page count: {}", metadata.page_count);

        // Note: Full metadata extraction from PDF info dictionaries
        // requires more sophisticated lopdf API usage and will be
        // enhanced in future phases

        debug!("Metadata extraction complete");
        metadata
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_extractor_creation() {
        let _extractor = MetadataExtractor;
    }

    #[test]
    fn test_document_metadata_default() {
        let metadata = DocumentMetadata::default();
        assert_eq!(metadata.page_count, 0);
        assert_eq!(metadata.title, None);
        assert_eq!(metadata.author, None);
    }
}
