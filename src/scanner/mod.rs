/// File scanner module
/// 
/// Recursively discovers and loads Rust source files from directories.

use crate::models::FileMetadata;
use anyhow::{anyhow, Result};
use log::info;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// File scanner for discovering Rust source files
pub struct FileScanner {
    root_path: PathBuf,
    exclude_patterns: Vec<String>,
}

impl FileScanner {
    /// Create a new file scanner
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            root_path,
            exclude_patterns: vec![
                "target".to_string(),
                ".git".to_string(),
                ".gitignore".to_string(),
                "node_modules".to_string(),
            ],
        }
    }

    /// Check if a path should be excluded
    fn should_exclude(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy().to_lowercase();
        self.exclude_patterns
            .iter()
            .any(|pattern| path_str.contains(&pattern.to_lowercase()))
    }

    /// Scan directory recursively for Rust files
    pub fn scan(&self) -> Result<Vec<PathBuf>> {
        info!("Scanning directory: {}", self.root_path.display());
        
        let mut rust_files = Vec::new();

        for entry in WalkDir::new(&self.root_path)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| !self.should_exclude(e.path()))
        {
            let path = entry.path();
            
            // Check if it's a .rs file
            if path.extension().map_or(false, |ext| ext == "rs") {
                rust_files.push(path.to_path_buf());
                info!("Found Rust file: {}", path.display());
            }
        }

        if rust_files.is_empty() {
            return Err(anyhow!("No Rust files found in {}", self.root_path.display()));
        }

        info!("Found {} Rust files", rust_files.len());
        Ok(rust_files)
    }

    /// Scan a single file and load metadata
    pub fn scan_file(&self, path: &Path) -> Result<FileMetadata> {
        if !path.exists() {
            return Err(anyhow!("File not found: {}", path.display()));
        }

        if !path.extension().map_or(false, |ext| ext == "rs") {
            return Err(anyhow!("Not a Rust file: {}", path.display()));
        }

        FileMetadata::new(path.to_path_buf())
    }

    /// Load content of a Rust file
    pub fn load_file(&self, path: &Path) -> Result<String> {
        std::fs::read_to_string(path)
            .map_err(|e| anyhow!("Failed to read {}: {}", path.display(), e))
    }

    /// Get all files in directory and their metadata
    pub fn scan_with_metadata(&self) -> Result<Vec<FileMetadata>> {
        let files = self.scan()?;
        let mut metadata = Vec::new();

        for file_path in files {
            match FileMetadata::new(file_path) {
                Ok(fm) => metadata.push(fm),
                Err(e) => {
                    log::warn!("Failed to get metadata: {}", e);
                }
            }
        }

        Ok(metadata)
    }

    /// Count total lines in all Rust files
    pub fn count_total_lines(&self) -> Result<usize> {
        let files = self.scan()?;
        let mut total_lines = 0;

        for file_path in files {
            match std::fs::read_to_string(&file_path) {
                Ok(content) => total_lines += content.lines().count(),
                Err(e) => log::warn!("Failed to count lines in {}: {}", file_path.display(), e),
            }
        }

        Ok(total_lines)
    }

    /// Validate that the root path exists and is a directory
    pub fn validate(&self) -> Result<()> {
        if !self.root_path.exists() {
            return Err(anyhow!("Path does not exist: {}", self.root_path.display()));
        }

        if !self.root_path.is_dir() {
            return Err(anyhow!(
                "Path is not a directory: {}",
                self.root_path.display()
            ));
        }

        Ok(())
    }

    /// Add exclude pattern
    pub fn add_exclude(&mut self, pattern: String) {
        self.exclude_patterns.push(pattern);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_exclude_patterns() {
        let scanner = FileScanner::new(PathBuf::from("/tmp"));
        let target_path = Path::new("/tmp/target/debug/main.rs");
        assert!(scanner.should_exclude(target_path));

        let normal_path = Path::new("/tmp/src/main.rs");
        assert!(!scanner.should_exclude(normal_path));
    }

    #[test]
    fn test_scanner_finds_rust_files() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let src_dir = temp_dir.path().join("src");
        fs::create_dir(&src_dir)?;
        fs::write(src_dir.join("main.rs"), "fn main() {}")?;
        fs::write(src_dir.join("lib.rs"), "pub fn hello() {}")?;

        let scanner = FileScanner::new(temp_dir.path().to_path_buf());
        let files = scanner.scan()?;

        assert_eq!(files.len(), 2);
        Ok(())
    }
}
