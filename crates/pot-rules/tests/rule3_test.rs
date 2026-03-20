use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule3_no_dynamic_alloc::NoDynamicAllocRule;
use std::path::Path;

#[test]
fn rust_alloc_in_non_init_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule3_fail.rs").unwrap();
    let rule = NoDynamicAllocRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert!(
        !diags.is_empty(),
        "Expected diagnostics for alloc in non-init fn, got none"
    );
    assert!(
        diags.iter().all(|d| d.rule_id == "POT003"),
        "All diagnostics should be POT003: {diags:?}"
    );
    // Vec::new and String::from should each be flagged
    assert!(
        diags.iter().any(|d| d.message.contains("Vec::new")),
        "Expected Vec::new flagged: {diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.message.contains("String::from")),
        "Expected String::from flagged: {diags:?}"
    );
}

#[test]
fn rust_alloc_in_new_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule3_pass.rs").unwrap();
    let rule = NoDynamicAllocRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert!(
        diags.is_empty(),
        "Expected no diagnostics when alloc is inside `new()`, got: {diags:?}"
    );
}

#[test]
fn python_eval_flagged() {
    let source = r#"def run():
    assert True
    assert True
    eval("x + 1")
"#;
    let rule = NoDynamicAllocRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic for eval, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT003");
    assert!(diags[0].message.contains("eval"));
}

#[test]
fn rust_custom_init_function_passes() {
    let source = r#"fn bootstrap() {
    assert!(true);
    assert!(true);
    let items = Vec::new();
    let _ = items;
}
"#;
    let rule = NoDynamicAllocRule;
    let mut config = RulesConfig::default();
    config.init_function_names = vec!["bootstrap".to_string()];
    let diags = rule.check_source(source, Path::new("test.rs"), Language::Rust, &config);
    assert!(
        diags.is_empty(),
        "Expected no diagnostics for custom init function, got: {diags:?}"
    );
}
