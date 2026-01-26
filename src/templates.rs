//! Output templates for customizable formatting of extracted data
//!
//! Provides template rendering capabilities with support for variable substitution
//! and custom output formatting.

use crate::error::{PdfRipperError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Output template for formatting extraction results
///
/// Supports variable substitution with common template variables like:
/// - {{title}} - Document title
/// - {{author}} - Document author
/// - {{text}} - Extracted text content
/// - {{tables}} - Extracted tables
/// - {{images}} - Image count
/// - {{page_count}} - Number of pages
///
/// # Examples
///
/// ```ignore
/// use pdfripper::templates::OutputTemplate;
///
/// let template = OutputTemplate::new("text", "Title: {{title}}\nAuthor: {{author}}\n\n{{text}}");
/// let mut variables = std::collections::HashMap::new();
/// variables.insert("title".to_string(), "My PDF".to_string());
/// variables.insert("author".to_string(), "John Doe".to_string());
/// variables.insert("text".to_string(), "Content here".to_string());
/// let output = template.render(&variables)?;
/// println!("{}", output);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputTemplate {
    /// Template format name
    pub format: String,
    /// Template content with variable placeholders
    pub content: String,
}

impl OutputTemplate {
    /// Creates a new output template
    ///
    /// # Arguments
    ///
    /// * `format` - Name of the template format
    /// * `content` - Template content with {{variable}} placeholders
    ///
    /// # Returns
    ///
    /// A new OutputTemplate instance
    pub fn new(format: &str, content: &str) -> Self {
        OutputTemplate {
            format: format.to_string(),
            content: content.to_string(),
        }
    }

    /// Renders the template with provided variables
    ///
    /// # Arguments
    ///
    /// * `variables` - HashMap of variable names to values
    ///
    /// # Returns
    ///
    /// Rendered template string with variables substituted
    ///
    /// # Errors
    ///
    /// Returns error if rendering fails
    pub fn render(&self, variables: &HashMap<String, String>) -> Result<String> {
        let mut result = self.content.clone();

        for (key, value) in variables {
            let placeholder = format!("{{{{{}}}}}", key);
            result = result.replace(&placeholder, value);
        }

        Ok(result)
    }

    /// Gets default templates for common formats
    ///
    /// # Arguments
    ///
    /// * `format` - Template format name (text, json, markdown)
    ///
    /// # Returns
    ///
    /// A default template for the specified format
    pub fn default_for_format(format: &str) -> Self {
        match format {
            "text" => OutputTemplate::new(
                "text",
                "Document: {{title}}\n\
                 Author: {{author}}\n\
                 Pages: {{page_count}}\n\
                 \n\
                 {{text}}",
            ),
            "markdown" => OutputTemplate::new(
                "markdown",
                "# {{title}}\n\n\
                 **Author:** {{author}}\n\n\
                 **Pages:** {{page_count}}\n\n\
                 ## Content\n\n\
                 {{text}}",
            ),
            "json" => OutputTemplate::new(
                "json",
                "{\n\
                 \"title\": \"{{title}}\",\n\
                 \"author\": \"{{author}}\",\n\
                 \"pages\": {{page_count}},\n\
                 \"content\": {{text}}\n\
                 }",
            ),
            _ => OutputTemplate::new("text", "{{text}}"),
        }
    }
}

/// Template variable builder for convenient variable management
///
/// # Examples
///
/// ```ignore
/// use pdfripper::templates::TemplateVariables;
///
/// let vars = TemplateVariables::new()
///     .add("title", "My Document")
///     .add("author", "Jane Doe")
///     .add("page_count", "42")
///     .build();
/// ```
pub struct TemplateVariables {
    variables: HashMap<String, String>,
}

impl TemplateVariables {
    /// Creates a new template variable builder
    pub fn new() -> Self {
        TemplateVariables {
            variables: HashMap::new(),
        }
    }

    /// Adds a variable to the builder
    ///
    /// # Arguments
    ///
    /// * `key` - Variable name
    /// * `value` - Variable value
    pub fn add(mut self, key: &str, value: &str) -> Self {
        self.variables.insert(key.to_string(), value.to_string());
        self
    }

    /// Adds a variable as a display-able value
    ///
    /// # Arguments
    ///
    /// * `key` - Variable name
    /// * `value` - Value implementing Display
    pub fn add_display<T: std::fmt::Display>(mut self, key: &str, value: T) -> Self {
        self.variables.insert(key.to_string(), value.to_string());
        self
    }

    /// Builds the variable map
    pub fn build(self) -> HashMap<String, String> {
        self.variables
    }
}

impl Default for TemplateVariables {
    fn default() -> Self {
        Self::new()
    }
}

/// Template validator for checking template syntax
pub struct TemplateValidator;

impl TemplateValidator {
    /// Validates template syntax
    ///
    /// # Arguments
    ///
    /// * `template` - Template content to validate
    ///
    /// # Returns
    ///
    /// Ok if template is valid, Err with list of issues if invalid
    pub fn validate(template: &str) -> Result<()> {
        let mut depth = 0;
        let mut chars = template.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '{' {
                if chars.peek() == Some(&'{') {
                    depth += 1;
                    chars.next();
                }
            } else if ch == '}' && chars.peek() == Some(&'}') {
                depth -= 1;
                if depth < 0 {
                    return Err(PdfRipperError::Other(
                        "Unmatched closing braces in template".to_string(),
                    ));
                }
                chars.next();
            }
        }

        if depth != 0 {
            return Err(PdfRipperError::Other(
                "Unmatched opening braces in template".to_string(),
            ));
        }

        Ok(())
    }

    /// Extracts all variable names from a template
    ///
    /// # Arguments
    ///
    /// * `template` - Template content
    ///
    /// # Returns
    ///
    /// List of variable names found in the template
    pub fn extract_variables(template: &str) -> Vec<String> {
        let mut variables = Vec::new();
        let mut in_variable = false;
        let mut current_var = String::new();
        let mut brace_count = 0;

        for ch in template.chars() {
            if ch == '{' {
                brace_count += 1;
                if brace_count == 2 {
                    in_variable = true;
                }
            } else if ch == '}' {
                brace_count -= 1;
                if brace_count == 0 && in_variable {
                    in_variable = false;
                    if !current_var.is_empty() {
                        variables.push(current_var.clone());
                        current_var.clear();
                    }
                }
            } else if in_variable && brace_count == 2 {
                current_var.push(ch);
            }
        }

        variables
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_creation() {
        let template = OutputTemplate::new("test", "Hello {{name}}");
        assert_eq!(template.format, "test");
        assert!(template.content.contains("{{name}}"));
    }

    #[test]
    fn test_template_render_simple() {
        let template = OutputTemplate::new("test", "Hello {{name}}");
        let mut vars = HashMap::new();
        vars.insert("name".to_string(), "World".to_string());
        let result = template.render(&vars).unwrap();
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_template_render_multiple_variables() {
        let template = OutputTemplate::new("test", "{{greeting}} {{name}}!");
        let mut vars = HashMap::new();
        vars.insert("greeting".to_string(), "Hello".to_string());
        vars.insert("name".to_string(), "Alice".to_string());
        let result = template.render(&vars).unwrap();
        assert_eq!(result, "Hello Alice!");
    }

    #[test]
    fn test_template_render_missing_variable() {
        let template = OutputTemplate::new("test", "Hello {{name}}");
        let vars = HashMap::new();
        let result = template.render(&vars).unwrap();
        assert_eq!(result, "Hello {{name}}");
    }

    #[test]
    fn test_default_template_text() {
        let template = OutputTemplate::default_for_format("text");
        assert_eq!(template.format, "text");
        assert!(template.content.contains("{{title}}"));
    }

    #[test]
    fn test_default_template_markdown() {
        let template = OutputTemplate::default_for_format("markdown");
        assert_eq!(template.format, "markdown");
        assert!(template.content.contains("# {{title}}"));
    }

    #[test]
    fn test_template_variables_builder() {
        let vars = TemplateVariables::new()
            .add("title", "Test")
            .add("author", "Jane Doe")
            .build();
        assert_eq!(vars.get("title").unwrap(), "Test");
        assert_eq!(vars.get("author").unwrap(), "Jane Doe");
    }

    #[test]
    fn test_template_variables_add_display() {
        let vars = TemplateVariables::new().add_display("count", 42).build();
        assert_eq!(vars.get("count").unwrap(), "42");
    }

    #[test]
    fn test_template_validator_valid_template() {
        let result = TemplateValidator::validate("Hello {{name}}");
        assert!(result.is_ok());
    }

    #[test]
    fn test_template_validator_unmatched_opening() {
        let result = TemplateValidator::validate("Hello {{name}");
        assert!(result.is_err());
    }

    #[test]
    fn test_template_validator_unmatched_closing() {
        let result = TemplateValidator::validate("Hello }}name{{");
        assert!(result.is_err());
    }

    #[test]
    fn test_template_validator_extract_variables() {
        let template = "Hello {{name}}, you are {{age}} years old";
        let vars = TemplateValidator::extract_variables(template);
        assert_eq!(vars.len(), 2);
        assert!(vars.contains(&"name".to_string()));
        assert!(vars.contains(&"age".to_string()));
    }

    #[test]
    fn test_template_validator_extract_no_variables() {
        let template = "Hello World";
        let vars = TemplateValidator::extract_variables(template);
        assert!(vars.is_empty());
    }
}
