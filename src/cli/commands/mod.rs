//! Command execution handlers
//!
//! Implements the logic for each CLI subcommand.

pub mod extract;

pub use extract::execute_extract;

use crate::cli::args::{Commands, ConfigAction};
use crate::config::Config;
use crate::error::Result;
use std::path::PathBuf;
use tracing::info;

/// Executes a CLI command
///
/// # Arguments
///
/// * `command` - The command to execute
/// * `config_path` - Optional path to configuration file
/// * `config` - The configuration
///
/// # Returns
///
/// Returns `Result<()>` indicating success or failure
pub fn execute_sync(
    command: Commands,
    _config_path: Option<PathBuf>,
    config: &Config,
) -> Result<()> {
    match command {
        Commands::Extract {
            input,
            output,
            format,
            frontmatter,
            detect_headings,
            ocr,
            ocr_language,
            ocr_dpi,
            ocr_confidence,
            images,
            image_dir,
            deduplicate_images,
        } => {
            execute_extract(
                &input,
                output.as_deref(),
                format,
                frontmatter,
                detect_headings,
                ocr,
                &ocr_language,
                ocr_dpi,
                ocr_confidence,
                images,
                &image_dir,
                deduplicate_images,
                config,
            )?;
        }
        Commands::Config(action) => {
            execute_config(action, config)?;
        }
    }

    Ok(())
}

/// Executes a config subcommand
fn execute_config(action: ConfigAction, config: &Config) -> Result<()> {
    match action {
        ConfigAction::Show => {
            info!("Current configuration:");
            let output = toml::to_string_pretty(config).map_err(|e| {
                crate::error::PdfRipperError::ConfigError(format!(
                    "Failed to serialize config: {}",
                    e
                ))
            })?;
            println!("{}", output);
            Ok(())
        }
        ConfigAction::Validate => {
            config.validate()?;
            println!("Configuration is valid!");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_config_validate() {
        let config = Config::default();
        let result = execute_config(ConfigAction::Validate, &config);
        assert!(result.is_ok());
    }
}
