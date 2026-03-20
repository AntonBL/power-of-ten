use std::path::Path;

use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;

/// Rule POT007: check return values — discard of non-void function call results.
pub struct CheckReturnsRule;

/// Callee names whose return values may always be discarded.
const DEFAULT_VOID_ALLOWED: &[&str] = &[
    "print",
    "println",
    "eprintln",
    "dbg",
    "console.log",
    "console.warn",
    "console.error",
    "console.assert",
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
];

impl Rule for CheckReturnsRule {
    pot_core::rule_metadata!(
        "POT007",
        "Check Return Values",
        7,
        &[Language::Python, Language::Rust, Language::TypeScript],
        pot_core::diagnostic::Severity::Deny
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
        walk_tree(
            tree.root_node(),
            source,
            file_path,
            language,
            config,
            self,
            &mut diagnostics,
        );
        diagnostics
    }
}

/// Walk the CST looking for expression statements whose sole child is a call.
fn walk_tree(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    language: Language,
    config: &RulesConfig,
    rule: &CheckReturnsRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    check_node(node, source, file_path, language, config, rule, diagnostics);

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_tree(child, source, file_path, language, config, rule, diagnostics);
    }
}

fn check_node(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    language: Language,
    config: &RulesConfig,
    rule: &CheckReturnsRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let kind = node.kind();

    // All three languages use `expression_statement` for bare expression statements.
    if kind != "expression_statement" {
        return;
    }

    // Find the single meaningful child.
    let call_node = find_call_child(node, language);
    let Some(call_node) = call_node else {
        return;
    };

    // Extract callee text.
    let callee = extract_callee(call_node, source, language);
    let callee_base = callee.rsplit('.').next().unwrap_or(callee);

    // Check against allow-lists.
    if is_allowed(callee_base, callee, config) {
        return;
    }

    diagnostics.push(
        Diagnostic::new(
            rule.id(),
            rule.rule_number(),
            file_path,
            node_span(call_node),
            config.rule7_check_returns,
            format!("Return value of `{callee}()` is discarded"),
        )
        .with_language(language)
        .with_suggestion("Assign the return value or document why it is intentionally discarded"),
    );
}

/// Find a direct call child inside an `expression_statement`.
///
/// Python:  the child kind is `call`.
/// Rust:    the child kind is `call_expression` or `macro_invocation`.
/// TS:      the child kind is `call_expression` or `await_expression` wrapping one.
fn find_call_child(
    expr_stmt: tree_sitter::Node<'_>,
    language: Language,
) -> Option<tree_sitter::Node<'_>> {
    let mut cursor = expr_stmt.walk();
    for child in expr_stmt.children(&mut cursor) {
        let ck = child.kind();
        let is_call = match language {
            Language::Python => ck == "call",
            Language::Rust => ck == "call_expression" || ck == "macro_invocation",
            Language::TypeScript => {
                ck == "call_expression"
                    || (ck == "await_expression" && has_call_child(child))
            }
        };
        if is_call {
            return Some(child);
        }
    }
    None
}

fn has_call_child(node: tree_sitter::Node<'_>) -> bool {
    let mut cursor = node.walk();
    let result = node
        .children(&mut cursor)
        .any(|c| c.kind() == "call_expression");
    result
}

/// Extract the callee text from a call node.
fn extract_callee<'s>(
    call_node: tree_sitter::Node<'_>,
    source: &'s str,
    language: Language,
) -> &'s str {
    match language {
        Language::Python | Language::TypeScript => {
            // `call` (Python) / `call_expression` (TS) both use `function` field
            call_node
                .child_by_field_name("function")
                .and_then(|n| n.utf8_text(source.as_bytes()).ok())
                .unwrap_or("")
        }
        Language::Rust => {
            // `call_expression` uses `function` field; `macro_invocation` uses `macro` field
            if call_node.kind() == "macro_invocation" {
                call_node
                    .child_by_field_name("macro")
                    .and_then(|n| n.utf8_text(source.as_bytes()).ok())
                    .unwrap_or("")
            } else {
                call_node
                    .child_by_field_name("function")
                    .and_then(|n| n.utf8_text(source.as_bytes()).ok())
                    .unwrap_or("")
            }
        }
    }
}

fn is_allowed(callee_base: &str, callee_full: &str, config: &RulesConfig) -> bool {
    DEFAULT_VOID_ALLOWED.contains(&callee_base)
        || DEFAULT_VOID_ALLOWED.contains(&callee_full)
        || config
            .allow_void_discard
            .iter()
            .any(|a| a == callee_base || a == callee_full)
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
    fn python_discarded_return_flagged() {
        let source = std::fs::read_to_string(
            "../../tests/fixtures/python/rule7_fail.py",
        )
        .expect("fixture missing");
        let rule = CheckReturnsRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
        assert_eq!(
            diags.len(),
            2,
            "Expected 2 diagnostics (some_function + another_function), got: {diags:?}"
        );
        assert!(diags.iter().all(|d| d.rule_id == "POT007"));
    }

    #[test]
    fn python_assigned_return_passes() {
        let source = std::fs::read_to_string(
            "../../tests/fixtures/python/rule7_pass.py",
        )
        .expect("fixture missing");
        let rule = CheckReturnsRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
        assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
    }

    #[test]
    fn python_print_allowed() {
        let source = "def f():\n    assert True\n    assert True\n    print(\"hello\")\n";
        let rule = CheckReturnsRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
        assert!(diags.is_empty(), "print should be allowed, got: {diags:?}");
    }
}
