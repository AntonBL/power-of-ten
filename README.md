# pot — Power of Ten Linter

A multi-language linter enforcing Gerard Holzmann's [Power of Ten](https://spinroot.com/gerard/pdf/P10.pdf) rules for safety-critical coding. Written in Rust, checks Python, Rust, and TypeScript.

## Why?

Existing linters do an excellent job with style, bug patterns, and type errors — but none enforce the properties that matter most in safety-critical code: that every loop terminates, that no function recurses, that assertions are dense enough to catch violations at the point where they occur. `pot` fills this gap. It provides novel checks (via tree-sitter) for the rules no existing tool covers, and acts as a compliance orchestrator that verifies your existing tools (Clippy, Ruff, ESLint) are configured strictly enough to cover the rest.

## Quick Start

```bash
# Install from source
cargo install --path crates/pot-cli

# Initialize a project (auto-detects languages, generates pot.toml and linter configs)
pot init

# Run checks
pot check
```

## Rules

| Rule | ID | Description | Novel? |
|------|----|-------------|--------|
| No Recursion | POT001 | Detects direct and indirect recursion via call graph analysis | Yes |
| Bounded Loops | POT002 | Flags `while True` / `loop {}` without bounded break conditions | Yes |
| No Dynamic Allocation | POT003 | Flags heap allocation outside init functions (Rust strict, Python/TS spirit) | Yes |
| Function Length | POT004 | Functions must be ≤60 lines (configurable) | |
| Assertion Density | POT005 | Minimum 2 assertions per function (configurable) | Yes |
| Minimal Scope | POT006 | Flags module-level mutable state, `global`, `var`, `static mut` | |
| Check Return Values | POT007 | Flags discarded return values at statement level | |
| Limit Metaprogramming | POT008 | Flags `eval()`, `exec()`, dangerous metaprogramming | |
| Restrict Indirection | POT009 | Flags deep attribute chains, `unsafe`, `any` type | |
| Strict Tooling | POT010 | Verifies Clippy/Ruff/ESLint configs are strict | |

Rules marked **Novel** have no equivalent in any existing mainstream linter. The others are enforced by delegating to — and verifying the configuration of — tools already present in your project.

## Configuration

`pot` reads `pot.toml` from your project root:

```toml
[project]
languages = ["rust", "python", "typescript"]

[rules]
rule1_no_recursion = "deny"    # deny | warn | allow
rule2_bounded_loops = "deny"
rule5_min_assertions = "deny"
max_function_lines = 60
min_assertions = 2
```

Run `pot init` to generate a config with sensible defaults. If linter configs (Clippy, Ruff, ESLint) already exist, `pot init` reports any gaps against the Power of Ten templates without overwriting your files. Pass `--fix` to patch them.

## CLI Reference

```
pot check [path]                  Check for violations (default: current directory)
pot check --rule 1,2,5 [path]    Check specific rules only
pot check --lang rust [path]      Check a specific language only
pot check --format json [path]    JSON output for CI integration
pot init                          Generate pot.toml and linter configs
pot init --lang rust,python       Override language auto-detection
pot init --fix                    Patch existing configs to match Power of Ten
```

## Architecture

`pot` uses a two-layer model:

- **Layer 1 — Novel checks** built directly on tree-sitter: recursion (call-graph cycle detection), loop bounds, assertion density, scope analysis, metaprogramming patterns, and indirection depth. Files are processed in parallel via rayon; each rule implements the `Rule` trait from `pot-core`.

- **Layer 2 — Delegated verification** of existing tool configs: Clippy, Ruff, ESLint, mypy, and tsconfig. `pot` checks that these tools are configured strictly enough rather than reimplementing what they already do well.

Six crates make up the workspace:

| Crate | Role |
|-------|------|
| `pot-core` | Core types: `Language`, `Diagnostic`, `Config`, `Rule` trait |
| `pot-parser` | Tree-sitter integration for Python, Rust, and TypeScript |
| `pot-rules` | All ten rule implementations plus call-graph analysis |
| `pot-delegated` | Config verification for Clippy, Ruff, ESLint, mypy, tsconfig |
| `pot-diagnostic` | Terminal (coloured) and JSON output formatting |
| `pot-cli` | The `pot` binary (`check`, `init` subcommands) |

## Development

```bash
cargo build                       # Build all crates
cargo test --all                  # Run all tests
scripts/check.sh                  # Full self-compliance check (fmt, clippy, tests)
cargo run --bin pot -- check .    # Run pot on itself
```

The project enforces its own rules: `#![deny(clippy::all, clippy::pedantic, clippy::nursery)]`, no `unwrap()`/`expect()` outside tests, and functions capped at 60 lines.

## License

MIT
