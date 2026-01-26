//! Image analysis using Ollama vision models
//!
//! Provides functionality to analyze images using vision-capable AI models
//! for object detection, description, and text extraction.

use crate::ai::client::{GenerateRequest, OllamaClient};
use crate::error::{PdfRipperError, Result};
use crate::image::ExtractedImage;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use tracing::{debug, warn};

/// Analyzes images using Ollama vision models
///
/// Provides detailed analysis of extracted images including descriptions,
/// detected objects, and text content.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::VisionAnalyzer;
/// use pdfripper::ai::OllamaClient;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let client = OllamaClient::new("http://localhost:11434".to_string());
///     let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());
///     Ok(())
/// }
/// ```
pub struct VisionAnalyzer {
    /// Ollama client for API communication
    client: OllamaClient,

    /// Vision model name to use for analysis
    model: String,
}

impl VisionAnalyzer {
    /// Creates a new VisionAnalyzer
    ///
    /// # Arguments
    ///
    /// * `client` - OllamaClient instance
    /// * `model` - Vision model name (e.g., "llama3.2-vision")
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::{VisionAnalyzer, OllamaClient};
    ///
    /// let client = OllamaClient::new("http://localhost:11434".to_string());
    /// let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());
    /// ```
    pub fn new(client: OllamaClient, model: String) -> Self {
        debug!("Created new VisionAnalyzer with model: {}", model);
        VisionAnalyzer { client, model }
    }

    /// Analyzes an extracted image
    ///
    /// Provides detailed analysis including description, detected objects,
    /// and extracted text content.
    ///
    /// # Arguments
    ///
    /// * `image` - The extracted image to analyze
    ///
    /// # Returns
    ///
    /// An ImageAnalysis with description, detected objects, and text content
    ///
    /// # Errors
    ///
    /// Returns AiError if the analysis fails or the response cannot be parsed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::VisionAnalyzer;
    /// use pdfripper::ai::OllamaClient;
    /// use pdfripper::image::ExtractedImage;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = OllamaClient::new("http://localhost:11434".to_string());
    ///     let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());
    ///     // Assuming you have an ExtractedImage:
    ///     // let analysis = analyzer.analyze_image(&image).await?;
    ///     // println!("Description: {}", analysis.description);
    ///     Ok(())
    /// }
    /// ```
    pub async fn analyze_image(&self, image: &ExtractedImage) -> Result<super::ImageAnalysis> {
        debug!("Analyzing image: {}", image.id);

        // Encode image to base64
        let encoded = STANDARD.encode(&image.data);

        // Build the analysis prompt
        let prompt = self.build_analysis_prompt(&image.id);

        // Create request with image
        let request = GenerateRequest::new(self.model.clone(), prompt).with_images(vec![encoded]);

        // Call Ollama with vision model
        let response = self.client.generate(request).await?;

        debug!("Received vision analysis response from Ollama");

        // Parse response
        self.parse_vision_response(&response.response)
    }

    /// Builds the image analysis prompt
    fn build_analysis_prompt(&self, image_id: &str) -> String {
        format!(
            "Analyze this image and provide a detailed analysis.\n\n\
             Image ID: {}\n\n\
             Respond with JSON containing:\n\
             {{\n\
               \"description\": \"Detailed description of the image\",\n\
               \"detected_objects\": [\"object1\", \"object2\"],\n\
               \"text_content\": \"Any visible text in the image or null\"\n\
             }}\n\n\
             Be thorough and accurate. Respond ONLY with valid JSON, no additional text.",
            image_id
        )
    }

    /// Parses the vision analysis response from Ollama
    fn parse_vision_response(&self, response: &str) -> Result<super::ImageAnalysis> {
        debug!("Parsing vision analysis response");

        // Try to extract JSON from the response
        let json_str = self.extract_json(response)?;

        let json: Value = serde_json::from_str(&json_str).map_err(|e| {
            warn!("Failed to parse JSON response: {}", e);
            PdfRipperError::AiError(format!("Invalid JSON in vision response: {}", e))
        })?;

        let description = json
            .get("description")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .ok_or_else(|| {
                warn!("Missing 'description' field in vision response");
                PdfRipperError::AiError("Missing description in vision response".to_string())
            })?;

        let detected_objects: Vec<String> = json
            .get("detected_objects")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let text_content = json.get("text_content").and_then(|v| {
            if v.is_null() {
                None
            } else {
                v.as_str().map(|s| s.to_string())
            }
        });

        debug!(
            "Parsed vision analysis: {} objects detected, text_content: {}",
            detected_objects.len(),
            text_content.is_some()
        );

        Ok(super::ImageAnalysis::new(
            description,
            detected_objects,
            text_content,
        ))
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

    #[test]
    fn test_vision_analyzer_creation() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());
        assert_eq!(analyzer.model, "llama3.2-vision");
    }

    #[test]
    fn test_build_analysis_prompt() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let prompt = analyzer.build_analysis_prompt("image_1");
        assert!(prompt.contains("image_1"));
        assert!(prompt.contains("JSON"));
        assert!(prompt.contains("description"));
    }

    #[test]
    fn test_extract_json_with_plain_json() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response =
            r#"{"description": "A chart", "detected_objects": ["chart"], "text_content": null}"#;

        let json = analyzer.extract_json(response).unwrap();
        assert_eq!(json, response);
    }

    #[test]
    fn test_extract_json_with_markdown_fence() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response = r#"Here's the analysis:
```json
{"description": "A chart", "detected_objects": ["chart"], "text_content": null}
```"#;

        let json = analyzer.extract_json(response).unwrap();
        assert!(json.contains("A chart"));
    }

    #[test]
    fn test_parse_valid_vision_response() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response = r#"{"description": "A bar chart", "detected_objects": ["chart", "axis"], "text_content": "Q1 2024"}"#;

        let analysis = analyzer.parse_vision_response(response).unwrap();
        assert_eq!(analysis.description, "A bar chart");
        assert_eq!(analysis.detected_objects.len(), 2);
        assert_eq!(analysis.text_content, Some("Q1 2024".to_string()));
    }

    #[test]
    fn test_parse_vision_response_with_null_text() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response =
            r#"{"description": "An image", "detected_objects": ["image"], "text_content": null}"#;

        let analysis = analyzer.parse_vision_response(response).unwrap();
        assert_eq!(analysis.description, "An image");
        assert!(analysis.text_content.is_none());
    }

    #[test]
    fn test_parse_vision_response_with_extra_text() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response = r#"Based on my analysis:
{"description": "A photograph", "detected_objects": ["person", "building"], "text_content": null}
The image shows interesting content."#;

        let analysis = analyzer.parse_vision_response(response).unwrap();
        assert_eq!(analysis.description, "A photograph");
        assert_eq!(analysis.detected_objects.len(), 2);
    }

    #[test]
    fn test_parse_vision_response_missing_description() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response = r#"{"detected_objects": ["chart"], "text_content": null}"#;

        let result = analyzer.parse_vision_response(response);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_vision_response_invalid_json() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response = "This is not JSON at all";
        let result = analyzer.parse_vision_response(response);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_vision_response_empty_objects() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let analyzer = VisionAnalyzer::new(client, "llama3.2-vision".to_string());

        let response =
            r#"{"description": "A blank image", "detected_objects": [], "text_content": null}"#;

        let analysis = analyzer.parse_vision_response(response).unwrap();
        assert_eq!(analysis.description, "A blank image");
        assert!(analysis.detected_objects.is_empty());
    }
}
