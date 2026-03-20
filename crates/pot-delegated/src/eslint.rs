//! Verification of `.eslintrc*` configuration for TypeScript projects.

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

/// Candidate `ESLint` config file names to search for.
const CANDIDATES: &[&str] =
    &[".eslintrc.json", ".eslintrc.js", ".eslintrc.cjs", ".eslintrc.yaml", ".eslintrc.yml"];

/// Verify that an `ESLint` config exists and contains the required Power of Ten rules.
#[must_use]
pub fn verify(project_root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let found = CANDIDATES
        .iter()
        .map(|name| project_root.join(name))
        .find(|p| p.exists());

    let Some(config_path) = found else {
        let default = project_root.join(".eslintrc.json");
        diagnostics.push(
            Diagnostic::new(
                RULE_ID,
                RULE_NUMBER,
                &default,
                Span {
                    start_line: 0,
                    start_col: 0,
                    end_line: 0,
                    end_col: 0,
                },
                Severity::Warn,
                ".eslintrc not found — run `pot init` to generate".to_string(),
            )
            .with_language(Language::TypeScript),
        );
        return diagnostics;
    };

    let Ok(content) = std::fs::read_to_string(&config_path) else {
        return diagnostics;
    };

    if !content.contains("max-lines-per-function") {
        diagnostics.push(missing_diag(
            &config_path,
            "ESLint config missing `max-lines-per-function` rule".to_string(),
        ));
    }

    if !content.contains("complexity") {
        diagnostics.push(missing_diag(
            &config_path,
            "ESLint config missing `complexity` rule".to_string(),
        ));
    }

    if !content.contains("no-eval") {
        diagnostics.push(missing_diag(
            &config_path,
            "ESLint config missing `no-eval` rule".to_string(),
        ));
    }

    diagnostics
}
