#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![warn(missing_docs)]

//! Delegated tool configuration verification for the Power of Ten linter.
//!
//! Each sub-module verifies that a specific external tool's config file exists
//! and contains the settings required by the Power of Ten rules.

pub mod clippy;
pub mod eslint;
pub mod mypy;
pub mod ruff;
pub mod tsconfig;

use std::path::Path;

use pot_core::diagnostic::Diagnostic;
use pot_core::language::Language;

/// Run all delegated config verification checks for the detected languages.
#[must_use]
pub fn verify_configs(project_root: &Path, languages: &[Language]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for lang in languages {
        match lang {
            Language::Rust => diagnostics.extend(clippy::verify(project_root)),
            Language::Python => {
                diagnostics.extend(ruff::verify(project_root));
                diagnostics.extend(mypy::verify(project_root));
            }
            Language::TypeScript => {
                diagnostics.extend(eslint::verify(project_root));
                diagnostics.extend(tsconfig::verify(project_root));
            }
        }
    }
    diagnostics
}
