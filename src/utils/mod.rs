/// Utility functions for RustGuard
/// 
/// Provides:
/// - Terminal formatting and colors
/// - Progress tracking
/// - String utilities
/// - Path utilities

use std::path::Path;

/// Pretty-print a file path relative to workspace
pub fn format_path(path: &Path, max_len: usize) -> String {
    let path_str = path.to_string_lossy().to_string();
    if path_str.len() > max_len {
        format!("...{}", &path_str[path_str.len() - max_len..])
    } else {
        path_str
    }
}

/// Format a code snippet for display
pub fn format_snippet(snippet: &str, max_lines: usize) -> String {
    snippet
        .lines()
        .take(max_lines)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Create a horizontal separator line
pub fn separator(width: usize, char: char) -> String {
    std::iter::repeat(char).take(width).collect()
}

/// Format bytes as human readable size
pub fn format_bytes(bytes: usize) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_idx])
}

/// Format duration in milliseconds
pub fn format_duration(ms: u128) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else {
        format!("{:.2}s", ms as f64 / 1000.0)
    }
}

/// Create a progress message
pub fn progress_message(current: usize, total: usize, prefix: &str) -> String {
    let percentage = if total == 0 {
        100
    } else {
        (current as f64 / total as f64 * 100.0) as usize
    };
    format!("{} [{}/{}] {}%", prefix, current, total, percentage)
}

/// Terminal color codes
pub mod colors {
    use colored::Colorize;

    pub fn success(s: &str) -> String {
        s.green().to_string()
    }

    pub fn error(s: &str) -> String {
        s.red().to_string()
    }

    pub fn warning(s: &str) -> String {
        s.yellow().to_string()
    }

    pub fn info(s: &str) -> String {
        s.cyan().to_string()
    }

    pub fn highlight(s: &str) -> String {
        s.bright_white().bold().to_string()
    }

    pub fn muted(s: &str) -> String {
        s.dimmed().to_string()
    }
}

/// Get terminal width
pub fn terminal_width() -> usize {
    crossterm::terminal::size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80)
}

/// Box drawing characters for nice UI
pub mod box_chars {
    pub const HORIZONTAL: &str = "─";
    pub const VERTICAL: &str = "│";
    pub const TOP_LEFT: &str = "┌";
    pub const TOP_RIGHT: &str = "┐";
    pub const BOTTOM_LEFT: &str = "└";
    pub const BOTTOM_RIGHT: &str = "┘";
    pub const T_DOWN: &str = "┬";
    pub const T_UP: &str = "┴";
    pub const T_RIGHT: &str = "├";
    pub const T_LEFT: &str = "┤";
    pub const CROSS: &str = "┼";
}

/// Draw a box around text
pub fn draw_box(content: &str, _title: Option<&str>) -> String {
    let lines: Vec<&str> = content.lines().collect();
    if lines.is_empty() {
        return String::new();
    }

    let width = lines.iter().map(|l| l.len()).max().unwrap_or(0) + 2;
    let mut result = String::new();

    // Top border
    result.push_str(box_chars::TOP_LEFT);
    result.push_str(&box_chars::HORIZONTAL.repeat(width));
    result.push_str(box_chars::TOP_RIGHT);
    result.push('\n');

    // Content
    for line in &lines {
        result.push_str(box_chars::VERTICAL);
        result.push(' ');
        result.push_str(line);
        result.push_str(&" ".repeat(width.saturating_sub(line.len() + 1)));
        result.push_str(box_chars::VERTICAL);
        result.push('\n');
    }

    // Bottom border
    result.push_str(box_chars::BOTTOM_LEFT);
    result.push_str(&box_chars::HORIZONTAL.repeat(width));
    result.push_str(box_chars::BOTTOM_RIGHT);

    result
}

/// Indent text by N spaces
pub fn indent(text: &str, spaces: usize) -> String {
    let prefix = " ".repeat(spaces);
    text.lines()
        .map(|line| format!("{}{}", prefix, line))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.00 MB");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(500), "500ms");
        assert_eq!(format_duration(2000), "2.00s");
    }

    #[test]
    fn test_progress_message() {
        let msg = progress_message(5, 10, "Testing");
        assert!(msg.contains("50%"));
    }
}
