# RustGuard Development Guide

## Project Overview

RustGuard is a Rust static analysis and verification tool designed for production use. It combines pattern detection with bounded model checking to identify potential runtime issues.

## Architecture

### Core Modules

#### 1. **CLI Module** (`src/cli/mod.rs`)
- Command parsing using `clap`
- Argument validation
- Command routing
- Global options handling

**Key Types:**
- `Cli` - Main CLI struct with subcommands
- `Commands` - Enum of available commands

#### 2. **Scanner Module** (`src/scanner/mod.rs`)
- Directory traversal using `walkdir`
- `.rs` file discovery
- Metadata collection
- Pattern-based exclusion

**Key Types:**
- `FileScanner` - Main scanner struct
- Exclusion patterns for `target/`, `.git/`, etc.

#### 3. **Analyzer Module** (`src/analyzer/mod.rs`)
- Regex-based pattern matching
- Danger detection (unwrap, expect, panic)
- Unsafe block identification
- Arithmetic issue detection

**Patterns Detected:**
```rust
// Directly matched patterns
.unwrap()
.expect()
panic!()
unsafe {}
```

#### 4. **Parser Module** (`src/parser/mod.rs`)
- AST parsing using `syn`
- Function analysis
- Macro detection
- Control flow extraction

**Supports:**
- Rust 2021 edition syntax
- Standard library macros
- User-defined macros

#### 5. **Executor Module** (`src/executor/mod.rs`)
- Source compilation
- Binary execution
- Panic detection
- Timeout handling

**Features:**
- Automatic compilation
- Process management
- Signal handling
- Output capture

#### 6. **Verifier Module** (`src/verifier/mod.rs`)
- Bounded integer exploration
- Boolean value testing
- Path-based analysis
- Contradiction detection

**Strategies:**
- Boolean values: `true`, `false`
- Integers: `0, 1, -1, MAX, MIN`
- Paths: Code branch combinations

#### 7. **Reporting Module** (`src/reporting/mod.rs`)
- Terminal report generation
- JSON serialization
- Statistics calculation
- Colored output

**Output Formats:**
- Terminal (colored, formatted)
- JSON (structured, machine-readable)
- Statistics (summary metrics)

#### 8. **Models Module** (`src/models/mod.rs`)
- Data structures for analysis
- Bug report representation
- Analysis results aggregation

**Key Types:**
- `BugReport` - Individual issues
- `AnalysisResult` - Aggregated findings
- `SeverityLevel` - Issue severity
- `IssueCategory` - Issue classification

#### 9. **Utils Module** (`src/utils/mod.rs`)
- Terminal formatting
- Color management
- String utilities
- Progress helpers

## Development Workflow

### Adding a New Pattern

1. **Update Analyzer** (`src/analyzer/mod.rs`)
   ```rust
   // Add new pattern
   new_pattern: Regex::new(r"pattern_regex")?,
   
   // Create detection method
   fn find_new_issues(&self, line: &str, ...) -> Vec<BugReport> {
       // Pattern matching logic
   }
   
   // Call in analyze()
   bugs.extend(self.find_new_issues(...));
   ```

2. **Update Models** if adding new issue category:
   ```rust
   pub enum IssueCategory {
       // ... existing variants
       NewIssueType,
   }
   ```

3. **Test thoroughly** before merging

### Adding a New Command

1. **Define in CLI** (`src/cli/mod.rs`)
   ```rust
   #[derive(Subcommand)]
   pub enum Commands {
       // ... existing commands
       NewCommand {
           #[arg(...)]
           option: Type,
       },
   }
   ```

2. **Implement handler** in `src/main.rs`
   ```rust
   Commands::NewCommand { option } => {
       handle_new_command(option).await?;
   }
   ```

3. **Document** in README

### Testing

#### Unit Tests
```bash
cargo test
```

#### Integration Tests
```bash
cargo run -- scan ./examples
```

#### Benchmarking
```bash
time cargo run --release -- scan ./large_project
```

## Code Style

### Naming Conventions
- Functions: `snake_case`
- Types: `PascalCase`
- Constants: `SCREAMING_SNAKE_CASE`
- Variables: `snake_case`

### Documentation
Every public item should have doc comments:
```rust
/// Brief description
///
/// Longer explanation if needed.
///
/// # Examples
/// ```
/// // Example usage
/// ```
pub fn function_name() {}
```

### Error Handling
Use `anyhow::Result<T>` for fallible operations:
```rust
pub fn operation() -> anyhow::Result<Output> {
    let value = risky_operation()?;
    Ok(value)
}
```

## Performance Considerations

### Analysis Time
- Target: <1ms per small file
- Acceptable: <10ms per file
- Unacceptable: >100ms per file

### Memory Usage
- Base: ~10MB
- Per 100 files: ~1MB
- Total overhead: <100MB for typical project

### Optimizations
1. Pre-compile regex patterns
2. Lazy-load heavy dependencies
3. Stream large files
4. Use progress bars for UX

## Common Tasks

### Building
```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# With logging
RUST_LOG=debug cargo run -- scan .
```

### Testing
```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture
```

### Formatting
```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Clippy lints
cargo clippy
```

### Documentation
```bash
# Build and open docs
cargo doc --open

# Test documentation examples
cargo test --doc
```

## Debugging

### Enable Debug Logging
```bash
RUST_LOG=debug cargo run -- scan .
```

### Use println! Debugging
```rust
dbg!(variable);
println!("{:#?}", complex_value);
```

### Inspect Generated JSON
```bash
rustguard scan . -o report.json
jq . report.json  # Pretty print
```

## Performance Profiling

### Compile-time
```bash
time cargo build --release
```

### Runtime
```bash
time ./target/release/rustguard scan ./large_project
```

### Memory
```bash
/usr/bin/time -v ./target/release/rustguard scan .
```

## Known Issues and Limitations

1. **Macro Analysis** - Complex macros may not be fully analyzed
2. **Async Code** - Limited analysis of async patterns
3. **Generics** - Generic type constraints may not be fully understood
4. **Trait Objects** - Dynamic dispatch analysis is limited
5. **External Crates** - Only analyzes local code, not dependencies

## Future Improvements

- [ ] Incremental analysis (only re-analyze changed files)
- [ ] Database-backed caching
- [ ] LSP (Language Server Protocol) integration
- [ ] Real-time monitoring
- [ ] Machine learning-based heuristics
- [ ] Z3/SMT solver integration
- [ ] Dataflow analysis
- [ ] Type state analysis

## Contributing Guidelines

1. Fork and create feature branch
2. Write tests for new features
3. Ensure all tests pass: `cargo test`
4. Format code: `cargo fmt`
5. Run clippy: `cargo clippy`
6. Update documentation
7. Submit pull request

## Release Checklist

- [ ] Update version in `Cargo.toml`
- [ ] Update `CHANGELOG.md`
- [ ] Run full test suite
- [ ] Build release binary
- [ ] Test on multiple platforms
- [ ] Create git tag
- [ ] Publish to crates.io

## Dependencies

### Runtime
- `clap`: CLI parsing
- `colored`: Terminal colors
- `crossterm`: Terminal control
- `indicatif`: Progress bars
- `regex`: Pattern matching
- `serde`/`serde_json`: Serialization
- `syn`: Rust AST parsing
- `tokio`: Async runtime
- `log`/`env_logger`: Logging

### Development
- `tempfile`: Testing utilities

## Support

- **Documentation**: See README.md
- **Issues**: GitHub Issues
- **Discussions**: GitHub Discussions
- **Bugs**: security@rustguard.dev

---

Happy hacking! 🦀
