use anyhow::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ParsedTerminalOutput {
    pub assertions_checked: usize,
    pub violations_found: usize,
    pub unsafe_operations: usize,
    pub branch_coverage: Option<f64>,
    pub panics_detected: usize,
    pub overflow_risks: usize,
    pub runtime_seconds: Option<f64>,
    pub warnings: Vec<String>,
    pub violations: Vec<ParsedViolation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedViolation {
    pub label: String,
    pub severity: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AnalyticsSummary {
    pub coverage_percent: f64,
    pub assertions_checked: usize,
    pub violations_found: usize,
    pub unsafe_operations: usize,
    pub branch_coverage: f64,
    pub panics_detected: usize,
    pub overflow_risks: usize,
}

pub fn parse_terminal_output(output: &str) -> ParsedTerminalOutput {
    let mut parsed = ParsedTerminalOutput::default();

    parsed.assertions_checked = capture_usize(output, r"Assertions checked:\s*(\d+)");
    parsed.violations_found = capture_usize(output, r"Potential violations?:\s*(\d+)");
    parsed.unsafe_operations = capture_usize(output, r"Unsafe memory accesses?:\s*(\d+)");
    parsed.panics_detected = capture_usize(output, r"Potential panics detected:\s*(\d+)");
    parsed.overflow_risks = capture_usize(output, r"Overflow violations?:\s*(\d+)");

    if let Ok(regex) = Regex::new(r"Condition coverage:\s*(\d+(?:\.\d+)?)%") {
        if let Some(caps) = regex.captures(output) {
            parsed.branch_coverage = caps.get(1).and_then(|m| m.as_str().parse::<f64>().ok());
        }
    }

    if let Ok(regex) = Regex::new(r"Verification runtime:\s*(\d+(?:\.\d+)?)s") {
        if let Some(caps) = regex.captures(output) {
            parsed.runtime_seconds = caps.get(1).and_then(|m| m.as_str().parse::<f64>().ok());
        }
    }

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("warning:") || trimmed.starts_with("warn:") {
            parsed.warnings.push(trimmed.to_string());
        }

        if trimmed.contains("violation") || trimmed.contains("panic") || trimmed.contains("unsafe") {
            parsed.violations.push(ParsedViolation {
                label: trimmed.split(':').next().unwrap_or("violation").trim().to_string(),
                severity: classify_severity(trimmed).to_string(),
                detail: trimmed.to_string(),
            });
        }
    }

    if parsed.violations_found == 0 {
        parsed.violations_found = parsed.violations.len();
    }

    parsed
}

pub fn parse_json_report(source: &str) -> Result<AnalyticsSummary> {
    let value: serde_json::Value = serde_json::from_str(source)?;

    Ok(AnalyticsSummary {
        coverage_percent: value
            .pointer("/summary/coverage_percent")
            .and_then(|value| value.as_f64())
            .unwrap_or_default(),
        assertions_checked: value
            .pointer("/summary/assertions_checked")
            .and_then(|value| value.as_u64())
            .unwrap_or_default() as usize,
        violations_found: value
            .pointer("/summary/violations_found")
            .and_then(|value| value.as_u64())
            .unwrap_or_default() as usize,
        unsafe_operations: value
            .pointer("/summary/unsafe_operations")
            .and_then(|value| value.as_u64())
            .unwrap_or_default() as usize,
        branch_coverage: value
            .pointer("/summary/branch_coverage")
            .and_then(|value| value.as_f64())
            .unwrap_or_default(),
        panics_detected: value
            .pointer("/summary/panics_detected")
            .and_then(|value| value.as_u64())
            .unwrap_or_default() as usize,
        overflow_risks: value
            .pointer("/summary/overflow_risks")
            .and_then(|value| value.as_u64())
            .unwrap_or_default() as usize,
    })
}

fn classify_severity(line: &str) -> &'static str {
    let lower = line.to_lowercase();
    if lower.contains("panic") || lower.contains("unsafe") {
        "critical"
    } else if lower.contains("overflow") || lower.contains("violation") {
        "error"
    } else {
        "warning"
    }
}

fn capture_usize(source: &str, pattern: &str) -> usize {
    Regex::new(pattern)
        .ok()
        .and_then(|regex| regex.captures(source))
        .and_then(|captures| captures.get(1))
        .and_then(|value| value.as_str().parse::<usize>().ok())
        .unwrap_or_default()
}