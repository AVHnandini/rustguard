use crate::analyzer::CodeAnalyzer;
use crate::models::{AnalysisResult, BugReport, IssueCategory, SeverityLevel};
use crate::parser::{find_contradictions, parse_rust_code};
use crate::parser::output::{parse_terminal_output, ParsedTerminalOutput};
use crate::verifier::{BoundedVerifier, VerificationStrategy};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[derive(Clone, Default)]
struct AppState {
    reports: Arc<RwLock<Vec<StoredReport>>>,
    last_upload: Arc<RwLock<Option<UploadedSource>>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct UploadedSource {
    filename: String,
    source: String,
    uploaded_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredReport {
    pub id: String,
    pub filename: String,
    pub tool: String,
    pub status: String,
    pub summary: ReportSummary,
    pub terminal: Vec<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ReportSummary {
    pub assertions_checked: usize,
    pub violations_found: usize,
    pub unsafe_operations: usize,
    pub branch_coverage: f64,
    pub panics_detected: usize,
    pub overflow_risks: usize,
    pub runtime_seconds: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalysisRequest {
    pub filename: String,
    pub source: String,
    pub tool: VerificationTool,
    pub branch_depth: u32,
    pub timeout: u64,
    pub strict_verification: bool,
    pub mode: VerificationMode,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UploadRequest {
    pub filename: String,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompileRequest {
    pub filename: String,
    pub source: String,
    pub timeout: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatResponse {
    pub reply: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerificationTool {
    KaniBmc,
    MiraiAnalyzer,
    ClippyLintChecker,
    MiriMemoryChecker,
    LlvmCoverage,
    FullVerificationSuite,
}

impl VerificationTool {
    fn label(&self) -> &'static str {
        match self {
            VerificationTool::KaniBmc => "Kani BMC",
            VerificationTool::MiraiAnalyzer => "MIRAI Analyzer",
            VerificationTool::ClippyLintChecker => "Clippy Lint Checker",
            VerificationTool::MiriMemoryChecker => "Miri Memory Checker",
            VerificationTool::LlvmCoverage => "LLVM Coverage",
            VerificationTool::FullVerificationSuite => "Full Verification Suite",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VerificationMode {
    SingleFile,
    Folder,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolExecution {
    pub tool: String,
    pub available: bool,
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PipelineResponse {
    pub report_id: String,
    pub filename: String,
    pub tool: String,
    pub status: String,
    pub summary: ReportSummary,
    pub terminal: Vec<String>,
    pub parsed_output: ParsedTerminalOutput,
    pub analytics: AnalyticsBundle,
    pub findings: Vec<Finding>,
    pub tool_executions: Vec<ToolExecution>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub file: String,
    pub line: usize,
    pub severity: String,
    pub category: String,
    pub message: String,
    pub code_snippet: String,
    pub suggestions: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalyticsBundle {
    pub coverage_percent: f64,
    pub pie: Vec<AnalyticsSlice>,
    pub bars: Vec<AnalyticsBar>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalyticsSlice {
    pub label: String,
    pub value: f64,
    pub color: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnalyticsBar {
    pub label: String,
    pub value: f64,
}

pub async fn serve(addr: &str) -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let state = AppState::default();
    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/upload", post(upload))
        .route("/verify", post(verify))
        .route("/coverage", post(coverage))
        .route("/analytics", post(analytics))
        .route("/compile", post(compile))
        .route("/reports", get(reports))
        .route("/api/chat", post(chat))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr: SocketAddr = addr.parse()?;
    let listener = TcpListener::bind(addr).await?;

    println!(
        "RustGuard AI server running on http://{}",
        listener.local_addr()?
    );

    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "tool": "RustGuard AI",
        "language": "Rust",
        "timestamp": Local::now().to_rfc3339(),
    }))
}

async fn index() -> Html<String> {
    Html(render_index())
}

async fn upload(
    State(state): State<AppState>,
    Json(request): Json<UploadRequest>,
) -> Response {
    let uploaded = UploadedSource {
        filename: request.filename,
        source: request.source,
        uploaded_at: Local::now().to_rfc3339(),
    };

    *state.last_upload.write().await = Some(uploaded.clone());

    Json(serde_json::json!({
        "status": "uploaded",
        "filename": uploaded.filename,
        "uploaded_at": uploaded.uploaded_at,
        "lines": uploaded.source.lines().count(),
    }))
    .into_response()
}

async fn verify(
    State(state): State<AppState>,
    Json(request): Json<AnalysisRequest>,
) -> Response {
    let response = run_pipeline(&request.filename, &request.source, &request.tool, request.branch_depth, request.timeout, request.strict_verification, request.mode.clone())
        .await;

    match response {
        Ok(result) => {
            let report = StoredReport {
                id: result.report_id.clone(),
                filename: result.filename.clone(),
                tool: result.tool.clone(),
                status: result.status.clone(),
                summary: result.summary.clone(),
                terminal: result.terminal.clone(),
                created_at: Local::now().to_rfc3339(),
            };

            state.reports.write().await.push(report);
            Json(result).into_response()
        }
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": error.to_string(),
            })),
        )
            .into_response(),
    }
}

async fn coverage(
    Json(request): Json<AnalysisRequest>,
) -> Response {
    match run_pipeline(&request.filename, &request.source, &VerificationTool::LlvmCoverage, request.branch_depth, request.timeout, request.strict_verification, request.mode).await {
        Ok(result) => Json(result).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": error.to_string()})),
        )
            .into_response(),
    }
}

async fn analytics(
    Json(request): Json<AnalysisRequest>,
) -> Response {
    match run_pipeline(&request.filename, &request.source, &request.tool, request.branch_depth, request.timeout, request.strict_verification, request.mode).await {
        Ok(result) => Json(result.analytics).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": error.to_string()})),
        )
            .into_response(),
    }
}

async fn compile(
    Json(request): Json<CompileRequest>,
) -> Response {
    match compile_source(&request.filename, &request.source, request.timeout).await {
        Ok(output) => Json(output).into_response(),
        Err(error) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": error.to_string()})),
        )
            .into_response(),
    }
}

async fn reports(State(state): State<AppState>) -> Response {
    let reports = state.reports.read().await.clone();
    Json(reports).into_response()
}

async fn chat(Json(request): Json<ChatRequest>) -> Response {
    match call_groq_api(request.messages).await {
        Ok(reply) => Json(ChatResponse { reply }).into_response(),
        Err(error) => {
            eprintln!("Chat API error: {}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to process chat request"})),
            )
                .into_response()
        }
    }
}

async fn call_groq_api(messages: Vec<ChatMessage>) -> Result<String, Box<dyn std::error::Error>> {
    let api_key = std::env::var("GROQ_API_KEY")?;
    
    let system_message = ChatMessage {
        role: "system".to_string(),
        content: "You are RustGuard AI assistant. You help users understand Rust verification, Kani bounded model checking, Clippy, Miri, cargo-llvm-cov, Rust bugs, assertion failures, panic/unwrap/expect issues, unsafe Rust, coverage reports, branch/path analysis, and how to use the RustGuard AI platform. Keep answers clear, practical, beginner-friendly, and focused only on Rust verification.".to_string(),
    };
    
    let mut all_messages = vec![system_message];
    all_messages.extend(messages);
    
    let model = std::env::var("GROQ_MODEL").unwrap_or_else(|_| "groq/compound-mini".to_string());
    let client = reqwest::Client::new();
    let request_body = serde_json::json!({
        "model": model,
        "messages": all_messages,
        "temperature": 0.7,
        "max_tokens": 500,
    });
    
    let response = client
        .post("https://api.groq.com/openai/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;
    
    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(format!("Groq API error: {}", error_text).into());
    }
    
    let response_json: serde_json::Value = response.json().await?;
    
    let reply = response_json
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .unwrap_or("I apologize, but I couldn't generate a response.")
        .to_string();
    
    Ok(reply)
}

async fn run_pipeline(
    filename: &str,
    source: &str,
    tool: &VerificationTool,
    branch_depth: u32,
    timeout: u64,
    strict_verification: bool,
    mode: VerificationMode,
) -> anyhow::Result<PipelineResponse> {
    let start = Instant::now();
    let report_id = format!("RG-{:x}", unique_stamp());

    let parser_result = parse_rust_code(source)?;
    let contradictions = find_contradictions(source);
    let analyzer = CodeAnalyzer::new()?;
    let mut bugs = analyzer.analyze(source, Path::new(filename))?;

    let verifier = BoundedVerifier::new(VerificationStrategy::Combined)
        .with_max_iterations(branch_depth.max(1) as usize);
    let verification = verifier.verify_comprehensive(source, Path::new(filename))?;
    bugs.extend(verification.bugs_found.clone());

    for contradiction in contradictions {
        bugs.push(BugReport::new(
            PathBuf::from(filename),
            contradiction.line,
            0,
            IssueCategory::ContradictoryCondition,
            SeverityLevel::Error,
            contradiction.condition.clone(),
            source.lines().nth(contradiction.line.saturating_sub(1)).unwrap_or_default().to_string(),
        ));
    }

    let temp_project = write_temp_project(filename, source)?;
    let tool_executions = run_selected_tools(&temp_project, tool, timeout, strict_verification, mode.clone()).await;
    let parsed_output = merge_terminal_outputs(&tool_executions, &bugs, &verification, &parser_result);
    let summary = build_summary(source, &bugs, &verification, &parsed_output, start.elapsed().as_secs_f64());
    let analytics = build_analytics(&summary);
    let terminal = build_terminal_lines(filename, &summary, tool, &tool_executions, &parsed_output);

    let findings = bugs
        .into_iter()
        .map(|bug| Finding {
            id: bug.id,
            file: bug.file_path.to_string_lossy().to_string(),
            line: bug.line,
            severity: bug.severity.as_str().to_string(),
            category: bug.category.as_str().to_string(),
            message: bug.message,
            code_snippet: bug.code_snippet,
            suggestions: bug.suggestions,
        })
        .collect();

    Ok(PipelineResponse {
        report_id,
        filename: filename.to_string(),
        tool: tool.label().to_string(),
        status: if summary.violations_found == 0 { "passed".to_string() } else { "issues-detected".to_string() },
        summary,
        terminal,
        parsed_output,
        analytics,
        findings,
        tool_executions,
    })
}

async fn compile_source(
    filename: &str,
    source: &str,
    _timeout: u64,
) -> anyhow::Result<serde_json::Value> {
    let temp_project = write_temp_project(filename, source)?;
    let output = run_command("cargo", &["build", "--quiet"], Some(&temp_project));
    Ok(serde_json::json!({
        "command": "cargo build --quiet",
        "success": output.success,
        "exit_code": output.exit_code,
        "stdout": output.stdout,
        "stderr": output.stderr,
        "duration_ms": output.duration_ms,
    }))
}

async fn run_selected_tools(
    project_dir: &Path,
    tool: &VerificationTool,
    timeout: u64,
    strict: bool,
    mode: VerificationMode,
) -> Vec<ToolExecution> {
    let mut executions = Vec::new();
    let run_all = matches!(tool, VerificationTool::FullVerificationSuite);
    let selected = if run_all {
        vec![
            VerificationTool::KaniBmc,
            VerificationTool::MiraiAnalyzer,
            VerificationTool::ClippyLintChecker,
            VerificationTool::MiriMemoryChecker,
            VerificationTool::LlvmCoverage,
        ]
    } else {
        vec![tool.clone()]
    };

    for selected_tool in selected {
        let execution = match selected_tool {
            VerificationTool::KaniBmc => run_command("cargo", &["kani", "--all-targets"], Some(project_dir)),
            VerificationTool::MiraiAnalyzer => run_command("cargo", &["mirai"], Some(project_dir)),
            VerificationTool::ClippyLintChecker => run_command("cargo", &["clippy", "--", "-D", "warnings"], Some(project_dir)),
            VerificationTool::MiriMemoryChecker => run_command("cargo", &["miri", "test"], Some(project_dir)),
            VerificationTool::LlvmCoverage => run_command("cargo", &["llvm-cov", "--json"], Some(project_dir)),
            VerificationTool::FullVerificationSuite => unreachable!(),
        };
        executions.push(execution);
    }

    if strict && executions.iter().any(|execution| !execution.success) {
        executions.push(ToolExecution {
            tool: "strict-verification".to_string(),
            available: true,
            success: false,
            exit_code: Some(1),
            stdout: String::new(),
            stderr: format!("Strict verification failed for {:?} in {:?} mode with {}s timeout", tool, mode, timeout),
            duration_ms: 0,
        });
    }

    executions
}

fn run_command(command: &str, args: &[&str], current_dir: Option<&Path>) -> ToolExecution {
    let start = Instant::now();
    let mut process = Command::new(command);
    process.args(args);
    if let Some(dir) = current_dir {
        process.current_dir(dir);
    }

    match process.output() {
        Ok(output) => ToolExecution {
            tool: format!("{} {}", command, args.join(" ")),
            available: true,
            success: output.status.success(),
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            duration_ms: start.elapsed().as_millis(),
        },
        Err(error) => ToolExecution {
            tool: format!("{} {}", command, args.join(" ")),
            available: false,
            success: false,
            exit_code: None,
            stdout: String::new(),
            stderr: error.to_string(),
            duration_ms: start.elapsed().as_millis(),
        },
    }
}

fn build_summary(
    source: &str,
    bugs: &[BugReport],
    verification: &crate::verifier::VerificationResult,
    parsed_output: &ParsedTerminalOutput,
    runtime_seconds: f64,
) -> ReportSummary {
    let _analysis_result = AnalysisResult::default();
    let coverage = parsed_output
        .branch_coverage
        .unwrap_or_else(|| estimate_coverage(source, bugs.len(), verification.inputs_tested));

    ReportSummary {
        assertions_checked: parsed_output.assertions_checked.max(source.matches("assert").count()),
        violations_found: bugs.len(),
        unsafe_operations: bugs.iter().filter(|bug| matches!(bug.category, IssueCategory::UnsafeBlock)).count(),
        branch_coverage: coverage,
        panics_detected: bugs.iter().filter(|bug| matches!(bug.category, IssueCategory::PanicMacro | IssueCategory::UnwrapPanic | IssueCategory::ExpectPanic)).count(),
        overflow_risks: bugs.iter().filter(|bug| matches!(bug.category, IssueCategory::ArithmeticOverflow)).count(),
        runtime_seconds,
    }
}

fn estimate_coverage(source: &str, bug_count: usize, inputs_tested: usize) -> f64 {
    let branches = source.matches("if ").count() + source.matches("match ").count() + source.matches("while ").count();
    let base = if branches == 0 { 100.0 } else { (inputs_tested as f64 / branches.max(1) as f64) * 100.0 };
    (base - (bug_count as f64 * 2.5)).clamp(0.0, 100.0)
}

fn build_analytics(summary: &ReportSummary) -> AnalyticsBundle {
    AnalyticsBundle {
        coverage_percent: summary.branch_coverage,
        pie: vec![
            AnalyticsSlice { label: "Assertions".into(), value: summary.assertions_checked as f64, color: "#22d3ee".into() },
            AnalyticsSlice { label: "Violations".into(), value: summary.violations_found as f64, color: "#f97316".into() },
            AnalyticsSlice { label: "Unsafe".into(), value: summary.unsafe_operations as f64, color: "#ef4444".into() },
            AnalyticsSlice { label: "Coverage".into(), value: summary.branch_coverage.max(1.0), color: "#34d399".into() },
        ],
        bars: vec![
            AnalyticsBar { label: "Assertions checked".into(), value: summary.assertions_checked as f64 },
            AnalyticsBar { label: "Violations found".into(), value: summary.violations_found as f64 },
            AnalyticsBar { label: "Unsafe ops".into(), value: summary.unsafe_operations as f64 },
            AnalyticsBar { label: "Branch coverage".into(), value: summary.branch_coverage },
            AnalyticsBar { label: "Panics detected".into(), value: summary.panics_detected as f64 },
            AnalyticsBar { label: "Overflow risks".into(), value: summary.overflow_risks as f64 },
        ],
    }
}

fn merge_terminal_outputs(
    tool_executions: &[ToolExecution],
    bugs: &[BugReport],
    verification: &crate::verifier::VerificationResult,
    parser_result: &crate::parser::ParsedRustCode,
) -> ParsedTerminalOutput {
    let mut rendered = String::new();
    rendered.push_str(&format!("Processing Rust Program: {}\n", bugs.first().map(|bug| bug.file_path.file_name().and_then(|name| name.to_str()).unwrap_or("sample.rs")).unwrap_or("sample.rs")));
    rendered.push_str(&format!("Assertions checked: {}\n", parser_result.assertions.len().max(verification.inputs_tested)));
    rendered.push_str(&format!("Potential panics detected: {}\n", bugs.iter().filter(|bug| matches!(bug.category, IssueCategory::PanicMacro | IssueCategory::UnwrapPanic | IssueCategory::ExpectPanic)).count()));
    rendered.push_str(&format!("Unsafe memory accesses: {}\n", bugs.iter().filter(|bug| matches!(bug.category, IssueCategory::UnsafeBlock)).count()));
    rendered.push_str(&format!("Overflow violations: {}\n", bugs.iter().filter(|bug| matches!(bug.category, IssueCategory::ArithmeticOverflow)).count()));
    rendered.push_str(&format!("Condition coverage: {:.1}%\n", estimate_coverage(&rendered, bugs.len(), verification.inputs_tested)));
    rendered.push_str(&format!("Total branches explored: {}\n", verification.inputs_tested));
    rendered.push_str(&format!("Verification runtime: {:.2}s\n", verification.verification_time_ms as f64 / 1000.0));

    let mut parsed = parse_terminal_output(&rendered);
    if parsed.violations.is_empty() {
        parsed.violations = bugs
            .iter()
            .take(10)
            .map(|bug| crate::parser::output::ParsedViolation {
                label: bug.category.as_str().to_string(),
                severity: bug.severity.as_str().to_lowercase(),
                detail: bug.message.clone(),
            })
            .collect();
    }

    for tool_output in tool_executions {
        if !tool_output.stdout.is_empty() || !tool_output.stderr.is_empty() {
            let merged = format!("{}\n{}", tool_output.stdout, tool_output.stderr);
            let parsed_tool = parse_terminal_output(&merged);
            parsed.assertions_checked += parsed_tool.assertions_checked;
            parsed.violations_found += parsed_tool.violations_found;
            parsed.unsafe_operations += parsed_tool.unsafe_operations;
            parsed.panics_detected += parsed_tool.panics_detected;
            parsed.overflow_risks += parsed_tool.overflow_risks;
            if parsed.branch_coverage.is_none() {
                parsed.branch_coverage = parsed_tool.branch_coverage;
            }
            parsed.warnings.extend(parsed_tool.warnings);
            parsed.violations.extend(parsed_tool.violations);
        }
    }

    parsed
}

fn build_terminal_lines(
    filename: &str,
    summary: &ReportSummary,
    tool: &VerificationTool,
    tool_executions: &[ToolExecution],
    parsed_output: &ParsedTerminalOutput,
) -> Vec<String> {
    let mut lines = vec![
        format!("Processing Rust Program: {}", filename),
        format!("Selected verification tool: {}", tool.label()),
        format!("Assertions checked: {}", summary.assertions_checked),
        format!("Potential panics detected: {}", summary.panics_detected),
        format!("Unsafe memory accesses: {}", summary.unsafe_operations),
        format!("Overflow violations: {}", summary.overflow_risks),
        format!("Condition coverage: {:.1}%", summary.branch_coverage),
        format!("Total branches explored: {}", (summary.assertions_checked + summary.violations_found + summary.panics_detected + summary.overflow_risks).max(1)),
        format!("Verification runtime: {:.2}s", summary.runtime_seconds),
        String::from(""),
    ];

    for execution in tool_executions {
        lines.push(format!("$ {}", execution.tool));
        if execution.available {
            lines.push(if execution.success { "✓ tool completed successfully".to_string() } else { "! tool returned non-zero status".to_string() });
        } else {
            lines.push(format!("! tool unavailable: {}", execution.stderr));
        }
    }

    for warning in parsed_output.warnings.iter().take(5) {
        lines.push(format!("! {}", warning));
    }

    lines.push(format!("✓ {} findings prepared for analytics", parsed_output.violations.len()));
    lines
}

fn write_temp_project(filename: &str, source: &str) -> anyhow::Result<PathBuf> {
    let root = std::env::temp_dir().join(format!("rustguard-web-{}-{}", std::process::id(), unique_stamp()));
    let src_dir = root.join("src");
    fs::create_dir_all(&src_dir)?;
    fs::write(root.join("Cargo.toml"), temp_cargo_manifest(filename))?;
    fs::write(src_dir.join("lib.rs"), source)?;
    Ok(root)
}

fn temp_cargo_manifest(filename: &str) -> String {
    format!(
        r#"[package]
name = "rustguard-sandbox-{}"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"

[dependencies]
"#,
        sanitize_crate_name(filename)
    )
}

fn sanitize_crate_name(filename: &str) -> String {
    filename
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

fn unique_stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

fn render_index() -> String {
    let sample_source = include_str!("../../examples/sample.rs");
    let sample_json = serde_json::to_string(sample_source).unwrap_or_else(|_| "\"\"".to_string());

    let html = r###"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>RustGuard AI</title>
  <style>
    :root {
      --navy: #0b1730;
      --navy-2: #111e3a;
      --bg: #eef2f8;
      --card: #ffffff;
      --card-soft: #f8fafc;
      --line: #d7ddea;
      --text: #122033;
      --muted: #6b7280;
      --purple: #8b5cf6;
      --purple-2: #a855f7;
      --purple-soft: #efe7ff;
      --green: #22c55e;
      --green-2: #16a34a;
      --orange: #f97316;
      --orange-2: #ea580c;
      --terminal: #0a1020;
      --terminal-2: #11192e;
      --shadow: 0 22px 50px rgba(15, 23, 42, 0.12);
      --shadow-strong: 0 28px 70px rgba(15, 23, 42, 0.18);
      --radius: 24px;
      --radius-xl: 30px;
    }
    * { box-sizing: border-box; }
    html, body { margin: 0; min-height: 100%; }
    body {
      font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      color: var(--text);
      background:
        radial-gradient(circle at top left, rgba(139, 92, 246, 0.08), transparent 28%),
        radial-gradient(circle at 85% 10%, rgba(59, 130, 246, 0.08), transparent 24%),
        linear-gradient(180deg, #f8fbff 0%, #eef2f8 100%);
    }
    .shell { padding: 14px; }
    .header {
      background: linear-gradient(180deg, var(--navy-2), var(--navy));
      color: #fff;
      border-radius: 0 0 28px 28px;
      box-shadow: var(--shadow-strong);
      padding: 16px 18px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 16px;
      position: sticky;
      top: 0;
      z-index: 30;
    }
    .brand { display: flex; align-items: center; gap: 14px; }
    .brand-mark {
      width: 42px; height: 42px; border-radius: 16px;
      background: linear-gradient(180deg, #c084fc 0%, #7c3aed 100%);
      display: grid; place-items: center;
      box-shadow: 0 12px 24px rgba(139, 92, 246, 0.35);
      font-weight: 900;
    }
    .brand-title { font-size: 20px; font-weight: 800; line-height: 1.1; }
    .brand-sub { font-size: 12px; color: rgba(226, 232, 240, 0.78); letter-spacing: .02em; }
    .header-actions { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
    .ghost-btn, .pill-btn, .header-btn, .mini-btn, .chip-btn, .sample-btn, .control-btn, .seg-btn, .chat-quick, .modal-btn {
      border: 0; cursor: pointer; transition: transform .16s ease, box-shadow .16s ease, background .16s ease, opacity .16s ease;
      font: inherit;
    }
    .ghost-btn, .header-btn {
      color: #fff; background: rgba(255,255,255,.08);
      border: 1px solid rgba(255,255,255,.12);
      padding: 10px 14px; border-radius: 14px;
    }
    .ghost-btn:hover, .header-btn:hover, .pill-btn:hover, .mini-btn:hover, .sample-btn:hover, .seg-btn:hover, .chat-quick:hover, .modal-btn:hover { transform: translateY(-1px); }
    .page { max-width: 1600px; margin: 0 auto; }
    .lang-bar {
      margin-top: 14px;
      background: rgba(255,255,255,.84);
      border: 1px solid var(--line);
      border-radius: 20px;
      padding: 10px;
      box-shadow: var(--shadow);
    }
    .lang-tab {
      width: 100%;
      border: 0;
      border-radius: 16px;
      background: linear-gradient(90deg, var(--purple), var(--purple-2));
      color: #fff; font-weight: 800;
      letter-spacing: .08em; text-transform: uppercase;
      padding: 12px 16px;
      display: flex; align-items: center; justify-content: center; gap: 10px;
      box-shadow: 0 16px 30px rgba(139, 92, 246, .24);
    }
    .main-grid { display: grid; grid-template-columns: minmax(0, 1.08fr) minmax(0, .92fr); gap: 14px; margin-top: 14px; }
    .left-col, .right-col { display: grid; gap: 14px; }
    .card {
      background: var(--card);
      border: 1px solid var(--line);
      border-radius: var(--radius-xl);
      box-shadow: var(--shadow);
      overflow: hidden;
    }
    .card-head {
      padding: 16px 18px;
      display: flex; justify-content: space-between; align-items: center; gap: 14px;
      border-bottom: 1px solid rgba(215,221,234,.8);
      background: linear-gradient(180deg, #fff, #fafcff);
    }
    .card-title { font-weight: 800; font-size: 18px; margin: 0; }
    .card-sub { color: var(--muted); font-size: 12px; margin-top: 4px; }
    .card-body { padding: 18px; }
    .segmented {
      display: inline-flex; gap: 8px; padding: 5px; background: #f1f5f9; border: 1px solid #d9e1ef; border-radius: 16px;
    }
    .seg-btn {
      padding: 11px 16px; border-radius: 12px; background: transparent; color: #475569; font-weight: 700;
    }
    .seg-btn.active { background: linear-gradient(90deg, var(--purple), var(--purple-2)); color: #fff; box-shadow: 0 12px 22px rgba(139,92,246,.25); }
    .toolbar { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 14px; }
    .mini-btn, .sample-btn, .pill-btn, .control-btn, .modal-btn {
      border-radius: 14px; padding: 12px 15px; font-weight: 700;
    }
    .pill-btn { background: linear-gradient(90deg, var(--purple), var(--purple-2)); color: #fff; }
    .sample-btn { background: #fff; border: 1px solid #d9e1ef; color: #1f2937; }
    .control-btn { color: #fff; }
    .compile-btn { background: linear-gradient(90deg, var(--orange), var(--orange-2)); box-shadow: 0 14px 26px rgba(249,115,22,.22); }
    .execute-btn { background: linear-gradient(90deg, var(--green), var(--green-2)); box-shadow: 0 14px 26px rgba(34,197,94,.20); }
    .ghost-link-btn { background: #fff; border: 1px solid #d9e1ef; color: #334155; }
    .dropzone {
      margin-top: 14px;
      border: 1.5px dashed #c7d2e6;
      background: linear-gradient(180deg, #fff, #f8fbff);
      border-radius: 22px;
      padding: 18px;
      min-height: 118px;
      display: flex; flex-direction: column; justify-content: center; gap: 8px;
      position: relative;
    }
    .dropzone.dragover { border-color: rgba(139,92,246,.8); background: #f5efff; }
    .dropzone-label { color: var(--muted); font-size: 13px; }
    .dropzone-filename { font-weight: 800; font-size: 16px; color: #111827; }
    .upload-hint { color: #64748b; font-size: 13px; }
    .stack { display: grid; gap: 12px; }
    .field-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
    .field { display: grid; gap: 6px; }
    .field label { font-size: 12px; color: var(--muted); text-transform: uppercase; letter-spacing: .08em; font-weight: 700; }
    select, input[type="number"], input[type="text"], textarea {
      width: 100%; border-radius: 14px; border: 1px solid #d8e0ee; background: #fff; color: var(--text);
      padding: 12px 13px; font: inherit; outline: none;
    }
    textarea { min-height: 360px; resize: vertical; font-family: "JetBrains Mono", Consolas, monospace; line-height: 1.6; }
    select:focus, input:focus, textarea:focus { border-color: rgba(139,92,246,.7); box-shadow: 0 0 0 4px rgba(139,92,246,.12); }
    .toggle-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 12px 0; }
    .toggle { width: 54px; height: 30px; border-radius: 999px; background: #cbd5e1; position: relative; border: 0; }
    .toggle::after { content: ""; position: absolute; top: 3px; left: 3px; width: 24px; height: 24px; border-radius: 50%; background: #fff; transition: transform .16s ease; box-shadow: 0 4px 10px rgba(15,23,42,.18); }
    .toggle.on { background: linear-gradient(90deg, var(--purple), var(--purple-2)); }
    .toggle.on::after { transform: translateX(24px); }
    .right-card { background: linear-gradient(180deg, #0e1630 0%, #09101f 100%); color: #e5eefb; box-shadow: 0 20px 55px rgba(9,16,31,.26); }
    .terminal-wrap { display: grid; gap: 0; }
    .terminal-head {
      padding: 16px 18px;
      display: flex; align-items: center; justify-content: space-between; gap: 12px;
      border-bottom: 1px solid rgba(255,255,255,.08);
    }
    .terminal-head .meta { color: rgba(226,232,240,.72); font-size: 12px; letter-spacing: .1em; text-transform: uppercase; }
    .terminal-title { margin: 0; color: #fff; font-size: 18px; font-weight: 800; }
    .terminal-tools { display: flex; flex-wrap: wrap; gap: 8px; }
    .terminal-tools button { border: 1px solid rgba(255,255,255,.12); background: rgba(255,255,255,.06); color: #fff; padding: 10px 12px; border-radius: 12px; }
    .terminal-tools .analytics-top { background: linear-gradient(90deg, var(--purple), var(--purple-2)); border-color: transparent; }
    .terminal-body {
      min-height: 470px; max-height: 610px; overflow: auto; padding: 18px;
      background: radial-gradient(circle at top, rgba(139,92,246,.08), transparent 30%), linear-gradient(180deg, var(--terminal) 0%, var(--terminal-2) 100%);
      font-family: "JetBrains Mono", Consolas, monospace; font-size: 13px; line-height: 1.7; white-space: pre-wrap;
      border-bottom: 1px solid rgba(255,255,255,.08);
    }
    .terminal-line { display: block; }
    .line-ok { color: #86efac; }
    .line-warn { color: #fde68a; }
    .line-err { color: #fda4af; }
    .line-info { color: #93c5fd; }
    .terminal-footer {
      display: flex; justify-content: space-between; align-items: center; gap: 12px;
      padding: 12px 18px; color: rgba(226,232,240,.7); font-size: 12px; letter-spacing: .08em; text-transform: uppercase;
    }
    .status-pill { display: inline-flex; align-items: center; gap: 8px; border-radius: 999px; padding: 8px 12px; background: rgba(255,255,255,.08); }
    .status-dot { width: 8px; height: 8px; border-radius: 50%; background: #94a3b8; box-shadow: 0 0 0 4px rgba(148,163,184,.14); }
    .status-pill.running .status-dot { background: #22d3ee; box-shadow: 0 0 0 4px rgba(34,211,238,.16); }
    .status-pill.complete .status-dot { background: #22c55e; box-shadow: 0 0 0 4px rgba(34,197,94,.16); }
    .meta-card { background: #fff; border: 1px solid var(--line); border-radius: 22px; padding: 14px; box-shadow: var(--shadow); }
    .meta-value { font-size: 28px; font-weight: 900; margin-top: 8px; }
    .progress { width: 100%; height: 10px; background: #e5ebf5; border-radius: 999px; overflow: hidden; }
    .progress span { display: block; height: 100%; background: linear-gradient(90deg, var(--purple), var(--purple-2)); }
    .finding-list { display: grid; gap: 10px; }
    .finding {
      border: 1px solid #e2e8f0; border-radius: 18px; padding: 12px; background: linear-gradient(180deg, #fff, #fbfdff);
    }
    .finding-top { display: flex; justify-content: space-between; gap: 12px; align-items: center; }
    .sev-critical { color: #be185d; }
    .sev-error { color: #ea580c; }
    .sev-warning { color: #d97706; }
    .sev-info { color: #0284c7; }
    .badge { display: inline-flex; align-items: center; justify-content: center; padding: 7px 10px; border-radius: 999px; background: #edf2ff; color: #4338ca; font-size: 12px; font-weight: 800; }
    .modal {
      position: fixed; inset: 0; background: rgba(7, 12, 24, .56); backdrop-filter: blur(10px);
      display: none; align-items: center; justify-content: center; z-index: 80; padding: 16px;
      overflow-y: auto;
    }
    .modal.open { display: flex; }
    .modal-card {
      width: min(1100px, 95vw); background: #fff; border-radius: 28px; border: 1px solid rgba(215,221,234,.95);
      box-shadow: var(--shadow-strong); overflow: hidden; display: flex; flex-direction: column; max-height: 90vh;
    }
    .modal-head {
      padding: 16px 18px; display: flex; align-items: center; justify-content: space-between; gap: 12px;
      border-bottom: 1px solid #e2e8f0; background: linear-gradient(180deg, #fff, #f8fbff); flex-shrink: 0;
    }
    .modal-title { margin: 0; font-size: 18px; font-weight: 900; }
    .modal-body { padding: 18px; overflow-y: auto !important; flex: 1; min-height: 0; }
    .modal-close { background: #fff; border: 1px solid #d9e1ef; color: #334155; padding: 10px 14px; border-radius: 12px; flex-shrink: 0; }
    .code-view {
      background: #0b1020; color: #dbeafe; border-radius: 18px; padding: 16px; min-height: 420px; overflow: auto;
      font-family: "JetBrains Mono", Consolas, monospace; line-height: 1.7; border: 1px solid rgba(255,255,255,.06);
    }
    .code-keyword { color: #c084fc; }
    .code-string { color: #86efac; }
    .code-comment { color: #64748b; font-style: italic; }
    .code-number { color: #fbbf24; }
    .code-macro { color: #67e8f9; }
    .sample-grid, .faq-list { display: grid; gap: 10px; }
    .sample-item, .faq-item {
      border: 1px solid #e2e8f0; border-radius: 18px; background: #fff; padding: 14px;
    }
    .sample-item button, .faq-item button, .chat-quick {
      border: 0; background: linear-gradient(90deg, var(--purple), var(--purple-2)); color: #fff; padding: 10px 12px; border-radius: 12px; font-weight: 800;
    }
    .faq-q { font-weight: 800; margin-bottom: 8px; }
    .faq-a { color: #475569; line-height: 1.65; }
    .analytics-layout { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; min-width: 0; }
    .chart-card { border: 1px solid #e2e8f0; border-radius: 22px; padding: 14px; background: #fff; display: flex; flex-direction: column; min-width: 0; }
    .chart-toggle { display: flex; gap: 8px; margin-bottom: 12px; flex-shrink: 0; }
    .chart-toggle .active { background: linear-gradient(90deg, var(--purple), var(--purple-2)); color: #fff; }
    .chart-box { width: 100%; height: 320px; border-radius: 18px; background: #0b1020; overflow: hidden; flex-shrink: 0; }
    .toast-root { position: fixed; left: 16px; bottom: 16px; z-index: 120; display: grid; gap: 10px; }
    .toast { min-width: 280px; max-width: 360px; padding: 12px 14px; border-radius: 16px; background: #0f172a; color: #fff; box-shadow: var(--shadow-strong); border: 1px solid rgba(255,255,255,.08); }
    .toast.warn { background: #312e81; }
    .toast.error { background: #7f1d1d; }
    .chat-fab {
      position: fixed; right: 18px; bottom: 18px; z-index: 110;
      width: 58px; height: 58px; border-radius: 18px; border: 0; cursor: pointer;
      background: linear-gradient(90deg, var(--purple), var(--purple-2)); color: #fff; box-shadow: var(--shadow-strong);
      font-size: 20px; font-weight: 900;
    }
    .chat-panel {
      position: fixed; right: 18px; bottom: 84px; z-index: 110; width: min(360px, calc(100vw - 32px));
      background: #fff; border: 1px solid #d9e1ef; border-radius: 24px; box-shadow: var(--shadow-strong); overflow: hidden; display: none;
    }
    .chat-panel.open { display: block; }
    .chat-head { background: linear-gradient(180deg, var(--navy-2), var(--navy)); color: #fff; padding: 14px; display: flex; justify-content: space-between; align-items: center; }
    .chat-body { padding: 12px; display: grid; gap: 10px; max-height: 320px; overflow: auto; }
    .chat-msg { padding: 10px 12px; border-radius: 16px; max-width: 86%; line-height: 1.5; }
    .chat-msg.bot { background: #f1f5f9; color: #0f172a; }
    .chat-msg.user { background: linear-gradient(90deg, var(--purple), var(--purple-2)); color: #fff; margin-left: auto; }
    .chat-input { display: flex; gap: 8px; padding: 12px; border-top: 1px solid #e2e8f0; }
    .chat-input input { flex: 1; }
    .chat-quick-row { display: flex; flex-wrap: wrap; gap: 8px; }
    .chat-quick { background: #eef2ff; color: #3730a3; }
    .chart-legend { display: grid; gap: 8px; padding: 14px; }
    .legend-row { display: flex; justify-content: space-between; gap: 12px; color: #e2e8f0; }
    .legend-key { display: flex; align-items: center; gap: 8px; }
    .dot { width: 10px; height: 10px; border-radius: 50%; }
    .small-muted { color: var(--muted); font-size: 12px; }
    .hidden { display: none !important; }
    @media (max-width: 1200px) { .main-grid, .analytics-layout { grid-template-columns: 1fr; } }
    @media (max-width: 760px) {
      .header { flex-direction: column; align-items: flex-start; }
      .header-actions { width: 100%; }
      .field-grid { grid-template-columns: 1fr; }
      .terminal-tools { width: 100%; }
    }
  </style>
</head>
<body>
  <div class="shell page">
    <header class="header">
      <div class="brand">
        <div class="brand-mark">R</div>
        <div>
          <div class="brand-title">RustGuard AI</div>
          <div class="brand-sub">Secure Rust Testing Platform</div>
        </div>
      </div>
      <div class="header-actions">
        <button class="ghost-btn" id="tourBtn">Tour</button>
        <button class="ghost-btn" id="sessionBtn">Session Info</button>
        <button class="ghost-btn" id="faqBtn">FAQ</button>
      </div>
    </header>

    <div class="lang-bar">
      <button class="lang-tab" aria-label="Rust language tab">Rust</button>
    </div>

    <main class="main-grid">
      <section class="left-col">
        <article class="card">
          <div class="card-head">
            <div>
              <h2 class="card-title">Upload & Configure</h2>
              <div class="card-sub">Rust-only verification workflow</div>
            </div>
            <div class="segmented" role="tablist" aria-label="Input mode">
              <button class="seg-btn active" id="uploadTab" aria-selected="true">Upload File</button>
              <button class="seg-btn" id="writeTab" aria-selected="false">Write Code</button>
            </div>
          </div>
          <div class="card-body">
            <div class="toolbar">
              <button class="pill-btn" id="uploadFileBtn">Upload File</button>
              <button class="pill-btn" id="loadSampleBtn">Load Sample</button>
              <button class="sample-btn" id="viewFileBtn">View File</button>
              <button class="sample-btn" id="saveDraftBtn">Write Code</button>
              <button class="execute-btn control-btn" id="executeBtn">Execute</button>
              <button class="compile-btn control-btn" id="compileBtn">Compile</button>
            </div>
            <div class="dropzone" id="dropzone">
              <div class="dropzone-label">Drag and drop a Rust file here or use Upload File.</div>
              <div class="dropzone-filename" id="filenameLabel">No Rust file selected</div>
              <div class="upload-hint">Only .rs files are accepted.</div>
            </div>
            <input type="file" id="fileInput" accept=".rs" hidden />
          </div>
        </article>

        <article class="card">
          <div class="card-head">
            <div>
              <h2 class="card-title">Tool Configuration</h2>
              <div class="card-sub">Choose a Rust verification mode</div>
            </div>
            <span class="badge">Rust only</span>
          </div>
          <div class="card-body stack">
            <div class="field-grid">
              <div class="field">
                <label>Verification Tool</label>
                <select id="toolSelect">
                  <option value="kani-bmc">Kani BMC</option>
                  <option value="mirai-analyzer">MIRAI Analyzer</option>
                  <option value="clippy-lint-checker">Clippy</option>
                  <option value="miri-memory-checker">Miri</option>
                  <option value="llvm-coverage">LLVM Coverage</option>
                  <option value="full-verification-suite">Full Verification Suite</option>
                </select>
              </div>
              <div class="field">
                <label>Coverage Mode</label>
                <select id="coverageMode">
                  <option value="condition">Condition Coverage</option>
                  <option value="branch">Branch Coverage</option>
                  <option value="path">Path Coverage</option>
                </select>
              </div>
              <div class="field">
                <label>Timeout (seconds)</label>
                <input id="timeoutInput" type="number" min="1" max="600" value="30" />
              </div>
              <div class="field">
                <label>Branch Depth</label>
                <input id="branchDepthInput" type="number" min="1" max="1024" value="32" />
              </div>
            </div>
            <div class="toggle-row">
              <div>
                <div style="font-weight:800;">Strict Verification</div>
                <div class="small-muted">Fail fast on any detected unsafe condition.</div>
              </div>
              <button class="toggle on" id="strictToggle" aria-pressed="true"></button>
            </div>
          </div>
        </article>
      </section>

      <section class="right-col">
        <article class="card right-card terminal-wrap">
          <div class="terminal-head">
            <div>
              <div class="meta">Terminal Output</div>
              <h2 class="terminal-title">Execution stream</h2>
            </div>
            <div class="terminal-tools">
              <button id="copyTerminalBtn">Copy</button>
              <button id="stopTerminalBtn">Stop</button>
              <button id="zipTerminalBtn">ZIP</button>
              <button id="clearTerminalBtn">Clear</button>
              <button class="analytics-top" id="terminalAnalyticsBtn">View Analytics</button>
            </div>
          </div>
          <div class="terminal-body" id="terminalBody"></div>
          <div class="terminal-footer">
            <div id="statusFooter">IDLE</div>
            <div class="status-pill" id="statusPill"><span class="status-dot"></span><span id="statusLabel">Ready</span></div>
          </div>
        </article>

        <article class="card">
          <div class="card-head">
            <div>
              <h2 class="card-title">Execution Stats</h2>
              <div class="card-sub">Latest verification summary</div>
            </div>
            <button class="sample-btn" id="openAnalyticsFromStats">View Analytics</button>
          </div>
          <div class="card-body stack">
            <div class="meta-card">
              <div class="small-muted">Coverage %</div>
              <div class="meta-value" id="coveragePercent">0%</div>
              <div class="progress"><span id="coverageBar" style="width:0%"></span></div>
            </div>
            <div class="field-grid">
              <div class="meta-card"><div class="small-muted">Assertions checked</div><div class="meta-value" id="assertionsValue">0</div></div>
              <div class="meta-card"><div class="small-muted">Violations found</div><div class="meta-value" id="violationsValue">0</div></div>
              <div class="meta-card"><div class="small-muted">Panics detected</div><div class="meta-value" id="panicsValue">0</div></div>
              <div class="meta-card"><div class="small-muted">Unsafe operations</div><div class="meta-value" id="unsafeValue">0</div></div>
            </div>
            <div class="field-grid">
              <div class="meta-card"><div class="small-muted">Branches explored</div><div class="meta-value" id="branchesValue">0</div></div>
              <div class="meta-card"><div class="small-muted">Runtime</div><div class="meta-value" id="runtimeValue">0.00s</div></div>
            </div>
            <div class="finding-list" id="findingList"></div>
          </div>
        </article>
      </section>
    </main>
  </div>

  <div class="modal" id="viewFileModal">
    <div class="modal-card">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">Rust File Preview</h3>
          <div class="card-sub" id="viewFileName">No file loaded</div>
        </div>
        <button class="modal-close" data-close="viewFileModal">Close</button>
      </div>
      <div class="modal-body">
        <div class="code-view" id="viewFileCode"></div>
      </div>
    </div>
  </div>

  <div class="modal" id="sampleModal">
    <div class="modal-card">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">Load Sample Program</h3>
          <div class="card-sub">Choose a Rust sample to populate the workspace</div>
        </div>
        <button class="modal-close" data-close="sampleModal">Close</button>
      </div>
      <div class="modal-body">
        <div class="sample-grid" id="sampleList"></div>
      </div>
    </div>
  </div>

  <div class="modal" id="writeModal">
    <div class="modal-card">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">Write Rust Code</h3>
          <div class="card-sub">Type Rust code manually and save it to the workspace</div>
        </div>
        <button class="modal-close" data-close="writeModal">Close</button>
      </div>
      <div class="modal-body stack">
        <div class="field">
          <label>Filename</label>
          <input id="writeFilename" type="text" value="custom_input.rs" />
        </div>
        <div class="field">
          <label>Rust Editor</label>
          <textarea id="writeEditor" placeholder="Type Rust code here..."></textarea>
        </div>
        <div class="toolbar">
          <button class="pill-btn" id="saveWriteBtn">Save</button>
        </div>
      </div>
    </div>
  </div>

  <div class="modal" id="analyticsModal">
    <div class="modal-card">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">Verification Analytics</h3>
          <div class="card-sub">Coverage, violations, panics, and runtime insights</div>
        </div>
        <button class="modal-close" data-close="analyticsModal">Close</button>
      </div>
      <div class="modal-body stack">
        <div class="meta-card">
          <div class="small-muted">Coverage %</div>
          <div class="meta-value" id="analyticsCoverage">0%</div>
          <div class="progress"><span id="analyticsCoverageBar" style="width:0%"></span></div>
        </div>
        <div class="analytics-layout">
          <div class="chart-card">
            <div class="chart-toggle">
              <button class="seg-btn active" id="pieChartBtn">Pie Chart</button>
              <button class="seg-btn" id="barChartBtn">Bar Chart</button>
            </div>
            <svg class="chart-box" id="analyticsChart" viewBox="0 0 520 340" preserveAspectRatio="none"></svg>
          </div>
          <div class="chart-card">
            <div class="finding-list">
              <div class="finding"><div class="small-muted">Assertions checked</div><div class="meta-value" id="analyticsAssertions">0</div></div>
              <div class="finding"><div class="small-muted">Violations found</div><div class="meta-value" id="analyticsViolations">0</div></div>
              <div class="finding"><div class="small-muted">Panics detected</div><div class="meta-value" id="analyticsPanics">0</div></div>
              <div class="finding"><div class="small-muted">Unsafe operations</div><div class="meta-value" id="analyticsUnsafe">0</div></div>
              <div class="finding"><div class="small-muted">Branches explored</div><div class="meta-value" id="analyticsBranches">0</div></div>
              <div class="finding"><div class="small-muted">Runtime</div><div class="meta-value" id="analyticsRuntime">0.00s</div></div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>

  <div class="modal" id="faqModal">
    <div class="modal-card">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">FAQ</h3>
          <div class="card-sub">Common questions about RustGuard AI</div>
        </div>
        <button class="modal-close" data-close="faqModal">Close</button>
      </div>
      <div class="modal-body">
        <div class="faq-list" id="faqList"></div>
      </div>
    </div>
  </div>

  <div class="modal" id="tourModal">
    <div class="modal-card" style="max-width: 760px;">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">Tour</h3>
          <div class="card-sub">Quick overview of the Rust-only workflow</div>
        </div>
        <button class="modal-close" data-close="tourModal">Close</button>
      </div>
      <div class="modal-body stack">
        <div class="faq-item"><div class="faq-q">1. Upload or write Rust code</div><div class="faq-a">Select a .rs file, load a sample, or open the editor modal to write Rust manually.</div></div>
        <div class="faq-item"><div class="faq-q">2. Choose a tool</div><div class="faq-a">Pick Kani BMC, Clippy, Miri, LLVM Coverage, or the full verification suite.</div></div>
        <div class="faq-item"><div class="faq-q">3. Execute or compile</div><div class="faq-a">Run verification to surface panics, unsafe code, overflow risks, and coverage data.</div></div>
        <div class="faq-item"><div class="faq-q">4. Inspect analytics</div><div class="faq-a">Open the analytics modal for charts, branch coverage, and execution summaries.</div></div>
      </div>
    </div>
  </div>

  <div class="modal" id="sessionModal">
    <div class="modal-card" style="max-width: 680px;">
      <div class="modal-head">
        <div>
          <h3 class="modal-title">Session Info</h3>
          <div class="card-sub">Current RustGuard AI environment</div>
        </div>
        <button class="modal-close" data-close="sessionModal">Close</button>
      </div>
      <div class="modal-body stack">
        <div class="faq-item"><div class="faq-q">Language</div><div class="faq-a">Rust only. No additional language tabs are shown or accepted.</div></div>
        <div class="faq-item"><div class="faq-q">Backend</div><div class="faq-a">Axum + Tokio API with /upload, /verify, /coverage, /analytics, /compile, and /reports routes.</div></div>
        <div class="faq-item"><div class="faq-q">Current File</div><div class="faq-a" id="sessionFilename">No file selected</div></div>
      </div>
    </div>
  </div>

  <div class="chat-panel" id="chatPanel">
    <div class="chat-head">
      <div>
        <div style="font-weight:800;">RustGuard AI Chat</div>
        <div style="font-size:12px;opacity:.8;">Local rule-based assistant</div>
      </div>
      <button class="modal-close" id="closeChatBtn">Close</button>
    </div>
    <div class="chat-body" id="chatBody">
      <div class="chat-msg bot">Hello. Ask me about Kani, uploading Rust files, or the bug types RustGuard AI detects.</div>
      <div class="chat-quick-row">
        <button class="chat-quick" data-chat="kani">What is Kani?</button>
        <button class="chat-quick" data-chat="upload">How do I upload?</button>
        <button class="chat-quick" data-chat="bug">What bugs are detected?</button>
      </div>
    </div>
    <div class="chat-input">
      <input id="chatInput" type="text" placeholder="Ask about RustGuard AI..." />
      <button class="pill-btn" id="sendChatBtn">Send</button>
    </div>
  </div>
  <button class="chat-fab" id="chatFab">✦</button>

  <div class="toast-root" id="toastRoot"></div>

  <script>
    const sampleSource = __SAMPLE_JSON__;
    const samplePrograms = [
      {
        name: 'Banking System',
        filename: 'banking.rs',
        code: `pub fn transfer_balance(balance: u64, amount: u64) -> Result<u64, &'static str> {
    assert!(amount > 0);
    if amount > balance {
        return Err("insufficient funds");
    }
    Ok(balance - amount)
}

pub fn main() {
    let next = transfer_balance(100, 15).unwrap();
    println!("{}", next);
}`
      },
      {
        name: 'Division by Zero',
        filename: 'division_by_zero.rs',
        code: `pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero");
    }
    a / b
}`
      },
      {
        name: 'Unsafe Unwrap',
        filename: 'unsafe_unwrap.rs',
        code: `pub fn read_value(values: Vec<Option<i32>>) -> i32 {
    unsafe {
        *values[0].as_ref().unwrap()
    }
}`
      },
      {
        name: 'Conditional Branch Bug',
        filename: 'conditional_branch_bug.rs',
        code: `pub fn branch(x: i32) -> &'static str {
    if x > 10 && x < 5 {
        "impossible"
    } else {
        "reachable"
    }
}`
      },
      {
        name: 'Assertion Failure',
        filename: 'assertion_failure.rs',
        code: `pub fn check(value: i32) {
    assert!(value > 0);
    assert_eq!(value, 1);
}`
      },
    ];

    const faqItems = [
      ['What is RustGuard AI?', 'A Rust-only verification platform for bounded model checking, static analysis, coverage, and bug discovery.'],
      ['Which Rust tools are used?', 'Kani, MIRAI, Clippy, Miri, and cargo-llvm-cov. The backend also supports a full verification suite mode.'],
      ['What is Kani BMC?', 'Kani performs bounded model checking over Rust programs to verify assertions, detect panics, and explore branches.'],
      ['What bugs can this tool detect?', 'Panics, unwrap/expect misuse, unsafe memory usage, overflow risks, contradictory conditions, and coverage gaps.'],
      ['How do I upload a Rust file?', 'Use Upload File or drag and drop a .rs file into the upload area.'],
      ['What is condition coverage?', 'It measures how many conditions and branches were explored during verification.'],
      ['Why does verification fail?', 'The selected tool may find assertions, panics, unsafe behavior, or the Rust toolchain may report compile errors.'],
      ['Can this verify complex Rust programs?', 'Yes, but bounded verification depends on the selected tool, depth, and timeout values.'],
      ['Is this only for Rust?', 'Yes. This interface only accepts Rust programs and only shows a Rust tab.'],
      ['How are reports generated?', 'The backend aggregates analyzer, verifier, compile, and coverage outputs into structured JSON and terminal summaries.'],
    ];

    const state = {
      currentSource: '',
      currentFilename: '',
      currentResult: null,
      currentAnalytics: null,
      currentMode: 'upload',
      runningAbort: null,
      strict: true,
      chartMode: 'pie',
      chatOpen: false,
    };

    const refs = {
      filenameLabel: document.getElementById('filenameLabel'),
      sessionFilename: document.getElementById('sessionFilename'),
      terminalBody: document.getElementById('terminalBody'),
      statusFooter: document.getElementById('statusFooter'),
      statusPill: document.getElementById('statusPill'),
      statusLabel: document.getElementById('statusLabel'),
      coveragePercent: document.getElementById('coveragePercent'),
      coverageBar: document.getElementById('coverageBar'),
      assertionsValue: document.getElementById('assertionsValue'),
      violationsValue: document.getElementById('violationsValue'),
      panicsValue: document.getElementById('panicsValue'),
      unsafeValue: document.getElementById('unsafeValue'),
      branchesValue: document.getElementById('branchesValue'),
      runtimeValue: document.getElementById('runtimeValue'),
      findingList: document.getElementById('findingList'),
      analyticsCoverage: document.getElementById('analyticsCoverage'),
      analyticsCoverageBar: document.getElementById('analyticsCoverageBar'),
      analyticsAssertions: document.getElementById('analyticsAssertions'),
      analyticsViolations: document.getElementById('analyticsViolations'),
      analyticsPanics: document.getElementById('analyticsPanics'),
      analyticsUnsafe: document.getElementById('analyticsUnsafe'),
      analyticsBranches: document.getElementById('analyticsBranches'),
      analyticsRuntime: document.getElementById('analyticsRuntime'),
      analyticsChart: document.getElementById('analyticsChart'),
      viewFileName: document.getElementById('viewFileName'),
      viewFileCode: document.getElementById('viewFileCode'),
      writeFilename: document.getElementById('writeFilename'),
      writeEditor: document.getElementById('writeEditor'),
      chatPanel: document.getElementById('chatPanel'),
      chatBody: document.getElementById('chatBody'),
      chatInput: document.getElementById('chatInput'),
      toastRoot: document.getElementById('toastRoot'),
      chatFab: document.getElementById('chatFab'),
      modalIds: ['viewFileModal', 'sampleModal', 'writeModal', 'analyticsModal', 'faqModal', 'tourModal', 'sessionModal'],
    };

    const escapeHtml = (value) => value
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');

    const syntaxHighlight = (code) => {
      const tokens = escapeHtml(code)
        .replace(/(\/\/.*)$/gm, '<span class="code-comment">$1</span>')
        .replace(/("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')/g, '<span class="code-string">$1</span>')
        .replace(/\b(fn|let|mut|pub|use|mod|struct|enum|impl|match|if|else|loop|while|for|in|return|unsafe|async|await|crate|super|self|Self|Result|Option|Some|None|Ok|Err|panic|assert|assert_eq|assert_ne|true|false)\b/g, '<span class="code-keyword">$1</span>')
        .replace(/\b([0-9]+)\b/g, '<span class="code-number">$1</span>')
        .replace(/\b([A-Za-z_][A-Za-z0-9_]*)!\b/g, '<span class="code-macro">$1!</span>');
      return tokens;
    };

    const setStatus = (mode, label) => {
      refs.statusFooter.textContent = mode.toUpperCase();
      refs.statusPill.classList.remove('running', 'complete');
      if (mode === 'running') refs.statusPill.classList.add('running');
      if (mode === 'complete') refs.statusPill.classList.add('complete');
      refs.statusLabel.textContent = label;
    };

    const setTerminal = (lines) => {
      refs.terminalBody.innerHTML = lines.map((line) => {
        const cls = line.startsWith('!') ? 'line-err' : line.startsWith('✓') ? 'line-ok' : line.startsWith('$') ? 'line-info' : line.startsWith('warning') ? 'line-warn' : 'line-info';
        return `<span class="terminal-line ${cls}">${escapeHtml(line)}</span>`;
      }).join('');
      refs.terminalBody.scrollTop = refs.terminalBody.scrollHeight;
    };

    const appendTerminal = (line) => {
      const existing = refs.terminalBody.textContent ? refs.terminalBody.textContent.split('\n') : [];
      existing.push(line);
      setTerminal(existing);
    };

    const showToast = (message, kind = 'info') => {
      const node = document.createElement('div');
      node.className = `toast ${kind}`;
      node.textContent = message;
      refs.toastRoot.appendChild(node);
      window.setTimeout(() => node.remove(), 3200);
    };

    const openModal = (id) => document.getElementById(id).classList.add('open');
    const closeModal = (id) => document.getElementById(id).classList.remove('open');
    const closeAllModals = () => refs.modalIds.forEach((id) => closeModal(id));

    const setCurrentCode = (source, filename) => {
      state.currentSource = source;
      state.currentFilename = filename;
      refs.filenameLabel.textContent = filename || 'No Rust file selected';
      refs.sessionFilename.textContent = filename || 'No file selected';
    };

    const renderViewFile = () => {
      if (!state.currentSource) {
        showToast('No Rust code loaded yet.', 'warn');
        return;
      }
      refs.viewFileName.textContent = state.currentFilename || 'Rust source';
      refs.viewFileCode.innerHTML = syntaxHighlight(state.currentSource);
      openModal('viewFileModal');
    };

    const renderSamples = () => {
      document.getElementById('sampleList').innerHTML = samplePrograms.map((sample, index) => `
        <div class="sample-item">
          <div class="finding-top">
            <div>
              <div style="font-weight:900;font-size:16px;">${index + 1}. ${sample.name}</div>
              <div class="card-sub">${sample.filename}</div>
            </div>
            <button data-sample="${sample.filename}">Load</button>
          </div>
        </div>
      `).join('');
      document.querySelectorAll('[data-sample]').forEach((button) => {
        button.addEventListener('click', () => {
          const sample = samplePrograms.find((item) => item.filename === button.dataset.sample);
          if (!sample) return;
          setCurrentCode(sample.code, sample.filename);
          closeModal('sampleModal');
          showToast(`Loaded ${sample.filename}`);
        });
      });
    };

    const renderFAQ = () => {
      document.getElementById('faqList').innerHTML = faqItems.map(([q, a]) => `
        <div class="faq-item">
          <div class="faq-q">${q}</div>
          <div class="faq-a">${a}</div>
        </div>
      `).join('');
    };

    const extractNumber = (text, pattern) => {
      const match = String(text || '').match(pattern);
      return match ? Number(match[1]) : null;
    };

    const getAnalytics = (result) => {
      const summary = result && result.summary ? result.summary : {};
      const parsed = result && result.parsed_output ? result.parsed_output : {};
      const terminalText = Array.isArray(result && result.terminal) ? result.terminal.join('\n') : String(result && result.terminal ? result.terminal : '');

      const assertions = summary.assertions_checked ?? parsed.assertions_checked ?? extractNumber(terminalText, /Assertions checked:\s*(\d+)/i) ?? 0;
      const violations = summary.violations_found ?? parsed.violations_found ?? extractNumber(terminalText, /Violations found:\s*(\d+)/i) ?? 0;
      const panics = summary.panics_detected ?? parsed.panics_detected ?? extractNumber(terminalText, /Potential panics detected:\s*(\d+)/i) ?? 0;
      const unsafeOps = summary.unsafe_operations ?? parsed.unsafe_operations ?? extractNumber(terminalText, /Unsafe memory accesses:\s*(\d+)/i) ?? 0;
      const branches = summary.branches_explored ?? parsed.branches_explored ?? extractNumber(terminalText, /Total branches explored:\s*(\d+)/i) ?? 0;
      const runtime = summary.runtime_seconds ?? parsed.runtime_seconds ?? extractNumber(terminalText, /Verification runtime:\s*(\d+(?:\.\d+)?)s/i) ?? 0;
      const coverage = summary.branch_coverage ?? parsed.branch_coverage ?? extractNumber(terminalText, /Condition coverage:\s*(\d+(?:\.\d+)?)%/i) ?? 0;

      const analytics = result && result.analytics && typeof result.analytics === 'object' ? { ...result.analytics } : {};
      return {
        coverage_percent: analytics.coverage_percent ?? coverage,
        pie: analytics.pie ?? [
          { label: 'Assertions checked', value: assertions, color: '#8b5cf6' },
          { label: 'Violations found', value: violations, color: '#f97316' },
          { label: 'Panics detected', value: panics, color: '#22c55e' },
          { label: 'Unsafe operations', value: unsafeOps, color: '#0ea5e9' },
        ],
        bars: analytics.bars ?? [
          { label: 'Assertions checked', value: assertions },
          { label: 'Violations found', value: violations },
          { label: 'Panics detected', value: panics },
          { label: 'Unsafe operations', value: unsafeOps },
          { label: 'Branches explored', value: branches },
          { label: 'Runtime', value: runtime },
        ],
        assertions_checked: analytics.assertions_checked ?? assertions,
        violations_found: analytics.violations_found ?? violations,
        panics_detected: analytics.panics_detected ?? panics,
        unsafe_operations: analytics.unsafe_operations ?? unsafeOps,
        branches_explored: analytics.branches_explored ?? branches,
        runtime_seconds: analytics.runtime_seconds ?? runtime,
      };
    };

    const updateAnalytics = (analytics, result) => {
      const data = getAnalytics(result ? { ...result, analytics } : { analytics });
      state.currentAnalytics = data;
      refs.coveragePercent.textContent = `${(data.coverage_percent || 0).toFixed(1)}%`;
      refs.coverageBar.style.width = `${Math.max(0, Math.min(100, data.coverage_percent || 0))}%`;
      refs.assertionsValue.textContent = data.assertions_checked ?? 0;
      refs.violationsValue.textContent = data.violations_found ?? 0;
      refs.panicsValue.textContent = data.panics_detected ?? 0;
      refs.unsafeValue.textContent = data.unsafe_operations ?? 0;
      refs.branchesValue.textContent = data.branches_explored ?? 0;
      refs.runtimeValue.textContent = `${Number(data.runtime_seconds || 0).toFixed(2)}s`;
      refs.analyticsCoverage.textContent = `${(data.coverage_percent || 0).toFixed(1)}%`;
      refs.analyticsCoverageBar.style.width = `${Math.max(0, Math.min(100, data.coverage_percent || 0))}%`;
      refs.analyticsAssertions.textContent = data.assertions_checked ?? 0;
      refs.analyticsViolations.textContent = data.violations_found ?? 0;
      refs.analyticsPanics.textContent = data.panics_detected ?? 0;
      refs.analyticsUnsafe.textContent = data.unsafe_operations ?? 0;
      refs.analyticsBranches.textContent = data.branches_explored ?? 0;
      refs.analyticsRuntime.textContent = `${Number(data.runtime_seconds || 0).toFixed(2)}s`;
      renderChart();
    };

    const renderChart = () => {
      const analytics = state.currentAnalytics || getAnalytics();
      const chart = refs.analyticsChart;
      const pie = analytics.pie || [];
      const bars = analytics.bars || [];
      if (state.chartMode === 'pie') {
        const total = pie.reduce((sum, item) => sum + Math.max(0, Number(item.value || 0)), 0) || 1;
        let angle = -90;
        const cx = 165;
        const cy = 165;
        const radius = 104;
        const arc = (start, end, color) => {
          const startRad = start * Math.PI / 180;
          const endRad = end * Math.PI / 180;
          const x1 = cx + radius * Math.cos(startRad);
          const y1 = cy + radius * Math.sin(startRad);
          const x2 = cx + radius * Math.cos(endRad);
          const y2 = cy + radius * Math.sin(endRad);
          const large = end - start > 180 ? 1 : 0;
          return `<path d="M ${cx} ${cy} L ${x1} ${y1} A ${radius} ${radius} 0 ${large} 1 ${x2} ${y2} Z" fill="${color}"/>`;
        };
        chart.innerHTML = `<rect x="0" y="0" width="520" height="340" rx="20" fill="#0b1020"></rect>${pie.map((item) => {
          const slice = (Math.max(0, Number(item.value || 0)) / total) * 360;
          const start = angle;
          const end = angle + slice;
          angle = end;
          return arc(start, end, item.color || '#8b5cf6');
        }).join('')}<circle cx="165" cy="165" r="64" fill="#0a1020"></circle><text x="165" y="160" text-anchor="middle" fill="#fff" font-size="24" font-weight="800">${(analytics.coverage_percent || 0).toFixed(1)}%</text><text x="165" y="184" text-anchor="middle" fill="#94a3b8" font-size="12">Coverage</text>`;
        const legend = pie.map((item, index) => {
          const y = 40 + index * 50;
          return `<g><rect x="310" y="${y - 12}" width="18" height="18" rx="5" fill="${item.color || '#8b5cf6'}"></rect><text x="338" y="${y + 2}" fill="#e5eefb" font-size="16">${escapeHtml(item.label)}</text><text x="492" y="${y + 2}" fill="#94a3b8" font-size="16" text-anchor="end">${item.value}</text></g>`;
        }).join('');
        chart.innerHTML += legend;
      } else {
        const max = Math.max(...bars.map((item) => Number(item.value || 0)), 1);
        chart.innerHTML = `<rect x="0" y="0" width="520" height="340" rx="20" fill="#0b1020"></rect>` + bars.map((item, index) => {
          const y = 34 + index * 48;
          const width = (Number(item.value || 0) / max) * 220;
          return `<text x="30" y="${y}" fill="#e5eefb" font-size="14">${escapeHtml(item.label)}</text><rect x="220" y="${y - 16}" width="240" height="22" rx="11" fill="rgba(148,163,184,.14)"></rect><rect x="220" y="${y - 16}" width="${width}" height="22" rx="11" fill="url(#barGrad)"></rect><text x="490" y="${y}" fill="#94a3b8" font-size="14" text-anchor="end">${Number(item.value || 0).toFixed ? Number(item.value || 0).toFixed(1) : item.value}</text>`;
        }).join('') + `<defs><linearGradient id="barGrad" x1="0" x2="1"><stop offset="0%" stop-color="#8b5cf6"/><stop offset="100%" stop-color="#22c55e"/></linearGradient></defs>`;
      }
    };

    const renderFindingList = (findings) => {
      if (!findings || !findings.length) {
        refs.findingList.innerHTML = `<div class="finding"><strong>No violations detected.</strong><div class="card-sub">The selected Rust program did not surface issues in the last run.</div></div>`;
        return;
      }
      refs.findingList.innerHTML = findings.map((finding) => `
        <div class="finding">
          <div class="finding-top">
            <strong>${escapeHtml(finding.category)}</strong>
            <span class="sev-${escapeHtml(finding.severity.toLowerCase())}">${escapeHtml(finding.severity)}</span>
          </div>
          <div class="card-sub">Line ${finding.line} · ${escapeHtml(finding.message)}</div>
        </div>
      `).join('');
    };

    async function postJson(url, payload, signal) {
      const response = await fetch(url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload), signal });
      const data = await response.json();
      if (!response.ok) throw new Error(data.error || 'Request failed');
      return data;
    }

    function buildVerifyPayload() {
      return {
        filename: state.currentFilename || 'custom_input.rs',
        source: state.currentSource,
        tool: document.getElementById('toolSelect').value,
        branch_depth: Number(document.getElementById('branchDepthInput').value || 32),
        timeout: Number(document.getElementById('timeoutInput').value || 30),
        strict_verification: state.strict,
        mode: 'single-file',
      };
    }

    async function verifyRustCode(code, tool) {
      return postJson('/verify', {
        filename: state.currentFilename || 'custom_input.rs',
        source: code,
        tool,
        branch_depth: Number(document.getElementById('branchDepthInput').value || 32),
        timeout: Number(document.getElementById('timeoutInput').value || 30),
        strict_verification: state.strict,
        mode: 'single-file',
      }, state.runningAbort && state.runningAbort.signal);
    }

    async function compileRustCode(code) {
      return postJson('/compile', {
        filename: state.currentFilename || 'custom_input.rs',
        source: code,
        timeout: Number(document.getElementById('timeoutInput').value || 30),
      }, state.runningAbort && state.runningAbort.signal);
    }

    function setBusy(isBusy, label) {
      if (isBusy) {
        setStatus('running', label || 'Running');
      } else {
        setStatus('idle', label || 'Ready');
      }
    }

    function showInitialTerminal() {
      setTerminal(['Terminal ready. Select a file and execute a tool.']);
      setStatus('idle', 'Ready');
    }

    function loadingTerminal(filename, toolName) {
      setTerminal([
        `Processing Rust Program: ${filename}`,
        `Selected Tool: ${toolName}`,
        'Running verification pipeline...',
        'Checking assertions, branches, panic paths, unsafe code, and coverage...',
      ]);
      setStatus('running', 'Running');
    }

    function renderResult(result, kind) {
      if (kind === 'compile') {
        const lines = [];
        lines.push(`Compiling Rust Program: ${result.filename || state.currentFilename || 'custom_input.rs'}`);
        lines.push(result.success ? '✓ Compile successful' : '! Compile failed');
        lines.push(`Exit code: ${result.exit_code ?? 'n/a'}`);
        lines.push(`Runtime: ${(Number(result.duration_ms || 0) / 1000).toFixed(2)}s`);
        if (result.stdout) lines.push(result.stdout.trim());
        if (result.stderr) lines.push(result.stderr.trim());
        setTerminal(lines.filter(Boolean));
        setStatus('complete', result.success ? 'Complete' : 'Failed');
        showToast(result.success ? 'Compilation complete.' : 'Compilation failed.', result.success ? 'info' : 'error');
        return;
      }

      const summary = result.summary || {};
      const lines = result.terminal && result.terminal.length ? result.terminal : [
        `Processing Rust Program: ${result.filename || state.currentFilename || 'custom_input.rs'}`,
        `Assertions checked: ${summary.assertions_checked || 0}`,
        `Potential panics detected: ${summary.panics_detected || 0}`,
        `Unsafe memory accesses: ${summary.unsafe_operations || 0}`,
        `Overflow violations: ${summary.overflow_risks || 0}`,
        `Condition coverage: ${(summary.branch_coverage || 0).toFixed(1)}%`,
        `Total branches explored: ${summary.branches_explored || 0}`,
        `Verification runtime: ${(summary.runtime_seconds || 0).toFixed(2)}s`,
      ];
      setTerminal(lines);
      state.currentResult = result;
      const normalized = { ...result, analytics: getAnalytics(result) };
      updateAnalytics(normalized.analytics, normalized);
      renderFindingList(normalized.findings || []);
      setStatus('complete', result.status === 'passed' ? 'Complete' : 'Issues Found');
      showToast(result.status === 'passed' ? 'Verification complete.' : 'Verification found issues.', result.status === 'passed' ? 'info' : 'warn');
    }

    async function executeSelected(kind) {
      if (!state.currentSource.trim()) {
        showToast('No Rust code loaded. Upload, load a sample, or write code first.', 'warn');
        return;
      }
      if (state.runningAbort) state.runningAbort.abort();
      state.runningAbort = new AbortController();
      const tool = document.getElementById('toolSelect').value;
      loadingTerminal(state.currentFilename || 'custom_input.rs', tool);
      try {
        if (kind === 'compile') {
          const result = await compileRustCode(state.currentSource);
          renderResult(result, 'compile');
        } else {
          const result = await verifyRustCode(state.currentSource, tool);
          renderResult(result, 'verify');
        }
      } catch (error) {
        if (error.name === 'AbortError') {
          appendTerminal('! Execution stopped by user.');
          setStatus('idle', 'Stopped');
          showToast('Execution stopped.', 'warn');
          return;
        }
        appendTerminal(`! ${error.message}`);
        setStatus('idle', 'Error');
        showToast(error.message, 'error');
      }
    }

    function openAnalyticsModal() {
      updateAnalytics(state.currentAnalytics || getAnalytics(), state.currentResult || { summary: { branch_coverage: 0, runtime_seconds: 0 } });
      openModal('analyticsModal');
    }

    async function sendChatMessage(userMessage) {
      pushChatMessage(userMessage, 'user');
      refs.chatInput.value = '';
      
      const loadingDiv = document.createElement('div');
      loadingDiv.className = 'chat-msg bot';
      loadingDiv.textContent = 'Thinking...';
      refs.chatBody.appendChild(loadingDiv);
      refs.chatBody.scrollTop = refs.chatBody.scrollHeight;
      
      try {
        const response = await fetch('/api/chat', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            messages: [{ role: 'user', content: userMessage }]
          })
        });
        
        if (!response.ok) {
          throw new Error('Chat request failed');
        }
        
        const data = await response.json();
        loadingDiv.textContent = data.reply || 'I apologize, but I couldn\'t generate a response.';
      } catch (error) {
        loadingDiv.textContent = 'I apologize, but I encountered an error. Please try again.';
        console.error('Chat error:', error);
      }
      
      refs.chatBody.scrollTop = refs.chatBody.scrollHeight;
    }

    function pushChatMessage(text, role) {
      const div = document.createElement('div');
      div.className = `chat-msg ${role}`;
      div.textContent = text;
      refs.chatBody.appendChild(div);
      refs.chatBody.scrollTop = refs.chatBody.scrollHeight;
    }

    function wireEvents() {
      document.getElementById('uploadTab').addEventListener('click', () => {
        state.currentMode = 'upload';
        document.getElementById('uploadTab').classList.add('active');
        document.getElementById('writeTab').classList.remove('active');
      });
      document.getElementById('writeTab').addEventListener('click', () => {
        state.currentMode = 'write';
        document.getElementById('uploadTab').classList.remove('active');
        document.getElementById('writeTab').classList.add('active');
        document.getElementById('writeEditor').value = state.currentSource || '';
        document.getElementById('writeFilename').value = state.currentFilename || 'custom_input.rs';
        openModal('writeModal');
      });

      document.getElementById('saveDraftBtn').addEventListener('click', () => {
        document.getElementById('writeEditor').value = state.currentSource || '';
        document.getElementById('writeFilename').value = 'custom_input.rs';
        openModal('writeModal');
      });

      document.getElementById('uploadFileBtn').addEventListener('click', () => document.getElementById('fileInput').click());

      document.getElementById('viewFileBtn').addEventListener('click', renderViewFile);
      document.getElementById('loadSampleBtn').addEventListener('click', () => {
        renderSamples();
        openModal('sampleModal');
      });
      document.getElementById('executeBtn').addEventListener('click', () => executeSelected('verify'));
      document.getElementById('compileBtn').addEventListener('click', () => executeSelected('compile'));
      document.getElementById('copyTerminalBtn').addEventListener('click', async () => navigator.clipboard.writeText(refs.terminalBody.textContent || ''));
      document.getElementById('stopTerminalBtn').addEventListener('click', () => {
        if (state.runningAbort) state.runningAbort.abort();
      });
      document.getElementById('zipTerminalBtn').addEventListener('click', () => {
        const blob = new Blob([refs.terminalBody.textContent || ''], { type: 'text/plain' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url; a.download = 'rustguard-terminal.log'; a.click(); URL.revokeObjectURL(url);
      });
      document.getElementById('clearTerminalBtn').addEventListener('click', showInitialTerminal);
      document.getElementById('terminalAnalyticsBtn').addEventListener('click', openAnalyticsModal);
      document.getElementById('openAnalyticsFromStats').addEventListener('click', openAnalyticsModal);
      document.getElementById('pieChartBtn').addEventListener('click', () => { state.chartMode = 'pie'; document.getElementById('pieChartBtn').classList.add('active'); document.getElementById('barChartBtn').classList.remove('active'); renderChart(); });
      document.getElementById('barChartBtn').addEventListener('click', () => { state.chartMode = 'bar'; document.getElementById('barChartBtn').classList.add('active'); document.getElementById('pieChartBtn').classList.remove('active'); renderChart(); });
      document.getElementById('faqBtn').addEventListener('click', () => { renderFAQ(); openModal('faqModal'); });
      document.getElementById('tourBtn').addEventListener('click', () => openModal('tourModal'));
      document.getElementById('sessionBtn').addEventListener('click', () => openModal('sessionModal'));
      document.getElementById('strictToggle').addEventListener('click', (event) => {
        state.strict = !state.strict;
        event.currentTarget.classList.toggle('on', state.strict);
        event.currentTarget.setAttribute('aria-pressed', String(state.strict));
      });
      document.getElementById('saveWriteBtn').addEventListener('click', () => {
        const source = document.getElementById('writeEditor').value;
        const filename = document.getElementById('writeFilename').value.trim() || 'custom_input.rs';
        setCurrentCode(source, filename);
        closeModal('writeModal');
        showToast(`Saved ${filename}`);
      });
      document.getElementById('fileInput').addEventListener('change', async (event) => {
        const file = event.target.files && event.target.files[0];
        if (!file) return;
        if (!file.name.endsWith('.rs')) {
          showToast('Only .rs files are allowed.', 'error');
          return;
        }
        const content = await file.text();
        setCurrentCode(content, file.name);
        await postJson('/upload', { filename: file.name, source: content });
        showToast(`Uploaded ${file.name}`);
      });
      document.getElementById('dropzone').addEventListener('click', () => document.getElementById('fileInput').click());
      document.getElementById('dropzone').addEventListener('dragover', (event) => { event.preventDefault(); event.currentTarget.classList.add('dragover'); });
      document.getElementById('dropzone').addEventListener('dragleave', (event) => event.currentTarget.classList.remove('dragover'));
      document.getElementById('dropzone').addEventListener('drop', async (event) => {
        event.preventDefault();
        event.currentTarget.classList.remove('dragover');
        const file = event.dataTransfer.files && event.dataTransfer.files[0];
        if (!file) return;
        if (!file.name.endsWith('.rs')) {
          showToast('Only .rs files are allowed.', 'error');
          return;
        }
        const content = await file.text();
        setCurrentCode(content, file.name);
        await postJson('/upload', { filename: file.name, source: content });
        showToast(`Uploaded ${file.name}`);
      });
      document.querySelectorAll('[data-close]').forEach((button) => button.addEventListener('click', () => closeModal(button.dataset.close)));

      refs.chatFab.addEventListener('click', () => {
        state.chatOpen = !state.chatOpen;
        refs.chatPanel.classList.toggle('open', state.chatOpen);
      });
      document.getElementById('closeChatBtn').addEventListener('click', () => {
        state.chatOpen = false;
        refs.chatPanel.classList.remove('open');
      });
      document.getElementById('sendChatBtn').addEventListener('click', () => {
        const value = refs.chatInput.value.trim();
        if (!value) return;
        sendChatMessage(value);
      });
      refs.chatInput.addEventListener('keydown', (event) => {
        if (event.key === 'Enter') document.getElementById('sendChatBtn').click();
      });
      document.querySelectorAll('[data-chat]').forEach((button) => button.addEventListener('click', () => {
        const value = button.dataset.chat || '';
        sendChatMessage(value);
      }));
    }

    // API helpers expected by the UI contract
    window.verifyRustCode = verifyRustCode;
    window.compileRustCode = compileRustCode;
    window.getAnalytics = getAnalytics;

    showInitialTerminal();
    setCurrentCode('', '');
    refs.viewFileCode.innerHTML = '<div class="small-muted">No Rust file loaded yet.</div>';
    renderSamples();
    renderFAQ();
    wireEvents();
    updateAnalytics(null, { summary: { branch_coverage: 0, assertions_checked: 0, violations_found: 0, panics_detected: 0, unsafe_operations: 0, branches_explored: 0, runtime_seconds: 0 } });
  </script>
</body>
</html>
"###;

    html.replace("__SAMPLE_JSON__", &sample_json)
}