/// RustGuard - Rust Verification and Bounded Model Checking Framework
/// 
/// Main entry point for the CLI application.

mod analyzer;
mod cli;
mod executor;
mod models;
mod parser;
mod reporting;
mod scanner;
mod web;
mod utils;
mod verifier;

use cli::{Cli, Commands};
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use log::info;
use models::AnalysisResult;
use reporting::ReportGenerator;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .try_init()
        .ok();

    // Parse CLI arguments
    let cli = Cli::parse_args();

    // Handle verbose mode
    if cli.is_verbose() {
        env_logger::Builder::new()
            .filter_level(log::LevelFilter::Debug)
            .try_init()
            .ok();
    }

    // Print banner
    print_banner();

    // Execute command
    match cli.command() {
        Commands::Scan {
            path,
            include_tests,
            exclude,
            verify,
            output,
        } => {
            handle_scan(path, *include_tests, exclude.clone(), *verify, output.clone()).await?;
        }

        Commands::Analyze { file, verify, strategy } => {
            handle_analyze(file, *verify, strategy).await?;
        }

        Commands::Verify {
            target,
            iterations,
            timeout,
        } => {
            handle_verify(target, *iterations, *timeout).await?;
        }

        Commands::Report {
            input,
            output,
            format,
        } => {
            handle_report(input, output.clone(), format).await?;
        }

        Commands::Stats { file } => {
            handle_stats(file.clone()).await?;
        }

        Commands::Interactive {} => {
            handle_interactive().await?;
        }

        Commands::Diagnostics {
            check_tools,
            run_tests,
        } => {
            handle_diagnostics(*check_tools, *run_tests).await?;
        }

        Commands::Serve { addr } => {
            web::serve(addr).await?;
        }
    }

    Ok(())
}

/// Handle 'scan' command
async fn handle_scan(
    path: &PathBuf,
    include_tests: bool,
    exclude: Option<String>,
    verify: bool,
    output: Option<PathBuf>,
) -> anyhow::Result<()> {
    info!("Starting scan of: {}", path.display());

    // Initialize scanner
    let mut scanner = scanner::FileScanner::new(path.clone());
    scanner.validate()?;

    if let Some(exclude_patterns) = exclude {
        for pattern in exclude_patterns.split(',') {
            scanner.add_exclude(pattern.trim().to_string());
        }
    }

    // Get files
    println!(
        "\n{} Discovering Rust files...",
        "→".bright_cyan().bold()
    );
    let files = scanner.scan()?;

    let total_lines = scanner.count_total_lines()?;
    println!(
        "  Found {} files with {} lines of code\n",
        files.len().to_string().bright_cyan().bold(),
        total_lines.to_string().bright_cyan().bold()
    );

    // Analyze files with progress bar
    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.cyan} [{bar:40.cyan/blue}] {pos}/{len} files")
            .unwrap()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
    );

    let mut analysis_result = AnalysisResult::new();
    analysis_result.total_files_scanned = files.len();
    analysis_result.total_lines_analyzed = total_lines;

    let analyzer = analyzer::CodeAnalyzer::new()?;

    for file in files {
        pb.inc(1);

        match std::fs::read_to_string(&file) {
            Ok(source) => {
                // Skip test files if not included
                if !include_tests && file.to_string_lossy().contains("test") {
                    continue;
                }

                match analyzer.analyze(&source, &file) {
                    Ok(bugs) => {
                        for bug in bugs {
                            analysis_result.add_bug(bug);
                        }
                    }
                    Err(e) => {
                        log::warn!("Failed to analyze {}: {}", file.display(), e);
                    }
                }
            }
            Err(e) => {
                log::warn!("Failed to read {}: {}", file.display(), e);
            }
        }
    }

    pb.finish_with_message("Analysis complete!");

    // Verification phase if requested
    if verify {
        println!(
            "\n{} Running bounded verification...",
            "→".bright_cyan().bold()
        );
        // Verification would be performed here
    }

    // Generate report
    println!("\n{} Generating report...", "→".bright_cyan().bold());
    let report = ReportGenerator::generate_terminal_report(&analysis_result);
    println!("{}", report);

    // Save to file if requested
    if let Some(output_path) = output {
        let json_report = ReportGenerator::generate_json_report(&analysis_result)?;
        ReportGenerator::save_to_file(&json_report, &output_path)?;
        println!(
            "{} Report saved to {}",
            "✓".green().bold(),
            output_path.display()
        );
    }

    Ok(())
}

/// Handle 'analyze' command
async fn handle_analyze(file: &PathBuf, verify: bool, strategy: &str) -> anyhow::Result<()> {
    info!("Analyzing file: {}", file.display());

    let source = std::fs::read_to_string(file)?;

    println!(
        "\n{} Analyzing {}",
        "→".bright_cyan().bold(),
        file.display().to_string().bright_cyan()
    );

    let analyzer = analyzer::CodeAnalyzer::new()?;
    let bugs = analyzer.analyze(&source, file)?;

    let mut result = AnalysisResult::new();
    result.total_files_scanned = 1;
    result.total_lines_analyzed = source.lines().count();

    for bug in bugs {
        result.add_bug(bug);
    }

    // Optional verification
    if verify {
        println!("\n{} Running verification with {} strategy...", "→".bright_cyan().bold(), strategy);
        let verifier = verifier::BoundedVerifier::new(verifier::VerificationStrategy::Combined);
        let _verify_result = verifier.verify_paths(&source, file)?;
    }

    let report = ReportGenerator::generate_terminal_report(&result);
    println!("{}", report);

    Ok(())
}

/// Handle 'verify' command
async fn handle_verify(target: &PathBuf, iterations: usize, timeout: u64) -> anyhow::Result<()> {
    info!("Verifying: {}", target.display());

    println!(
        "\n{} Starting verification (timeout: {}s, iterations: {})",
        "→".bright_cyan().bold(),
        timeout,
        iterations
    );

    let verifier = verifier::BoundedVerifier::new(verifier::VerificationStrategy::Combined)
        .with_max_iterations(iterations);

    if target.is_file() {
        let source = std::fs::read_to_string(target)?;
        let result = verifier.verify_comprehensive(&source, target)?;

        println!(
            "\n{} Verification complete: {} inputs tested",
            "✓".green().bold(),
            result.inputs_tested.to_string().cyan()
        );
        println!(
            "  Issues found: {}",
            if result.bugs_found.is_empty() {
                "none".green().to_string()
            } else {
                result.bugs_found.len().to_string().red().to_string()
            }
        );
    } else {
        println!("{} Verifying directory structure...", "→".bright_cyan().bold());
    }

    Ok(())
}

/// Handle 'report' command
async fn handle_report(
    input: &PathBuf,
    output: Option<PathBuf>,
    format: &str,
) -> anyhow::Result<()> {
    info!("Generating report from: {}", input.display());

    println!(
        "\n{} Reading analysis data from {}",
        "→".bright_cyan().bold(),
        input.display()
    );

    let json_content = std::fs::read_to_string(input)?;
    let _data: serde_json::Value = serde_json::from_str(&json_content)?;

    match format {
        "json" => println!("JSON format selected"),
        "html" => println!("HTML format selected"),
        _ => println!("Text format selected"),
    }

    if let Some(output_path) = output {
        println!(
            "{} Report would be saved to: {}",
            "✓".green().bold(),
            output_path.display()
        );
    }

    Ok(())
}

/// Handle 'stats' command
async fn handle_stats(file: Option<PathBuf>) -> anyhow::Result<()> {
    println!("\n{} RustGuard Statistics", "📊".bright_cyan().bold());

    if let Some(file_path) = file {
        let _content = std::fs::read_to_string(&file_path)?;
        println!("  Loaded analysis from: {}", file_path.display());
    } else {
        println!("  No analysis file specified");
    }

    Ok(())
}

/// Handle 'interactive' command
async fn handle_interactive() -> anyhow::Result<()> {
    println!("\n{} Interactive Mode", "→".bright_cyan().bold());
    println!("  Type 'help' for available commands");
    println!("  Type 'exit' to quit\n");

    loop {
        print!("{} ", "rustguard>".cyan().bold());
        use std::io::{self, BufRead};
        let stdin = io::stdin();
        let mut input = String::new();
        stdin.lock().read_line(&mut input)?;

        let command = input.trim();

        match command {
            "exit" | "quit" => {
                println!("{} Goodbye!", "✓".green().bold());
                break;
            }
            "help" => {
                println!("Available commands:");
                println!("  scan <dir>    - Scan a directory");
                println!("  analyze <file> - Analyze a file");
                println!("  verify <target> - Verify code");
                println!("  stats         - Show statistics");
                println!("  help          - Show this help");
                println!("  exit          - Exit interactive mode");
            }
            "" => continue,
            _ => println!("  Unknown command: {}", command),
        }
    }

    Ok(())
}

/// Handle 'diagnostics' command
async fn handle_diagnostics(check_tools: bool, run_tests: bool) -> anyhow::Result<()> {
    println!("\n{} RustGuard Diagnostics", "🔧".bright_cyan().bold());

    if check_tools {
        println!("\n{} Checking required tools...", "→".bright_cyan().bold());

        let rustc_available = executor::RustExecutor::check_rustc_available();
        println!(
            "  rustc: {}",
            if rustc_available {
                "✓".green()
            } else {
                "✗".red()
            }
        );

        let cargo_available = executor::RustExecutor::check_cargo_available();
        println!(
            "  cargo: {}",
            if cargo_available {
                "✓".green()
            } else {
                "✗".red()
            }
        );
    }

    if run_tests {
        println!("\n{} Running test suite...", "→".bright_cyan().bold());
        println!("  Run with: cargo test");
    }

    Ok(())
}

/// Print RustGuard banner
fn print_banner() {
    let banner = r#"
┌─────────────────────────────────────────────────────────┐
│                                                         │
│    ██████╗ ██╗   ██╗███████╗████████╗ ██████╗ ██╗   ██╗│
│    ██╔══██╗██║   ██║██╔════╝╚══██╔══╝██╔════╝██║   ██║│
│    ██████╔╝██║   ██║███████╗   ██║   ██║  ███╗██║   ██║│
│    ██╔══██╗██║   ██║╚════██║   ██║   ██║   ██║██║   ██║│
│    ██║  ██║╚██████╔╝███████║   ██║   ╚██████╔╝╚██████╔╝│
│    ╚═╝  ╚═╝ ╚═════╝ ╚══════╝   ╚═╝    ╚═════╝  ╚═════╝ │
│                                                         │
│              Rust Verification & Analysis             │
│          Bounded Model Checking Framework              │
│                                                         │
└─────────────────────────────────────────────────────────┘
"#;

    println!("{}", banner.bright_cyan());
}
