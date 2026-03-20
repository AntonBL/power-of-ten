//! Verification of `clippy.toml` configuration for Rust projects.

use std::path::Path;

use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;

const RULE_ID: &str = "POT010";
const RULE_NUMBER: u8 = 10;

const fn warn_span() -> Span {
    Span {
        start_line: 1,
        start_col: 1,
        end_line: 1,
        end_col: 1,
    }
}

/// Verify that a `clippy.toml` exists and contains the required Power of Ten settings.
#[must_use]
pub fn verify(project_root: &Path) -> Vec<Diagnostic> {
    let config_path = project_root.join("clippy.toml");
    let mut diagnostics = Vec::new();

    if !config_path.exists() {
        diagnostics.push(
            Diagnostic::new(
                RULE_ID,
                RULE_NUMBER,
                &config_path,
                Span {
                    start_line: 0,
                    start_col: 0,
                    end_line: 0,
                    end_col: 0,
                },
                Severity::Warn,
                "clippy.toml not found — run `pot init` to generate".to_string(),
            )
            .with_language(Language::Rust),
        );
        return diagnostics;
    }

    let Ok(content) = std::fs::read_to_string(&config_path) else {
        return diagnostics;
    };

    if !content.contains("too-many-lines-threshold") {
        diagnostics.push(
            Diagnostic::new(
                RULE_ID,
                RULE_NUMBER,
                &config_path,
                warn_span(),
                Severity::Warn,
                "clippy.toml missing `too-many-lines-threshold` setting".to_string(),
            )
            .with_language(Language::Rust),
        );
    }

    if !content.contains("cognitive-complexity-threshold") {
        diagnostics.push(
            Diagnostic::new(
                RULE_ID,
                RULE_NUMBER,
                &config_path,
                warn_span(),
                Severity::Warn,
                "clippy.toml missing `cognitive-complexity-threshold` setting".to_string(),
            )
            .with_language(Language::Rust),
        );
    }

    diagnostics
}
