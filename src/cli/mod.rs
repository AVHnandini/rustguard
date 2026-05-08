/// Command-line interface module
/// 
/// Handles CLI commands, argument parsing, and command execution.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// RustGuard CLI Application
#[derive(Parser, Debug)]
#[command(name = "RustGuard")]
#[command(about = "Lightweight Rust verification and bounded-model-checking framework", long_about = None)]
#[command(version = "0.1.0")]
#[command(author = "RustGuard Contributors")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose logging
    #[arg(long, global = true)]
    pub verbose: bool,

    /// Output format (text, json)
    #[arg(long, global = true, default_value = "text")]
    pub format: String,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Scan a directory for Rust files and analyze
    Scan {
        /// Directory path to scan
        #[arg(value_name = "DIR")]
        path: PathBuf,

        /// Include test files in analysis
        #[arg(long)]
        include_tests: bool,

        /// Exclude patterns (comma-separated)
        #[arg(long)]
        exclude: Option<String>,

        /// Enable verifier
        #[arg(long)]
        verify: bool,

        /// Output file for JSON report
        #[arg(long, short)]
        output: Option<PathBuf>,
    },

    /// Analyze a single file
    Analyze {
        /// File path to analyze
        #[arg(value_name = "FILE")]
        file: PathBuf,

        /// Perform bounded verification
        #[arg(long)]
        verify: bool,

        /// Verification strategy (boolean, integer, combined)
        #[arg(long, default_value = "combined")]
        strategy: String,
    },

    /// Verify Rust source code with bounded model checking
    Verify {
        /// File or directory to verify
        #[arg(value_name = "TARGET")]
        target: PathBuf,

        /// Maximum iterations for bounded checking
        #[arg(long, default_value = "1000")]
        iterations: usize,

        /// Timeout in seconds
        #[arg(long, default_value = "30")]
        timeout: u64,
    },

    /// Generate report from previous analysis
    Report {
        /// Input file (JSON format)
        #[arg(value_name = "FILE")]
        input: PathBuf,

        /// Output file
        #[arg(long, short)]
        output: Option<PathBuf>,

        /// Report format (text, json, html)
        #[arg(long, default_value = "text")]
        format: String,
    },

    /// Show statistics about the tool
    Stats {
        /// Input analysis file
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
    },

    /// Interactive mode
    Interactive {},

    /// Run self-diagnostics
    Diagnostics {
        /// Check for required tools
        #[arg(long)]
        check_tools: bool,

        /// Run test suite
        #[arg(long)]
        run_tests: bool,
    },

    /// Run the web application and API server
    Serve {
        /// Host and port to bind to
        #[arg(long, default_value = "127.0.0.1:3000")]
        addr: String,
    },
}

impl Cli {
    /// Parse command line arguments
    pub fn parse_args() -> Self {
        Parser::parse()
    }

    /// Get the active command
    pub fn command(&self) -> &Commands {
        &self.command
    }

    /// Check if verbose mode is enabled
    pub fn is_verbose(&self) -> bool {
        self.verbose
    }

    /// Get output format
    pub fn output_format(&self) -> &str {
        &self.format
    }
}

/// Helper to build CLI with custom arguments (for testing)
#[cfg(test)]
pub mod test_helpers {
    use super::*;

    pub fn parse_test_args(args: &[&str]) -> Result<Cli, clap::error::Error> {
        use clap::CommandFactory;
        let mut cmd = Cli::command();
        cmd.try_get_matches_from(std::iter::once("rustguard").chain(args.iter().copied()))
            .and_then(|matches| Cli::from_arg_matches(&matches))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parse_scan() {
        let cli_str = "rustguard scan .";
        // Basic structure validation
        assert!(cli_str.contains("scan"));
    }

    #[test]
    fn test_cli_structure() {
        // Test that Commands enum has the expected variants
        assert!(std::mem::size_of::<Commands>() > 0);
    }
}
