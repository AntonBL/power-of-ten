# Power of Ten Linter — Design Specification

**Date:** 2026-03-19
**Status:** Draft
**Languages:** Python, Rust, TypeScript

## 1. Overview

A Rust library and CLI tool (`pot`) that enforces Gerard Holzmann's "Power of Ten" rules for safety-critical coding across Python, Rust, and TypeScript codebases.

The tool occupies a unique niche: it provides checks that **no existing linter offers** (recursion detection, loop bound enforcement, assertion density) while acting as a **compliance orchestrator** that ensures existing best-in-class tools (Clippy, Ruff, ESLint) are configured correctly.

### Design Principles

- **Novel where it matters** — build custom checks only for rules no existing tool covers
- **Delegate where tools exist** — verify and orchestrate existing linters for well-covered rules
- **Unified experience** — single `pot check` command, unified diagnostics across all languages
- **Configurable strictness** — each rule can be `deny`, `warn`, or `allow`
- **Practical over pure** — adapt rules to each language's idioms rather than forcing C semantics

## 2. Architecture

### 2.1 Two-Layer Model

```
┌─────────────────────────────────────────────────┐
│                  pot CLI                          │
├─────────────────────────────────────────────────┤
│                                                  │
│  Layer 1: Novel Checks (built-in, tree-sitter)  │
│  ┌───────────────────────────────────────────┐  │
│  │ Rule 1: Recursion detection (call graph)  │  │
│  │ Rule 2: Unbounded loop detection          │  │
│  │ Rule 3: Allocation-after-init (Rust)      │  │
│  │ Rule 5: Assertion density enforcement     │  │
│  │ Rule 6: Scope analysis (enhanced)         │  │
│  │ Rule 8: Metaprogramming detection         │  │
│  │ Rule 9: Indirection depth                 │  │
│  └───────────────────────────────────────────┘  │
│                                                  │
│  Layer 2: Delegated Checks (existing tools)     │
│  ┌───────────────────────────────────────────┐  │
│  │ Rule 4:  clippy/ruff/eslint → fn length   │  │
│  │ Rule 7:  clippy/mypy/tsc → return values  │  │
│  │ Rule 10: Verify tool configs are strict   │  │
│  └───────────────────────────────────────────┘  │
│                                                  │
│  Unified Diagnostic Output                      │
│  (terminal / JSON / SARIF)                      │
└─────────────────────────────────────────────────┘
```

### 2.2 Crate Structure

```
power-of-ten/
├── Cargo.toml                  # Workspace root
├── pot.toml                    # Example project config
├── crates/
│   ├── pot-core/               # Core types: Rule, Diagnostic, Severity, Config
│   │   └── src/lib.rs
│   ├── pot-parser/             # Tree-sitter integration, multi-language parsing
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── python.rs       # Python-specific tree-sitter queries
│   │       ├── rust.rs         # Rust-specific tree-sitter queries
│   │       └── typescript.rs   # TypeScript-specific tree-sitter queries
│   ├── pot-rules/              # All rule implementations
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── rule1_no_recursion.rs
│   │       ├── rule2_bounded_loops.rs
│   │       ├── rule3_no_dynamic_alloc.rs
│   │       ├── rule4_function_length.rs
│   │       ├── rule5_assertion_density.rs
│   │       ├── rule6_minimal_scope.rs
│   │       ├── rule7_check_returns.rs
│   │       ├── rule8_limit_metaprogramming.rs
│   │       ├── rule9_restrict_indirection.rs
│   │       └── rule10_strict_tooling.rs
│   ├── pot-delegated/          # Layer 2: existing tool config verification & execution
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── clippy.rs       # Verify/generate clippy.toml
│   │       ├── ruff.rs         # Verify/generate ruff.toml
│   │       ├── eslint.rs       # Verify/generate .eslintrc.json
│   │       ├── mypy.rs         # Verify/generate mypy.ini
│   │       └── tsconfig.rs     # Verify tsconfig.json strict settings
│   ├── pot-diagnostic/         # Unified diagnostic formatting
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── terminal.rs     # Colored terminal output
│   │       ├── json.rs         # JSON output
│   │       └── sarif.rs        # SARIF format for CI integration
│   └── pot-cli/                # CLI binary
│       └── src/
│           └── main.rs
├── configs/                    # Template configs for each tool
│   ├── clippy.toml.template
│   ├── ruff.toml.template
│   ├── eslintrc.json.template
│   ├── mypy.ini.template
│   └── tsconfig.strict.json.template
└── tests/
    ├── fixtures/               # Test code samples per language
    │   ├── python/
    │   ├── rust/
    │   └── typescript/
    └── integration/
```

### 2.3 Parsing Layer (tree-sitter)

All Layer 1 checks use tree-sitter for parsing. Each language gets a thin adapter that maps language-specific node types to a common vocabulary:

```rust
// pot-parser: Common abstraction over tree-sitter nodes
pub enum FunctionKind {
    Named { name: String },
    Lambda,
    Closure,
    ArrowFunction,
}

pub struct FunctionNode<'a> {
    pub kind: FunctionKind,
    pub node: tree_sitter::Node<'a>,
    pub body_range: Range<usize>,
    pub parameters: Vec<ParameterNode<'a>>,
}

pub struct LoopNode<'a> {
    pub kind: LoopKind,  // For, While, Loop (Rust)
    pub node: tree_sitter::Node<'a>,
    pub condition: Option<tree_sitter::Node<'a>>,
    pub body: tree_sitter::Node<'a>,
}

pub struct CallNode<'a> {
    pub callee: String,           // Resolved function name
    pub node: tree_sitter::Node<'a>,
    pub arguments: Vec<tree_sitter::Node<'a>>,
}

/// Language-agnostic file analysis result
pub struct ParsedFile<'a> {
    pub language: Language,
    pub tree: tree_sitter::Tree,
    pub source: &'a str,
    pub functions: Vec<FunctionNode<'a>>,
    pub loops: Vec<LoopNode<'a>>,
    pub calls: Vec<CallNode<'a>>,
    pub assertions: Vec<AssertionNode<'a>>,
}

pub trait LanguageAdapter {
    fn parse(&self, source: &str) -> Result<ParsedFile>;
    fn is_function_node(&self, node: &tree_sitter::Node) -> bool;
    fn is_loop_node(&self, node: &tree_sitter::Node) -> bool;
    fn is_assertion(&self, node: &tree_sitter::Node) -> bool;
    fn is_call(&self, node: &tree_sitter::Node) -> Option<String>; // returns callee name
}
```

### 2.4 Rule Trait

```rust
// pot-core: Rule interface
pub trait Rule {
    /// Unique identifier (e.g., "POT001")
    fn id(&self) -> &str;

    /// Human-readable name
    fn name(&self) -> &str;

    /// Which Power of Ten rule number (1-10)
    fn rule_number(&self) -> u8;

    /// Which languages this rule applies to
    fn applicable_languages(&self) -> &[Language];

    /// Run the check on a parsed file, return diagnostics
    fn check(&self, file: &ParsedFile, config: &RuleConfig) -> Vec<Diagnostic>;
}
```

### 2.5 Diagnostic Format

```rust
// pot-diagnostic: Unified diagnostic
pub struct Diagnostic {
    pub rule_id: String,          // "POT001"
    pub rule_number: u8,          // 1
    pub severity: Severity,       // Deny, Warn, Info
    pub message: String,          // "Direct recursion detected: parse_expr() calls itself"
    pub file: PathBuf,
    pub span: Span,               // line/col range
    pub language: Language,
    pub suggestion: Option<String>, // "Consider using an explicit stack with a loop"
    pub related: Vec<RelatedInfo>,  // For indirect recursion: show the call chain
}

pub struct RelatedInfo {
    pub message: String,
    pub file: PathBuf,
    pub span: Span,
}
```

## 3. Rule Specifications

### 3.1 Rule 1: No Recursion (POT001) — NOVEL

**Applies to:** Python, Rust, TypeScript

**What it detects:**
- Direct recursion: `fn foo() { foo() }`
- Indirect recursion: `fn foo() { bar() }` + `fn bar() { foo() }`
- Mutual recursion across files (within the same project)

**How it works:**
1. Build a call graph from all parsed files: for each function, collect all function calls within its body
2. Run cycle detection (Tarjan's algorithm or DFS-based) on the call graph
3. Report each cycle with the full call chain

**Language-specific considerations:**
- **Python:** Method calls (`self.foo()`) resolved via class scope. Dynamic dispatch (`getattr`) not tracked (flagged by Rule 8 instead).
- **Rust:** Trait method calls resolved by name (no type info from tree-sitter). Closures tracked as anonymous nodes.
- **TypeScript:** Method calls on `this` resolved via class scope. Callbacks passed to higher-order functions are a known limitation.

**Known limitations:**
- Without type information, method calls like `obj.foo()` can only be resolved by name, leading to potential false positives when different classes have methods with the same name. This is acceptable — the rule errs on the side of caution.
- Indirect recursion through callbacks/function pointers is partially detectable (the call to the HOF is visible, but the callback invocation may not be).

**Configurable:**
- `allow_tail_recursion: bool` — optionally allow tail-recursive functions (default: false)
- `max_call_depth: usize` — maximum call chain depth to analyze for indirect recursion (default: 10)

---

### 3.2 Rule 2: Bounded Loops (POT002) — NOVEL

**Applies to:** Python, Rust, TypeScript

**What it detects:**
- `while True` / `while true` / `loop {}` without a bounded break condition
- `while` loops where the condition depends on external/mutable state without a guard counter
- Iterators over unbounded sources without `.take()` or equivalent

**Heuristic approach (not formal verification):**

A loop is considered **bounded** if any of the following hold:
1. It's a `for` loop over a finite collection (list, array, range, slice)
2. It's a `for` loop with an explicit range/limit (e.g., `for i in 0..n`, `for i in range(n)`)
3. It's a `while`/`loop` with a counter variable that is incremented and compared to a bound
4. It has a `break` guarded by a counter comparison (e.g., `if count > MAX: break`)
5. It uses `.take(n)` or `.enumerate().take_while()` on an iterator

A loop is considered **unbounded** (flagged) if:
1. `while True` / `loop {}` without any of the above patterns
2. `while` with a condition that doesn't involve a counter or is not provably finite
3. Iteration over an iterator without `.take()` bounds

**Language-specific patterns:**

| Pattern | Python | Rust | TypeScript |
|---------|--------|------|------------|
| Bounded for | `for x in range(n)` | `for x in 0..n` | `for (let i=0; i<n; i++)` |
| Bounded while | `while i < MAX` | `while i < MAX` | `while (i < MAX)` |
| Unbounded (flagged) | `while True:` | `loop {}` | `while (true)` |
| Iterator bound | `islice(iter, n)` | `iter.take(n)` | `iter.slice(0, n)` |

**Configurable:**
- `allow_unbounded: Vec<String>` — function names where unbounded loops are allowed (e.g., `["main_loop", "event_loop", "serve"]`)
- `require_explicit_bound: bool` — if true, even `for` loops over collections require a `.take()` or length check (default: false, very strict)

---

### 3.3 Rule 3: No Dynamic Allocation After Init (POT003) — NOVEL (Rust-focused)

**Applies to:** Rust (strict), Python (spirit), TypeScript (spirit)

**Rust (strict mode):**

Detects heap-allocating patterns outside of functions annotated as `#[pot_init]` or named `init`/`new`/`setup`/`main`:

Flagged patterns:
- `Box::new()`, `Vec::new()`, `vec![]`, `String::from()`, `String::new()`
- `.push()`, `.insert()`, `.extend()` on collections
- `HashMap::new()`, `BTreeMap::new()`, `HashSet::new()`
- `Rc::new()`, `Arc::new()`
- Any call to `alloc::` functions

Allowed in:
- Functions named `new`, `init`, `setup`, `initialize`, `main`
- Functions annotated with `#[allow(pot::dynamic_alloc)]`
- Test functions (`#[test]`, `#[cfg(test)]`)

**Python (spirit — warn only):**
- `exec()`, `eval()`, `compile()` — dynamic code generation
- `__import__()`, `importlib.import_module()` — runtime imports
- `type()` with 3 args — dynamic class creation
- Unbounded `.append()` in loops without size guards

**TypeScript (spirit — warn only):**
- `eval()`, `new Function()`
- Dynamic `import()`
- Unbounded `.push()` in loops without size guards
- `new Proxy()`, `Reflect` usage

**Configurable:**
- `init_function_names: Vec<String>` — additional function names treated as init phase
- `strict_rust: bool` — enable strict allocation tracking for Rust (default: true)

---

### 3.4 Rule 4: Function Length (POT004) — DELEGATED

**Applies to:** Python, Rust, TypeScript

**Layer 1 (built-in check):**
Count non-blank, non-comment lines per function. Flag functions exceeding the configured limit.

**Layer 2 (delegated verification):**
Verify that existing linters are configured with matching thresholds:
- Clippy: `too_many_lines` in `clippy.toml`
- Ruff: `PLR0915` max-statements enabled
- ESLint: `max-lines-per-function` rule enabled

**Configurable:**
- `max_lines: usize` — maximum function length (default: 60)
- `count_blanks: bool` — whether to count blank lines (default: false)
- `count_comments: bool` — whether to count comment lines (default: false)

---

### 3.5 Rule 5: Minimum Assertion Density (POT005) — NOVEL

**Applies to:** Python, Rust, TypeScript

**What it detects:**
Functions with fewer than the configured minimum number of assertions.

**What counts as an assertion:**

| Language | Assertion Patterns |
|----------|-------------------|
| Python | `assert ...`, `raise ValueError(...)`, `raise TypeError(...)`, `raise RuntimeError(...)` on precondition checks |
| Rust | `assert!()`, `assert_eq!()`, `assert_ne!()`, `debug_assert!()`, `debug_assert_eq!()`, `ensure!()` (anyhow), explicit `if !cond { return Err(...) }` guard patterns |
| TypeScript | `console.assert()`, `assert()` (any function named assert), `throw new Error(...)` on precondition checks, `asserts` return type annotations |

**Trivially-true assertion detection:**
Assertions that can never fail are excluded from the count:
- `assert True` / `assert!(true)` / `console.assert(true)`
- `assert 1 == 1` and similar tautologies

**Exclusions:**
- Functions shorter than 5 lines (trivial getters/setters)
- Test functions (`#[test]`, `def test_*`, `it(...)`, `test(...)`)
- Main/entry functions

**Configurable:**
- `min_assertions: usize` — minimum per function (default: 2)
- `exclude_short_functions: usize` — skip functions under this line count (default: 5)
- `custom_assertion_patterns: Vec<String>` — additional patterns to count as assertions

---

### 3.6 Rule 6: Minimal Scope (POT006) — NOVEL (enhanced)

**Applies to:** Python, Rust, TypeScript

**What it detects:**
- Module-level mutable variables (globals)
- Variables declared far before their first use (> configurable threshold)
- Python: `global` and `nonlocal` keyword usage
- Rust: `static mut`, `lazy_static!` (warn)
- TypeScript: `var` declarations, module-level `let`

**How it works:**
For each variable declaration, find all references to that variable. If the first reference is inside a narrower scope (an inner block, a loop body, etc.), flag the declaration as being broader than necessary.

**Configurable:**
- `max_declaration_distance: usize` — max lines between declaration and first use (default: 10)
- `allow_module_constants: bool` — allow immutable module-level declarations (default: true)

---

### 3.7 Rule 7: Check Return Values (POT007) — PARTIALLY DELEGATED

**Applies to:** Python, Rust, TypeScript

**Layer 1 (built-in):**
- Detect function calls whose return values are discarded (statement-level call expressions)
- Detect functions without parameter validation in the first N lines

**Layer 2 (delegated):**
- Rust: verify `clippy::unwrap_used`, `clippy::expect_used` are denied
- Python: verify mypy strict mode
- TypeScript: verify `no-floating-promises`, `strictNullChecks`

**Configurable:**
- `allow_void_discard: Vec<String>` — functions whose return values may be ignored (e.g., `print`, `console.log`, `println!`)

---

### 3.8 Rule 8: Limit Metaprogramming (POT008) — NOVEL

**Applies to:** Python, Rust, TypeScript

**What it detects:**

| Language | Flagged Patterns |
|----------|-----------------|
| Python | `exec()`, `eval()`, `compile()`, metaclasses (`class Meta(type):`), `__getattr__`/`__setattr__` overrides, `setattr()`, monkey-patching, decorator stacking (> 3) |
| Rust | `include!()`, proc macro definitions, `macro_rules!` exceeding complexity threshold, excessive `cfg!()` directives (> 2 unique conditional compilation configs) |
| TypeScript | `eval()`, `new Function()`, `Proxy`, `Reflect`, `with` statement, complex template literal types, decorator usage |

**Configurable:**
- `max_decorators_per_function: usize` — Python/TS (default: 3)
- `max_cfg_directives: usize` — Rust conditional compilation limit (default: 2)
- `allow_proc_macros: bool` — Rust (default: false in strict, true otherwise)

---

### 3.9 Rule 9: Restrict Indirection (POT009) — NOVEL

**Applies to:** Python (adapted), Rust, TypeScript (adapted)

**What it detects:**

| Language | Flagged Patterns |
|----------|-----------------|
| Python | Attribute chains > N deep (`a.b.c.d.e`), `ctypes` pointer usage, `getattr()` chains, inheritance depth > N |
| Rust | Raw pointer usage (`*const`, `*mut`) outside `unsafe`, reference nesting > 2 (`&&&x`), function pointer types (`fn()`, `dyn Fn`), `unsafe` blocks |
| TypeScript | Optional chaining > N deep (`a?.b?.c?.d`), `any` type usage, type assertions (`as`), deeply nested generics |

**Configurable:**
- `max_chain_depth: usize` — attribute/optional chain depth (default: 3)
- `max_inheritance_depth: usize` — Python class hierarchy (default: 3)
- `allow_unsafe: bool` — Rust (default: false)
- `allow_any: bool` — TypeScript (default: false)

---

### 3.10 Rule 10: Strict Tooling (POT010) — DELEGATED

**Applies to:** Python, Rust, TypeScript

This rule is purely a Layer 2 config verification check. It verifies:

**Rust:**
- `Cargo.toml` or `clippy.toml` has pedantic/restriction lints enabled
- `#![deny(warnings)]` or equivalent in code
- CI runs `cargo clippy`

**Python:**
- `ruff.toml` or `pyproject.toml` has comprehensive rule set enabled
- `mypy.ini` or `pyproject.toml` has `strict = true`
- Bandit is configured

**TypeScript:**
- `tsconfig.json` has `strict: true`, `noUncheckedIndexedAccess: true`
- ESLint or Biome is configured with strict rules
- `no-explicit-any` is enabled

## 4. Setup & Init System

### 4.1 `pot init` Command

Auto-detects project languages from manifest files and generates:
1. `pot.toml` — Power of Ten configuration
2. Managed config files for each detected linter
3. Warnings about existing configs that conflict with Power of Ten recommendations

**Behavior:**
- If a linter config already exists, `pot init` compares it against the Power of Ten template and reports differences. It does NOT overwrite existing configs unless `--fix` is passed.
- If no linter config exists, `pot init` generates one from the template.
- `pot init --fix` will patch existing configs to add missing Power of Ten settings (preserving user customizations).

### 4.2 `pot check` Command

Runs all enabled rules across all detected languages:
1. Discover source files by language
2. Parse files with tree-sitter (parallel via rayon)
3. Run Layer 1 rules on parsed files
4. Run Layer 2 config verification
5. Optionally run delegated tools and collect their output
6. Merge all diagnostics and produce unified report

**Flags:**
- `--rule 1,2,5` — run specific rules only
- `--layer 1` — run only novel checks
- `--lang rust` — check specific language only
- `--format terminal|json|sarif` — output format
- `--fix` — auto-fix where possible (primarily Layer 2 config issues)

### 4.3 `pot report` Command

Generates a comprehensive compliance report:
- Per-rule pass/fail summary
- Per-file violation counts
- Trend over time (if run in CI with history)
- Exportable as JSON, SARIF, or HTML

## 5. Template Configurations

### 5.1 Clippy (Rust)

```toml
# clippy.toml (managed by pot)
too-many-lines-threshold = 60
cognitive-complexity-threshold = 10
disallowed-macros = ["include", "include_str", "include_bytes"]
```

Plus recommended `lib.rs` / `main.rs` attributes:
```rust
#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![forbid(unsafe_code)]
```

### 5.2 Ruff (Python)

```toml
# ruff.toml (managed by pot)
line-length = 100

[lint]
select = [
    "E", "W",        # pycodestyle
    "F",              # pyflakes
    "B",              # flake8-bugbear
    "S",              # flake8-bandit
    "C90",            # mccabe complexity
    "PLR",            # pylint refactor
    "UP",             # pyupgrade
    "RET",            # flake8-return
    "SIM",            # flake8-simplify
]

[lint.mccabe]
max-complexity = 10

[lint.pylint]
max-statements = 30
```

### 5.3 ESLint (TypeScript)

```json
{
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
```

### 5.4 mypy (Python)

```ini
# mypy.ini (managed by pot)
[mypy]
strict = true
warn_return_any = true
warn_unused_configs = true
disallow_untyped_defs = true
disallow_any_generics = true
check_untyped_defs = true
no_implicit_optional = true
```

### 5.5 tsconfig (TypeScript)

Verified settings (not generated — `pot` checks existing tsconfig):
```json
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noPropertyAccessFromIndexSignature": true
  }
}
```

## 6. Performance Design

- **Parallel file processing** via `rayon` — files are independent
- **Single-pass AST traversal** per file — all rules run during one walk
- **Tree-sitter's incremental parsing** — future: cache parse trees for unchanged files
- **Call graph built lazily** — only for Rule 1 (recursion detection), only when that rule is enabled
- **Content-hash caching** — skip re-checking files that haven't changed (store hashes in `.pot-cache/`)

## 7. Error Handling

- Parse errors: report as warnings, skip the file for rule checks, continue with other files
- Missing linter configs (Layer 2): report as Rule 10 violations
- Missing external tools: report as info-level message, skip delegated checks gracefully
- Conflicting configs: warn and recommend resolution

## 8. Testing Strategy

- **Unit tests per rule:** Test fixtures (small code snippets) per language, per rule, covering both passing and failing cases
- **Integration tests:** Full `pot check` runs on sample projects
- **False positive/negative tracking:** Maintain a corpus of edge cases with expected results
- **Cross-language consistency tests:** Same logical pattern in all three languages should produce equivalent diagnostics

## 9. Future Extensions

- **Additional languages:** tree-sitter makes adding Go, Java, C, C++ straightforward
- **IDE integration:** LSP server providing real-time Power of Ten diagnostics
- **CI/CD integration:** GitHub Action / pre-commit hook
- **Severity profiles:** `safety-critical` (all deny), `standard` (novel rules deny, others warn), `advisory` (all warn)
- **Deep Rust backend:** Optional `dylint` integration for type-aware Rule 3 checking
