use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::{parse, ParsedFile};

use crate::utils::is_test_function;

/// Rule POT005: enforce minimum assertion density per function.
pub struct AssertionDensityRule;

impl Rule for AssertionDensityRule {
    pot_core::rule_metadata!(
        "POT005",
        "Minimum Assertion Density",
        5,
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
        self.check_parsed(&parsed, file_path, config)
    }
}

impl AssertionDensityRule {
    fn check_parsed(
        &self,
        parsed: &ParsedFile,
        file_path: &std::path::Path,
        config: &RulesConfig,
    ) -> Vec<Diagnostic> {
        let min = config.min_assertions;
        let exclude_short = config.exclude_short_functions;
        let mut diagnostics = Vec::new();

        for func in &parsed.functions {
            let line_count = func.end_line.saturating_sub(func.start_line) + 1;
            if line_count < exclude_short {
                continue;
            }
            if is_test_function(&func.name, parsed.language) {
                continue;
            }

            let assertion_count = func
                .assertions
                .iter()
                .filter(|a| !a.is_trivially_true)
                .count();

            if assertion_count < min {
                let fn_name = func.name.as_deref().unwrap_or("<anonymous>");
                diagnostics.push(
                    Diagnostic::new(
                        self.id(),
                        self.rule_number(),
                        file_path,
                        Span {
                            start_line: func.start_line,
                            start_col: 1,
                            end_line: func.end_line,
                            end_col: 1,
                        },
                        config.rule5_min_assertions,
                        format!(
                            "{fn_name}() has {assertion_count} assertion(s) (minimum: {min})"
                        ),
                    )
                    .with_language(parsed.language)
                    .with_suggestion(format!(
                        "Add at least {} assertion(s) to validate preconditions",
                        min - assertion_count
                    )),
                );
            }
        }
        diagnostics
    }
}
