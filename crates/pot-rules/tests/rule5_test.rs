use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule5_assertion_density::AssertionDensityRule;
use std::path::Path;

#[test]
fn python_with_assertions_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule5_pass.py").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn python_without_assertions_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule5_fail.py").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].rule_id, "POT005");
    assert!(diags[0].message.contains("process"));
}

#[test]
fn rust_with_assertions_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule5_pass.rs").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn rust_without_assertions_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule5_fail.rs").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].rule_id, "POT005");
}

#[test]
fn typescript_with_assertions_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule5_pass.ts").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn typescript_without_assertions_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule5_fail.ts").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].rule_id, "POT005");
}

#[test]
fn short_function_is_excluded() {
    let source = "def tiny(x):\n    return x\n";
    let rule = AssertionDensityRule;
    let config = RulesConfig::default(); // exclude_short_functions = 5
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Short function should be excluded");
}

#[test]
fn test_function_is_excluded() {
    let source = r#"
def test_something():
    x = 1
    y = 2
    z = x + y
    return z
"#;
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Test function should be excluded");
}
