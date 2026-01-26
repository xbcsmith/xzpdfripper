//! Progress reporting for batch processing operations
//!
//! Provides progress bars and reporting utilities for long-running operations
//! like batch PDF processing.

use indicatif::{ProgressBar, ProgressStyle};
use std::fmt;

/// Progress reporter for batch operations
///
/// Displays progress bars with timing information for batch processing tasks.
///
/// # Examples
///
/// ```ignore
/// use pdfripper::progress::ProgressReporter;
///
/// let reporter = ProgressReporter::new(100, "Processing PDFs");
/// for i in 0..100 {
///     // Process item
///     reporter.update(i, &format!("Processing file {}", i));
/// }
/// reporter.finish("Completed successfully");
/// ```
pub struct ProgressReporter {
    bar: ProgressBar,
    total: u64,
}

impl ProgressReporter {
    /// Creates a new progress reporter
    ///
    /// # Arguments
    ///
    /// * `total` - Total number of items to process
    /// * `message` - Initial message to display
    ///
    /// # Returns
    ///
    /// A new ProgressReporter instance
    pub fn new(total: u64, message: &str) -> Self {
        let bar = ProgressBar::new(total);
        bar.set_style(
            ProgressStyle::default_bar()
                .template("[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}")
                .unwrap()
                .progress_chars("=>-"),
        );
        bar.set_message(message.to_string());

        ProgressReporter { bar, total }
    }

    /// Updates the progress bar
    ///
    /// # Arguments
    ///
    /// * `current` - Current position (0 to total)
    /// * `message` - Current status message
    pub fn update(&self, current: u64, message: &str) {
        self.bar.set_position(current);
        self.bar.set_message(message.to_string());
    }

    /// Increments the progress by one
    ///
    /// # Arguments
    ///
    /// * `message` - Current status message
    pub fn inc(&self, message: &str) {
        self.bar.inc(1);
        self.bar.set_message(message.to_string());
    }

    /// Finishes the progress bar with a message
    ///
    /// # Arguments
    ///
    /// * `message` - Completion message
    pub fn finish(&self, message: &str) {
        self.bar.finish_with_message(message.to_string());
    }

    /// Finishes the progress bar and returns timing information
    ///
    /// # Returns
    ///
    /// A TimingInfo struct with elapsed time and processing rate
    pub fn finish_with_timing(&self) -> TimingInfo {
        let elapsed = self.bar.elapsed();
        let rate = if elapsed.as_secs_f64() > 0.0 {
            self.total as f64 / elapsed.as_secs_f64()
        } else {
            0.0
        };

        self.bar.finish_with_message(format!(
            "Completed in {:.2}s ({:.2} items/sec)",
            elapsed.as_secs_f64(),
            rate
        ));

        TimingInfo {
            elapsed,
            total_items: self.total,
            rate,
        }
    }
}

/// Timing information for completed operations
///
/// Contains statistics about processing time and throughput.
#[derive(Debug, Clone)]
pub struct TimingInfo {
    /// Total elapsed time
    pub elapsed: std::time::Duration,
    /// Total number of items processed
    pub total_items: u64,
    /// Processing rate (items per second)
    pub rate: f64,
}

impl fmt::Display for TimingInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Processed {} items in {:.2}s ({:.2} items/sec)",
            self.total_items,
            self.elapsed.as_secs_f64(),
            self.rate
        )
    }
}

/// Batch processing statistics
///
/// Tracks metrics for batch operations including success/failure counts.
#[derive(Debug, Clone, Default)]
pub struct BatchStats {
    /// Total number of items processed
    pub total: u64,
    /// Number of successful processes
    pub successful: u64,
    /// Number of failed processes
    pub failed: u64,
    /// Number of skipped items
    pub skipped: u64,
}

impl BatchStats {
    /// Creates new batch statistics
    pub fn new() -> Self {
        BatchStats::default()
    }

    /// Records a successful operation
    pub fn record_success(&mut self) {
        self.successful += 1;
    }

    /// Records a failed operation
    pub fn record_failure(&mut self) {
        self.failed += 1;
    }

    /// Records a skipped operation
    pub fn record_skip(&mut self) {
        self.skipped += 1;
    }

    /// Calculates success rate as percentage
    pub fn success_rate(&self) -> f64 {
        if self.total == 0 {
            100.0
        } else {
            (self.successful as f64 / self.total as f64) * 100.0
        }
    }
}

impl fmt::Display for BatchStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Batch Statistics: Total={}, Successful={}, Failed={}, Skipped={}, Success Rate={:.1}%",
            self.total,
            self.successful,
            self.failed,
            self.skipped,
            self.success_rate()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_stats_creation() {
        let stats = BatchStats::new();
        assert_eq!(stats.total, 0);
        assert_eq!(stats.successful, 0);
        assert_eq!(stats.failed, 0);
    }

    #[test]
    fn test_batch_stats_record_success() {
        let mut stats = BatchStats::new();
        stats.total = 10;
        stats.record_success();
        assert_eq!(stats.successful, 1);
    }

    #[test]
    fn test_batch_stats_record_failure() {
        let mut stats = BatchStats::new();
        stats.total = 10;
        stats.record_failure();
        assert_eq!(stats.failed, 1);
    }

    #[test]
    fn test_batch_stats_success_rate_100_percent() {
        let stats = BatchStats {
            total: 10,
            successful: 10,
            failed: 0,
            skipped: 0,
        };
        assert_eq!(stats.success_rate(), 100.0);
    }

    #[test]
    fn test_batch_stats_success_rate_50_percent() {
        let stats = BatchStats {
            total: 10,
            successful: 5,
            failed: 5,
            skipped: 0,
        };
        assert_eq!(stats.success_rate(), 50.0);
    }

    #[test]
    fn test_batch_stats_success_rate_zero_total() {
        let stats = BatchStats {
            total: 0,
            successful: 0,
            failed: 0,
            skipped: 0,
        };
        assert_eq!(stats.success_rate(), 100.0);
    }

    #[test]
    fn test_timing_info_display() {
        let timing = TimingInfo {
            elapsed: std::time::Duration::from_secs(10),
            total_items: 100,
            rate: 10.0,
        };
        let display_str = timing.to_string();
        assert!(display_str.contains("100 items"));
        assert!(display_str.contains("10.00s"));
    }

    #[test]
    fn test_batch_stats_display() {
        let stats = BatchStats {
            total: 10,
            successful: 8,
            failed: 2,
            skipped: 0,
        };
        let display_str = stats.to_string();
        assert!(display_str.contains("Total=10"));
        assert!(display_str.contains("Successful=8"));
        assert!(display_str.contains("Failed=2"));
    }

    #[test]
    fn test_progress_reporter_creation() {
        let reporter = ProgressReporter::new(100, "Testing");
        // Just verify it doesn't panic
        reporter.finish("Done");
    }
}
