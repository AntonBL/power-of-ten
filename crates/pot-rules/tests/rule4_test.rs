use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule4_function_length::FunctionLengthRule;
use std::path::Path;

#[test]
fn python_long_function_flagged() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule4_fail.py").unwrap();
    let rule = FunctionLengthRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].rule_id, "POT004");
    assert!(diags[0].message.contains("lines"));
}

#[test]
fn python_short_function_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule4_pass.py").unwrap();
    let rule = FunctionLengthRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty());
}

#[test]
fn rust_long_function_flagged() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule4_fail.rs").unwrap();
    let rule = FunctionLengthRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert_eq!(diags.len(), 1);
}

#[test]
fn typescript_long_function_flagged() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule4_fail.ts").unwrap();
    let rule = FunctionLengthRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert_eq!(diags.len(), 1);
}

#[test]
fn custom_max_lines() {
    let source = "def f():\n    x = 1\n    y = 2\n    z = 3\n    w = 4\n    return w\n";
    let rule = FunctionLengthRule;
    let mut config = RulesConfig::default();
    config.max_function_lines = 3; // very strict
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1);
}
