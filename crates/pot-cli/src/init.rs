//! `pot init` command: detect languages, generate config files.

use std::path::Path;

const CLIPPY_TEMPLATE: &str = r#"# clippy.toml — managed by pot (Power of Ten)
too-many-lines-threshold = 60
cognitive-complexity-threshold = 10
disallowed-macros = ["include", "include_str", "include_bytes"]
"#;

const RUFF_TEMPLATE: &str = r#"# ruff.toml — managed by pot (Power of Ten)
line-length = 100

[lint]
select = [
    "E", "W",
    "F",
    "B",
    "S",
    "C90",
    "PLR",
    "UP",
    "RET",
    "SIM",
]

[lint.mccabe]
max-complexity = 10

[lint.pylint]
max-statements = 30
"#;

const MYPY_TEMPLATE: &str = r#"# mypy.ini — managed by pot (Power of Ten)
[mypy]
strict = true
warn_return_any = true
warn_unused_configs = true
disallow_untyped_defs = true
disallow_any_generics = true
check_untyped_defs = true
no_implicit_optional = true
"#;

const ESLINTRC_TEMPLATE: &str = r#"{
  "extends": [
    "eslint:recommended",
    "plugin:@typescript-eslint/strict-type-checked"
  ],
  "rules": {
    "max-lines-per-function": ["error", { "max": 60 }],
    "complexity": ["error", 10],
    "no-eval": "error",
    "no-new-func": "error",
    "prefer-const": "error",
    "no-var": "error",
    "@typescript-eslint/no-explicit-any": "error",
    "@typescript-eslint/no-floating-promises": "error",
    "@typescript-eslint/strict-boolean-expressions": "error"
  }
}
"#;

/// Run the init command: detect languages, generate pot.toml and linter configs.
pub fn run(path: &str, lang_override: Option<Vec<String>>, fix: bool) {
    let root = Path::new(path);

    // Detect languages
    let languages = if let Some(langs) = lang_override {
        langs
    } else {
        detect_languages(root)
    };

    if languages.is_empty() {
        eprintln!("No languages detected. Use --lang to specify.");
        return;
    }

    println!("Detected languages: {}", languages.join(", "));

    // Generate pot.toml
    generate_pot_toml(root, &languages);

    // Generate linter configs
    for lang in &languages {
        match lang.to_lowercase().as_str() {
            "rust" => generate_if_missing(root, "clippy.toml", CLIPPY_TEMPLATE, fix),
            "python" => {
                generate_if_missing(root, "ruff.toml", RUFF_TEMPLATE, fix);
                generate_if_missing(root, "mypy.ini", MYPY_TEMPLATE, fix);
            }
            "typescript" => {
                generate_if_missing(root, ".eslintrc.json", ESLINTRC_TEMPLATE, fix);
            }
            _ => eprintln!("Unknown language: {lang}"),
        }
    }

    println!("\nReady! Run `pot check` to verify compliance.");
}

fn detect_languages(root: &Path) -> Vec<String> {
    let mut langs = Vec::new();
    if root.join("Cargo.toml").exists() {
        langs.push("rust".to_string());
    }
    if root.join("pyproject.toml").exists()
        || root.join("setup.py").exists()
        || root.join("requirements.txt").exists()
    {
        langs.push("python".to_string());
    }
    if root.join("tsconfig.json").exists() || root.join("package.json").exists() {
        langs.push("typescript".to_string());
    }
    langs
}

fn generate_pot_toml(root: &Path, languages: &[String]) {
    let path = root.join("pot.toml");
    if path.exists() {
        println!("  pot.toml already exists, skipping");
        return;
    }
    let langs_str = languages
        .iter()
        .map(|l| format!("\"{}\"", l.to_lowercase()))
        .collect::<Vec<_>>()
        .join(", ");
    let content = format!(
        r#"[project]
languages = [{langs_str}]

[rules]
# Severity: deny, warn, allow
rule1_no_recursion = "deny"
rule2_bounded_loops = "deny"
rule3_no_dynamic_alloc = "warn"
rule4_function_length = "deny"
rule5_min_assertions = "deny"
rule6_minimal_scope = "warn"
rule7_check_returns = "deny"
rule8_limit_metaprogramming = "warn"
rule9_restrict_indirection = "warn"
rule10_strict_tooling = "deny"
max_function_lines = 60
min_assertions = 2
"#
    );
    std::fs::write(&path, content).expect("Failed to write pot.toml");
    println!("  Generated pot.toml");
}

fn generate_if_missing(root: &Path, filename: &str, template: &str, fix: bool) {
    let path = root.join(filename);
    if path.exists() && !fix {
        println!("  {filename} already exists, skipping (use --fix to overwrite)");
        return;
    }
    let existed = path.exists();
    std::fs::write(&path, template).unwrap_or_else(|_| panic!("Failed to write {filename}"));
    if fix && existed {
        println!("  Updated {filename}");
    } else {
        println!("  Generated {filename}");
    }
}
