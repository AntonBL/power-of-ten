use std::path::Path;

use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;

/// Rule POT003: no dynamic allocation after init.
pub struct NoDynamicAllocRule;

/// Rust heap-allocating patterns (qualified or method names).
const RUST_ALLOC_PATTERNS: &[&str] = &[
    "Box::new",
    "Vec::new",
    "vec",
    "String::from",
    "String::new",
    "HashMap::new",
    "BTreeMap::new",
    "HashSet::new",
    "Rc::new",
    "Arc::new",
    "push",
    "insert",
    "extend",
];

/// Python / TypeScript dynamic-code patterns.
const DYNAMIC_CODE_PATTERNS: &[&str] = &["eval", "exec", "import"];

/// Function names that are allowed to perform heap allocation.
const INIT_FUNCTION_NAMES: &[&str] = &["new", "init", "setup", "initialize", "main"];

impl Rule for NoDynamicAllocRule {
    pot_core::rule_metadata!(
        "POT003",
        "No Dynamic Allocation",
        3,
        &[Language::Python, Language::Rust, Language::TypeScript],
        pot_core::diagnostic::Severity::Warn
    );

    fn check_source(
        &self,
        source: &str,
        file_path: &Path,
        language: Language,
        config: &RulesConfig,
    ) -> Vec<Diagnostic> {
        let mut parser = tree_sitter::Parser::new();
        let ts_lang: tree_sitter::Language = match language {
            Language::Python => tree_sitter_python::LANGUAGE.into(),
            Language::Rust => tree_sitter_rust::LANGUAGE.into(),
            Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        };
        if parser.set_language(&ts_lang).is_err() {
            return vec![];
        }
        let Some(tree) = parser.parse(source, None) else {
            return vec![];
        };

        let mut diagnostics = Vec::new();
        match language {
            Language::Rust => check_rust_tree(
                tree.root_node(),
                source,
                file_path,
                config,
                self,
                &mut diagnostics,
            ),
            Language::Python | Language::TypeScript => check_dynamic_code_tree(
                tree.root_node(),
                source,
                file_path,
                language,
                config,
                self,
                &mut diagnostics,
            ),
        }
        diagnostics
    }
}

// ── Rust ──────────────────────────────────────────────────────────────────────

/// Walk Rust CST: find function items, check if they are init functions, then
/// scan their bodies for allocating call expressions.
fn check_rust_tree(
    root: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &NoDynamicAllocRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        if child.kind() == "function_item" {
            check_rust_function(child, source, file_path, config, rule, diagnostics);
        }
        // Also recurse into impl blocks and mod items
        if matches!(child.kind(), "impl_item" | "mod_item") {
            check_rust_tree(child, source, file_path, config, rule, diagnostics);
        }
    }
}

fn check_rust_function(
    func_node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &NoDynamicAllocRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // Get function name
    let fn_name = func_node
        .child_by_field_name("name")
        .and_then(|n| n.utf8_text(source.as_bytes()).ok())
        .unwrap_or("");

    // Check if this is an init-like function
    if is_init_function(fn_name, config) {
        return;
    }

    // Walk body looking for call expressions
    if let Some(body) = func_node.child_by_field_name("body") {
        collect_rust_alloc_calls(body, source, file_path, config, rule, diagnostics);
    }
}

fn collect_rust_alloc_calls(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &NoDynamicAllocRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let kind = node.kind();

    // `call_expression`: function call like `Vec::new()`, `Box::new(x)`, `foo.push(x)`
    if kind == "call_expression" {
        if let Some(func_node) = node.child_by_field_name("function") {
            let callee_text = func_node.utf8_text(source.as_bytes()).unwrap_or("");
            let pattern = classify_rust_call(callee_text);
            if let Some(pat) = pattern {
                diagnostics.push(
                    Diagnostic::new(
                        rule.id(),
                        rule.rule_number(),
                        file_path,
                        node_span(node),
                        config.rule3_no_dynamic_alloc,
                        format!("Heap allocation `{pat}` outside init function"),
                    )
                    .with_language(Language::Rust)
                    .with_suggestion(
                        "Move allocation to an init/new function, or use a pre-allocated buffer",
                    ),
                );
            }
        }
    }

    // `macro_invocation`: covers `vec![...]`, `format!(...)` etc.
    if kind == "macro_invocation" {
        if let Some(macro_name_node) = node.child_by_field_name("macro") {
            let name = macro_name_node.utf8_text(source.as_bytes()).unwrap_or("");
            if name == "vec" {
                diagnostics.push(
                    Diagnostic::new(
                        rule.id(),
                        rule.rule_number(),
                        file_path,
                        node_span(node),
                        config.rule3_no_dynamic_alloc,
                        "Heap allocation `vec!` outside init function".to_string(),
                    )
                    .with_language(Language::Rust)
                    .with_suggestion(
                        "Move allocation to an init/new function, or use a pre-allocated buffer",
                    ),
                );
            }
        }
    }

    // Don't recurse into nested function definitions
    if kind == "function_item" {
        return;
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_rust_alloc_calls(child, source, file_path, config, rule, diagnostics);
    }
}

/// Given a callee text, return the matched allocating pattern name, or `None`.
fn classify_rust_call(callee: &str) -> Option<&'static str> {
    for &pat in RUST_ALLOC_PATTERNS {
        if callee == pat || callee.ends_with(&format!("::{pat}")) || callee.ends_with(&format!(".{pat}")) {
            // Skip `vec` here — handled as macro_invocation
            if pat == "vec" {
                continue;
            }
            return Some(pat);
        }
    }
    // Check method calls: `items.push(x)` → callee is `items.push`
    if let Some(method) = callee.rsplit('.').next() {
        for &pat in &["push", "insert", "extend"] {
            if method == pat {
                return Some(pat);
            }
        }
    }
    None
}

// ── Python / TypeScript ───────────────────────────────────────────────────────

fn check_dynamic_code_tree(
    root: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    language: Language,
    config: &RulesConfig,
    rule: &NoDynamicAllocRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    walk_dynamic_code(root, source, file_path, language, config, rule, diagnostics);
}

fn walk_dynamic_code(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    language: Language,
    config: &RulesConfig,
    rule: &NoDynamicAllocRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let kind = node.kind();

    // Python: `call` nodes; TypeScript: `call_expression`
    let is_call = (language == Language::Python && kind == "call")
        || (language == Language::TypeScript && kind == "call_expression");

    if is_call {
        let callee_text = extract_callee_text(node, source, language);
        let base = callee_text.rsplit('.').next().unwrap_or(callee_text);
        if DYNAMIC_CODE_PATTERNS.contains(&base) {
            diagnostics.push(
                Diagnostic::new(
                    rule.id(),
                    rule.rule_number(),
                    file_path,
                    node_span(node),
                    config.rule3_no_dynamic_alloc,
                    format!("Dynamic code execution `{base}()` — use of {base} is disallowed"),
                )
                .with_language(language)
                .with_suggestion("Avoid eval/exec/dynamic import; use static dispatch instead"),
            );
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_dynamic_code(child, source, file_path, language, config, rule, diagnostics);
    }
}

/// Extract the callee text from a call node depending on language.
fn extract_callee_text<'s>(
    node: tree_sitter::Node<'_>,
    source: &'s str,
    _language: Language,
) -> &'s str {
    node.child_by_field_name("function")
        .and_then(|n| n.utf8_text(source.as_bytes()).ok())
        .unwrap_or("")
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn is_init_function(name: &str, config: &RulesConfig) -> bool {
    INIT_FUNCTION_NAMES.contains(&name)
        || config.init_function_names.iter().any(|n| n == name)
}

fn node_span(node: tree_sitter::Node<'_>) -> Span {
    Span {
        start_line: node.start_position().row + 1,
        start_col: node.start_position().column + 1,
        end_line: node.end_position().row + 1,
        end_col: node.end_position().column + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_alloc_in_non_init_flagged() {
        let source = std::fs::read_to_string(
            "../../tests/fixtures/rust/rule3_fail.rs",
        )
        .expect("fixture missing");
        let rule = NoDynamicAllocRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
        assert!(
            !diags.is_empty(),
            "Expected diagnostics for alloc in non-init fn, got none"
        );
        assert!(diags.iter().all(|d| d.rule_id == "POT003"));
    }

    #[test]
    fn rust_alloc_in_new_passes() {
        let source = std::fs::read_to_string(
            "../../tests/fixtures/rust/rule3_pass.rs",
        )
        .expect("fixture missing");
        let rule = NoDynamicAllocRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
        assert!(diags.is_empty(), "Expected no diagnostics in init fn, got: {diags:?}");
    }

    #[test]
    fn python_eval_flagged() {
        let source = "def run():\n    assert True\n    assert True\n    eval(\"x\")\n";
        let rule = NoDynamicAllocRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
        assert_eq!(diags.len(), 1, "Expected 1 diagnostic for eval, got: {diags:?}");
        assert_eq!(diags[0].rule_id, "POT003");
        assert!(diags[0].message.contains("eval"));
    }
}
