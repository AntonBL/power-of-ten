use pot_core::language::Language;

// ── clippy ────────────────────────────────────────────────────────────────────

#[test]
fn missing_clippy_toml_flagged() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::clippy::verify(temp.path());
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("clippy.toml not found"));
}

#[test]
fn valid_clippy_toml_passes() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("clippy.toml"),
        "too-many-lines-threshold = 60\ncognitive-complexity-threshold = 10\n",
    )
    .unwrap();
    let diags = pot_delegated::clippy::verify(temp.path());
    assert!(diags.is_empty());
}

#[test]
fn clippy_toml_missing_settings_flagged() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("clippy.toml"), "# empty\n").unwrap();
    let diags = pot_delegated::clippy::verify(temp.path());
    assert_eq!(diags.len(), 2);
    assert!(diags[0].message.contains("too-many-lines-threshold"));
    assert!(diags[1].message.contains("cognitive-complexity-threshold"));
}

// ── ruff ──────────────────────────────────────────────────────────────────────

#[test]
fn missing_ruff_config_flagged() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::ruff::verify(temp.path());
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("ruff.toml not found"));
}

#[test]
fn valid_ruff_toml_passes() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("ruff.toml"),
        "[lint.mccabe]\nmax-complexity = 10\n\n[lint.pylint]\nmax-statements = 30\n",
    )
    .unwrap();
    let diags = pot_delegated::ruff::verify(temp.path());
    assert!(diags.is_empty());
}

#[test]
fn ruff_toml_missing_settings_flagged() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("ruff.toml"), "line-length = 100\n").unwrap();
    let diags = pot_delegated::ruff::verify(temp.path());
    assert_eq!(diags.len(), 2);
}

// ── eslint ────────────────────────────────────────────────────────────────────

#[test]
fn missing_eslint_config_flagged() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::eslint::verify(temp.path());
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains(".eslintrc not found"));
}

#[test]
fn valid_eslintrc_passes() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join(".eslintrc.json"),
        r#"{"rules":{"max-lines-per-function":["error",{"max":60}],"complexity":["error",10],"no-eval":"error"}}"#,
    )
    .unwrap();
    let diags = pot_delegated::eslint::verify(temp.path());
    assert!(diags.is_empty());
}

#[test]
fn eslintrc_missing_rules_flagged() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join(".eslintrc.json"), r#"{"rules":{}}"#).unwrap();
    let diags = pot_delegated::eslint::verify(temp.path());
    assert_eq!(diags.len(), 3);
}

// ── mypy ──────────────────────────────────────────────────────────────────────

#[test]
fn missing_mypy_config_flagged() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::mypy::verify(temp.path());
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("mypy.ini not found"));
}

#[test]
fn valid_mypy_ini_passes() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("mypy.ini"),
        "[mypy]\nstrict = true\ndisallow_untyped_defs = true\n",
    )
    .unwrap();
    let diags = pot_delegated::mypy::verify(temp.path());
    assert!(diags.is_empty());
}

#[test]
fn mypy_ini_missing_settings_flagged() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("mypy.ini"), "[mypy]\n# empty\n").unwrap();
    let diags = pot_delegated::mypy::verify(temp.path());
    assert_eq!(diags.len(), 2);
}

// ── tsconfig ──────────────────────────────────────────────────────────────────

#[test]
fn missing_tsconfig_flagged() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::tsconfig::verify(temp.path());
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("tsconfig.json not found"));
}

#[test]
fn valid_tsconfig_passes() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"noUncheckedIndexedAccess":true}}"#,
    )
    .unwrap();
    let diags = pot_delegated::tsconfig::verify(temp.path());
    assert!(diags.is_empty());
}

#[test]
fn tsconfig_missing_settings_flagged() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("tsconfig.json"), r#"{"compilerOptions":{}}"#).unwrap();
    let diags = pot_delegated::tsconfig::verify(temp.path());
    assert_eq!(diags.len(), 2);
}

// ── verify_configs orchestration ─────────────────────────────────────────────

#[test]
fn verify_configs_rust_only() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::verify_configs(temp.path(), &[Language::Rust]);
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("clippy.toml not found"));
}

#[test]
fn verify_configs_python_only() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::verify_configs(temp.path(), &[Language::Python]);
    // ruff missing + mypy missing = 2 diagnostics
    assert_eq!(diags.len(), 2);
}

#[test]
fn verify_configs_typescript_only() {
    let temp = tempfile::tempdir().unwrap();
    let diags = pot_delegated::verify_configs(temp.path(), &[Language::TypeScript]);
    // eslint missing + tsconfig missing = 2 diagnostics
    assert_eq!(diags.len(), 2);
}

#[test]
fn verify_configs_all_present_and_valid() {
    let temp = tempfile::tempdir().unwrap();

    std::fs::write(
        temp.path().join("clippy.toml"),
        "too-many-lines-threshold = 60\ncognitive-complexity-threshold = 10\n",
    )
    .unwrap();
    std::fs::write(
        temp.path().join("ruff.toml"),
        "[lint.mccabe]\nmax-complexity = 10\n\n[lint.pylint]\nmax-statements = 30\n",
    )
    .unwrap();
    std::fs::write(
        temp.path().join(".eslintrc.json"),
        r#"{"rules":{"max-lines-per-function":["error",{"max":60}],"complexity":["error",10],"no-eval":"error"}}"#,
    )
    .unwrap();
    std::fs::write(
        temp.path().join("mypy.ini"),
        "[mypy]\nstrict = true\ndisallow_untyped_defs = true\n",
    )
    .unwrap();
    std::fs::write(
        temp.path().join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"noUncheckedIndexedAccess":true}}"#,
    )
    .unwrap();

    let diags = pot_delegated::verify_configs(
        temp.path(),
        &[Language::Rust, Language::Python, Language::TypeScript],
    );
    assert!(diags.is_empty());
}
