use std::path::Path;

use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;

/// Rule POT006: minimal scope — avoid module-level mutable state and wide-scope keywords.
pub struct MinimalScopeRule;

impl Rule for MinimalScopeRule {
    pot_core::rule_metadata!(
        "POT006",
        "Minimal Scope",
        6,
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
            Language::Python => {
                check_python_tree(tree.root_node(), source, file_path, config, self, &mut diagnostics);
            }
            Language::Rust => {
                check_rust_tree(tree.root_node(), source, file_path, config, self, &mut diagnostics);
            }
            Language::TypeScript => {
                check_typescript_tree(tree.root_node(), source, file_path, config, self, &mut diagnostics);
            }
        }
        diagnostics
    }
}

// ── Python ────────────────────────────────────────────────────────────────────

/// Walk the Python CST and flag:
/// - `global_statement` nodes (anywhere in the tree)
/// - `nonlocal_statement` nodes (anywhere in the tree)
/// - top-level `expression_statement` > `assignment` whose LHS is not `ALL_CAPS`
fn check_python_tree(
    root: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // First pass: walk entire tree for global/nonlocal
    walk_for_global_nonlocal(root, source, file_path, config, rule, diagnostics);

    // Second pass: only top-level children for mutable module-level assignments
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        if child.kind() == "expression_statement" {
            check_python_top_level_assignment(child, source, file_path, config, rule, diagnostics);
        }
    }
}

fn walk_for_global_nonlocal(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let kind = node.kind();
    if kind == "global_statement" {
        let text = node.utf8_text(source.as_bytes()).unwrap_or("");
        diagnostics.push(
            Diagnostic::new(
                rule.id(),
                rule.rule_number(),
                file_path,
                node_span(node),
                config.rule6_minimal_scope,
                format!("`{text}` — `global` widens variable scope"),
            )
            .with_language(Language::Python)
            .with_suggestion("Pass the value as a parameter or return it instead of using `global`"),
        );
    } else if kind == "nonlocal_statement" {
        let text = node.utf8_text(source.as_bytes()).unwrap_or("");
        diagnostics.push(
            Diagnostic::new(
                rule.id(),
                rule.rule_number(),
                file_path,
                node_span(node),
                config.rule6_minimal_scope,
                format!("`{text}` — `nonlocal` widens variable scope"),
            )
            .with_language(Language::Python)
            .with_suggestion("Refactor to avoid capturing mutable state from outer scopes"),
        );
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_for_global_nonlocal(child, source, file_path, config, rule, diagnostics);
    }
}

/// Check whether a top-level `expression_statement` wraps an `assignment` whose
/// left-hand side is a plain identifier that is not an `ALL_CAPS` constant.
fn check_python_top_level_assignment(
    stmt: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut cursor = stmt.walk();
    for child in stmt.children(&mut cursor) {
        if child.kind() != "assignment" {
            continue;
        }
        let Some(lhs) = child.child_by_field_name("left") else {
            continue;
        };
        if lhs.kind() != "identifier" {
            continue;
        }
        let name = lhs.utf8_text(source.as_bytes()).unwrap_or("");
        // ALL_CAPS (with optional digits/underscores) are treated as constants
        if is_all_caps_constant(name) {
            continue;
        }
        diagnostics.push(
            Diagnostic::new(
                rule.id(),
                rule.rule_number(),
                file_path,
                node_span(child),
                config.rule6_minimal_scope,
                format!("Module-level mutable assignment `{name}` — use UPPER_CASE for constants or move inside a function"),
            )
            .with_language(Language::Python)
            .with_suggestion("Move mutable state into functions or use UPPER_CASE naming for true constants"),
        );
    }
}

/// Returns `true` when `name` matches the `ALL_CAPS_WITH_UNDERSCORES` pattern.
fn is_all_caps_constant(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

// ── Rust ──────────────────────────────────────────────────────────────────────

/// Walk the Rust CST and flag `static_item` nodes that contain a
/// `mutable_specifier` (`static mut …`).
fn check_rust_tree(
    root: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        if child.kind() == "static_item" {
            check_rust_static_item(child, source, file_path, config, rule, diagnostics);
        }
    }
}

fn check_rust_static_item(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // A `static mut` item contains a child node of kind `mutable_specifier`
    let mut cursor = node.walk();
    let has_mut = node
        .children(&mut cursor)
        .any(|c| c.kind() == "mutable_specifier");
    if !has_mut {
        return;
    }
    let text = node.utf8_text(source.as_bytes()).unwrap_or("static mut …");
    diagnostics.push(
        Diagnostic::new(
            rule.id(),
            rule.rule_number(),
            file_path,
            node_span(node),
            config.rule6_minimal_scope,
            format!("`static mut` declaration: `{text}`"),
        )
        .with_language(Language::Rust)
        .with_suggestion("Use a mutex-protected static (e.g. `std::sync::Mutex`) or pass state explicitly"),
    );
}

// ── TypeScript ────────────────────────────────────────────────────────────────

/// Walk the TypeScript CST and flag:
/// - Any `variable_declaration` using `var`
/// - Top-level `lexical_declaration` using `let` (module-level mutable state)
fn check_typescript_tree(
    root: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // Walk entire tree for `var` declarations
    walk_for_var(root, source, file_path, config, rule, diagnostics);

    // Only top-level children for `let` declarations
    let mut cursor = root.walk();
    for child in root.children(&mut cursor) {
        if child.kind() == "lexical_declaration" {
            check_typescript_top_level_let(child, source, file_path, config, rule, diagnostics);
        }
    }
}

fn walk_for_var(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if node.kind() == "variable_declaration" {
        // The first named child is the keyword token; check its text
        if let Some(kw) = node.child(0) {
            let kw_text = kw.utf8_text(source.as_bytes()).unwrap_or("");
            if kw_text == "var" {
                diagnostics.push(
                    Diagnostic::new(
                        rule.id(),
                        rule.rule_number(),
                        file_path,
                        node_span(node),
                        config.rule6_minimal_scope,
                        "`var` declaration — use `let` or `const` instead".to_string(),
                    )
                    .with_language(Language::TypeScript)
                    .with_suggestion("Replace `var` with `const` (preferred) or `let`"),
                );
            }
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_for_var(child, source, file_path, config, rule, diagnostics);
    }
}

fn check_typescript_top_level_let(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &MinimalScopeRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    // lexical_declaration: first child is the keyword ("let" or "const")
    let Some(kw) = node.child(0) else { return };
    let kw_text = kw.utf8_text(source.as_bytes()).unwrap_or("");
    if kw_text != "let" {
        return; // `const` is fine
    }
    diagnostics.push(
        Diagnostic::new(
            rule.id(),
            rule.rule_number(),
            file_path,
            node_span(node),
            config.rule6_minimal_scope,
            "Module-level `let` declaration — module-level mutable state should be avoided".to_string(),
        )
        .with_language(Language::TypeScript)
        .with_suggestion("Use `const` for immutable values or encapsulate mutable state inside a function/class"),
    );
}

// ── Helpers ───────────────────────────────────────────────────────────────────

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
    use pot_core::config::RulesConfig;

    #[test]
    fn all_caps_constant_detection() {
        assert!(is_all_caps_constant("MAX_SIZE"));
        assert!(is_all_caps_constant("HTTP2_TIMEOUT"));
        assert!(!is_all_caps_constant("mutable_state"));
        assert!(!is_all_caps_constant("MyClass"));
        assert!(!is_all_caps_constant(""));
    }

    #[test]
    fn python_global_inline() {
        let source = "x = 1\ndef f():\n    global x\n    x = 2\n";
        let rule = MinimalScopeRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(source, Path::new("t.py"), Language::Python, &config);
        // Expect: 1 global_statement + 1 module-level mutable assignment
        assert!(
            diags.iter().any(|d| d.message.contains("global")),
            "should flag `global` keyword: {diags:?}"
        );
    }

    #[test]
    fn rust_static_mut_inline() {
        let source = "static mut COUNTER: i32 = 0;\nfn f() {}\n";
        let rule = MinimalScopeRule;
        let config = RulesConfig::default();
        let diags = rule.check_source(source, Path::new("t.rs"), Language::Rust, &config);
        assert_eq!(diags.len(), 1, "should flag static mut: {diags:?}");
        assert_eq!(diags[0].rule_id, "POT006");
    }
}
