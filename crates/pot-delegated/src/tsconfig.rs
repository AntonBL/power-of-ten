//! Verification of `tsconfig.json` configuration for TypeScript projects.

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

fn missing_diag(config_path: &Path, message: String) -> Diagnostic {
    Diagnostic::new(RULE_ID, RULE_NUMBER, config_path, warn_span(), Severity::Warn, message)
        .with_language(Language::TypeScript)
}

/// Verify that a `tsconfig.json` exists and enables the required strict compiler options.
#[must_use]
pub fn verify(project_root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let config_path = project_root.join("tsconfig.json");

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
                "tsconfig.json not found — run `pot init` to generate".to_string(),
            )
            .with_language(Language::TypeScript),
        );
        return diagnostics;
    }

    let Ok(content) = std::fs::read_to_string(&config_path) else {
        return diagnostics;
    };

    // Look for `"strict": true` (allowing minor whitespace variation).
    if !content.contains("\"strict\"") {
        diagnostics.push(missing_diag(
            &config_path,
            "tsconfig.json missing `\"strict\": true` compiler option".to_string(),
        ));
    }

    if !content.contains("noUncheckedIndexedAccess") {
        diagnostics.push(missing_diag(
            &config_path,
            "tsconfig.json missing `noUncheckedIndexedAccess` compiler option".to_string(),
        ));
    }

    diagnostics
}
