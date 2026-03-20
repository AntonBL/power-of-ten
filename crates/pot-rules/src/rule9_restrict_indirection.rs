use std::path::Path;

use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;

/// Rule POT009: restrict indirection — deep attribute chains, unsafe blocks, `any` types.
pub struct RestrictIndirectionRule;

impl Rule for RestrictIndirectionRule {
    pot_core::rule_metadata!(
        "POT009",
        "Restrict Indirection",
        9,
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
        walk_node(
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

/// Recursively walk the CST, dispatching per-language detection.
fn walk_node(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    language: Language,
    config: &RulesConfig,
    rule: &RestrictIndirectionRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let should_recurse = match language {
        Language::Python => check_python(node, file_path, config, rule, diagnostics),
        Language::Rust => {
            check_rust(node, file_path, config, rule, diagnostics);
            true
        }
        Language::TypeScript => {
            check_typescript(node, source, file_path, config, rule, diagnostics);
            true
        }
    };

    if should_recurse {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            walk_node(child, source, file_path, language, config, rule, diagnostics);
        }
    }
}

/// Python: detect attribute chains deeper than `config.max_chain_depth`.
///
/// Returns `false` when the node was a violating chain (skip recursing into it
/// to avoid double-counting sub-chains within the same expression).
fn check_python(
    node: tree_sitter::Node<'_>,
    file_path: &Path,
    config: &RulesConfig,
    rule: &RestrictIndirectionRule,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    if node.kind() != "attribute" {
        return true; // nothing to check, keep recursing
    }
    let depth = count_attribute_depth(node);
    if depth <= config.max_chain_depth {
        return true; // within limit, keep recursing
    }
    diagnostics.push(
        Diagnostic::new(
            rule.id(),
            rule.rule_number(),
            file_path,
            node_span(node),
            config.rule9_restrict_indirection,
            format!(
                "Attribute chain depth {} exceeds maximum {}",
                depth, config.max_chain_depth
            ),
        )
        .with_language(Language::Python)
        .with_suggestion("Extract intermediate values into local variables"),
    );
    false // stop recursing into children of this chain
}

/// Rust: detect `unsafe` blocks.
fn check_rust(
    node: tree_sitter::Node<'_>,
    file_path: &Path,
    config: &RulesConfig,
    rule: &RestrictIndirectionRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if node.kind() != "unsafe_block" {
        return;
    }
    diagnostics.push(
        Diagnostic::new(
            rule.id(),
            rule.rule_number(),
            file_path,
            node_span(node),
            config.rule9_restrict_indirection,
            "Use of unsafe block".to_string(),
        )
        .with_language(Language::Rust)
        .with_suggestion("Avoid unsafe code in safety-critical systems"),
    );
}

/// TypeScript: detect `any` type annotations.
fn check_typescript(
    node: tree_sitter::Node<'_>,
    source: &str,
    file_path: &Path,
    config: &RulesConfig,
    rule: &RestrictIndirectionRule,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if node.kind() != "predefined_type" {
        return;
    }
    let text = node.utf8_text(source.as_bytes()).unwrap_or("");
    if text != "any" {
        return;
    }
    diagnostics.push(
        Diagnostic::new(
            rule.id(),
            rule.rule_number(),
            file_path,
            node_span(node),
            config.rule9_restrict_indirection,
            "Use of `any` type \u{2014} bypasses type safety".to_string(),
        )
        .with_language(Language::TypeScript)
        .with_suggestion("Use a specific type or `unknown` instead of `any`"),
    );
}

/// Build a [`Span`] from a tree-sitter node's position (1-based lines/cols).
fn node_span(node: tree_sitter::Node<'_>) -> Span {
    Span {
        start_line: node.start_position().row + 1,
        start_col: node.start_position().column + 1,
        end_line: node.end_position().row + 1,
        end_col: node.end_position().column + 1,
    }
}

/// Count the depth of a nested `attribute` chain in terms of named segments.
///
/// Tree-sitter represents `a.b.c.d` as:
/// ```text
/// attribute                   ← outermost (.d)
///   object: attribute         ← .c
///     object: attribute       ← .b
///       object: identifier    ← a  (root)
/// ```
/// `a.b` = 2 segments, `a.b.c.d` = 4 segments.
fn count_attribute_depth(node: tree_sitter::Node<'_>) -> usize {
    // Start at 2: outermost attribute node = 2 names (root + one accessor).
    // Each nested attribute node adds one more name.
    let mut depth = 2usize;
    let mut current = node;
    while let Some(obj) = current.child_by_field_name("object") {
        if obj.kind() == "attribute" {
            depth += 1;
            current = obj;
        } else {
            break;
        }
    }
    depth
}

#[cfg(test)]
mod tests {
    use super::*;
    use pot_core::config::RulesConfig;

    #[test]
    fn count_depth_inline() {
        // Exercise the rule on an inline snippet (no external fixture needed).
        let source = "x = a.b.c.d\n";
        let rule = RestrictIndirectionRule;
        let config = RulesConfig::default(); // max_chain_depth = 3
        let diags =
            rule.check_source(source, Path::new("t.py"), Language::Python, &config);
        assert_eq!(diags.len(), 1, "depth-4 chain should be flagged: {diags:?}");
        assert_eq!(diags[0].rule_id, "POT009");
    }
}
