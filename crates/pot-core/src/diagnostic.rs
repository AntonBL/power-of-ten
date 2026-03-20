use std::borrow::Cow;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::language::Language;

/// Severity level of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The rule violation must be fixed; it is treated as an error.
    Deny,
    /// The rule violation is advisory only.
    Warn,
    /// Purely informational.
    Info,
}

/// A half-open byte/character span within a source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// 1-based starting line number.
    pub start_line: usize,
    /// 0-based starting column.
    pub start_col: usize,
    /// 1-based ending line number (inclusive).
    pub end_line: usize,
    /// 0-based ending column (exclusive).
    pub end_col: usize,
}

/// A single linter finding emitted by a rule.
#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    /// Short machine-readable rule identifier, e.g. `"POT001"`.
    pub rule_id: &'static str,
    /// Numeric rule number (1–10).
    pub rule_number: u8,
    /// How severe this finding is.
    pub severity: Severity,
    /// Human-readable description of the problem.
    pub message: String,
    /// Path to the file that triggered the diagnostic.
    pub file: PathBuf,
    /// Source location of the offending code.
    pub span: Span,
    /// Language of the file.
    pub language: Language,
    /// Optional fix hint shown to the user.
    pub suggestion: Option<Cow<'static, str>>,
    /// Secondary locations related to this finding.
    pub related: Vec<RelatedInfo>,
}

/// A secondary source location attached to a [`Diagnostic`].
#[derive(Debug, Clone, Serialize)]
pub struct RelatedInfo {
    /// Description of why this location is relevant.
    pub message: String,
    /// File containing the related location.
    pub file: PathBuf,
    /// Span within that file.
    pub span: Span,
}

impl Diagnostic {
    /// Create a new [`Diagnostic`] with required fields.
    ///
    /// The `language` field defaults to [`Language::Rust`]; use
    /// [`Self::with_language`] to override it.
    #[must_use]
    pub fn new(
        rule_id: &'static str,
        rule_number: u8,
        file: &std::path::Path,
        span: Span,
        severity: Severity,
        message: String,
    ) -> Self {
        Self {
            rule_id,
            rule_number,
            severity,
            message,
            file: file.to_path_buf(),
            span,
            language: Language::Rust, // default, overridden by caller
            suggestion: None,
            related: vec![],
        }
    }

    /// Override the detected language.
    #[must_use]
    #[allow(clippy::missing_const_for_fn)] // Vec/String fields prevent const construction
    pub fn with_language(mut self, lang: Language) -> Self {
        self.language = lang;
        self
    }

    /// Attach a fix suggestion shown to the user.
    #[must_use]
    pub fn with_suggestion(mut self, s: impl Into<Cow<'static, str>>) -> Self {
        self.suggestion = Some(s.into());
        self
    }

    /// Attach secondary source locations.
    #[must_use]
    pub fn with_related(mut self, r: Vec<RelatedInfo>) -> Self {
        self.related = r;
        self
    }
}
