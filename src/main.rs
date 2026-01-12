//! PDF Ripper CLI - Main entry point
//!
//! High-performance tool for extracting data from PDF files.

use clap::Parser;
use pdfripper::cli::args::Cli;
use pdfripper::config::Config;
use pdfripper::error::Result;
use std::process;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Initialize logging based on verbosity level
fn init_logging(verbose: bool) {
    let level = if verbose {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    };

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| format!("pdfripper={}", level)),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn main() {
    let cli = Cli::parse();

    // Initialize logging
    init_logging(cli.verbose);

    // Execute command
    if let Err(e) = run(cli) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

/// Runs the main CLI logic
fn run(cli: Cli) -> Result<()> {
    // Load configuration
    let config = Config::load(cli.config.as_deref())?;
    config.validate()?;

    // Execute the command
    pdfripper::cli::commands::execute_sync(cli.command, cli.config, &config)?;

    Ok(())
}
