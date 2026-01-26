//! Document categorization using Ollama AI models
//!
//! Provides functionality to categorize PDF documents using AI-powered analysis.

use crate::ai::client::{GenerateRequest, OllamaClient};
use crate::error::{PdfRipperError, Result};
use crate::types::PdfDocument;
use serde_json::Value;
use tracing::{debug, warn};

/// Document categorizer using Ollama
///
/// Analyzes documents and assigns categories based on their content.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::Categorizer;
/// use pdfripper::ai::OllamaClient;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let client = OllamaClient::new("http://localhost:11434".to_string());
///     let categorizer = Categorizer::new(client, "llama3".to_string());
///     // categorize documents...
///     Ok(())
/// }
/// ```
pub struct Categorizer {
    /// Ollama client for API communication
    client: OllamaClient,

    /// Model name to use for categorization
    model: String,
}

impl Categorizer {
    /// Creates a new Categorizer
    ///
    /// # Arguments
    ///
    /// * `client` - OllamaClient instance
    /// * `model` - Model name to use for categorization
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::{Categorizer, OllamaClient};
    ///
    /// let client = OllamaClient::new("http://localhost:11434".to_string());
    /// let categorizer = Categorizer::new(client, "llama3".to_string());
    /// ```
    pub fn new(client: OllamaClient, model: String) -> Self {
        Categorizer { client, model }
    }

    /// Categorizes a document
    ///
    /// Analyzes the document's metadata and content to assign a primary category,
    /// secondary categories, and a confidence score.
    ///
    /// # Arguments
    ///
    /// * `document` - The PDF document to categorize
    ///
    /// # Returns
    ///
    /// A DocumentCategory with primary category, secondary categories, and confidence
    ///
    /// # Errors
    ///
    /// Returns AiError if the categorization fails
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::Categorizer;
    /// use pdfripper::ai::OllamaClient;
    /// use pdfripper::PdfDocument;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = OllamaClient::new("http://localhost:11434".to_string());
    ///     let categorizer = Categorizer::new(client, "llama3".to_string());
    ///     let document = PdfDocument::new(Default::default(), vec![], "doc.pdf".into());
    ///     let category = categorizer.categorize(&document).await?;
    ///     println!("Category: {}", category.primary);
    ///     Ok(())
    /// }
    /// ```
    pub async fn categorize(&self, document: &PdfDocument) -> Result<super::DocumentCategory> {
        debug!("Categorizing document: {:?}", document.file_path);

        // Extract document features
        let title = document
            .metadata
            .title
            .as_deref()
            .unwrap_or("Unknown Title");
        let excerpt = self.extract_excerpt(document);
        let page_count = document.page_count();

        // Build prompt
        let prompt = self.build_categorization_prompt(title, &excerpt, page_count);

        // Call Ollama
        let request = GenerateRequest::new(self.model.clone(), prompt);

        let response = self.client.generate(request).await?;

        debug!("Received categorization response from Ollama");

        // Parse response
        self.parse_category_response(&response.response)
    }

    /// Extracts a text excerpt from the document
    ///
    /// Takes the first meaningful text from the document for analysis.
    fn extract_excerpt(&self, document: &PdfDocument) -> String {
        document
            .pages
            .iter()
            .take(3) // Look at first 3 pages
            .flat_map(|page| {
                page.text_blocks
                    .iter()
                    .take(10) // Take first 10 text blocks per page
                    .map(|block| block.content.clone())
            })
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(500) // Limit to 500 characters
            .collect()
    }

    /// Builds the categorization prompt
    fn build_categorization_prompt(&self, title: &str, excerpt: &str, page_count: u32) -> String {
        format!(
            "You are a document classifier. Analyze this document and provide categorization.\n\n\
             Document Title: {}\n\
             Page Count: {}\n\
             Content Excerpt: {}\n\n\
             Respond with JSON containing:\n\
             {{\n\
               \"primary\": \"primary category\",\n\
               \"secondary\": [\"category1\", \"category2\"],\n\
               \"confidence\": 0.95\n\
             }}\n\n\
             Respond ONLY with valid JSON, no additional text.",
            title, page_count, excerpt
        )
    }

    /// Parses the categorization response from Ollama
    fn parse_category_response(&self, response: &str) -> Result<super::DocumentCategory> {
        debug!("Parsing categorization response");

        // Try to extract JSON from the response
        let json_str = self.extract_json(response)?;

        let json: Value = serde_json::from_str(&json_str).map_err(|e| {
            warn!("Failed to parse JSON response: {}", e);
            PdfRipperError::AiError(format!("Invalid JSON in response: {}", e))
        })?;

        let primary = json
            .get("primary")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| {
                warn!("Missing 'primary' field in categorization response");
                PdfRipperError::AiError("Missing primary category in response".to_string())
            })?;

        let secondary = json
            .get("secondary")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let confidence = json
            .get("confidence")
            .and_then(|v| v.as_f64())
            .map(|f| f as f32)
            .unwrap_or(0.5)
            .clamp(0.0, 1.0);

        debug!(
            "Parsed category: {} with confidence: {}",
            primary, confidence
        );

        Ok(super::DocumentCategory::new(primary, secondary, confidence))
    }

    /// Extracts JSON from a response that may contain additional text
    fn extract_json(&self, response: &str) -> Result<String> {
        // Try to find JSON object in the response
        if let Some(start) = response.find('{') {
            if let Some(end) = response.rfind('}') {
                let json_str = &response[start..=end];
                return Ok(json_str.to_string());
            }
        }

        // If no JSON object found, return the whole response
        Ok(response.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DocumentMetadata;

    fn create_test_document() -> PdfDocument {
        let metadata = DocumentMetadata {
            title: Some("Test Document".to_string()),
            author: Some("Test Author".to_string()),
            page_count: 5,
            ..Default::default()
        };

        PdfDocument::new(metadata, vec![], "test.pdf".into())
    }

    #[test]
    fn test_categorizer_creation() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());
        assert_eq!(categorizer.model, "llama3");
    }

    #[test]
    fn test_extract_excerpt_empty_document() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());
        let doc = create_test_document();

        let excerpt = categorizer.extract_excerpt(&doc);
        assert!(excerpt.is_empty() || excerpt.len() <= 500);
    }

    #[test]
    fn test_build_categorization_prompt() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let prompt = categorizer.build_categorization_prompt("Test Title", "Test content", 10);

        assert!(prompt.contains("Test Title"));
        assert!(prompt.contains("10"));
        assert!(prompt.contains("Test content"));
        assert!(prompt.contains("JSON"));
    }

    #[test]
    fn test_extract_json_with_markdown_fence() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = r#"Here's the JSON:
```json
{"primary": "Technical", "secondary": [], "confidence": 0.95}
```"#;

        let json = categorizer.extract_json(response).unwrap();
        assert!(json.contains("Technical"));
    }

    #[test]
    fn test_extract_json_with_plain_json() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = r#"{"primary": "Technical", "secondary": [], "confidence": 0.95}"#;

        let json = categorizer.extract_json(response).unwrap();
        assert_eq!(json, response);
    }

    #[test]
    fn test_parse_valid_category_response() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response =
            r#"{"primary": "Technical", "secondary": ["API", "Software"], "confidence": 0.95}"#;

        let category = categorizer.parse_category_response(response).unwrap();
        assert_eq!(category.primary, "Technical");
        assert_eq!(category.secondary.len(), 2);
        assert_eq!(category.confidence, 0.95);
    }

    #[test]
    fn test_parse_response_with_extra_text() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = r#"Here is the categorization:
{"primary": "Technical", "secondary": ["API"], "confidence": 0.85}
This document is technical in nature."#;

        let category = categorizer.parse_category_response(response).unwrap();
        assert_eq!(category.primary, "Technical");
        assert_eq!(category.confidence, 0.85);
    }

    #[test]
    fn test_parse_response_missing_secondary() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = r#"{"primary": "Technical", "confidence": 0.75}"#;

        let category = categorizer.parse_category_response(response).unwrap();
        assert_eq!(category.primary, "Technical");
        assert_eq!(category.secondary.len(), 0);
        assert_eq!(category.confidence, 0.75);
    }

    #[test]
    fn test_parse_response_clamps_confidence() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = r#"{"primary": "Technical", "secondary": [], "confidence": 1.5}"#;

        let category = categorizer.parse_category_response(response).unwrap();
        assert_eq!(category.confidence, 1.0);
    }

    #[test]
    fn test_parse_response_invalid_json() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = "This is not JSON";
        let result = categorizer.parse_category_response(response);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_response_missing_primary() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let categorizer = Categorizer::new(client, "llama3".to_string());

        let response = r#"{"secondary": [], "confidence": 0.95}"#;

        let result = categorizer.parse_category_response(response);
        assert!(result.is_err());
    }
}
