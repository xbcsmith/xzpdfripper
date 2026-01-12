//! Command-line interface for PDF Ripper
//!
//! Provides argument parsing and command routing using clap.

pub mod args;
pub mod commands;

pub use args::{Cli, Commands, ConfigAction, OutputFormat};
pub use commands::execute_sync;
