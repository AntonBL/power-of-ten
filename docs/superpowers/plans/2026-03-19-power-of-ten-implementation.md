# Power of Ten Linter — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust CLI tool (`pot`) that enforces Holzmann's Power of Ten rules across Python, Rust, and TypeScript using tree-sitter parsing.

**Architecture:** Two-layer model — Layer 1 provides novel checks via tree-sitter (recursion, loop bounds, assertion density), Layer 2 verifies existing linter configurations (Clippy, Ruff, ESLint). Cargo workspace with six crates: pot-core, pot-parser, pot-rules, pot-delegated, pot-diagnostic, pot-cli.

**Tech Stack:** Rust, tree-sitter (tree-sitter-python, tree-sitter-rust, tree-sitter-typescript), clap (CLI), serde/toml (config), rayon (parallelism), colored (terminal output)

**Spec:** `docs/superpowers/specs/2026-03-19-power-of-ten-linter-design.md`

---

## Phase 0: Dogfooding — Strict Linting From Day One

### Task 0: Self-Compliance Setup

The Power of Ten linter must enforce Power of Ten rules on itself. Configure strict linting from the very first commit so the codebase never accumulates debt.

**Files:**
- Create: `clippy.toml`
- Create: `rustfmt.toml`
- Create: `scripts/check.sh`
- Modify: each crate's `lib.rs` / `main.rs` (lint attributes)

- [ ] **Step 1: Create clippy.toml with Power of Ten settings**

```toml
# clippy.toml — Power of Ten self-compliance
too-many-lines-threshold = 60
cognitive-complexity-threshold = 10
disallowed-macros = ["include", "include_str", "include_bytes"]
```

- [ ] **Step 2: Create rustfmt.toml**

```toml
edition = "2021"
max_width = 100
```

- [ ] **Step 3: Create lint attributes template**

Every crate's `lib.rs` (or `main.rs` for pot-cli) must start with:

```rust
#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![warn(missing_docs)]
// Rule 3 exception: pot itself is a CLI tool, not embedded — dynamic alloc is fine.
// Rule 1 exception: tree-sitter walker uses internal recursion (tracked for future iterative rewrite).
```

- [ ] **Step 4: Create self-check script**

`scripts/check.sh`:
```bash
#!/usr/bin/env bash
set -euo pipefail

echo "=== Power of Ten Self-Compliance Check ==="

echo "[1/4] Formatting..."
cargo fmt --all -- --check

echo "[2/4] Clippy (pedantic + nursery)..."
cargo clippy --all-targets --all-features -- -D warnings

echo "[3/4] Tests..."
cargo test --all

echo "[4/4] Function length audit..."
# Quick grep-based check: flag any fn body > 60 lines
# (replaced by pot check --rule 4 once the tool is functional)
echo "  Manual: review any functions flagged by clippy::too_many_lines"

echo "=== All checks passed ==="
```

- [ ] **Step 5: Make script executable and commit**

```bash
chmod +x scripts/check.sh
git add clippy.toml rustfmt.toml scripts/check.sh
git commit -m "chore: add Power of Ten self-compliance config and check script"
```

---

## Phase 1: Foundation

### Task 1: Scaffold Cargo Workspace

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/pot-core/Cargo.toml`
- Create: `crates/pot-core/src/lib.rs`
- Create: `crates/pot-parser/Cargo.toml`
- Create: `crates/pot-parser/src/lib.rs`
- Create: `crates/pot-rules/Cargo.toml`
- Create: `crates/pot-rules/src/lib.rs`
- Create: `crates/pot-delegated/Cargo.toml`
- Create: `crates/pot-delegated/src/lib.rs`
- Create: `crates/pot-diagnostic/Cargo.toml`
- Create: `crates/pot-diagnostic/src/lib.rs`
- Create: `crates/pot-cli/Cargo.toml`
- Create: `crates/pot-cli/src/main.rs`

- [ ] **Step 1: Create workspace Cargo.toml**

```toml
[workspace]
resolver = "2"
members = [
    "crates/pot-core",
    "crates/pot-parser",
    "crates/pot-rules",
    "crates/pot-delegated",
    "crates/pot-diagnostic",
    "crates/pot-cli",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"
repository = "https://github.com/user/power-of-ten"

[workspace.dependencies]
pot-core = { path = "crates/pot-core" }
pot-parser = { path = "crates/pot-parser" }
pot-rules = { path = "crates/pot-rules" }
pot-delegated = { path = "crates/pot-delegated" }
pot-diagnostic = { path = "crates/pot-diagnostic" }
serde = { version = "1", features = ["derive"] }
toml = "0.8"
thiserror = "2"
anyhow = "1"
```

- [ ] **Step 2: Create pot-core crate skeleton**

`crates/pot-core/Cargo.toml`:
```toml
[package]
name = "pot-core"
version.workspace = true
edition.workspace = true

[dependencies]
serde = { workspace = true }
thiserror = { workspace = true }
```

`crates/pot-core/src/lib.rs`:
```rust
pub mod config;
pub mod diagnostic;
pub mod language;
pub mod rule;
```

- [ ] **Step 3: Create remaining crate skeletons**

Each crate gets a minimal `Cargo.toml` with `pot-core` as dependency and an empty `src/lib.rs` (or `src/main.rs` for pot-cli). pot-cli uses `clap`.

`crates/pot-cli/Cargo.toml`:
```toml
[package]
name = "pot-cli"
version.workspace = true
edition.workspace = true

[[bin]]
name = "pot"
path = "src/main.rs"

[dependencies]
pot-core = { workspace = true }
pot-parser = { path = "../pot-parser" }
pot-rules = { path = "../pot-rules" }
pot-delegated = { path = "../pot-delegated" }
pot-diagnostic = { path = "../pot-diagnostic" }
clap = { version = "4", features = ["derive"] }
anyhow = { workspace = true }
```

`crates/pot-cli/src/main.rs`:
```rust
fn main() {
    println!("pot: Power of Ten linter");
}
```

- [ ] **Step 4: Verify workspace compiles**

Run: `cargo build`
Expected: Successful build, no errors.

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: scaffold cargo workspace with six crates"
```

---

### Task 2: Core Types — Language, Severity, Span

**Files:**
- Create: `crates/pot-core/src/language.rs`
- Create: `crates/pot-core/src/diagnostic.rs`
- Test: `crates/pot-core/src/language.rs` (inline tests)

- [ ] **Step 1: Write tests for Language enum**

In `crates/pot-core/src/language.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_language_from_extension() {
        assert_eq!(Language::from_extension("py"), Some(Language::Python));
        assert_eq!(Language::from_extension("rs"), Some(Language::Rust));
        assert_eq!(Language::from_extension("ts"), Some(Language::TypeScript));
        assert_eq!(Language::from_extension("tsx"), Some(Language::TypeScript));
        assert_eq!(Language::from_extension("txt"), None);
    }

    #[test]
    fn language_display_name() {
        assert_eq!(Language::Python.name(), "Python");
        assert_eq!(Language::Rust.name(), "Rust");
        assert_eq!(Language::TypeScript.name(), "TypeScript");
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p pot-core`
Expected: FAIL — types not defined yet.

- [ ] **Step 3: Implement Language enum**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Python,
    Rust,
    TypeScript,
}

impl Language {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "py" | "pyi" => Some(Self::Python),
            "rs" => Some(Self::Rust),
            "ts" | "tsx" => Some(Self::TypeScript),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Python => "Python",
            Self::Rust => "Rust",
            Self::TypeScript => "TypeScript",
        }
    }

    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            Self::Python => &["py", "pyi"],
            Self::Rust => &["rs"],
            Self::TypeScript => &["ts", "tsx"],
        }
    }
}
```

- [ ] **Step 4: Implement Diagnostic types**

In `crates/pot-core/src/diagnostic.rs`:
```rust
use std::borrow::Cow;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::language::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Deny,
    Warn,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
}

impl Span {
    /// Create a Span from a tree-sitter Node, converting 0-indexed to 1-indexed.
    pub fn from_node(node: &tree_sitter::Node) -> Self {
        Self {
            start_line: node.start_position().row + 1,
            start_col: node.start_position().column + 1,
            end_line: node.end_position().row + 1,
            end_col: node.end_position().column + 1,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub rule_id: &'static str,    // Always a known static like "POT005"
    pub rule_number: u8,
    pub severity: Severity,
    pub message: String,
    pub file: PathBuf,
    pub span: Span,
    pub language: Language,
    pub suggestion: Option<Cow<'static, str>>, // Static for common suggestions, owned for dynamic
    pub related: Vec<RelatedInfo>,
}

impl Diagnostic {
    /// Builder helper to reduce boilerplate in rule implementations.
    pub fn new(rule: &dyn crate::rule::Rule, file: &std::path::Path, span: Span, severity: Severity, message: String) -> Self {
        Self {
            rule_id: rule.id(),
            rule_number: rule.rule_number(),
            severity,
            message,
            file: file.to_path_buf(),
            span,
            language: Language::Rust, // overridden by caller
            suggestion: None,
            related: vec![],
        }
    }

    pub fn with_language(mut self, lang: Language) -> Self { self.language = lang; self }
    pub fn with_suggestion(mut self, s: impl Into<Cow<'static, str>>) -> Self { self.suggestion = Some(s.into()); self }
    pub fn with_related(mut self, r: Vec<RelatedInfo>) -> Self { self.related = r; self }
}

#[derive(Debug, Clone, Serialize)]
pub struct RelatedInfo {
    pub message: String,
    pub file: PathBuf,
    pub span: Span,
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test -p pot-core`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add crates/pot-core/
git commit -m "feat(pot-core): add Language, Severity, Span, Diagnostic types"
```

---

### Task 3: Core Types — Config and Rule Trait

**Files:**
- Create: `crates/pot-core/src/config.rs`
- Create: `crates/pot-core/src/rule.rs`
- Test: inline tests in both files

- [ ] **Step 1: Write test for config loading**

In `crates/pot-core/src/config.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_config() {
        let toml_str = r#"
            [project]
            languages = ["rust", "python"]
        "#;
        let config: PotConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.project.languages.len(), 2);
    }

    #[test]
    fn rule_severity_defaults_to_deny() {
        let toml_str = r#"
            [project]
            languages = ["rust"]
        "#;
        let config: PotConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.rules.rule1_no_recursion, Severity::Deny);
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p pot-core`
Expected: FAIL — config types not defined.

- [ ] **Step 3: Implement PotConfig**

```rust
use serde::{Deserialize, Serialize};
use crate::diagnostic::Severity;
use crate::language::Language;

fn default_deny() -> Severity { Severity::Deny }
fn default_warn() -> Severity { Severity::Warn }
fn default_max_lines() -> usize { 60 }
fn default_min_assertions() -> usize { 2 }
fn default_max_chain_depth() -> usize { 3 }
fn default_max_declaration_distance() -> usize { 10 }
fn default_exclude_short() -> usize { 5 }

#[derive(Debug, Deserialize, Serialize)]
pub struct PotConfig {
    pub project: ProjectConfig,
    #[serde(default)]
    pub rules: RulesConfig,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectConfig {
    pub languages: Vec<Language>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RulesConfig {
    #[serde(default = "default_deny")]
    pub rule1_no_recursion: Severity,
    #[serde(default = "default_deny")]
    pub rule2_bounded_loops: Severity,
    #[serde(default = "default_warn")]
    pub rule3_no_dynamic_alloc: Severity,
    #[serde(default = "default_deny")]
    pub rule4_function_length: Severity,
    #[serde(default = "default_deny")]
    pub rule5_min_assertions: Severity,
    #[serde(default = "default_warn")]
    pub rule6_minimal_scope: Severity,
    #[serde(default = "default_deny")]
    pub rule7_check_returns: Severity,
    #[serde(default = "default_warn")]
    pub rule8_limit_metaprogramming: Severity,
    #[serde(default = "default_warn")]
    pub rule9_restrict_indirection: Severity,
    #[serde(default = "default_deny")]
    pub rule10_strict_tooling: Severity,
    #[serde(default = "default_max_lines")]
    pub max_function_lines: usize,
    #[serde(default = "default_min_assertions")]
    pub min_assertions: usize,
    #[serde(default = "default_max_chain_depth")]
    pub max_chain_depth: usize,
    #[serde(default = "default_max_declaration_distance")]
    pub max_declaration_distance: usize,
    #[serde(default = "default_exclude_short")]
    pub exclude_short_functions: usize,
    #[serde(default)]
    pub allow_unbounded: Vec<String>,
    #[serde(default)]
    pub allow_void_discard: Vec<String>,
    #[serde(default)]
    pub init_function_names: Vec<String>,
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            rule1_no_recursion: Severity::Deny,
            rule2_bounded_loops: Severity::Deny,
            rule3_no_dynamic_alloc: Severity::Warn,
            rule4_function_length: Severity::Deny,
            rule5_min_assertions: Severity::Deny,
            rule6_minimal_scope: Severity::Warn,
            rule7_check_returns: Severity::Deny,
            rule8_limit_metaprogramming: Severity::Warn,
            rule9_restrict_indirection: Severity::Warn,
            rule10_strict_tooling: Severity::Deny,
            max_function_lines: 60,
            min_assertions: 2,
            max_chain_depth: 3,
            max_declaration_distance: 10,
            exclude_short_functions: 5,
            allow_unbounded: Vec::new(),
            allow_void_discard: Vec::new(),
            init_function_names: Vec::new(),
        }
    }
}
```

- [ ] **Step 4: Implement Rule trait**

In `crates/pot-core/src/rule.rs`:
```rust
use crate::config::RulesConfig;
use crate::diagnostic::{Diagnostic, Severity};
use crate::language::Language;
use std::borrow::Cow;

/// Macro to reduce boilerplate for rule metadata methods.
/// Usage: rule_metadata!("POT005", "Minimum Assertion Density", 5, &[Language::Python, Language::Rust, Language::TypeScript], Severity::Deny);
macro_rules! rule_metadata {
    ($id:expr, $name:expr, $num:expr, $langs:expr, $sev:expr) => {
        fn id(&self) -> &'static str { $id }
        fn name(&self) -> &'static str { $name }
        fn rule_number(&self) -> u8 { $num }
        fn applicable_languages(&self) -> &[Language] { $langs }
        fn default_severity(&self) -> Severity { $sev }
    };
}

/// Rules receive a pre-parsed `&ParsedFile` — parsing happens once per file
/// in the orchestrator (pot-cli check command), not per-rule.
pub trait Rule: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn rule_number(&self) -> u8;
    fn applicable_languages(&self) -> &[Language];
    fn default_severity(&self) -> Severity;
    fn check(
        &self,
        parsed: &pot_parser::ParsedFile,
        file_path: &std::path::Path,
        config: &RulesConfig,
    ) -> Vec<Diagnostic>;
}
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p pot-core`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add crates/pot-core/
git commit -m "feat(pot-core): add PotConfig, RulesConfig, Rule trait"
```

---

### Task 4: Parser — Tree-sitter Integration

**Files:**
- Modify: `crates/pot-parser/Cargo.toml` (add tree-sitter deps)
- Create: `crates/pot-parser/src/lib.rs`
- Create: `crates/pot-parser/src/adapter.rs`
- Create: `crates/pot-parser/src/python.rs`
- Create: `crates/pot-parser/src/rust_lang.rs`
- Create: `crates/pot-parser/src/typescript.rs`
- Test: `crates/pot-parser/tests/parse_test.rs`

- [ ] **Step 1: Add tree-sitter dependencies**

`crates/pot-parser/Cargo.toml`:
```toml
[package]
name = "pot-parser"
version.workspace = true
edition.workspace = true

[dependencies]
pot-core = { workspace = true }
tree-sitter = "0.24"
tree-sitter-python = "0.23"
tree-sitter-rust = "0.23"
tree-sitter-typescript = "0.23"
anyhow = { workspace = true }
```

- [ ] **Step 2: Write test for parsing Python**

`crates/pot-parser/tests/parse_test.rs`:
```rust
use pot_core::language::Language;
use pot_parser::parse;

#[test]
fn parse_python_function() {
    let source = r#"
def hello(name):
    print(name)
"#;
    let result = parse(source, Language::Python).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].name, Some("hello".to_string()));
}

#[test]
fn parse_rust_function() {
    let source = r#"
fn hello(name: &str) {
    println!("{}", name);
}
"#;
    let result = parse(source, Language::Rust).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].name, Some("hello".to_string()));
}

#[test]
fn parse_typescript_function() {
    let source = r#"
function hello(name: string) {
    console.log(name);
}
"#;
    let result = parse(source, Language::TypeScript).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].name, Some("hello".to_string()));
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test -p pot-parser`
Expected: FAIL — `parse` function not defined.

- [ ] **Step 4: Implement common types and parse entry point**

`crates/pot-parser/src/lib.rs`:
```rust
pub mod adapter;
pub mod language_spec;

use anyhow::Result;
use pot_core::language::Language;
use std::cell::RefCell;

/// Parsed file — single source of truth. Functions own their calls/assertions/loops.
/// Use `parsed.all_calls()` etc. for flat iterators when needed.
pub struct ParsedFile {
    pub language: Language,
    pub source: String,
    pub functions: Vec<FunctionInfo>,
}

impl ParsedFile {
    /// Flat iterator over all calls across all functions.
    pub fn all_calls(&self) -> impl Iterator<Item = &CallInfo> {
        self.functions.iter().flat_map(|f| &f.calls)
    }
    /// Flat iterator over all assertions across all functions.
    pub fn all_assertions(&self) -> impl Iterator<Item = &AssertionInfo> {
        self.functions.iter().flat_map(|f| &f.assertions)
    }
    /// Flat iterator over all loops across all functions.
    pub fn all_loops(&self) -> impl Iterator<Item = &LoopInfo> {
        self.functions.iter().flat_map(|f| &f.loops)
    }
}

#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: Option<String>,
    pub start_line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub calls: Vec<CallInfo>,
    pub assertions: Vec<AssertionInfo>,
    pub loops: Vec<LoopInfo>,
}

#[derive(Debug, Clone)]
pub struct LoopInfo {
    pub kind: LoopKind,
    pub start_line: usize,
    pub end_line: usize,
    pub has_bounded_condition: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LoopKind {
    For,
    While,
    Loop, // Rust's loop {}
}

#[derive(Debug, Clone)]
pub struct CallInfo {
    pub callee: String,
    pub start_line: usize,
    pub is_method_call: bool,
}

#[derive(Debug, Clone)]
pub struct AssertionInfo {
    pub kind: AssertionKind,
    pub start_line: usize,
    pub is_trivially_true: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssertionKind {
    Assert,
    AssertEq,
    DebugAssert,
    Raise,      // Python raise on precondition
    ThrowError, // TS throw new Error
    GuardReturn, // if !cond { return Err }
}

// Thread-local parser pool to avoid repeated Parser::new() + set_language().
thread_local! {
    static PARSER: RefCell<tree_sitter::Parser> = RefCell::new(tree_sitter::Parser::new());
}

pub fn parse(source: &str, language: Language) -> Result<ParsedFile> {
    let spec = language_spec::spec_for(language);
    adapter::parse_with_spec(source, language, &spec)
}
```

- [ ] **Step 5: Implement table-driven LanguageSpec**

Instead of three near-identical adapters, use a single data-driven approach.

`crates/pot-parser/src/language_spec.rs`:
```rust
use pot_core::language::Language;
use crate::LoopKind;

/// Table-driven language configuration — one shared tree walker parameterized by this.
pub struct LanguageSpec {
    pub language: Language,
    pub ts_language: tree_sitter::Language,
    pub function_kinds: &'static [&'static str],
    pub function_name_field: &'static str,     // "name" for all three
    pub function_body_field: &'static str,     // "body" for all three
    pub loop_kinds: &'static [(&'static str, LoopKind)],
    pub call_kind: &'static str,
    pub call_function_field: &'static str,
    pub assert_node_kinds: &'static [&'static str],    // "assert_statement", "macro_invocation"
    pub assert_call_names: &'static [&'static str],    // "assert!", "console.assert"
    pub unbounded_literals: &'static [&'static str],   // "True", "true"
    pub nested_function_kinds: &'static [&'static str], // stop recursing into nested fns
}

pub fn spec_for(language: Language) -> LanguageSpec {
    match language {
        Language::Python => LanguageSpec {
            language,
            ts_language: tree_sitter_python::LANGUAGE.into(),
            function_kinds: &["function_definition"],
            function_name_field: "name",
            function_body_field: "body",
            loop_kinds: &[("while_statement", LoopKind::While), ("for_statement", LoopKind::For)],
            call_kind: "call",
            call_function_field: "function",
            assert_node_kinds: &["assert_statement"],
            assert_call_names: &[],
            unbounded_literals: &["True"],
            nested_function_kinds: &["function_definition"],
        },
        Language::Rust => LanguageSpec {
            language,
            ts_language: tree_sitter_rust::LANGUAGE.into(),
            function_kinds: &["function_item"],
            function_name_field: "name",
            function_body_field: "body",
            loop_kinds: &[
                ("loop_expression", LoopKind::Loop),
                ("while_expression", LoopKind::While),
                ("for_expression", LoopKind::For),
            ],
            call_kind: "call_expression",
            call_function_field: "function",
            assert_node_kinds: &["macro_invocation"],
            assert_call_names: &["assert", "assert_eq", "assert_ne", "debug_assert", "debug_assert_eq", "ensure"],
            unbounded_literals: &[],  // Rust loop {} has no condition
            nested_function_kinds: &["function_item", "closure_expression"],
        },
        Language::TypeScript => LanguageSpec {
            language,
            ts_language: tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            function_kinds: &["function_declaration", "arrow_function", "method_definition"],
            function_name_field: "name",
            function_body_field: "body",
            loop_kinds: &[
                ("while_statement", LoopKind::While),
                ("for_statement", LoopKind::For),
                ("for_in_statement", LoopKind::For),
            ],
            call_kind: "call_expression",
            call_function_field: "function",
            assert_node_kinds: &[],
            assert_call_names: &["assert", "console.assert"],
            unbounded_literals: &["true"],
            nested_function_kinds: &["function_declaration", "arrow_function"],
        },
    }
}
```

- [ ] **Step 6: Implement shared Collector and adapter**

`crates/pot-parser/src/adapter.rs` — a single `Collector` struct that walks any tree-sitter tree using a `LanguageSpec`:
```rust
use anyhow::Result;
use pot_core::language::Language;
use tree_sitter::Node;
use crate::{ParsedFile, FunctionInfo, LoopInfo, CallInfo, AssertionInfo, LoopKind, AssertionKind};
use crate::language_spec::LanguageSpec;

/// Accumulates parse results — eliminates 7-parameter functions.
struct Collector<'a> {
    source: &'a str,
    spec: &'a LanguageSpec,
    functions: Vec<FunctionInfo>,
}

pub fn parse_with_spec(source: &str, language: Language, spec: &LanguageSpec) -> Result<ParsedFile> {
    crate::PARSER.with(|parser| {
        let mut parser = parser.borrow_mut();
        parser.set_language(&spec.ts_language)?;
        let tree = parser.parse(source, None)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse {} source", language.name()))?;

        let mut collector = Collector {
            source,
            spec,
            functions: Vec::new(),
        };
        collector.walk_top_level(tree.root_node());

        Ok(ParsedFile {
            language,
            source: source.to_string(),
            functions: collector.functions,
        })
    })
}

impl<'a> Collector<'a> {
    fn walk_top_level(&mut self, node: Node) {
        if self.spec.function_kinds.contains(&node.kind()) {
            self.collect_function(node);
            return;
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.walk_top_level(child);
        }
    }

    fn collect_function(&mut self, node: Node) {
        let name = node.child_by_field_name(self.spec.function_name_field)
            .and_then(|n| n.utf8_text(self.source.as_bytes()).ok())
            .map(|s| s.to_string());

        let mut calls = Vec::new();
        let mut assertions = Vec::new();
        let mut loops = Vec::new();

        if let Some(body) = node.child_by_field_name(self.spec.function_body_field) {
            self.walk_body(body, &mut calls, &mut assertions, &mut loops);
        }

        self.functions.push(FunctionInfo {
            name,
            start_line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            calls,
            assertions,
            loops,
        });
    }

    fn walk_body(
        &self,
        node: Node,
        calls: &mut Vec<CallInfo>,
        assertions: &mut Vec<AssertionInfo>,
        loops: &mut Vec<LoopInfo>,
    ) {
        // Stop at nested function definitions
        if self.spec.nested_function_kinds.contains(&node.kind()) {
            return;
        }

        // Check for calls
        if node.kind() == self.spec.call_kind {
            if let Some(func) = node.child_by_field_name(self.spec.call_function_field) {
                let callee = func.utf8_text(self.source.as_bytes()).unwrap_or("").to_string();
                calls.push(CallInfo {
                    is_method_call: callee.contains('.'),
                    callee,
                    start_line: node.start_position().row + 1,
                });
            }
        }

        // Check for assertions (node-based, e.g., assert_statement)
        if self.spec.assert_node_kinds.contains(&node.kind()) {
            assertions.push(AssertionInfo {
                kind: AssertionKind::Assert,
                start_line: node.start_position().row + 1,
                is_trivially_true: self.is_trivially_true(node),
            });
        }

        // Check for assertion calls (name-based, e.g., macro_invocation named "assert!")
        // (handled via assert_call_names matching against call callee)

        // Check for loops
        for (loop_kind_str, loop_kind) in self.spec.loop_kinds {
            if node.kind() == *loop_kind_str {
                let condition = node.child_by_field_name("condition");
                let is_unbounded = condition
                    .and_then(|c| c.utf8_text(self.source.as_bytes()).ok())
                    .map(|t| self.spec.unbounded_literals.contains(&t))
                    .unwrap_or(*loop_kind == LoopKind::Loop); // Rust `loop` has no condition
                loops.push(LoopInfo {
                    kind: loop_kind.clone(),
                    start_line: node.start_position().row + 1,
                    end_line: node.end_position().row + 1,
                    has_bounded_condition: !is_unbounded,
                });
            }
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.walk_body(child, calls, assertions, loops);
        }
    }

    fn is_trivially_true(&self, node: Node) -> bool {
        if let Some(condition) = node.children(&mut node.walk()).nth(1) {
            let text = condition.utf8_text(self.source.as_bytes()).unwrap_or("");
            return text == "True" || text == "true" || text == "1";
        }
        false
    }
}
```

This single adapter handles all three languages — no `python.rs`, `rust_lang.rs`, or `typescript.rs` needed.

- [ ] **Step 8: Run tests**

Run: `cargo test -p pot-parser`
Expected: PASS — all three parse tests green.

- [ ] **Step 9: Commit**

```bash
git add crates/pot-parser/
git commit -m "feat(pot-parser): tree-sitter parsing for Python, Rust, TypeScript"
```

---

### Task 5: Diagnostic — Terminal Output

**Files:**
- Modify: `crates/pot-diagnostic/Cargo.toml`
- Create: `crates/pot-diagnostic/src/lib.rs`
- Create: `crates/pot-diagnostic/src/terminal.rs`
- Test: `crates/pot-diagnostic/tests/format_test.rs`

- [ ] **Step 1: Write test for terminal formatting**

```rust
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_diagnostic::terminal::format_diagnostic;

#[test]
fn format_deny_diagnostic() {
    let diag = Diagnostic {
        rule_id: "POT001".to_string(),
        rule_number: 1,
        severity: Severity::Deny,
        message: "Direct recursion detected: foo() calls itself".to_string(),
        file: "src/main.rs".into(),
        span: Span { start_line: 10, start_col: 5, end_line: 10, end_col: 15 },
        language: Language::Rust,
        suggestion: Some("Use an explicit stack".to_string()),
        related: vec![],
    };
    let output = format_diagnostic(&diag, false); // false = no color
    assert!(output.contains("POT001"));
    assert!(output.contains("DENY"));
    assert!(output.contains("src/main.rs:10:5"));
    assert!(output.contains("Direct recursion"));
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p pot-diagnostic`
Expected: FAIL

- [ ] **Step 3: Implement terminal formatter**

`crates/pot-diagnostic/src/terminal.rs`:
```rust
use pot_core::diagnostic::{Diagnostic, Severity};

pub fn format_diagnostic(diag: &Diagnostic, color: bool) -> String {
    let severity_str = match diag.severity {
        Severity::Deny => if color { "\x1b[31mDENY\x1b[0m" } else { "DENY" },
        Severity::Warn => if color { "\x1b[33mWARN\x1b[0m" } else { "WARN" },
        Severity::Info => if color { "\x1b[36mINFO\x1b[0m" } else { "INFO" },
    };
    let severity_symbol = match diag.severity {
        Severity::Deny => if color { "\x1b[31m✗\x1b[0m" } else { "✗" },
        Severity::Warn => if color { "\x1b[33m⚠\x1b[0m" } else { "⚠" },
        Severity::Info => if color { "\x1b[36mℹ\x1b[0m" } else { "ℹ" },
    };

    let location = format!(
        "{}:{}:{}",
        diag.file.display(),
        diag.span.start_line,
        diag.span.start_col
    );

    let mut output = format!(
        "  {} {}  {}    {}\n",
        severity_symbol, severity_str, location, diag.message
    );

    if let Some(ref suggestion) = diag.suggestion {
        output.push_str(&format!("         Suggestion: {}\n", suggestion));
    }

    for related in &diag.related {
        output.push_str(&format!(
            "         Related: {}:{}:{} — {}\n",
            related.file.display(),
            related.span.start_line,
            related.span.start_col,
            related.message
        ));
    }

    output
}

pub fn format_report(diagnostics: &[Diagnostic], color: bool) -> String {
    let mut output = String::new();
    let deny_count = diagnostics.iter().filter(|d| d.severity == Severity::Deny).count();
    let warn_count = diagnostics.iter().filter(|d| d.severity == Severity::Warn).count();
    let violated_rules: std::collections::HashSet<_> = diagnostics.iter()
        .map(|d| d.rule_number)
        .collect();
    // Derive total from actual rules checked, not a hardcoded 10
    let total_rules = by_rule.keys().count().max(violated_rules.len());
    let pass_count = total_rules.saturating_sub(violated_rules.len());

    // Group by rule number
    let mut by_rule: std::collections::BTreeMap<u8, Vec<&Diagnostic>> = std::collections::BTreeMap::new();
    for diag in diagnostics {
        by_rule.entry(diag.rule_number).or_default().push(diag);
    }

    output.push_str("\nPower of Ten Compliance Report\n");
    output.push_str("══════════════════════════════\n\n");

    for (rule_num, diags) in &by_rule {
        let rule_name = rule_name_for(*rule_num);
        output.push_str(&format!("Rule {} — {}\n", rule_num, rule_name));
        for diag in diags {
            output.push_str(&format_diagnostic(diag, color));
        }
        output.push('\n');
    }

    output.push_str("══════════════════════════════\n");
    output.push_str(&format!(
        "Results: {} errors, {} warnings, {} passed\n",
        deny_count, warn_count, pass_count
    ));

    output
}

fn rule_name_for(rule_number: u8) -> &'static str {
    match rule_number {
        1 => "No Recursion",
        2 => "Bounded Loops",
        3 => "No Dynamic Allocation After Init",
        4 => "Function Length",
        5 => "Assertion Density",
        6 => "Minimal Scope",
        7 => "Check Return Values",
        8 => "Limit Metaprogramming",
        9 => "Restrict Indirection",
        10 => "Strict Tooling",
        _ => "Unknown",
    }
}
```

- [ ] **Step 4: Run tests**

Run: `cargo test -p pot-diagnostic`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/pot-diagnostic/
git commit -m "feat(pot-diagnostic): terminal diagnostic formatting"
```

---

## Phase 2: Novel Rules (Highest Value)

### Task 6: Rule 5 — Assertion Density (POT005)

Starting with this rule because it's the simplest novel check — pure counting.

**Files:**
- Create: `crates/pot-rules/src/rule5_assertion_density.rs`
- Modify: `crates/pot-rules/src/lib.rs`
- Create: `tests/fixtures/python/rule5_pass.py`
- Create: `tests/fixtures/python/rule5_fail.py`
- Create: `tests/fixtures/rust/rule5_pass.rs`
- Create: `tests/fixtures/rust/rule5_fail.rs`
- Create: `tests/fixtures/typescript/rule5_pass.ts`
- Create: `tests/fixtures/typescript/rule5_fail.ts`
- Test: `crates/pot-rules/tests/rule5_test.rs`

- [ ] **Step 1: Create test fixtures**

`tests/fixtures/python/rule5_pass.py`:
```python
def validate_input(data):
    assert isinstance(data, dict), "data must be a dict"
    assert "key" in data, "data must contain 'key'"
    return data["key"]
```

`tests/fixtures/python/rule5_fail.py`:
```python
def process(data):
    return data.strip()
```

- [ ] **Step 2: Write failing test**

`crates/pot-rules/tests/rule5_test.rs`:
```rust
use pot_core::config::RulesConfig;
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_rules::rule5_assertion_density::AssertionDensityRule;

#[test]
fn python_with_assertions_passes() {
    let source = std::fs::read_to_string("../../tests/fixtures/python/rule5_pass.py").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_file(&source, "test.py".as_ref(), Language::Python, &config);
    assert!(diags.is_empty(), "Expected no diagnostics, got: {:?}", diags);
}

#[test]
fn python_without_assertions_fails() {
    let source = std::fs::read_to_string("../../tests/fixtures/python/rule5_fail.py").unwrap();
    let rule = AssertionDensityRule;
    let config = RulesConfig::default();
    let diags = rule.check_file(&source, "test.py".as_ref(), Language::Python, &config);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].rule_id, "POT005");
    assert!(diags[0].message.contains("process"));
}
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p pot-rules -- rule5`
Expected: FAIL

- [ ] **Step 4: Implement AssertionDensityRule**

`crates/pot-rules/src/rule5_assertion_density.rs`:
```rust
use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::parse;

pub struct AssertionDensityRule;

impl Rule for AssertionDensityRule {
    fn id(&self) -> &str { "POT005" }
    fn name(&self) -> &str { "Minimum Assertion Density" }
    fn rule_number(&self) -> u8 { 5 }
    fn applicable_languages(&self) -> &[Language] {
        &[Language::Python, Language::Rust, Language::TypeScript]
    }
    fn default_severity(&self) -> Severity { Severity::Deny }

    fn check_file(
        &self,
        source: &str,
        file_path: &std::path::Path,
        language: Language,
        config: &RulesConfig,
    ) -> Vec<Diagnostic> {
        let parsed = match parse(source, language) {
            Ok(p) => p,
            Err(_) => return vec![],
        };

        let min = config.min_assertions;
        let exclude_short = config.exclude_short_functions;
        let mut diagnostics = Vec::new();

        for func in &parsed.functions {
            let line_count = func.end_line.saturating_sub(func.start_line) + 1;
            if line_count < exclude_short {
                continue;
            }

            // Skip test functions
            if is_test_function(&func.name, language) {
                continue;
            }

            let assertion_count = func.assertions.iter()
                .filter(|a| !a.is_trivially_true)
                .count();

            if assertion_count < min {
                let fn_name = func.name.as_deref().unwrap_or("<anonymous>");
                diagnostics.push(Diagnostic {
                    rule_id: self.id().to_string(),
                    rule_number: self.rule_number(),
                    severity: config.rule5_min_assertions,
                    message: format!(
                        "{} has {} assertion(s) (minimum: {})",
                        fn_name, assertion_count, min
                    ),
                    file: file_path.to_path_buf(),
                    span: Span {
                        start_line: func.start_line,
                        start_col: 1,
                        end_line: func.end_line,
                        end_col: 1,
                    },
                    language,
                    suggestion: Some(format!(
                        "Add at least {} assertion(s) to validate preconditions",
                        min - assertion_count
                    )),
                    related: vec![],
                });
            }
        }

        diagnostics
    }
}

/// Shared utility — used by rules 4, 5, 7 and potentially others.
/// Lives in `crates/pot-rules/src/utils.rs`, not private to any single rule.
fn is_test_function(name: &Option<String>, language: Language) -> bool {
    let name = match name {
        Some(n) => n,
        None => return false,
    };
    match language {
        Language::Python => name.starts_with("test_") || name == "test",
        Language::Rust => false, // Would need attribute checking — handle via tree-sitter later
        Language::TypeScript => name == "it" || name == "test" || name == "describe",
    }
}
```

- [ ] **Step 5: Register rule in pot-rules lib.rs**

```rust
pub mod rule5_assertion_density;

pub fn all_rules() -> Vec<Box<dyn pot_core::rule::Rule>> {
    vec![
        Box::new(rule5_assertion_density::AssertionDensityRule),
    ]
}
```

- [ ] **Step 6: Run tests**

Run: `cargo test -p pot-rules -- rule5`
Expected: PASS

- [ ] **Step 7: Add Rust and TypeScript test fixtures and tests**

Create matching fixtures and tests for Rust (`assert!`, `assert_eq!`) and TypeScript (`console.assert`, `throw new Error`).

- [ ] **Step 8: Run all rule5 tests**

Run: `cargo test -p pot-rules -- rule5`
Expected: PASS for all three languages.

- [ ] **Step 9: Commit**

```bash
git add crates/pot-rules/ tests/fixtures/
git commit -m "feat(rules): implement POT005 assertion density check"
```

---

### Task 7: Rule 4 — Function Length (POT004)

Simplest check — line counting. Both Layer 1 (built-in) and Layer 2 (delegated) components.

**Files:**
- Create: `crates/pot-rules/src/rule4_function_length.rs`
- Create: `tests/fixtures/python/rule4_pass.py`
- Create: `tests/fixtures/python/rule4_fail.py`
- Test: `crates/pot-rules/tests/rule4_test.rs`

- [ ] **Step 1: Create test fixtures**

`tests/fixtures/python/rule4_fail.py` — a function with 65+ lines (use numbered comments as filler).

`tests/fixtures/python/rule4_pass.py` — a function with < 60 lines.

- [ ] **Step 2: Write failing test**

```rust
#[test]
fn python_long_function_flagged() {
    let source = std::fs::read_to_string("../../tests/fixtures/python/rule4_fail.py").unwrap();
    let rule = FunctionLengthRule;
    let config = RulesConfig::default();
    let diags = rule.check_file(&source, "test.py".as_ref(), Language::Python, &config);
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("lines"));
}
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p pot-rules -- rule4`
Expected: FAIL

- [ ] **Step 4: Implement FunctionLengthRule**

Count non-blank, non-comment lines between function start and end. Compare against `config.max_function_lines`.

- [ ] **Step 5: Run tests**

Run: `cargo test -p pot-rules -- rule4`
Expected: PASS

- [ ] **Step 6: Add Rust and TypeScript fixtures and tests**

- [ ] **Step 7: Commit**

```bash
git add crates/pot-rules/ tests/fixtures/
git commit -m "feat(rules): implement POT004 function length check"
```

---

### Task 8: Rule 2 — Bounded Loops (POT002)

**Files:**
- Create: `crates/pot-rules/src/rule2_bounded_loops.rs`
- Create: `tests/fixtures/python/rule2_pass.py`
- Create: `tests/fixtures/python/rule2_fail.py`
- Create: `tests/fixtures/rust/rule2_pass.rs`
- Create: `tests/fixtures/rust/rule2_fail.rs`
- Test: `crates/pot-rules/tests/rule2_test.rs`

- [ ] **Step 1: Create test fixtures**

`tests/fixtures/python/rule2_fail.py`:
```python
def crawler():
    while True:
        page = fetch_next()
        if not page:
            break
```

`tests/fixtures/python/rule2_pass.py`:
```python
def crawler(max_pages=100):
    for i in range(max_pages):
        page = fetch_next()
        if not page:
            break
```

`tests/fixtures/rust/rule2_fail.rs`:
```rust
fn server() {
    loop {
        let conn = accept();
        handle(conn);
    }
}
```

- [ ] **Step 2: Write failing tests**

Test that `while True` without a counter-bounded break is flagged. Test that `for i in range(n)` passes. Test that `loop {}` in Rust is flagged.

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test -p pot-rules -- rule2`
Expected: FAIL

- [ ] **Step 4: Implement BoundedLoopsRule**

Logic:
1. For each loop in the parsed file, check `has_bounded_condition`.
2. For `while True` / `loop {}`: scan the loop body for a break guarded by a counter comparison.
3. Check the `allow_unbounded` config for function-name exceptions.

The heuristic for "bounded break" inside a `while True`:
- Look for `if COUNTER > LIMIT: break` or `if COUNTER >= LIMIT: break` patterns
- Look for a counter variable that increments inside the loop body

- [ ] **Step 5: Run tests**

Run: `cargo test -p pot-rules -- rule2`
Expected: PASS

- [ ] **Step 6: Add TypeScript fixtures and tests**

- [ ] **Step 7: Commit**

```bash
git add crates/pot-rules/ tests/fixtures/
git commit -m "feat(rules): implement POT002 bounded loops check"
```

---

### Task 9: Rule 1 — No Recursion (POT001)

The most complex novel check — requires cross-function call graph analysis.

**Files:**
- Create: `crates/pot-rules/src/rule1_no_recursion.rs`
- Create: `crates/pot-rules/src/call_graph.rs`
- Create: `tests/fixtures/python/rule1_direct.py`
- Create: `tests/fixtures/python/rule1_indirect.py`
- Create: `tests/fixtures/python/rule1_pass.py`
- Test: `crates/pot-rules/tests/rule1_test.rs`

- [ ] **Step 1: Create test fixtures**

`tests/fixtures/python/rule1_direct.py`:
```python
def factorial(n):
    if n <= 1:
        return 1
    return n * factorial(n - 1)
```

`tests/fixtures/python/rule1_indirect.py`:
```python
def is_even(n):
    if n == 0:
        return True
    return is_odd(n - 1)

def is_odd(n):
    if n == 0:
        return False
    return is_even(n - 1)
```

`tests/fixtures/python/rule1_pass.py`:
```python
def iterative_factorial(n):
    assert n >= 0, "n must be non-negative"
    assert isinstance(n, int), "n must be an integer"
    result = 1
    for i in range(1, n + 1):
        result *= i
    return result
```

- [ ] **Step 2: Write failing tests**

```rust
#[test]
fn detects_direct_recursion_python() {
    let source = std::fs::read_to_string("../../tests/fixtures/python/rule1_direct.py").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_file(&source, "test.py".as_ref(), Language::Python, &config);
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("factorial"));
    assert!(diags[0].message.contains("recursion"));
}

#[test]
fn detects_indirect_recursion_python() {
    let source = std::fs::read_to_string("../../tests/fixtures/python/rule1_indirect.py").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_file(&source, "test.py".as_ref(), Language::Python, &config);
    assert!(diags.len() >= 1); // at least one cycle reported
    let messages: Vec<_> = diags.iter().map(|d| &d.message).collect();
    assert!(messages.iter().any(|m| m.contains("is_even") || m.contains("is_odd")));
}

#[test]
fn no_recursion_passes() {
    let source = std::fs::read_to_string("../../tests/fixtures/python/rule1_pass.py").unwrap();
    let rule = NoRecursionRule;
    let config = RulesConfig::default();
    let diags = rule.check_file(&source, "test.py".as_ref(), Language::Python, &config);
    assert!(diags.is_empty());
}
```

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test -p pot-rules -- rule1`
Expected: FAIL

- [ ] **Step 4: Implement call graph builder**

`crates/pot-rules/src/call_graph.rs`:
```rust
use std::collections::{HashMap, HashSet};
use pot_parser::ParsedFile;

pub struct CallGraph {
    /// Map from function name -> set of functions it calls
    pub edges: HashMap<String, HashSet<String>>,
    /// Map from function name -> source location for diagnostics
    pub locations: HashMap<String, (usize, usize)>, // (start_line, end_line)
}

impl CallGraph {
    pub fn build(parsed: &ParsedFile) -> Self {
        let mut edges: HashMap<String, HashSet<String>> = HashMap::new();
        let mut locations = HashMap::new();

        let known_functions: HashSet<String> = parsed.functions.iter()
            .filter_map(|f| f.name.clone())
            .collect();

        for func in &parsed.functions {
            if let Some(ref name) = func.name {
                locations.insert(name.clone(), (func.start_line, func.end_line));

                let callees: HashSet<String> = func.calls.iter()
                    .filter(|c| {
                        // Only track calls to known functions in this file
                        // Strip self./this. prefix for method resolution
                        let callee = strip_receiver(&c.callee);
                        known_functions.contains(callee)
                    })
                    .map(|c| strip_receiver(&c.callee).to_string())
                    .collect();

                edges.insert(name.clone(), callees);
            }
        }

        CallGraph { edges, locations }
    }

    /// Find all cycles using iterative DFS (no recursion — we practice what we preach).
    pub fn find_cycles(&self) -> Vec<Vec<String>> {
        let mut visited = HashSet::new();
        let mut cycles = Vec::new();

        for start in self.edges.keys() {
            if visited.contains(start) {
                continue;
            }
            // Iterative DFS with explicit stack
            let mut stack: Vec<(String, Vec<String>)> = vec![(start.clone(), vec![start.clone()])];
            let mut on_stack: HashSet<String> = HashSet::new();
            on_stack.insert(start.clone());

            while let Some((node, path)) = stack.pop() {
                visited.insert(node.clone());

                if let Some(neighbors) = self.edges.get(&node) {
                    for neighbor in neighbors {
                        if on_stack.contains(neighbor) {
                            // Found a cycle — extract from path
                            if let Some(start_idx) = path.iter().position(|n| n == neighbor) {
                                let cycle: Vec<String> = path[start_idx..].to_vec();
                                cycles.push(cycle);
                            }
                        } else if !visited.contains(neighbor) {
                            let mut new_path = path.clone();
                            new_path.push(neighbor.clone());
                            on_stack.insert(neighbor.clone());
                            stack.push((neighbor.clone(), new_path));
                        }
                    }
                }
            }
        }

        cycles
    }
}

fn strip_receiver(callee: &str) -> &str {
    // "self.foo" -> "foo", "this.foo" -> "foo"
    if let Some(pos) = callee.rfind('.') {
        &callee[pos + 1..]
    } else {
        callee
    }
}
```

- [ ] **Step 5: Implement NoRecursionRule**

```rust
use crate::call_graph::CallGraph;
use pot_core::config::RulesConfig;
use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_core::rule::Rule;
use pot_parser::parse;

pub struct NoRecursionRule;

impl Rule for NoRecursionRule {
    fn id(&self) -> &str { "POT001" }
    fn name(&self) -> &str { "No Recursion" }
    fn rule_number(&self) -> u8 { 1 }
    fn applicable_languages(&self) -> &[Language] {
        &[Language::Python, Language::Rust, Language::TypeScript]
    }
    fn default_severity(&self) -> Severity { Severity::Deny }

    fn check_file(
        &self,
        source: &str,
        file_path: &std::path::Path,
        language: Language,
        config: &RulesConfig,
    ) -> Vec<Diagnostic> {
        let parsed = match parse(source, language) {
            Ok(p) => p,
            Err(_) => return vec![],
        };

        let graph = CallGraph::build(&parsed);
        let cycles = graph.find_cycles();
        let mut diagnostics = Vec::new();

        for cycle in cycles {
            let is_direct = cycle.len() == 1;
            let fn_name = &cycle[0];
            let (start_line, end_line) = graph.locations
                .get(fn_name)
                .copied()
                .unwrap_or((0, 0));

            let message = if is_direct {
                format!(
                    "Direct recursion detected: {}() calls itself",
                    fn_name
                )
            } else {
                let chain = cycle.iter()
                    .map(|n| format!("{}()", n))
                    .collect::<Vec<_>>()
                    .join(" → ");
                format!(
                    "Indirect recursion detected: {} → {}()",
                    chain, cycle[0]
                )
            };

            let related = if !is_direct {
                cycle[1..].iter().filter_map(|name| {
                    graph.locations.get(name).map(|(sl, _)| {
                        pot_core::diagnostic::RelatedInfo {
                            message: format!("{}() participates in the cycle", name),
                            file: file_path.to_path_buf(),
                            span: Span {
                                start_line: *sl, start_col: 1,
                                end_line: *sl, end_col: 1,
                            },
                        }
                    })
                }).collect()
            } else {
                vec![]
            };

            diagnostics.push(Diagnostic {
                rule_id: self.id().to_string(),
                rule_number: self.rule_number(),
                severity: config.rule1_no_recursion,
                message,
                file: file_path.to_path_buf(),
                span: Span {
                    start_line: start_line,
                    start_col: 1,
                    end_line: end_line,
                    end_col: 1,
                },
                language,
                suggestion: Some("Replace recursion with an explicit loop and stack".to_string()),
                related,
            });
        }

        diagnostics
    }
}
```

- [ ] **Step 6: Run tests**

Run: `cargo test -p pot-rules -- rule1`
Expected: PASS

- [ ] **Step 7: Add Rust and TypeScript fixtures and tests**

- [ ] **Step 8: Commit**

```bash
git add crates/pot-rules/ tests/fixtures/
git commit -m "feat(rules): implement POT001 no-recursion check with call graph analysis"
```

---

## Phase 3: Remaining Rules

### Task 10: Rule 8 — Limit Metaprogramming (POT008)

**Files:**
- Create: `crates/pot-rules/src/rule8_limit_metaprogramming.rs`
- Create: test fixtures per language
- Test: `crates/pot-rules/tests/rule8_test.rs`

- [ ] **Step 1: Create fixtures** — Python with `eval()`, `exec()`, metaclass; Rust with `include!()`, TypeScript with `eval()`, `new Function()`
- [ ] **Step 2: Write failing tests**
- [ ] **Step 3: Implement** — Pattern matching on call/expression node names. Straightforward string matching against known metaprogramming patterns per language.
- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(rules): implement POT008 metaprogramming detection"
```

---

### Task 11: Rule 9 — Restrict Indirection (POT009)

**Files:**
- Create: `crates/pot-rules/src/rule9_restrict_indirection.rs`
- Create: test fixtures per language
- Test: `crates/pot-rules/tests/rule9_test.rs`

- [ ] **Step 1: Create fixtures** — Python with `a.b.c.d.e`, Rust with `unsafe` block, TypeScript with `any` type
- [ ] **Step 2: Write failing tests**
- [ ] **Step 3: Implement** — For chain depth: walk the tree-sitter node, count consecutive `.` access. For `unsafe`/`any`: pattern match on node kinds.
- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(rules): implement POT009 indirection restriction"
```

---

### Task 12: Rule 6 — Minimal Scope (POT006)

**Files:**
- Create: `crates/pot-rules/src/rule6_minimal_scope.rs`
- Create: test fixtures per language
- Test: `crates/pot-rules/tests/rule6_test.rs`

- [ ] **Step 1: Create fixtures** — Python with `global x`, module-level mutable var; TS with `var`, module `let`; Rust with `static mut`
- [ ] **Step 2: Write failing tests**
- [ ] **Step 3: Implement** — Detect module-level mutable state, `global`/`nonlocal`, `var`, `static mut`. For declaration distance: find variable assignments and their first references, check line distance.
- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(rules): implement POT006 minimal scope check"
```

---

### Task 13: Rule 3 — No Dynamic Allocation After Init (POT003)

**Files:**
- Create: `crates/pot-rules/src/rule3_no_dynamic_alloc.rs`
- Create: test fixtures per language
- Test: `crates/pot-rules/tests/rule3_test.rs`

- [ ] **Step 1: Create fixtures** — Rust with `Vec::new()` in non-init function, `Box::new()` in init function (should pass); Python with `eval()`, `exec()`
- [ ] **Step 2: Write failing tests**
- [ ] **Step 3: Implement** — For Rust: check if the containing function name is in the init-function allowlist. If not, scan for heap-allocating patterns (`Box::new`, `Vec::new`, `vec![]`, `String::from`, etc.). For Python/TS: flag `eval`, `exec`, dynamic imports.
- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(rules): implement POT003 no-dynamic-allocation check"
```

---

### Task 14: Rule 7 — Check Return Values (POT007)

**Files:**
- Create: `crates/pot-rules/src/rule7_check_returns.rs`
- Create: test fixtures per language
- Test: `crates/pot-rules/tests/rule7_test.rs`

- [ ] **Step 1: Create fixtures** — function calls at statement level with discarded return values
- [ ] **Step 2: Write failing tests**
- [ ] **Step 3: Implement** — Detect expression statements that are function calls (return value discarded). Check against `allow_void_discard` list. Default allowlist includes `print`, `println!`, `console.log`, `console.warn`, `console.error`.
- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(rules): implement POT007 return value checking"
```

---

## Phase 4: Delegated Layer & CLI

### Task 15: Config Templates

**Files:**
- Create: `configs/clippy.toml.template`
- Create: `configs/ruff.toml.template`
- Create: `configs/eslintrc.json.template`
- Create: `configs/mypy.ini.template`
- Create: `configs/tsconfig.strict.json.template`

- [ ] **Step 1: Create template files** with the exact content from spec sections 5.1–5.5
- [ ] **Step 2: Commit**

```bash
git add configs/
git commit -m "feat: add linter config templates for Clippy, Ruff, ESLint, mypy, tsconfig"
```

---

### Task 16: Delegated — Config Verification (Rule 10)

**Files:**
- Modify: `crates/pot-delegated/Cargo.toml`
- Create: `crates/pot-delegated/src/lib.rs`
- Create: `crates/pot-delegated/src/clippy.rs`
- Create: `crates/pot-delegated/src/ruff.rs`
- Create: `crates/pot-delegated/src/eslint.rs`
- Create: `crates/pot-delegated/src/mypy.rs`
- Create: `crates/pot-delegated/src/tsconfig.rs`
- Test: `crates/pot-delegated/tests/verify_test.rs`

- [ ] **Step 1: Write test** — create a temp directory with a misconfigured `ruff.toml`, verify the checker reports the missing rules
- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement** — each module reads the relevant config file (if it exists), compares against required settings, returns diagnostics for missing/wrong settings
- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(pot-delegated): config verification for Clippy, Ruff, ESLint, mypy, tsconfig"
```

---

### Task 17: CLI — `pot check` Command

**Files:**
- Modify: `crates/pot-cli/Cargo.toml` (add rayon, walkdir)
- Modify: `crates/pot-cli/src/main.rs`
- Create: `crates/pot-cli/src/check.rs`
- Create: `crates/pot-cli/src/discover.rs`

- [ ] **Step 1: Write integration test**

`tests/integration/check_test.rs`:
```rust
use std::process::Command;

#[test]
fn pot_check_on_fixture_project() {
    let output = Command::new("cargo")
        .args(["run", "--bin", "pot", "--", "check", "--format", "json"])
        .current_dir("tests/fixtures/sample_project")
        .output()
        .expect("failed to run pot");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("POT005")); // missing assertions
}
```

- [ ] **Step 2: Implement CLI with clap**

```rust
use clap::{Parser, Subcommand, ValueEnum};
use pot_core::language::Language;

#[derive(Debug, Clone, ValueEnum)]
enum OutputFormat {
    Terminal,
    Json,
    Sarif,
}

#[derive(Parser)]
#[command(name = "pot", about = "Power of Ten linter")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Check {
        #[arg(long, value_delimiter = ',')]
        rule: Option<Vec<u8>>,
        #[arg(long)]
        layer: Option<u8>,
        #[arg(long, value_enum)]
        lang: Option<Language>,  // Uses Language enum directly
        #[arg(long, value_enum, default_value_t = OutputFormat::Terminal)]
        format: OutputFormat,    // Enum, not raw String
    },
    Init {
        #[arg(long, value_delimiter = ',', value_enum)]
        lang: Option<Vec<Language>>,
        #[arg(long)]
        fix: bool,
    },
}
```

Note: `Language` needs to derive `clap::ValueEnum` — add this to the Language enum in pot-core.

- [ ] **Step 3: Implement file discovery**

`discover.rs` — walk the directory tree, match files by extension, skip `.git`, `node_modules`, `target`, `__pycache__`, `venv`.

- [ ] **Step 4: Implement check command**

`check.rs` — load `pot.toml` config, discover files, parse in parallel with rayon, run all enabled rules, collect diagnostics, format output.

- [ ] **Step 5: Run integration test**

Run: `cargo test --test check_test`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git commit -m "feat(pot-cli): implement pot check command with file discovery and parallel execution"
```

---

### Task 18: CLI — `pot init` Command

**Files:**
- Create: `crates/pot-cli/src/init.rs`
- Test: `tests/integration/init_test.rs`

- [ ] **Step 1: Write integration test**

```rust
#[test]
fn pot_init_generates_config_files() {
    let temp = tempdir().unwrap();
    // Create a Cargo.toml to simulate a Rust project
    std::fs::write(temp.path().join("Cargo.toml"), "[package]\nname = \"test\"").unwrap();

    let output = Command::new("cargo")
        .args(["run", "--bin", "pot", "--", "init"])
        .current_dir(temp.path())
        .output()
        .unwrap();

    assert!(temp.path().join("pot.toml").exists());
    assert!(temp.path().join("clippy.toml").exists());
}
```

- [ ] **Step 2: Run test to verify it fails**
- [ ] **Step 3: Implement init command**

Logic:
1. Detect languages from manifest files (`Cargo.toml` → Rust, `pyproject.toml`/`setup.py` → Python, `tsconfig.json`/`package.json` → TypeScript)
2. Generate `pot.toml` with detected languages
3. For each language, check if linter config exists; if not, generate from template; if yes, compare and warn about differences
4. With `--fix`, patch existing configs

- [ ] **Step 4: Run tests** — Expected: PASS
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(pot-cli): implement pot init command with language detection and config generation"
```

---

### Task 19: JSON Output Format

**Files:**
- Create: `crates/pot-diagnostic/src/json.rs`
- Test: `crates/pot-diagnostic/tests/json_test.rs`

- [ ] **Step 1: Write test** — serialize diagnostics to JSON, verify structure
- [ ] **Step 2: Implement** — `serde_json::to_string_pretty` on `Vec<Diagnostic>` (already derives Serialize)
- [ ] **Step 3: Run tests** — Expected: PASS
- [ ] **Step 4: Wire into CLI** — `--format json` uses this formatter
- [ ] **Step 5: Commit**

```bash
git commit -m "feat(pot-diagnostic): add JSON output format"
```

---

### Task 20: Sample Project & End-to-End Test

**Files:**
- Create: `tests/fixtures/sample_project/pot.toml`
- Create: `tests/fixtures/sample_project/src/main.py`
- Create: `tests/fixtures/sample_project/src/lib.rs`
- Create: `tests/fixtures/sample_project/src/index.ts`
- Create: `tests/integration/e2e_test.rs`

- [ ] **Step 1: Create sample project** with deliberate violations of rules 1, 2, 4, 5, 8, 9
- [ ] **Step 2: Write e2e test**

```rust
#[test]
fn full_compliance_check_catches_all_violations() {
    let output = Command::new("cargo")
        .args(["run", "--bin", "pot", "--", "check", "--format", "json"])
        .current_dir("tests/fixtures/sample_project")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let diags: Vec<serde_json::Value> = serde_json::from_str(&stdout).unwrap();

    let rule_ids: Vec<&str> = diags.iter()
        .map(|d| d["rule_id"].as_str().unwrap())
        .collect();

    assert!(rule_ids.contains(&"POT001")); // recursion
    assert!(rule_ids.contains(&"POT002")); // unbounded loop
    assert!(rule_ids.contains(&"POT004")); // long function
    assert!(rule_ids.contains(&"POT005")); // missing assertions
}
```

- [ ] **Step 3: Run test** — Expected: PASS
- [ ] **Step 4: Commit**

```bash
git commit -m "test: add sample project and end-to-end integration test"
```

---

## Phase 5: Self-Compliance (Dogfooding)

### Task 21: Run `pot check` On Itself

Once the tool is functional (after Task 20), run it on the `pot` codebase itself.

**Files:**
- Create: `pot.toml` (in project root — Power of Ten config for self)
- Create: `tests/integration/self_check_test.rs`

- [ ] **Step 1: Create pot.toml for the pot codebase**

```toml
[project]
languages = ["rust"]

[rules]
rule1_no_recursion = "deny"
rule2_bounded_loops = "deny"
# Rule 3: pot is a CLI tool, not embedded — dynamic alloc is expected
rule3_no_dynamic_alloc = "allow"
rule4_function_length = "deny"
rule5_min_assertions = "warn"       # Aspirational — tighten over time
rule6_minimal_scope = "warn"
rule7_check_returns = "deny"
rule8_limit_metaprogramming = "warn"
rule9_restrict_indirection = "warn"
rule10_strict_tooling = "deny"

max_function_lines = 60
min_assertions = 1                  # Start at 1, ratchet to 2 over time
exclude_short_functions = 10        # More lenient for internal helpers

[rules.rule1]
# The tree-sitter adapter's walk_body uses internal recursion.
# Track this for future iterative rewrite.
# For now, allow recursion in the parser crate only.

[delegated.rust]
clippy = true
```

- [ ] **Step 2: Write self-check integration test**

`tests/integration/self_check_test.rs`:
```rust
use std::process::Command;

#[test]
fn pot_passes_its_own_checks() {
    // Run pot check on the pot codebase itself
    let output = Command::new("cargo")
        .args(["run", "--bin", "pot", "--", "check", "--format", "json", "--lang", "rust"])
        .output()
        .expect("failed to run pot");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse diagnostics
    let diags: Vec<serde_json::Value> = serde_json::from_str(&stdout)
        .unwrap_or_else(|_| panic!("Failed to parse pot output.\nstdout: {}\nstderr: {}", stdout, stderr));

    // Filter to only "deny" severity — warnings are allowed during development
    let errors: Vec<_> = diags.iter()
        .filter(|d| d["severity"].as_str() == Some("deny"))
        .collect();

    assert!(
        errors.is_empty(),
        "pot check found {} errors in its own codebase:\n{}",
        errors.len(),
        errors.iter()
            .map(|d| format!("  {} at {}:{} — {}",
                d["rule_id"].as_str().unwrap_or("?"),
                d["file"].as_str().unwrap_or("?"),
                d["span"]["start_line"],
                d["message"].as_str().unwrap_or("?")))
            .collect::<Vec<_>>()
            .join("\n")
    );
}
```

- [ ] **Step 3: Run self-check test**

Run: `cargo test --test self_check_test`
Expected: PASS — the pot codebase should have zero `deny`-level violations.

- [ ] **Step 4: Fix any violations found**

If the test reveals violations in the pot codebase itself (e.g., a function > 60 lines, missing assertions, accidental recursion), fix them. This is the ultimate validation that the rules are practical.

- [ ] **Step 5: Update scripts/check.sh to include pot self-check**

Add to `scripts/check.sh`:
```bash
echo "[5/5] Power of Ten self-check..."
cargo run --bin pot -- check --lang rust
```

- [ ] **Step 6: Commit**

```bash
git add pot.toml tests/integration/self_check_test.rs scripts/check.sh
git commit -m "feat: add Power of Ten self-compliance check — pot checks itself"
```

---

## Task Summary

| Phase | Task | Description | Deps |
|-------|------|-------------|------|
| 0 | 0 | Self-compliance setup (clippy, rustfmt, check script) | — |
| 1 | 1 | Scaffold workspace | 0 |
| 1 | 2 | Core types (Language, Diagnostic) | 1 |
| 1 | 3 | Config + Rule trait | 2 |
| 1 | 4 | Tree-sitter parser | 2 |
| 1 | 5 | Terminal diagnostic output | 2 |
| 2 | 6 | Rule 5 — Assertion density | 3, 4 |
| 2 | 7 | Rule 4 — Function length | 3, 4 |
| 2 | 8 | Rule 2 — Bounded loops | 3, 4 |
| 2 | 9 | Rule 1 — No recursion | 3, 4 |
| 3 | 10 | Rule 8 — Metaprogramming | 3, 4 |
| 3 | 11 | Rule 9 — Indirection | 3, 4 |
| 3 | 12 | Rule 6 — Minimal scope | 3, 4 |
| 3 | 13 | Rule 3 — Dynamic allocation | 3, 4 |
| 3 | 14 | Rule 7 — Return values | 3, 4 |
| 4 | 15 | Config templates | — |
| 4 | 16 | Delegated config verification | 15 |
| 4 | 17 | CLI `pot check` | 5, 6–14 |
| 4 | 18 | CLI `pot init` | 15, 16 |
| 4 | 19 | JSON output | 5 |
| 4 | 20 | E2E integration test | 17, 18 |
| 5 | 21 | Self-compliance — pot checks itself | 17, 20 |
