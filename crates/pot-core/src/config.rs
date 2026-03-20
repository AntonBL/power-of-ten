use serde::{Deserialize, Serialize};

use crate::diagnostic::Severity;
use crate::language::Language;

/// Top-level configuration loaded from pot.toml.
#[derive(Debug, Deserialize, Serialize)]
pub struct PotConfig {
    /// Project settings.
    pub project: ProjectConfig,
    /// Rule settings.
    #[serde(default)]
    pub rules: RulesConfig,
}

/// Project-level config.
#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectConfig {
    /// Which languages to check.
    pub languages: Vec<Language>,
}

/// Per-rule configuration with defaults.
#[derive(Debug, Deserialize, Serialize)]
pub struct RulesConfig {
    /// Severity for Rule 1: no recursion.
    #[serde(default = "default_deny")]
    pub rule1_no_recursion: Severity,
    /// Severity for Rule 2: bounded loops.
    #[serde(default = "default_deny")]
    pub rule2_bounded_loops: Severity,
    /// Severity for Rule 3: no dynamic allocation.
    #[serde(default = "default_warn")]
    pub rule3_no_dynamic_alloc: Severity,
    /// Severity for Rule 4: function length.
    #[serde(default = "default_deny")]
    pub rule4_function_length: Severity,
    /// Severity for Rule 5: minimum assertions.
    #[serde(default = "default_deny")]
    pub rule5_min_assertions: Severity,
    /// Severity for Rule 6: minimal scope.
    #[serde(default = "default_warn")]
    pub rule6_minimal_scope: Severity,
    /// Severity for Rule 7: check returns.
    #[serde(default = "default_deny")]
    pub rule7_check_returns: Severity,
    /// Severity for Rule 8: limit metaprogramming.
    #[serde(default = "default_warn")]
    pub rule8_limit_metaprogramming: Severity,
    /// Severity for Rule 9: restrict indirection.
    #[serde(default = "default_warn")]
    pub rule9_restrict_indirection: Severity,
    /// Severity for Rule 10: strict tooling.
    #[serde(default = "default_deny")]
    pub rule10_strict_tooling: Severity,
    /// Maximum allowed lines per function (Rule 4).
    #[serde(default = "default_max_lines")]
    pub max_function_lines: usize,
    /// Minimum number of assertions per function (Rule 5).
    #[serde(default = "default_min_assertions")]
    pub min_assertions: usize,
    /// Maximum pointer/call chain depth (Rule 9).
    #[serde(default = "default_max_chain_depth")]
    pub max_chain_depth: usize,
    /// Maximum lines between declaration and first use (Rule 6).
    #[serde(default = "default_max_declaration_distance")]
    pub max_declaration_distance: usize,
    /// Functions shorter than this line count are exempt from Rule 5.
    #[serde(default = "default_exclude_short")]
    pub exclude_short_functions: usize,
    /// Function names exempt from loop-bound checks (Rule 2).
    #[serde(default)]
    pub allow_unbounded: Vec<String>,
    /// Function names where discarding the return value is allowed (Rule 7).
    #[serde(default)]
    pub allow_void_discard: Vec<String>,
    /// Names that count as initialisation functions for assertion exemptions.
    #[serde(default)]
    pub init_function_names: Vec<String>,
}

const fn default_deny() -> Severity {
    Severity::Deny
}
const fn default_warn() -> Severity {
    Severity::Warn
}
const fn default_max_lines() -> usize {
    60
}
const fn default_min_assertions() -> usize {
    2
}
const fn default_max_chain_depth() -> usize {
    3
}
const fn default_max_declaration_distance() -> usize {
    10
}
const fn default_exclude_short() -> usize {
    5
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            rule1_no_recursion: Severity::Deny,
            rule2_bounded_loops: Severity::Deny,
            rule3_no_dynamic_alloc: Severity::Warn,
            rule4_function_length: Severity::Deny,
            rule5_min_assertions: Severity::Deny,
            rule6_minimal_scope: Severity::Warn,
            rule7_check_returns: Severity::Deny,
            rule8_limit_metaprogramming: Severity::Warn,
            rule9_restrict_indirection: Severity::Warn,
            rule10_strict_tooling: Severity::Deny,
            max_function_lines: 60,
            min_assertions: 2,
            max_chain_depth: 3,
            max_declaration_distance: 10,
            exclude_short_functions: 5,
            allow_unbounded: Vec::new(),
            allow_void_discard: Vec::new(),
            init_function_names: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_config() {
        let toml_str = r#"
            [project]
            languages = ["rust", "python"]
        "#;
        let config: PotConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.project.languages.len(), 2);
    }

    #[test]
    fn rule_severity_defaults_to_deny() {
        let toml_str = r#"
            [project]
            languages = ["rust"]
        "#;
        let config: PotConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.rules.rule1_no_recursion, Severity::Deny);
    }

    #[test]
    fn rules_config_default() {
        let config = RulesConfig::default();
        assert_eq!(config.max_function_lines, 60);
        assert_eq!(config.min_assertions, 2);
    }
}
