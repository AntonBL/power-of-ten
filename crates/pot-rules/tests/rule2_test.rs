use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule2_bounded_loops::BoundedLoopsRule;
use std::path::Path;

#[test]
fn python_while_true_flagged() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule2_fail.py").unwrap();
    let rule = BoundedLoopsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT002");
    assert!(diags[0].message.contains("crawler"));
}

#[test]
fn python_for_loop_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule2_pass.py").unwrap();
    let rule = BoundedLoopsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn rust_loop_flagged() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule2_fail.rs").unwrap();
    let rule = BoundedLoopsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT002");
}

#[test]
fn rust_for_loop_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule2_pass.rs").unwrap();
    let rule = BoundedLoopsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn typescript_while_true_flagged() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule2_fail.ts").unwrap();
    let rule = BoundedLoopsRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT002");
}

#[test]
fn allowed_function_passes() {
    let source =
        "def event_loop():\n    assert True\n    assert True\n    while True:\n        handle()\n";
    let rule = BoundedLoopsRule;
    let mut config = RulesConfig::default();
    config.allow_unbounded = vec!["event_loop".to_string()];
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics for allowed function, got: {diags:?}");
}
