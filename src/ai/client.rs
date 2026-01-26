//! Ollama HTTP client for communication with Ollama API
//!
//! Provides the HTTP client and request/response types for communicating
//! with Ollama's API endpoints.

use crate::error::{PdfRipperError, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, warn};

/// Request sent to Ollama's generate endpoint
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::GenerateRequest;
///
/// let request = GenerateRequest {
///     model: "llama3".to_string(),
///     prompt: "Hello, world!".to_string(),
///     images: None,
///     stream: false,
/// };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateRequest {
    /// Model name to use for generation
    pub model: String,

    /// Prompt text to send to the model
    pub prompt: String,

    /// Optional base64-encoded images for vision models
    pub images: Option<Vec<String>>,

    /// Whether to stream the response
    pub stream: bool,
}

impl GenerateRequest {
    /// Creates a new GenerateRequest
    pub fn new(model: String, prompt: String) -> Self {
        GenerateRequest {
            model,
            prompt,
            images: None,
            stream: false,
        }
    }

    /// Adds images to the request for vision model analysis
    pub fn with_images(mut self, images: Vec<String>) -> Self {
        self.images = Some(images);
        self
    }

    /// Enables streaming mode
    pub fn with_streaming(mut self, stream: bool) -> Self {
        self.stream = stream;
        self
    }
}

/// Response received from Ollama's generate endpoint
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::GenerateResponse;
///
/// let response = GenerateResponse {
///     response: "Generated text".to_string(),
///     done: true,
/// };
/// assert!(response.done);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateResponse {
    /// The generated text response
    pub response: String,

    /// Whether the generation is complete
    pub done: bool,
}

/// HTTP client for communicating with Ollama API
///
/// Handles all HTTP communication with the Ollama API server.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::ai::OllamaClient;
///
/// let client = OllamaClient::new("http://localhost:11434".to_string());
/// ```
pub struct OllamaClient {
    /// Base URL of Ollama server
    base_url: String,

    /// HTTP client instance
    http_client: reqwest::Client,
}

impl OllamaClient {
    /// Creates a new OllamaClient
    ///
    /// # Arguments
    ///
    /// * `base_url` - URL of the Ollama server (e.g., "http://localhost:11434")
    ///
    /// # Returns
    ///
    /// A new OllamaClient instance
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::OllamaClient;
    ///
    /// let client = OllamaClient::new("http://localhost:11434".to_string());
    /// ```
    pub fn new(base_url: String) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(300))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        debug!("Created new OllamaClient for: {}", base_url);

        OllamaClient {
            base_url,
            http_client,
        }
    }

    /// Sends a generate request to Ollama
    ///
    /// # Arguments
    ///
    /// * `request` - The GenerateRequest to send
    ///
    /// # Returns
    ///
    /// The GenerateResponse from Ollama
    ///
    /// # Errors
    ///
    /// Returns PdfRipperError if the request fails or the response cannot be parsed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::{OllamaClient, GenerateRequest};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = OllamaClient::new("http://localhost:11434".to_string());
    ///     let request = GenerateRequest::new(
    ///         "llama3".to_string(),
    ///         "Hello!".to_string(),
    ///     );
    ///     let response = client.generate(request).await?;
    ///     println!("{}", response.response);
    ///     Ok(())
    /// }
    /// ```
    pub async fn generate(&self, request: GenerateRequest) -> Result<GenerateResponse> {
        let url = format!("{}/api/generate", self.base_url);

        debug!(
            "Sending generate request to {} with model {}",
            url, request.model
        );

        let response: reqwest::Response = self
            .http_client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| {
            warn!("Failed to send request to Ollama: {}", e);
            PdfRipperError::AiError(format!("Failed to connect to Ollama: {}", e))
        })?;

        if !response.status().is_success() {
            let status = response.status();
            warn!("Ollama API returned error status: {}", status);
            return Err(PdfRipperError::AiError(format!(
                "Ollama API error: {}",
                status
            )));
        }

        let result: GenerateResponse = response.json().await.map_err(|e| {
            warn!("Failed to parse Ollama response: {}", e);
            PdfRipperError::AiError(format!("Failed to parse response from Ollama: {}", e))
        })?;

        debug!("Received response from Ollama, done: {}", result.done);

        Ok(result)
    }

    /// Checks if Ollama server is available
    ///
    /// # Returns
    ///
    /// true if the server responds to a health check, false otherwise
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use pdfripper::ai::OllamaClient;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let client = OllamaClient::new("http://localhost:11434".to_string());
    ///     if client.is_available().await {
    ///         println!("Ollama is running");
    ///     }
    /// }
    /// ```
    pub async fn is_available(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);

        match self.http_client.get(&url).send().await {
            Ok(response) => response.status().is_success(),
            Err(e) => {
                debug!("Ollama availability check failed: {}", e);
                false
            }
        }
    }

    /// Gets the base URL of the Ollama server
    pub fn base_url(&self) -> &str {
        &self.base_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_request_creation() {
        let request = GenerateRequest::new("llama3".to_string(), "Hello".to_string());
        assert_eq!(request.model, "llama3");
        assert_eq!(request.prompt, "Hello");
        assert!(!request.stream);
        assert!(request.images.is_none());
    }

    #[test]
    fn test_generate_request_with_images() {
        let images = vec!["base64_data".to_string()];
        let request = GenerateRequest::new("llama3.2-vision".to_string(), "Analyze".to_string())
            .with_images(images.clone());

        assert_eq!(request.images, Some(images));
    }

    #[test]
    fn test_generate_request_with_streaming() {
        let request =
            GenerateRequest::new("llama3".to_string(), "Hello".to_string()).with_streaming(true);

        assert!(request.stream);
    }

    #[test]
    fn test_generate_response_creation() {
        let response = GenerateResponse {
            response: "Test response".to_string(),
            done: true,
        };
        assert_eq!(response.response, "Test response");
        assert!(response.done);
    }

    #[test]
    fn test_ollama_client_creation() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        assert_eq!(client.base_url(), "http://localhost:11434");
    }

    #[test]
    fn test_ollama_client_base_url_with_trailing_slash() {
        let client = OllamaClient::new("http://localhost:11434/".to_string());
        assert_eq!(client.base_url(), "http://localhost:11434/");
    }

    #[tokio::test]
    async fn test_ollama_client_is_available_returns_bool() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let _result = client.is_available().await;
        // Result depends on whether Ollama is running, so we just verify it returns
    }
}
