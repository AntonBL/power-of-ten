//! Verification of `ruff.toml` (or `pyproject.toml`) configuration for Python projects.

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
        .with_language(Language::Python)
}

/// Verify that a `ruff.toml` or `pyproject.toml` contains the required Power of Ten settings.
#[must_use]
pub fn verify(project_root: &Path) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // Prefer ruff.toml; fall back to pyproject.toml.
    let ruff_path = project_root.join("ruff.toml");
    let pyproject_path = project_root.join("pyproject.toml");

    let (config_path, content) = if ruff_path.exists() {
        let Ok(content) = std::fs::read_to_string(&ruff_path) else {
            return diagnostics;
        };
        (ruff_path, content)
    } else if pyproject_path.exists() {
        let Ok(content) = std::fs::read_to_string(&pyproject_path) else {
            return diagnostics;
        };
        (pyproject_path, content)
    } else {
        diagnostics.push(
            Diagnostic::new(
                RULE_ID,
                RULE_NUMBER,
                &ruff_path,
                Span {
                    start_line: 0,
                    start_col: 0,
                    end_line: 0,
                    end_col: 0,
                },
                Severity::Warn,
                "ruff.toml not found — run `pot init` to generate".to_string(),
            )
            .with_language(Language::Python),
        );
        return diagnostics;
    };

    if !content.contains("max-complexity") {
        diagnostics.push(missing_diag(
            &config_path,
            "ruff config missing `max-complexity` (lint.mccabe) setting".to_string(),
        ));
    }

    if !content.contains("max-statements") {
        diagnostics.push(missing_diag(
            &config_path,
            "ruff config missing `max-statements` (lint.pylint) setting".to_string(),
        ));
    }

    diagnostics
}
