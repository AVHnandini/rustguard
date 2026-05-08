# RustGuard

**RustGuard is a premium Rust verification, analysis, and reporting platform.**

RustGuard combines Rust static analysis, bounded model checking, and verification analytics into a polished toolkit for Rust developers and security teams.

## What RustGuard Does

RustGuard helps identify and verify Rust issues across source code, including:

- unwrap() / expect() panic risk
- panic!() usage
- unsafe code blocks
- assertion failures
- arithmetic overflow risks
- unreachable control-flow paths
- branch and coverage analytics
- bounded verification with Kani-style checks

It also includes a modern landing page and dashboard flow to showcase verification capabilities.

## Features

### ? Core Verification

- Pattern detection for unsafe and error-prone Rust idioms
- Semantic analysis of branches and conditionals
- Bounded verification / model checking for selected Rust logic
- Coverage and branch analysis overview
- Structured reports in terminal and JSON formats

### ?? Frontend Experience

- Next.js landing page with premium styling
- Tailwind CSS and Framer Motion animations
- Dashboard placeholder route for verification workflows
- Smooth navigation and polished developer UX

## Installation

### Build the Rust CLI

`ash
git clone https://github.com/rustguard/rustguard.git
cd rustguard
cargo build --release
`

Run the help command to confirm the CLI is available:

`ash
cargo run --release -- --help
`

### Install the website dependencies

`ash
npm install
`

## Running RustGuard

### CLI Usage

Scan a directory:

`ash
cargo run -- scan ./src
`

Analyze a single file:

`ash
cargo run -- analyze ./src/main.rs
`

Run bounded verification:

`ash
cargo run -- verify ./src/main.rs --iterations 1000 --timeout 30
`

Generate a JSON report:

`ash
cargo run -- scan ./src --output report.json
`

### Run the landing page

`ash
npm run dev
`

Then open:

`	ext
http://localhost:3003
`

The landing page includes a /dashboard route for the verification workspace.

## CLI Commands

### scan <PATH>

Recursively scan Rust source files and analyze them.

Options:

- --include-tests — include test source files
- --exclude <PATTERNS> — comma-separated exclude patterns
- --verify — enable bounded verification
- -o, --output <FILE> — write JSON output

### nalyze <FILE>

Analyze a single Rust file in detail.

Options:

- --verify — run verification checks
- --strategy <STRATEGY> — verification strategy such as oolean, integer, or combined

### erify <TARGET>

Perform bounded model checking for a file or directory.

Options:

- --iterations <N> — maximum iterations (default: 1000)
- --timeout <SECS> — execution timeout in seconds (default: 30)

### eport <FILE>

Render an existing analysis report.

Options:

- -o, --output <FILE> — output destination
- --format <FORMAT> — 	ext, json, or html

### stats [FILE]

Show summary statistics from an analysis report.

### interactive

Launch interactive exploration mode.

### diagnostics

Run tool health checks and environment validation.

## Project Layout

`	ext
rustguard/
+-- app/                   # Next.js landing page and dashboard route
+-- components/            # UI components for landing page
+-- examples/              # Example Rust source files
+-- src/                   # Rust implementation
¦   +-- analyzer/          # Analysis logic
¦   +-- cli/               # CLI parsing and commands
¦   +-- executor/          # Execution, compilation, and runtime verification
¦   +-- models/            # Data structures
¦   +-- parser/            # Rust AST parsing and semantic extraction
¦   +-- reporting/          # Output generation and report formatting
¦   +-- scanner/            # File discovery and source collection
¦   +-- verifier/          # Bounded model checking and verification flows
¦   +-- utils/             # Shared helper utilities
+-- Cargo.toml             # Rust dependencies
+-- package.json           # Frontend dependencies
+-- tailwind.config.ts     # Tailwind CSS setup
+-- tsconfig.json          # TypeScript configuration
+-- README.md              # Project documentation
`

## Environment

Store secrets and configuration in .env when needed.

Example variables:

`env
GROQ_API_KEY=your_groq_api_key_here
GROQ_MODEL=groq/compound-mini
`

## Contributing

1. Fork the repository.
2. Create a new branch.
3. Add your changes.
4. Run tests and verify the site if needed.
5. Submit a pull request.

## License

MIT License
