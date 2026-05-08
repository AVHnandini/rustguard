/// Reporting module
/// 
/// Generates various output formats for analysis results including:
/// - Terminal reports with colors and tables
/// - JSON reports
/// - Summary statistics

use crate::models::{AnalysisResult, BugReport, SeverityLevel};
use crate::utils::*;
use colored::Colorize;
use serde_json::json;
use std::path::Path;

/// Report generator
pub struct ReportGenerator;

impl ReportGenerator {
    /// Generate a terminal report
    pub fn generate_terminal_report(result: &AnalysisResult) -> String {
        let mut output = String::new();

        // Header
        output.push_str(&format!("\n{}\n", "═".repeat(80).bright_cyan().bold()));
        output.push_str(&format!("  {} RustGuard Analysis Report {}\n", "▓".cyan(), "▓".cyan()));
        output.push_str(&format!("{}\n\n", "═".repeat(80).bright_cyan().bold()));

        // Summary statistics
        output.push_str(&Self::format_summary(result));

        // Severity breakdown
        output.push_str(&Self::format_severity_breakdown(result));

        // Category breakdown
        output.push_str(&Self::format_category_breakdown(result));

        // Bug details
        if !result.all_bugs.is_empty() {
            output.push_str(&Self::format_bug_details(result));
        }

        // Footer
        output.push_str(&format!("\n{}\n", "═".repeat(80).bright_cyan().bold()));
        output.push_str(&format!(
            "  Analysis completed in {}\n",
            colors::info(&format_duration(result.total_analysis_time_ms))
        ));
        output.push_str(&format!("{}\n", "═".repeat(80).bright_cyan().bold()));

        output
    }

    /// Format summary section
    fn format_summary(result: &AnalysisResult) -> String {
        let mut output = String::new();

        output.push_str(&format!("  {}\n", "SUMMARY".bold()));
        output.push_str(&format!("  {}\n", "─".repeat(60)));
        output.push_str(&format!(
            "  Files Scanned:        {}\n",
            colors::highlight(&result.total_files_scanned.to_string())
        ));
        output.push_str(&format!(
            "  Lines Analyzed:       {}\n",
            colors::highlight(&result.total_lines_analyzed.to_string())
        ));
        output.push_str(&format!(
            "  Total Issues Found:   {}\n",
            colors::highlight(&result.total_bugs_found.to_string())
        ));

        let critical = result.critical_count();
        let errors = result.error_count();
        let warnings = result.warning_count();

        output.push_str(&format!(
            "  Critical Issues:      {}\n",
            if critical > 0 {
                critical.to_string().bright_red().to_string()
            } else {
                "0".green().to_string()
            }
        ));

        output.push_str(&format!(
            "  Errors:               {}\n",
            if errors > 0 {
                errors.to_string().red().to_string()
            } else {
                "0".green().to_string()
            }
        ));

        output.push_str(&format!(
            "  Warnings:             {}\n",
            if warnings > 0 {
                warnings.to_string().yellow().to_string()
            } else {
                "0".green().to_string()
            }
        ));

        output.push_str(&format!(
            "  Analysis Time:        {}\n\n",
            colors::info(&format_duration(result.total_analysis_time_ms))
        ));

        output
    }

    /// Format severity breakdown
    fn format_severity_breakdown(result: &AnalysisResult) -> String {
        let mut output = String::new();

        output.push_str(&format!("  {}\n", "SEVERITY BREAKDOWN".bold()));
        output.push_str(&format!("  {}\n", "─".repeat(60)));

        for (severity, count) in &result.bugs_by_severity {
            let bar = "█".repeat(*count);
            output.push_str(&format!("    {:12} {} ({})\n", severity, bar.cyan(), count));
        }

        output.push_str("\n");
        output
    }

    /// Format category breakdown
    fn format_category_breakdown(result: &AnalysisResult) -> String {
        let mut output = String::new();

        output.push_str(&format!("  {}\n", "ISSUE CATEGORIES".bold()));
        output.push_str(&format!("  {}\n", "─".repeat(60)));

        let mut categories: Vec<_> = result.bugs_by_category.iter().collect();
        categories.sort_by_key(|&(_, count)| std::cmp::Reverse(*count));

        for (category, count) in categories.iter().take(10) {
            output.push_str(&format!("    {:30} {:3} issues\n", category, count));
        }

        output.push_str("\n");
        output
    }

    /// Format detailed bug information
    fn format_bug_details(result: &AnalysisResult) -> String {
        let mut output = String::new();

        output.push_str(&format!("  {}\n", "DETECTED ISSUES".bold()));
        output.push_str(&format!("  {}\n\n", "─".repeat(60)));

        for bug in result.all_bugs.iter().take(50) {
            output.push_str(&Self::format_single_bug(bug));
        }

        if result.all_bugs.len() > 50 {
            output.push_str(&format!(
                "  {} {} more issues...\n\n",
                "...".dimmed(),
                result.all_bugs.len() - 50
            ));
        }

        output
    }

    /// Format a single bug report
    fn format_single_bug(bug: &BugReport) -> String {
        let mut output = String::new();

        // Bug header
        let severity_color = match bug.severity {
            SeverityLevel::Critical => format!("● {}", bug.severity.as_str()).bright_red().bold(),
            SeverityLevel::Error => format!("● {}", bug.severity.as_str()).red().bold(),
            SeverityLevel::Warning => format!("● {}", bug.severity.as_str()).yellow().bold(),
            SeverityLevel::Info => format!("● {}", bug.severity.as_str()).cyan(),
        };

        output.push_str(&format!(
            "  [{}:{}] {} - {}\n",
            format_path(bug.file_path.as_path(), 40).cyan(),
            bug.line.to_string().bright_white(),
            severity_color,
            bug.category.as_str().bold()
        ));

        // Message
        output.push_str(&format!("    Message: {}\n", bug.message));

        // Code snippet (max 2 lines)
        let snippet = format_snippet(&bug.code_snippet, 2);
        for line in snippet.lines() {
            output.push_str(&format!("    > {}\n", line.dimmed()));
        }

        // Suggestions
        if !bug.suggestions.is_empty() {
            output.push_str("    Suggestions:\n");
            for suggestion in &bug.suggestions {
                output.push_str(&format!("      • {}\n", suggestion.dimmed()));
            }
        }

        output.push('\n');
        output
    }

    /// Generate JSON report
    pub fn generate_json_report(result: &AnalysisResult) -> anyhow::Result<String> {
        let json = json!({
            "metadata": {
                "tool": "RustGuard",
                "version": "0.1.0",
                "timestamp": chrono::Local::now().to_rfc3339(),
            },
            "summary": {
                "files_scanned": result.total_files_scanned,
                "lines_analyzed": result.total_lines_analyzed,
                "total_bugs": result.total_bugs_found,
                "critical": result.critical_count(),
                "errors": result.error_count(),
                "warnings": result.warning_count(),
                "analysis_time_ms": result.total_analysis_time_ms,
            },
            "bugs": result.all_bugs.iter().map(|bug| {
                json!({
                    "id": bug.id,
                    "file": bug.file_path.to_string_lossy(),
                    "line": bug.line,
                    "column": bug.column,
                    "category": bug.category.as_str(),
                    "severity": bug.severity.as_str(),
                    "message": bug.message,
                    "code": bug.code_snippet,
                    "suggestions": bug.suggestions,
                })
            }).collect::<Vec<_>>(),
        });

        Ok(serde_json::to_string_pretty(&json)?)
    }

    /// Generate statistics report
    pub fn generate_stats_report(result: &AnalysisResult) -> String {
        let mut output = String::new();

        output.push_str(&format!("\n{}\n", "═".repeat(50).cyan().bold()));
        output.push_str(&format!("  {} RustGuard Statistics {}\n", "📊".cyan(), "📊".cyan()));
        output.push_str(&format!("{}\n\n", "═".repeat(50).cyan().bold()));

        output.push_str(&format!(
            "Files Scanned:        {}\n",
            result.total_files_scanned.to_string().bold()
        ));
        output.push_str(&format!(
            "Lines Analyzed:       {}\n",
            result.total_lines_analyzed.to_string().bold()
        ));
        output.push_str(&format!(
            "Total Issues:         {}\n",
            result.total_bugs_found.to_string().bold()
        ));

        output.push_str(&format!(
            "Analysis Time:        {}\n",
            format_duration(result.total_analysis_time_ms).bold()
        ));

        let avg_issues_per_file = if result.total_files_scanned > 0 {
            result.total_bugs_found as f64 / result.total_files_scanned as f64
        } else {
            0.0
        };

        output.push_str(&format!(
            "Avg Issues per File:  {:.2}\n",
            avg_issues_per_file
        ));

        output.push_str(&format!(
            "\n{}\n",
            "═".repeat(50).cyan().bold()
        ));

        output
    }

    /// Generate a quick summary for console output
    pub fn generate_quick_summary(result: &AnalysisResult) -> String {
        let critical = result.critical_count();
        let errors = result.error_count();
        let warnings = result.warning_count();

        format!(
            "{} {} | {} {} | {} {} | Total: {}",
            if critical > 0 {
                "🔴".to_string()
            } else {
                "⚪".to_string()
            },
            critical,
            if errors > 0 { "🟠" } else { "⚪" },
            errors,
            if warnings > 0 { "🟡" } else { "⚪" },
            warnings,
            result.total_bugs_found
        )
    }

    /// Save report to file
    pub fn save_to_file(content: &str, path: &Path) -> anyhow::Result<()> {
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::IssueCategory;
    use std::path::PathBuf;

    #[test]
    fn test_generate_terminal_report() {
        let mut result = AnalysisResult::new();
        result.total_files_scanned = 5;
        result.total_lines_analyzed = 1000;

        let report = ReportGenerator::generate_terminal_report(&result);
        assert!(report.contains("RustGuard Analysis Report"));
        assert!(report.contains("5"));
    }

    #[test]
    fn test_generate_json_report() {
        let result = AnalysisResult::new();
        let json = ReportGenerator::generate_json_report(&result).unwrap();
        assert!(json.contains("RustGuard"));
        assert!(json.contains("summary"));
    }

    #[test]
    fn test_generate_stats_report() {
        let mut result = AnalysisResult::new();
        result.total_files_scanned = 10;

        let stats = ReportGenerator::generate_stats_report(&result);
        assert!(stats.contains("10"));
    }
}
