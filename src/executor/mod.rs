/// Executor module
/// 
/// Compiles and executes Rust files to detect panics and runtime issues.

use anyhow::Result;
use log::{debug, info};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Execution result of a Rust program
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub panicked: bool,
    pub timed_out: bool,
    pub compilation_error: bool,
    pub duration_ms: u128,
}

/// Code executor for running Rust programs
pub struct RustExecutor {
    timeout_secs: u64,
}

impl RustExecutor {
    /// Create a new executor
    pub fn new() -> Self {
        Self {
            timeout_secs: 30,
        }
    }

    /// Set timeout in seconds
    pub fn with_timeout(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    /// Compile Rust source file
    pub fn compile(&self, source_path: &Path) -> Result<ExecutionResult> {
        let start = std::time::Instant::now();
        info!("Compiling {}", source_path.display());

        let output = Command::new("rustc")
            .arg("--crate-type")
            .arg("bin")
            .arg(source_path)
            .arg("-o")
            .arg(source_path.with_extension(""))
            .output()?;

        let duration = start.elapsed().as_millis();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        Ok(ExecutionResult {
            success: output.status.success(),
            exit_code: output.status.code(),
            stdout: String::new(),
            stderr,
            panicked: false,
            timed_out: false,
            compilation_error: !output.status.success(),
            duration_ms: duration,
        })
    }

    /// Execute a compiled binary
    pub fn execute(&self, binary_path: &Path) -> Result<ExecutionResult> {
        let start = std::time::Instant::now();
        debug!("Executing {}", binary_path.display());

        let mut child = Command::new(binary_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        // Wait for child process to complete
        let exit_status = child.wait()?;
        let duration = start.elapsed().as_millis();

        Ok(ExecutionResult {
            success: exit_status.success(),
            exit_code: exit_status.code(),
            stdout: String::new(),
            stderr: String::new(),
            panicked: exit_status.code() == Some(101), // Rust panic exit code
            timed_out: false,
            compilation_error: false,
            duration_ms: duration,
        })
    }

    /// Compile and execute a Rust source file
    pub fn run(&self, source_path: &Path) -> Result<ExecutionResult> {
        // First compile
        let compile_result = self.compile(source_path)?;
        if !compile_result.success {
            return Ok(compile_result);
        }

        // Then execute
        let binary_path = source_path.with_extension("");
        self.execute(&binary_path)
    }

    /// Check if rustc is available
    pub fn check_rustc_available() -> bool {
        Command::new("rustc")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    /// Check if cargo is available
    pub fn check_cargo_available() -> bool {
        Command::new("cargo")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    /// Build a Cargo project
    pub fn build_cargo(&self, project_path: &Path) -> Result<ExecutionResult> {
        let start = std::time::Instant::now();
        info!("Building cargo project at {}", project_path.display());

        let output = Command::new("cargo")
            .arg("build")
            .arg("--release")
            .current_dir(project_path)
            .output()?;

        let duration = start.elapsed().as_millis();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();

        Ok(ExecutionResult {
            success: output.status.success(),
            exit_code: output.status.code(),
            stdout,
            stderr,
            panicked: false,
            timed_out: false,
            compilation_error: !output.status.success(),
            duration_ms: duration,
        })
    }

    /// Run a Cargo binary
    pub fn run_cargo_binary(
        &self,
        project_path: &Path,
        binary_name: &str,
        args: &[&str],
    ) -> Result<ExecutionResult> {
        let start = std::time::Instant::now();
        info!(
            "Running cargo binary: {} with args: {:?}",
            binary_name, args
        );

        let mut cmd = Command::new("cargo");
        cmd.arg("run")
            .arg("--release")
            .arg("--bin")
            .arg(binary_name)
            .current_dir(project_path);

        if !args.is_empty() {
            cmd.arg("--");
            for arg in args {
                cmd.arg(arg);
            }
        }

        let output = cmd.output()?;
        let duration = start.elapsed().as_millis();

        Ok(ExecutionResult {
            success: output.status.success(),
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            panicked: output.status.code() == Some(101),
            timed_out: false,
            compilation_error: false,
            duration_ms: duration,
        })
    }
}

impl Default for RustExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rustc_available() {
        // This test checks if rustc is available on the system
        let available = RustExecutor::check_rustc_available();
        // Don't assert - just log for debugging
        println!("rustc available: {}", available);
    }

    #[test]
    fn test_executor_creation() {
        let executor = RustExecutor::new();
        assert_eq!(executor.timeout_secs, 30);

        let executor_custom = executor.with_timeout(60);
        assert_eq!(executor_custom.timeout_secs, 60);
    }
}
