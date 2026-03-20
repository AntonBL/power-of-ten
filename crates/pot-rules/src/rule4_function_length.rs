use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::parse;

/// Rule POT004: enforce maximum function length.
pub struct FunctionLengthRule;

impl Rule for FunctionLengthRule {
    pot_core::rule_metadata!(
        "POT004",
        "Function Length",
        4,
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

        let mut diagnostics = Vec::new();
        let max = config.max_function_lines;

        for func in &parsed.functions {
            let func_source = &source[func.start_byte..func.end_byte];
            let line_count = count_logical_lines(func_source, language);

            if line_count > max {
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
                        config.rule4_function_length,
                        format!("{fn_name}() is {line_count} lines (maximum: {max})"),
                    )
                    .with_language(language)
                    .with_suggestion("Break this function into smaller, focused functions"),
                );
            }
        }
        diagnostics
    }
}

fn count_logical_lines(source: &str, language: Language) -> usize {
    let comment_prefix = match language {
        Language::Python => "#",
        Language::Rust | Language::TypeScript => "//",
    };
    source
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with(comment_prefix)
        })
        .count()
}
