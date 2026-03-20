use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule8_limit_metaprogramming::LimitMetaprogrammingRule;
use std::path::Path;

#[test]
fn python_with_eval_exec_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule8_fail.py").unwrap();
    let rule = LimitMetaprogrammingRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert_eq!(diags.len(), 2, "Expected 2 diagnostics (eval + exec), got: {diags:?}");
    assert!(diags.iter().all(|d| d.rule_id == "POT008"));
    assert!(diags.iter().any(|d| d.message.contains("eval")));
    assert!(diags.iter().any(|d| d.message.contains("exec")));
}

#[test]
fn python_without_metaprogramming_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/python/rule8_pass.py").unwrap();
    let rule = LimitMetaprogrammingRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.py"), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn typescript_with_eval_fails() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule8_fail.ts").unwrap();
    let rule = LimitMetaprogrammingRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert_eq!(diags.len(), 1, "Expected 1 diagnostic (eval), got: {diags:?}");
    assert_eq!(diags[0].rule_id, "POT008");
    assert!(diags[0].message.contains("eval"));
}

#[test]
fn typescript_without_metaprogramming_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/typescript/rule8_pass.ts").unwrap();
    let rule = LimitMetaprogrammingRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.ts"), Language::TypeScript, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn rust_safe_code_passes() {
    let source =
        std::fs::read_to_string("../../tests/fixtures/rust/rule8_pass.rs").unwrap();
    let rule = LimitMetaprogrammingRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(&source, Path::new("test.rs"), Language::Rust, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {diags:?}");
}

#[test]
fn python_all_banned_functions_detected() {
    let source = r#"
def bad():
    assert True
    assert True
    x = eval("1")
    exec("y = 2")
    obj = compile("z = 3", "<string>", "exec")
    mod = __import__("os")
    setattr(obj, "attr", 1)
    val = getattr(obj, "attr")
    return val
"#;
    let rule = LimitMetaprogrammingRule;
    let config = RulesConfig::default();
    let diags = rule.check_source(source, Path::new("test.py"), Language::Python, &config);
    // All 6 banned functions should be flagged
    assert_eq!(diags.len(), 6, "Expected 6 diagnostics, got: {diags:?}");
}
