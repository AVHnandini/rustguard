/// Data models for RustGuard
/// 
/// This module defines all core data structures used throughout the analysis pipeline:
/// - BugReport: Individual detected issues
/// - SeverityLevel: Risk assessment categories
/// - AnalysisResult: Complete analysis output
/// - FileMetadata: Source file information

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Severity level of detected issues
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum SeverityLevel {
    Info,
    Warning,
    Error,
    Critical,
}

impl SeverityLevel {
    pub fn as_str(&self) -> &str {
        match self {
            SeverityLevel::Info => "INFO",
            SeverityLevel::Warning => "WARNING",
            SeverityLevel::Error => "ERROR",
            SeverityLevel::Critical => "CRITICAL",
        }
    }

    pub fn color_code(&self) -> &str {
        match self {
            SeverityLevel::Info => "\x1b[36m", // cyan
            SeverityLevel::Warning => "\x1b[33m", // yellow
            SeverityLevel::Error => "\x1b[31m", // red
            SeverityLevel::Critical => "\x1b[35m", // magenta
        }
    }
}

/// Category of detected issue
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum IssueCategory {
    AssertionFailure,
    UnwrapPanic,
    ExpectPanic,
    UnsafeBlock,
    ArithmeticOverflow,
    NullPointer,
    ContradictoryCondition,
    UnreachableCode,
    DataRace,
    PanicMacro,
}

impl IssueCategory {
    pub fn as_str(&self) -> &str {
        match self {
            IssueCategory::AssertionFailure => "Assertion Failure",
            IssueCategory::UnwrapPanic => "Unwrap Panic",
            IssueCategory::ExpectPanic => "Expect Panic",
            IssueCategory::UnsafeBlock => "Unsafe Block",
            IssueCategory::ArithmeticOverflow => "Arithmetic Overflow",
            IssueCategory::NullPointer => "Null Pointer",
            IssueCategory::ContradictoryCondition => "Contradictory Condition",
            IssueCategory::UnreachableCode => "Unreachable Code",
            IssueCategory::DataRace => "Data Race",
            IssueCategory::PanicMacro => "Panic Macro",
        }
    }
}

/// A single detected bug or issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BugReport {
    pub id: String,
    pub file_path: PathBuf,
    pub line: usize,
    pub column: usize,
    pub category: IssueCategory,
    pub severity: SeverityLevel,
    pub message: String,
    pub code_snippet: String,
    pub suggestions: Vec<String>,
    pub timestamp: String,
}

impl BugReport {
    pub fn new(
        file_path: PathBuf,
        line: usize,
        column: usize,
        category: IssueCategory,
        severity: SeverityLevel,
        message: String,
        code_snippet: String,
    ) -> Self {
        let id = format!("BUG-{:x}", uuid_simple());
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        Self {
            id,
            file_path,
            line,
            column,
            category,
            severity,
            message,
            code_snippet,
            suggestions: Vec::new(),
            timestamp,
        }
    }

    pub fn with_suggestions(mut self, suggestions: Vec<String>) -> Self {
        self.suggestions = suggestions;
        self
    }
}

/// File metadata during scanning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub path: PathBuf,
    pub name: String,
    pub lines: usize,
    pub bytes: usize,
    pub is_test: bool,
    pub is_lib: bool,
    pub last_modified: String,
}

impl FileMetadata {
    pub fn new(path: PathBuf) -> anyhow::Result<Self> {
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let content = std::fs::read_to_string(&path)?;
        let lines = content.lines().count();
        let bytes = content.len();

        let is_test = path.to_string_lossy().contains("test") || 
                      path.to_string_lossy().contains("tests");
        let is_lib = name == "lib.rs";

        let metadata = std::fs::metadata(&path)?;
        let modified = metadata.modified()?;
        let duration = modified.elapsed().unwrap_or_default();
        let last_modified = format!("{:.0}s ago", duration.as_secs());

        Ok(Self {
            path,
            name,
            lines,
            bytes,
            is_test,
            is_lib,
            last_modified,
        })
    }
}

/// Results from analyzing a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAnalysisResult {
    pub file_path: PathBuf,
    pub bugs: Vec<BugReport>,
    pub analysis_time_ms: u128,
    pub file_size_bytes: usize,
    pub suspicious_patterns: usize,
    pub safe_patterns: usize,
}

impl FileAnalysisResult {
    pub fn new(file_path: PathBuf) -> Self {
        Self {
            file_path,
            bugs: Vec::new(),
            analysis_time_ms: 0,
            file_size_bytes: 0,
            suspicious_patterns: 0,
            safe_patterns: 0,
        }
    }
}

/// Complete analysis results for all files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub total_files_scanned: usize,
    pub total_bugs_found: usize,
    pub bugs_by_severity: HashMap<String, usize>,
    pub bugs_by_category: HashMap<String, usize>,
    pub all_bugs: Vec<BugReport>,
    pub file_results: Vec<FileAnalysisResult>,
    pub total_analysis_time_ms: u128,
    pub total_lines_analyzed: usize,
}

impl AnalysisResult {
    pub fn new() -> Self {
        Self {
            total_files_scanned: 0,
            total_bugs_found: 0,
            bugs_by_severity: HashMap::new(),
            bugs_by_category: HashMap::new(),
            all_bugs: Vec::new(),
            file_results: Vec::new(),
            total_analysis_time_ms: 0,
            total_lines_analyzed: 0,
        }
    }

    pub fn add_bug(&mut self, bug: BugReport) {
        let severity_key = bug.severity.as_str().to_string();
        let category_key = bug.category.as_str().to_string();

        *self.bugs_by_severity.entry(severity_key).or_insert(0) += 1;
        *self.bugs_by_category.entry(category_key).or_insert(0) += 1;

        self.all_bugs.push(bug);
        self.total_bugs_found += 1;
    }

    pub fn critical_count(&self) -> usize {
        self.bugs_by_severity.get("CRITICAL").copied().unwrap_or(0)
    }

    pub fn error_count(&self) -> usize {
        self.bugs_by_severity.get("ERROR").copied().unwrap_or(0)
    }

    pub fn warning_count(&self) -> usize {
        self.bugs_by_severity.get("WARNING").copied().unwrap_or(0)
    }
}

impl Default for AnalysisResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Simple UUID-like ID generator
fn uuid_simple() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();
    
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(now.as_nanos() as u64);
    hasher.finish()
}
