/// Main analyzer module
/// 
/// Detects dangerous patterns, assertions, panics, and other issues in Rust code.

use crate::models::{BugReport, IssueCategory, SeverityLevel};
use anyhow::Result;
use log::debug;
use regex::Regex;

/// Code analyzer
pub struct CodeAnalyzer {
    unwrap_pattern: Regex,
    expect_pattern: Regex,
    panic_pattern: Regex,
    assert_pattern: Regex,
    unsafe_pattern: Regex,
    arithmetic_pattern: Regex,
}

impl CodeAnalyzer {
    /// Create a new analyzer with all patterns compiled
    pub fn new() -> Result<Self> {
        Ok(Self {
            unwrap_pattern: Regex::new(r"\.unwrap\s*\(\)")?,
            expect_pattern: Regex::new(r"\.expect\s*\(")?,
            panic_pattern: Regex::new(r"panic!\s*\(")?,
            assert_pattern: Regex::new(r"assert(?:_eq|_ne|!)?\s*\(")?,
            unsafe_pattern: Regex::new(r"\bunsafe\s*\{")?,
            arithmetic_pattern: Regex::new(r"(\w+)\s*([+\-*/])\s*(\w+)")?,
        })
    }

    /// Analyze source file and find all issues
    pub fn analyze(&self, source: &str, file_path: &std::path::Path) -> Result<Vec<BugReport>> {
        let mut bugs = Vec::new();

        for (line_num, line) in source.lines().enumerate() {
            let line_num = line_num + 1;

            // Check each pattern
            bugs.extend(self.find_unwraps(line, line_num, file_path));
            bugs.extend(self.find_expects(line, line_num, file_path));
            bugs.extend(self.find_panics(line, line_num, file_path));
            bugs.extend(self.find_assertions(line, line_num, file_path));
            bugs.extend(self.find_unsafe_blocks(line, line_num, file_path));
            bugs.extend(self.find_arithmetic_issues(line, line_num, file_path));
        }

        // Check for contradictory conditions
        bugs.extend(self.find_contradictions(source, file_path));

        debug!("Found {} issues in {}", bugs.len(), file_path.display());
        Ok(bugs)
    }

    /// Find all unwrap() calls
    fn find_unwraps(
        &self,
        line: &str,
        line_num: usize,
        file_path: &std::path::Path,
    ) -> Vec<BugReport> {
        let mut bugs = Vec::new();

        for mat in self.unwrap_pattern.find_iter(line) {
            let column = mat.start();
            let bug = BugReport::new(
                file_path.to_path_buf(),
                line_num,
                column,
                IssueCategory::UnwrapPanic,
                SeverityLevel::Warning,
                "Potentially panicking unwrap() call".to_string(),
                line.to_string(),
            )
            .with_suggestions(vec![
                "Consider using `match` or `if let` instead".to_string(),
                "Use `.ok()` and propagate error with `?`".to_string(),
                "Use `.unwrap_or()` or `.unwrap_or_else()`".to_string(),
            ]);

            bugs.push(bug);
        }

        bugs
    }

    /// Find all expect() calls
    fn find_expects(
        &self,
        line: &str,
        line_num: usize,
        file_path: &std::path::Path,
    ) -> Vec<BugReport> {
        let mut bugs = Vec::new();

        for mat in self.expect_pattern.find_iter(line) {
            let column = mat.start();
            let bug = BugReport::new(
                file_path.to_path_buf(),
                line_num,
                column,
                IssueCategory::ExpectPanic,
                SeverityLevel::Warning,
                "Potentially panicking expect() call".to_string(),
                line.to_string(),
            )
            .with_suggestions(vec![
                "Consider proper error handling".to_string(),
                "Use error propagation with `?`".to_string(),
                "Verify the condition before expect()".to_string(),
            ]);

            bugs.push(bug);
        }

        bugs
    }

    /// Find all panic! macros
    fn find_panics(
        &self,
        line: &str,
        line_num: usize,
        file_path: &std::path::Path,
    ) -> Vec<BugReport> {
        let mut bugs = Vec::new();

        for mat in self.panic_pattern.find_iter(line) {
            let column = mat.start();
            let bug = BugReport::new(
                file_path.to_path_buf(),
                line_num,
                column,
                IssueCategory::PanicMacro,
                SeverityLevel::Error,
                "Direct panic! macro call - will crash on execution".to_string(),
                line.to_string(),
            )
            .with_suggestions(vec![
                "Use `Result` types for error cases".to_string(),
                "Consider `unreachable!()` only for truly unreachable code".to_string(),
                "Use assertions only for invariants".to_string(),
            ]);

            bugs.push(bug);
        }

        bugs
    }

    /// Find all assertions
    fn find_assertions(
        &self,
        line: &str,
        line_num: usize,
        file_path: &std::path::Path,
    ) -> Vec<BugReport> {
        let mut bugs = Vec::new();

        for mat in self.assert_pattern.find_iter(line) {
            let column = mat.start();
            let bug = BugReport::new(
                file_path.to_path_buf(),
                line_num,
                column,
                IssueCategory::AssertionFailure,
                SeverityLevel::Info,
                "Assertion found - verify condition is correct".to_string(),
                line.to_string(),
            )
            .with_suggestions(vec![
                "Ensure the assertion condition is always true for valid input".to_string(),
                "Consider if this should be a check instead of an assertion".to_string(),
            ]);

            bugs.push(bug);
        }

        bugs
    }

    /// Find all unsafe blocks
    fn find_unsafe_blocks(
        &self,
        line: &str,
        line_num: usize,
        file_path: &std::path::Path,
    ) -> Vec<BugReport> {
        let mut bugs = Vec::new();

        for mat in self.unsafe_pattern.find_iter(line) {
            let column = mat.start();
            let bug = BugReport::new(
                file_path.to_path_buf(),
                line_num,
                column,
                IssueCategory::UnsafeBlock,
                SeverityLevel::Critical,
                "Unsafe block detected - requires careful analysis".to_string(),
                line.to_string(),
            )
            .with_suggestions(vec![
                "Verify all safety invariants are maintained".to_string(),
                "Document why the unsafe block is necessary".to_string(),
                "Consider safe alternatives".to_string(),
            ]);

            bugs.push(bug);
        }

        bugs
    }

    /// Find potential arithmetic issues
    fn find_arithmetic_issues(
        &self,
        line: &str,
        line_num: usize,
        file_path: &std::path::Path,
    ) -> Vec<BugReport> {
        let mut bugs = Vec::new();

        // Check for unchecked arithmetic in arithmetic operations
        if line.contains("+") || line.contains("-") || line.contains("*") || line.contains("/") {
            if !line.contains("checked") && !line.contains("wrapping") && !line.contains("saturating")
            {
                // Potential overflow/underflow without explicit handling
                if line.contains("as u8")
                    || line.contains("as u16")
                    || line.contains("as u32")
                    || line.contains("as i8")
                    || line.contains("as i16")
                    || line.contains("as i32")
                {
                    bugs.push(
                        BugReport::new(
                            file_path.to_path_buf(),
                            line_num,
                            0,
                            IssueCategory::ArithmeticOverflow,
                            SeverityLevel::Warning,
                            "Unchecked arithmetic cast could overflow".to_string(),
                            line.to_string(),
                        )
                        .with_suggestions(vec![
                            "Use `checked_*` methods for safe arithmetic".to_string(),
                            "Use `wrapping_*` if wrapping is intended".to_string(),
                            "Use `saturating_*` to clamp at boundaries".to_string(),
                        ]),
                    );
                }
            }
        }

        bugs
    }

    /// Find contradictory conditions
    fn find_contradictions(&self, source: &str, file_path: &std::path::Path) -> Vec<BugReport> {
        let mut bugs = Vec::new();
        let lines: Vec<&str> = source.lines().collect();

        for (idx, line) in lines.iter().enumerate() {
            let line_num = idx + 1;

            // Check for contradictory boolean operations
            if line.contains("&&") {
                if let Some(contradiction) = detect_contradiction(line) {
                    bugs.push(
                        BugReport::new(
                            file_path.to_path_buf(),
                            line_num,
                            0,
                            IssueCategory::ContradictoryCondition,
                            SeverityLevel::Error,
                            format!("Contradictory condition: {}", contradiction),
                            line.to_string(),
                        )
                        .with_suggestions(vec![
                            "Check the logical bounds".to_string(),
                            "Review the condition for errors".to_string(),
                        ]),
                    );
                }
            }
        }

        bugs
    }
}

impl Default for CodeAnalyzer {
    fn default() -> Self {
        Self::new().expect("Failed to initialize analyzer patterns")
    }
}

/// Detect obvious contradictions in conditions
fn detect_contradiction(line: &str) -> Option<String> {
    // Pattern: x > N && x < M where N >= M
    let re = Regex::new(r"(\w+)\s*>\s*(\d+)\s*&&\s*\1\s*<\s*(\d+)").ok()?;
    if let Some(caps) = re.captures(line) {
        let var = caps.get(1)?.as_str();
        let left: i64 = caps.get(2)?.as_str().parse().ok()?;
        let right: i64 = caps.get(3)?.as_str().parse().ok()?;

        if left >= right {
            return Some(format!(
                "{} > {} && {} < {} is always false",
                var, left, var, right
            ));
        }
    }

    // Pattern: x >= N && x <= M where N > M
    let re = Regex::new(r"(\w+)\s*>=\s*(\d+)\s*&&\s*\1\s*<=\s*(\d+)").ok()?;
    if let Some(caps) = re.captures(line) {
        let var = caps.get(1)?.as_str();
        let left: i64 = caps.get(2)?.as_str().parse().ok()?;
        let right: i64 = caps.get(3)?.as_str().parse().ok()?;

        if left > right {
            return Some(format!(
                "{} >= {} && {} <= {} is always false",
                var, left, var, right
            ));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_find_unwraps() -> Result<()> {
        let analyzer = CodeAnalyzer::new()?;
        let file = PathBuf::from("test.rs");
        let line = "let x = some_option.unwrap();";

        let bugs = analyzer.find_unwraps(line, 1, &file);
        assert_eq!(bugs.len(), 1);
        assert_eq!(bugs[0].category, IssueCategory::UnwrapPanic);
        Ok(())
    }

    #[test]
    fn test_find_panics() -> Result<()> {
        let analyzer = CodeAnalyzer::new()?;
        let file = PathBuf::from("test.rs");
        let line = "panic!(\"Something went wrong\");";

        let bugs = analyzer.find_panics(line, 1, &file);
        assert_eq!(bugs.len(), 1);
        assert_eq!(bugs[0].severity, SeverityLevel::Error);
        Ok(())
    }

    #[test]
    fn test_contradiction_detection() {
        let contradiction = detect_contradiction("if x > 10 && x < 5");
        assert!(contradiction.is_some());
        assert!(contradiction.unwrap().contains("always false"));
    }
}
