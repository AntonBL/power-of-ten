use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::{parse, LoopKind};

/// Rule POT002: detect unbounded loops.
pub struct BoundedLoopsRule;

impl Rule for BoundedLoopsRule {
    pot_core::rule_metadata!(
        "POT002",
        "Bounded Loops",
        2,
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

        for func in &parsed.functions {
            let fn_name = func.name.as_deref().unwrap_or("<anonymous>");

            if config.allow_unbounded.iter().any(|allowed| allowed == fn_name) {
                continue;
            }

            for loop_info in &func.loops {
                if !loop_info.has_bounded_condition {
                    let loop_desc = match loop_info.kind {
                        LoopKind::While => "while True",
                        LoopKind::Loop => "loop {}",
                        LoopKind::For => "unbounded for",
                    };
                    diagnostics.push(
                        Diagnostic::new(
                            self.id(),
                            self.rule_number(),
                            file_path,
                            Span {
                                start_line: loop_info.start_line,
                                start_col: 1,
                                end_line: loop_info.end_line,
                                end_col: 1,
                            },
                            config.rule2_bounded_loops,
                            format!("Unbounded {loop_desc} in {fn_name}()"),
                        )
                        .with_language(language)
                        .with_suggestion(
                            "Add a counter with a maximum iteration bound, or add function to allow_unbounded",
                        ),
                    );
                }
            }
        }
        diagnostics
    }
}
