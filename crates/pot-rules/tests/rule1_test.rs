use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule1_no_recursion::NoRecursionRule;
use std::path::Path;

#[test]
fn detects_direct_recursion_python() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule1_direct.py").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT001");
    assert!(
        diags[0].message.contains("Direct recursion"),
        "Expected direct recursion message, got: {}",
        diags[0].message
    );
    assert!(
        diags[0].message.contains("factorial"),
        "Expected mention of factorial, got: {}",
        diags[0].message
    );
}

#[test]
fn detects_indirect_recursion_python() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule1_indirect.py").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(
        !diags.is_empty(),
        "Expected at least 1 diagnostic for indirect recursion"
    );
    assert_eq!(diags[0].rule_id, "POT001");
    assert!(
        diags[0].message.contains("Indirect recursion"),
        "Expected indirect recursion message, got: {}",
        diags[0].message
    );
}

#[test]
fn no_recursion_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule1_pass.py").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(
        diags.is_empty(),
        "Expected no diagnostics, got: {diags:?}"
    );
}

#[test]
fn detects_direct_recursion_rust() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule1_direct.rs").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT001");
    assert!(
        diags[0].message.contains("fibonacci"),
        "Expected mention of fibonacci, got: {}",
        diags[0].message
    );
}

#[test]
fn detects_direct_recursion_typescript() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule1_direct.ts").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic, got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT001");
    assert!(
        diags[0].message.contains("countdown"),
        "Expected mention of countdown, got: {}",
        diags[0].message
    );
}
