use crate::config::RulesConfig;
use crate::diagnostic::{Diagnostic, Severity};
use crate::language::Language;

/// Macro to reduce boilerplate for rule metadata methods.
#[macro_export]
macro_rules! rule_metadata {
    ($id:expr, $name:expr, $num:expr, $langs:expr, $sev:expr) => {
        fn id(&self) -> &'static str {
            $id
        }
        fn name(&self) -> &'static str {
            $name
        }
        fn rule_number(&self) -> u8 {
            $num
        }
        fn applicable_languages(&self) -> &[Language] {
            $langs
        }
        fn default_severity(&self) -> Severity {
            $sev
        }
    };
}

/// A single Power of Ten rule check.
///
/// Rules receive a pre-parsed file — parsing happens once per file in the
/// orchestrator, not per-rule.
pub trait Rule: Send + Sync {
    /// Unique identifier (e.g., `"POT001"`).
    fn id(&self) -> &'static str;
    /// Human-readable name.
    fn name(&self) -> &'static str;
    /// Which Power of Ten rule number (1–10).
    fn rule_number(&self) -> u8;
    /// Which languages this rule applies to.
    fn applicable_languages(&self) -> &[Language];
    /// Default severity level.
    fn default_severity(&self) -> Severity;
    /// Run the check on a parsed file, return diagnostics.
    ///
    /// Note: the `source` and `language` are provided separately because
    /// `pot-parser` is not a dependency of `pot-core` (to avoid circular deps).
    /// The actual `ParsedFile` will be used in `pot-rules` which depends on both.
    fn check_source(
        &self,
        source: &str,
        file_path: &std::path::Path,
        language: Language,
        config: &RulesConfig,
    ) -> Vec<Diagnostic>;
}
