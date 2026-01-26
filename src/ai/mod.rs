//! AI and Ollama integration module
//!
//! Provides document categorization, image analysis, and other AI-powered
//! features using Ollama models.

pub mod categorizer;
pub mod client;
pub mod vision;

pub use categorizer::Categorizer;
pub use client::{GenerateRequest, GenerateResponse, OllamaClient};
pub use vision::VisionAnalyzer;

use serde::{Deserialize, Serialize};

/// Category information for a document
///
/// Contains the primary category, related secondary categories, and
/// a confidence score for the categorization.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::DocumentCategory;
///
/// let category = DocumentCategory {
///     primary: "Technical Documentation".to_string(),
///     secondary: vec!["Software".to_string(), "API".to_string()],
///     confidence: 0.95,
/// };
/// assert_eq!(category.primary, "Technical Documentation");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentCategory {
    /// Primary document category
    pub primary: String,

    /// Secondary categories or tags
    pub secondary: Vec<String>,

    /// Confidence score (0.0 to 1.0)
    pub confidence: f32,
}

impl DocumentCategory {
    /// Creates a new DocumentCategory
    pub fn new(primary: String, secondary: Vec<String>, confidence: f32) -> Self {
        DocumentCategory {
            primary,
            secondary,
            confidence,
        }
    }

    /// Validates the confidence score is in valid range
    pub fn is_valid(&self) -> bool {
        self.confidence >= 0.0 && self.confidence <= 1.0 && !self.primary.is_empty()
    }
}

/// Analysis results for an image
///
/// Contains structured information extracted from an image using
/// vision AI models.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::ImageAnalysis;
///
/// let analysis = ImageAnalysis {
///     description: "A bar chart showing sales data".to_string(),
///     detected_objects: vec!["chart".to_string(), "axis".to_string()],
///     text_content: Some("Q1 2024".to_string()),
/// };
/// assert!(!analysis.description.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageAnalysis {
    /// Detailed description of the image
    pub description: String,

    /// Detected objects or elements in the image
    pub detected_objects: Vec<String>,

    /// Text content extracted from the image (if any)
    pub text_content: Option<String>,
}

impl ImageAnalysis {
    /// Creates a new ImageAnalysis
    pub fn new(
        description: String,
        detected_objects: Vec<String>,
        text_content: Option<String>,
    ) -> Self {
        ImageAnalysis {
            description,
            detected_objects,
            text_content,
        }
    }
}

/// Configuration for AI features
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::AiConfig;
///
/// let config = AiConfig::default();
/// assert!(!config.enabled);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    /// Enable AI features
    #[serde(default)]
    pub enabled: bool,

    /// Ollama server URL
    #[serde(default = "default_ollama_url")]
    pub ollama_url: String,

    /// Text generation model name
    #[serde(default = "default_text_model")]
    pub text_model: String,

    /// Vision model name for image analysis
    #[serde(default = "default_vision_model")]
    pub vision_model: String,

    /// Enable document categorization
    #[serde(default)]
    pub categorize: bool,

    /// Enable image analysis with vision model
    #[serde(default)]
    pub analyze_images: bool,
}

/// Default Ollama URL
fn default_ollama_url() -> String {
    "http://localhost:11434".to_string()
}

/// Default text generation model
fn default_text_model() -> String {
    "llama3".to_string()
}

/// Default vision model for image analysis
fn default_vision_model() -> String {
    "llama3.2-vision".to_string()
}

impl Default for AiConfig {
    fn default() -> Self {
        AiConfig {
            enabled: false,
            ollama_url: default_ollama_url(),
            text_model: default_text_model(),
            vision_model: default_vision_model(),
            categorize: false,
            analyze_images: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_config_default() {
        let config = AiConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.ollama_url, "http://localhost:11434");
        assert_eq!(config.text_model, "llama3");
        assert_eq!(config.vision_model, "llama3.2-vision");
    }

    #[test]
    fn test_ai_config_disabled_by_default() {
        let config = AiConfig::default();
        assert!(!config.categorize);
        assert!(!config.analyze_images);
    }

    #[test]
    fn test_document_category_creation() {
        let category =
            DocumentCategory::new("Technical".to_string(), vec!["API".to_string()], 0.95);
        assert_eq!(category.primary, "Technical");
        assert_eq!(category.confidence, 0.95);
    }

    #[test]
    fn test_document_category_valid() {
        let category = DocumentCategory::new("Tech".to_string(), vec![], 0.5);
        assert!(category.is_valid());
    }

    #[test]
    fn test_document_category_invalid_confidence() {
        let mut category = DocumentCategory::new("Tech".to_string(), vec![], 0.5);
        category.confidence = 1.5;
        assert!(!category.is_valid());
    }

    #[test]
    fn test_document_category_invalid_empty_primary() {
        let category = DocumentCategory::new(String::new(), vec![], 0.5);
        assert!(!category.is_valid());
    }

    #[test]
    fn test_image_analysis_creation() {
        let analysis = ImageAnalysis::new(
            "A chart".to_string(),
            vec!["chart".to_string()],
            Some("Data".to_string()),
        );
        assert_eq!(analysis.description, "A chart");
        assert_eq!(analysis.detected_objects.len(), 1);
        assert!(analysis.text_content.is_some());
    }

    #[test]
    fn test_image_analysis_no_text() {
        let analysis = ImageAnalysis::new("An image".to_string(), vec![], None);
        assert!(analysis.text_content.is_none());
    }
}
