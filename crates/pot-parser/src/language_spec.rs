//! Per-language configuration tables for the tree-sitter adapter.

use crate::LoopKind;
use pot_core::language::Language;

/// Table-driven specification that parameterizes the shared tree walker
/// for a particular language.
pub struct LanguageSpec {
    /// The tree-sitter grammar to use for parsing.
    pub ts_language: tree_sitter::Language,
    /// Node kinds that represent function definitions at the top level.
    pub function_kinds: &'static [&'static str],
    /// Field name for the function's identifier.
    pub function_name_field: &'static str,
    /// Field name for the function body block.
    pub function_body_field: &'static str,
    /// Mapping from node kind to our `LoopKind`.
    pub loop_kinds: &'static [(&'static str, LoopKind)],
    /// Node kind for function/method call expressions.
    pub call_kind: &'static str,
    /// Field name for the callee in a call expression.
    pub call_function_field: &'static str,
    /// Node kinds that are assertion statements (e.g. Python `assert_statement`).
    pub assert_node_kinds: &'static [&'static str],
    /// Callee names that count as assertion calls (e.g. Rust `assert`, `assert_eq`).
    pub assert_call_names: &'static [&'static str],
    /// Literal texts that make a while-condition unbounded (e.g. `"True"` in Python).
    pub unbounded_literals: &'static [&'static str],
    /// Node kinds for nested function definitions (skipped when walking a body).
    pub nested_function_kinds: &'static [&'static str],
}

/// Return the `LanguageSpec` for the given language.
#[must_use]
#[allow(clippy::too_many_lines)] // table-driven config is intentionally one big match
pub fn spec_for(language: Language) -> LanguageSpec {
    match language {
        Language::Python => LanguageSpec {
            ts_language: tree_sitter_python::LANGUAGE.into(),
            function_kinds: &["function_definition"],
            function_name_field: "name",
            function_body_field: "body",
            loop_kinds: &[
                ("while_statement", LoopKind::While),
                ("for_statement", LoopKind::For),
            ],
            call_kind: "call",
            call_function_field: "function",
            assert_node_kinds: &["assert_statement"],
            assert_call_names: &[],
            unbounded_literals: &["True"],
            nested_function_kinds: &["function_definition"],
        },
        Language::Rust => LanguageSpec {
            ts_language: tree_sitter_rust::LANGUAGE.into(),
            function_kinds: &["function_item"],
            function_name_field: "name",
            function_body_field: "body",
            loop_kinds: &[
                ("loop_expression", LoopKind::Loop),
                ("while_expression", LoopKind::While),
                ("for_expression", LoopKind::For),
            ],
            call_kind: "call_expression",
            call_function_field: "function",
            assert_node_kinds: &["macro_invocation"],
            assert_call_names: &[
                "assert",
                "assert_eq",
                "assert_ne",
                "debug_assert",
                "debug_assert_eq",
                "ensure",
            ],
            unbounded_literals: &[],
            nested_function_kinds: &["function_item", "closure_expression"],
        },
        Language::TypeScript => LanguageSpec {
            ts_language: tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            function_kinds: &[
                "function_declaration",
                "arrow_function",
                "method_definition",
            ],
            function_name_field: "name",
            function_body_field: "body",
            loop_kinds: &[
                ("while_statement", LoopKind::While),
                ("for_statement", LoopKind::For),
                ("for_in_statement", LoopKind::For),
            ],
            call_kind: "call_expression",
            call_function_field: "function",
            assert_node_kinds: &[],
            assert_call_names: &["assert", "console.assert"],
            unbounded_literals: &["true", "(true)"],
            nested_function_kinds: &["function_declaration", "arrow_function"],
        },
    }
}
