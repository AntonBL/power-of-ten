use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule7_check_returns::CheckReturnsRule;
use std::path::Path;

#[test]
fn python_discarded_return_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule7_fail.py").unwrap();
    let rule = CheckReturnsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(
        diags.len(),
        2,
        "Expected 2 diagnostics (some_function + another_function), got: {diags:?}"
    );
    assert!(diags.iter().all(|d| d.rule_id == "POT007"));
    assert!(diags.iter().any(|d| d.message.contains("some_function")));
    assert!(diags.iter().any(|d| d.message.contains("another_function")));
}

#[test]
fn python_assigned_return_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule7_pass.py").unwrap();
    let rule = CheckReturnsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn python_print_allowed() {
    let source = "def f():\n    assert True\n    assert True\n    print(\"hello\")\n";
    let rule = CheckReturnsRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "print should be allowed, got: {diags:?}");
}

#[test]
fn python_custom_allow_list_passes() {
    let source = "def f():\n    assert True\n    assert True\n    fire_and_forget()\n";
    let rule = CheckReturnsRule;
    let mut config = RulesConfig::default();
    config.allow_void_discard = vec!["fire_and_forget".to_string()];
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Allowed function should not be flagged, got: {diags:?}");
}

#[test]
fn typescript_discarded_return_fails() {
    let source = r#"function process(): void {
    console.assert(true, "ok");
    console.assert(true, "ok");
    computeValue();
}
"#;
    let rule = CheckReturnsRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(source, Path::new("test.ts"), Language::TypeScript, &config);
    assert_eq!(
        diags.len(),
        1,
        "Expected 1 diagnostic for computeValue(), got: {diags:?}"
    );
    assert_eq!(diags[0].rule_id, "POT007");
    assert!(diags[0].message.contains("computeValue"));
}

#[test]
fn typescript_console_log_allowed() {
    let source = r#"function greet(): void {
    console.assert(true, "ok");
    console.assert(true, "ok");
    console.log("hello");
}
"#;
    let rule = CheckReturnsRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(source, Path::new("test.ts"), Language::TypeScript, &config);
    assert!(diags.is_empty(), "console.log should be allowed, got: {diags:?}");
}
