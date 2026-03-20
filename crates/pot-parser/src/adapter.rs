//! Shared tree-sitter walker that uses a [`LanguageSpec`] to collect
//! function, call, assertion, and loop information from any supported language.

use anyhow::Result;
use pot_core::language::Language;
use tree_sitter::Node;

use crate::language_spec::LanguageSpec;
use crate::{AssertionInfo, AssertionKind, CallInfo, FunctionInfo, LoopInfo, LoopKind, ParsedFile};

/// Parse `source` using the given `LanguageSpec` and return a [`ParsedFile`].
///
/// # Errors
///
/// Returns an error if tree-sitter cannot set the language grammar or fails
/// to produce a parse tree.
pub fn parse_with_spec(
    source: &str,
    language: Language,
    spec: &LanguageSpec,
) -> Result<ParsedFile> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&spec.ts_language)?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| anyhow::anyhow!("Failed to parse {} source", language.name()))?;

    let mut collector = Collector {
        source,
        spec,
        functions: Vec::new(),
    };
    collector.walk_top_level(tree.root_node());

    Ok(ParsedFile {
        language,
        source: source.to_string(),
        functions: collector.functions,
    })
}

struct Collector<'a> {
    source: &'a str,
    spec: &'a LanguageSpec,
    functions: Vec<FunctionInfo>,
}

impl Collector<'_> {
    fn walk_top_level(&mut self, node: Node) {
        if self.spec.function_kinds.contains(&node.kind()) {
            self.collect_function(node);
            return;
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.walk_top_level(child);
        }
    }

    fn collect_function(&mut self, node: Node) {
        let name = node
            .child_by_field_name(self.spec.function_name_field)
            .and_then(|n| n.utf8_text(self.source.as_bytes()).ok())
            .map(String::from);

        let mut calls = Vec::new();
        let mut assertions = Vec::new();
        let mut loops = Vec::new();

        if let Some(body) = node.child_by_field_name(self.spec.function_body_field) {
            self.walk_body(body, &mut calls, &mut assertions, &mut loops);
        }

        self.functions.push(FunctionInfo {
            name,
            start_line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            calls,
            assertions,
            loops,
        });
    }

    #[allow(clippy::too_many_lines)]
    fn walk_body(
        &self,
        node: Node,
        calls: &mut Vec<CallInfo>,
        assertions: &mut Vec<AssertionInfo>,
        loops: &mut Vec<LoopInfo>,
    ) {
        // Stop at nested function definitions — they are separate scopes.
        if self.spec.nested_function_kinds.contains(&node.kind()) {
            return;
        }

        // Check for function calls.
        if node.kind() == self.spec.call_kind {
            if let Some(func) = node.child_by_field_name(self.spec.call_function_field) {
                let callee = func
                    .utf8_text(self.source.as_bytes())
                    .unwrap_or("")
                    .to_string();
                let is_method_call = callee.contains('.');
                calls.push(CallInfo {
                    callee,
                    start_line: node.start_position().row + 1,
                    is_method_call,
                });
            }
        }

        // Check for assertion *statements* (e.g. Python `assert_statement`).
        if self.spec.assert_node_kinds.contains(&node.kind()) {
            // For Rust macro_invocation, only count it if the macro name is
            // in the assert_call_names list.
            if node.kind() == "macro_invocation" {
                let macro_name = node
                    .child_by_field_name("macro")
                    .and_then(|n| n.utf8_text(self.source.as_bytes()).ok())
                    .unwrap_or("");
                if self.spec.assert_call_names.contains(&macro_name) {
                    let kind = assertion_kind_from_name(macro_name);
                    assertions.push(AssertionInfo {
                        kind,
                        start_line: node.start_position().row + 1,
                        is_trivially_true: false,
                    });
                }
            } else {
                assertions.push(AssertionInfo {
                    kind: AssertionKind::Assert,
                    start_line: node.start_position().row + 1,
                    is_trivially_true: is_trivially_true_assertion(self.source, node),
                });
            }
        }

        // Check for assertion calls (for languages where assertions are
        // regular function calls rather than statement nodes or macros,
        // e.g. TypeScript `console.assert(...)`).
        if node.kind() == self.spec.call_kind {
            let callee_name = node
                .child_by_field_name(self.spec.call_function_field)
                .and_then(|n| n.utf8_text(self.source.as_bytes()).ok())
                .unwrap_or("");
            if self.spec.assert_call_names.contains(&callee_name) {
                // Skip if already handled by assert_node_kinds above.
                if !self.spec.assert_node_kinds.contains(&node.kind()) {
                    assertions.push(AssertionInfo {
                        kind: assertion_kind_from_name(callee_name),
                        start_line: node.start_position().row + 1,
                        is_trivially_true: false,
                    });
                }
            }
        }

        // Check for loops.
        for &(loop_kind_str, ref loop_kind) in self.spec.loop_kinds {
            if node.kind() == loop_kind_str {
                let is_unbounded = if *loop_kind == LoopKind::Loop {
                    // Rust `loop` is always unbounded (unless break, but
                    // that requires deeper analysis).
                    true
                } else {
                    node.child_by_field_name("condition")
                        .and_then(|c| c.utf8_text(self.source.as_bytes()).ok())
                        .is_some_and(|t| self.spec.unbounded_literals.contains(&t))
                };
                loops.push(LoopInfo {
                    kind: loop_kind.clone(),
                    start_line: node.start_position().row + 1,
                    end_line: node.end_position().row + 1,
                    has_bounded_condition: !is_unbounded,
                });
            }
        }

        // Recurse into children.
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.walk_body(child, calls, assertions, loops);
        }
    }
}

/// Determine the `AssertionKind` from a callee/macro name.
fn assertion_kind_from_name(name: &str) -> AssertionKind {
    match name {
        "assert_eq" | "assert_ne" | "debug_assert_eq" => AssertionKind::AssertEq,
        "debug_assert" => AssertionKind::DebugAssert,
        _ => AssertionKind::Assert,
    }
}

/// Heuristic: an assertion node is trivially true if the condition operand
/// is a boolean/integer literal like `True`, `true`, or `1`.
fn is_trivially_true_assertion(source: &str, node: Node) -> bool {
    // The condition is typically the second child (after the `assert` keyword).
    if let Some(condition) = node.children(&mut node.walk()).nth(1) {
        let text = condition
            .utf8_text(source.as_bytes())
            .unwrap_or("");
        return text == "True" || text == "true" || text == "1";
    }
    false
}
