use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule6_minimal_scope::MinimalScopeRule;
use std::path::Path;

// ── Python ────────────────────────────────────────────────────────────────────

#[test]
fn python_global_keyword_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule6_fail.py").unwrap();
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    // Expect: 1 global_statement + 1 module-level mutable assignment
    assert!(
        diags.len() >= 2,
        "Expected at least 2 diagnostics (global + mutable assignment), got: {diags:?}"
    );
    assert!(
        diags.iter().all(|d| d.rule_id == "POT006"),
        "All diagnostics should be POT006: {diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.message.contains("global")),
        "Should flag `global` keyword: {diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.message.contains("mutable_state")),
        "Should flag module-level mutable assignment: {diags:?}"
    );
}

#[test]
fn python_uppercase_constant_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule6_pass.py").unwrap();
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(
        diags.is_empty(),
        "UPPER_CASE constant and local state should not be flagged: {diags:?}"
    );
}

#[test]
fn python_nonlocal_keyword_fails() {
    let source = "def outer():\n    x = 0\n    def inner():\n        nonlocal x\n        x += 1\n    inner()\n";
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    assert!(
        diags.iter().any(|d| d.message.contains("nonlocal")),
        "Should flag `nonlocal` keyword: {diags:?}"
    );
}

// ── Rust ──────────────────────────────────────────────────────────────────────

#[test]
fn rust_static_mut_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule6_fail.rs").unwrap();
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert_eq!(
        diags.len(),
        1,
        "Expected 1 diagnostic for `static mut`, got: {diags:?}"
    );
    assert_eq!(diags[0].rule_id, "POT006");
    assert!(
        diags[0].message.contains("static mut"),
        "Message should mention `static mut`: {}",
        diags[0].message
    );
}

#[test]
fn rust_immutable_static_passes() {
    let source = "static MAX: i32 = 100;\nfn f() { assert!(true); assert!(true); let _ = MAX; }\n";
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.rs"), Language::Rust, &config);
    assert!(
        diags.is_empty(),
        "Immutable `static` should not be flagged: {diags:?}"
    );
}

// ── TypeScript ────────────────────────────────────────────────────────────────

#[test]
fn typescript_var_declaration_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule6_fail.ts").unwrap();
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert!(
        diags.iter().any(|d| d.message.contains("var")),
        "Should flag `var` declaration: {diags:?}"
    );
    assert!(
        diags.iter().all(|d| d.rule_id == "POT006"),
        "All diagnostics should be POT006: {diags:?}"
    );
}

#[test]
fn typescript_const_passes() {
    let source = "const MAX_SIZE: number = 100;\nfunction f(): void {\n    console.assert(true, 'ok');\n    console.assert(true, 'ok');\n}\n";
    let rule = MinimalScopeRule;
    let config = RulesConfig::default();
    let diags =
        rule.check_source(source, Path::new("test.ts"), Language::TypeScript, &config);
    assert!(
        diags.is_empty(),
        "Top-level `const` should not be flagged: {diags:?}"
    );
}
