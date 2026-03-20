use crate::call_graph::CallGraph;
use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, RelatedInfo, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::parse;

/// Rule POT001: no recursion allowed (direct or indirect).
pub struct NoRecursionRule;

impl Rule for NoRecursionRule {
    pot_core::rule_metadata!(
        "POT001",
        "No Recursion",
        1,
        &[Language::Python, Language::Rust, Language::TypeScript],
        pot_core::diagnostic::Severity::Deny
    );

    fn check_source(
        &self,
        source: &str,
        file_path: &std::path::Path,
        language: Language,
        config: &RulesConfig,
    ) -> Vec<Diagnostic> {
        let Ok(parsed) = parse(source, language) else {
            return vec![];
        };

        let graph = CallGraph::build(&parsed);
        graph
            .find_cycles()
            .iter()
            .map(|cycle| cycle_to_diagnostic(self, cycle, &graph, file_path, language, config))
            .collect()
    }
}

/// Build a [`Diagnostic`] from a single detected cycle.
fn cycle_to_diagnostic(
    rule: &NoRecursionRule,
    cycle: &[String],
    graph: &CallGraph,
    file_path: &std::path::Path,
    language: Language,
    config: &RulesConfig,
) -> Diagnostic {
    let is_direct = cycle.len() == 1;
    let fn_name = &cycle[0];
    let (start_line, end_line) = graph.locations.get(fn_name).copied().unwrap_or((0, 0));

    let message = if is_direct {
        format!("Direct recursion detected: {fn_name}() calls itself")
    } else {
        let chain = cycle
            .iter()
            .map(|n| format!("{n}()"))
            .collect::<Vec<_>>()
            .join(" -> ");
        format!("Indirect recursion detected: {chain} -> {}()", cycle[0])
    };

    let related = build_related_info(cycle, graph, file_path);

    Diagnostic::new(
        rule.id(),
        rule.rule_number(),
        file_path,
        Span { start_line, start_col: 1, end_line, end_col: 1 },
        config.rule1_no_recursion,
        message,
    )
    .with_language(language)
    .with_suggestion("Replace recursion with an explicit loop and stack")
    .with_related(related)
}

/// Build related-info entries for indirect recursion participants.
fn build_related_info(
    cycle: &[String],
    graph: &CallGraph,
    file_path: &std::path::Path,
) -> Vec<RelatedInfo> {
    if cycle.len() <= 1 {
        return vec![];
    }
    cycle[1..]
        .iter()
        .filter_map(|name| {
            graph.locations.get(name).map(|(sl, _)| RelatedInfo {
                message: format!("{name}() participates in the cycle"),
                file: file_path.to_path_buf(),
                span: Span { start_line: *sl, start_col: 1, end_line: *sl, end_col: 1 },
            })
        })
        .collect()
}
