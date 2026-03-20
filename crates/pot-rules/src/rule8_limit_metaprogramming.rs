use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::parse;

/// Rule POT008: limit metaprogramming — ban dynamic code execution patterns.
pub struct LimitMetaprogrammingRule;

const PYTHON_BANNED: &[&str] = &["eval", "exec", "compile", "__import__", "setattr", "getattr"];
const RUST_BANNED: &[&str] = &["include"];
const TS_BANNED: &[&str] = &["eval"];

impl Rule for LimitMetaprogrammingRule {
    pot_core::rule_metadata!(
        "POT008",
        "Limit Metaprogramming",
        8,
        &[Language::Python, Language::Rust, Language::TypeScript],
        pot_core::diagnostic::Severity::Warn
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

        let banned: &[&str] = match language {
            Language::Python => PYTHON_BANNED,
            Language::Rust => RUST_BANNED,
            Language::TypeScript => TS_BANNED,
        };

        let mut diagnostics = Vec::new();

        for func in &parsed.functions {
            for call in &func.calls {
                let callee = strip_receiver(&call.callee);
                if banned.contains(&callee) {
                    diagnostics.push(
                        Diagnostic::new(
                            self.id(),
                            self.rule_number(),
                            file_path,
                            Span {
                                start_line: call.start_line,
                                start_col: 1,
                                end_line: call.start_line,
                                end_col: 1,
                            },
                            config.rule8_limit_metaprogramming,
                            format!(
                                "Use of {callee}() — metaprogramming obscures code analysis"
                            ),
                        )
                        .with_language(language)
                        .with_suggestion(format!(
                            "Avoid {callee}() in safety-critical code"
                        )),
                    );
                }
            }
        }

        diagnostics
    }
}

/// Strip the receiver from a callee string, e.g. `"obj.method"` → `"method"`.
fn strip_receiver(callee: &str) -> &str {
    callee.rsplit('.').next().unwrap_or(callee)
}
