use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule9_restrict_indirection::RestrictIndirectionRule;
use std::path::Path;

// ── Python ───────────────────────────────────────────────────────────────────

#[test]
fn python_deep_chain_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule9_fail.py").unwrap();
    let rule = RestrictIndirectionRule;
    let config = RulesConfig::default(); // max_chain_depth = 3
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(
        diags.len(),
        1,
        "Expected 1 diagnostic for deep attribute chain, got: {diags:?}"
    );
    assert_eq!(diags[0].rule_id, "POT009");
    assert!(
        diags[0].message.contains("exceeds maximum"),
        "unexpected message: {}",
        diags[0].message
    );
}

#[test]
fn python_shallow_chain_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule9_pass.py").unwrap();
    let rule = RestrictIndirectionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn python_custom_max_chain_depth() {
    // With depth limit = 1, even `a.b` (depth 1) should still pass, but
    // `a.b.c` (depth 2) should fail.
    let source = "x = a.b.c\n";
    let rule = RestrictIndirectionRule;
    let mut config = RulesConfig::default();
    config.max_chain_depth = 1;
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 1, "depth-2 chain should fail with limit 1: {diags:?}");
}

// ── Rust ─────────────────────────────────────────────────────────────────────

#[test]
fn rust_unsafe_block_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule9_fail.rs").unwrap();
    let rule = RestrictIndirectionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert_eq!(
        diags.len(),
        1,
        "Expected 1 diagnostic for unsafe block, got: {diags:?}"
    );
    assert_eq!(diags[0].rule_id, "POT009");
    assert!(
        diags[0].message.contains("unsafe"),
        "unexpected message: {}",
        diags[0].message
    );
}

#[test]
fn rust_safe_code_passes() {
    let source = r#"fn safe() {
    assert!(true);
    assert!(true);
    let x = 42;
    let _ = x + 1;
}
"#;
    let rule = RestrictIndirectionRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.rs"), Language::Rust, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

// ── TypeScript ────────────────────────────────────────────────────────────────

#[test]
fn typescript_any_type_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule9_fail.ts").unwrap();
    let rule = RestrictIndirectionRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    // Two `any` annotations in the fixture (param + return type)
    assert_eq!(
        diags.len(),
        2,
        "Expected 2 diagnostics for `any` annotations, got: {diags:?}"
    );
    assert!(diags.iter().all(|d| d.rule_id == "POT009"));
    assert!(diags.iter().all(|d| d.message.contains("any")));
}

#[test]
fn typescript_typed_code_passes() {
    let source = r#"function add(a: number, b: number): number {
    console.assert(a >= 0, "non-negative");
    console.assert(b >= 0, "non-negative");
    return a + b;
}
"#;
    let rule = RestrictIndirectionRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(source, Path::new("test.ts"), Language::TypeScript, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}
