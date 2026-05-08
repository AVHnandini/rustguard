/// Rust code parser module
/// 
/// Uses `syn` to parse and extract information from Rust source files.

pub mod output;

use crate::models::IssueCategory;
use anyhow::Result;
use log::debug;
use syn::{
    parse_file, Expr, ExprMacro, ItemFn, Macro, MacroDelimiter, Stmt, Item,
};

/// Parsed Rust code structure
#[derive(Debug, Clone)]
pub struct ParsedRustCode {
    pub functions: Vec<FunctionInfo>,
    pub macros_used: Vec<MacroUsage>,
    pub unsafe_blocks: Vec<UnsafeBlockInfo>,
    pub assertions: Vec<AssertionInfo>,
    pub conditionals: Vec<ConditionalInfo>,
}

#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: String,
    pub start_line: usize,
    pub is_unsafe: bool,
    pub has_panic: bool,
    pub has_unwrap: bool,
}

#[derive(Debug, Clone)]
pub struct MacroUsage {
    pub name: String,
    pub line: usize,
    pub args: String,
}

#[derive(Debug, Clone)]
pub struct UnsafeBlockInfo {
    pub line: usize,
    pub context: String,
}

#[derive(Debug, Clone)]
pub struct AssertionInfo {
    pub line: usize,
    pub condition: String,
}

#[derive(Debug, Clone)]
pub struct ConditionalInfo {
    pub line: usize,
    pub condition: String,
    pub has_contradiction: bool,
}

/// Parse Rust source code
pub fn parse_rust_code(source: &str) -> Result<ParsedRustCode> {
    match parse_file(source) {
        Ok(file) => {
            let mut code = ParsedRustCode {
                functions: Vec::new(),
                macros_used: Vec::new(),
                unsafe_blocks: Vec::new(),
                assertions: Vec::new(),
                conditionals: Vec::new(),
            };

            // Analyze items in the file
            for (idx, item) in file.items.iter().enumerate() {
                match item {
                    Item::Fn(item_fn) => {
                        analyze_function(item_fn, idx, &mut code);
                    }
                    Item::Macro(_) => {
                        // Top-level macro
                    }
                    _ => {}
                }
            }

            Ok(code)
        }
        Err(e) => {
            // If parsing fails, return empty but valid structure
            debug!("Parse error (continuing with regex analysis): {}", e);
            Ok(ParsedRustCode {
                functions: Vec::new(),
                macros_used: Vec::new(),
                unsafe_blocks: Vec::new(),
                assertions: Vec::new(),
                conditionals: Vec::new(),
            })
        }
    }
}

/// Analyze function for dangerous patterns
fn analyze_function(func: &ItemFn, line_idx: usize, code: &mut ParsedRustCode) {
    let name = func.sig.ident.to_string();
    let is_unsafe = func.sig.unsafety.is_some();

    let mut has_panic = false;
    let mut has_unwrap = false;

    // Scan function body for dangerous patterns
    for stmt in &func.block.stmts {
        scan_statement(stmt, &mut has_panic, &mut has_unwrap, code);
    }

    code.functions.push(FunctionInfo {
        name,
        start_line: line_idx + 1,
        is_unsafe,
        has_panic,
        has_unwrap,
    });
}

/// Recursively scan statement for dangerous patterns
fn scan_statement(stmt: &Stmt, has_panic: &mut bool, has_unwrap: &mut bool, code: &mut ParsedRustCode) {
    match stmt {
        Stmt::Expr(expr, _) => {
            scan_expression(expr, has_panic, has_unwrap, code);
        }
        Stmt::Item(_) => {
            // Items like nested functions are handled separately
        }
        Stmt::Local(local) => {
            if let Some(init) = &local.init {
                scan_expression(&init.expr, has_panic, has_unwrap, code);
            }
        }
        _ => {}
    }
}

/// Recursively scan expression for dangerous patterns
fn scan_expression(
    expr: &Expr,
    has_panic: &mut bool,
    has_unwrap: &mut bool,
    code: &mut ParsedRustCode,
) {
    match expr {
        Expr::Macro(ExprMacro { mac, .. }) => {
            check_macro(mac, has_panic, has_unwrap, code);
        }
        Expr::Call(call) => {
            // Check for unwrap(), expect(), panic!()
            if let Expr::Path(path_expr) = &*call.func {
                let path_str = quote::quote!(#path_expr).to_string();
                if path_str.contains("unwrap") {
                    *has_unwrap = true;
                }
            }
        }
        Expr::If(_) => {
            // Conditional block found
            code.conditionals.push(ConditionalInfo {
                line: 0,
                condition: "detected".to_string(),
                has_contradiction: false,
            });
        }
        Expr::Block(block) => {
            if block.label.is_none() {
                for stmt in &block.block.stmts {
                    scan_statement(stmt, has_panic, has_unwrap, code);
                }
            }
        }
        _ => {}
    }
}

/// Check macro for dangerous patterns
fn check_macro(
    mac: &Macro,
    has_panic: &mut bool,
    _has_unwrap: &mut bool,
    code: &mut ParsedRustCode,
) {
    let path_str = mac.path.segments.iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");

    let args = match &mac.delimiter {
        MacroDelimiter::Paren(_) => "(...)",
        MacroDelimiter::Brace(_) => "{...}",
        MacroDelimiter::Bracket(_) => "[...]",
    }.to_string();

    code.macros_used.push(MacroUsage {
        name: path_str.clone(),
        line: 0,
        args,
    });

    match path_str.as_str() {
        "panic" | "panic_any" => *has_panic = true,
        "assert" | "assert_eq" | "assert_ne" => {
            code.assertions.push(AssertionInfo {
                line: 0,
                condition: "assertion detected".to_string(),
            });
        }
        _ => {}
    }
}

/// Find contradictory conditions (regex-based fallback)
pub fn find_contradictions(source: &str) -> Vec<ConditionalInfo> {
    let mut contradictions = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    for (line_idx, line) in lines.iter().enumerate() {
        // Pattern: if x > N && x < M where N >= M
        if line.contains("&&") || line.contains("||") {
            if let Some(contradiction) = check_condition_logic(line) {
                contradictions.push(ConditionalInfo {
                    line: line_idx + 1,
                    condition: contradiction,
                    has_contradiction: true,
                });
            }
        }
    }

    contradictions
}

/// Check single condition for logical errors
fn check_condition_logic(line: &str) -> Option<String> {
    // Very basic: check for obvious contradictions
    if line.contains("> ") && line.contains("< ") {
        // Could be checking for contradictory bounds
        // e.g., if x > 10 && x < 5
        
        // Extract numbers if possible
        let re = regex::Regex::new(r"> (\d+).*< (\d+)").ok()?;
        if let Some(caps) = re.captures(line) {
            let left: i32 = caps.get(1)?.as_str().parse().ok()?;
            let right: i32 = caps.get(2)?.as_str().parse().ok()?;
            
            if left >= right {
                return Some(format!(
                    "Contradictory bounds: x > {} && x < {} is always false",
                    left, right
                ));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_code() -> Result<()> {
        let code = r#"
        fn main() {
            let x = 5;
            assert!(x > 0);
        }
        "#;
        
        let parsed = parse_rust_code(code)?;
        assert_eq!(parsed.functions.len(), 1);
        assert_eq!(parsed.functions[0].name, "main");
        Ok(())
    }

    #[test]
    fn test_find_contradictions() {
        let code = "if x > 10 && x < 5 { }";
        let contradictions = find_contradictions(code);
        assert!(contradictions.len() > 0);
        assert!(contradictions[0].has_contradiction);
    }
}
