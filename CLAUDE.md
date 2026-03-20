# CLAUDE.md — Project Context

## What is this?

`pot` (Power of Ten) is a Rust CLI tool that enforces Gerard Holzmann's Power of Ten rules across Python, Rust, and TypeScript codebases. It uses tree-sitter for multi-language parsing and delegates to existing tools (Clippy, Ruff, ESLint) where they already provide adequate coverage.

## Workspace Structure

```
crates/pot-core/        Core types: Language, Diagnostic, Config, Rule trait
crates/pot-parser/      Tree-sitter parsing for Python, Rust, TypeScript
crates/pot-rules/       All ten rule implementations + call graph + utils
crates/pot-delegated/   Config verification for Clippy, Ruff, ESLint, mypy, tsconfig
crates/pot-diagnostic/  Terminal (coloured) and JSON output formatting
crates/pot-cli/         CLI binary — `pot check` and `pot init` subcommands
configs/                Template configs for external linters
tests/fixtures/         Test code samples per language
```

## Key Architecture Decisions

- Tree-sitter for all Layer 1 parsing. Each language has a thin adapter in `pot-parser` that maps language-specific node types to a common vocabulary (`FunctionNode`, `LoopNode`, `CallNode`, etc.).
- Each rule implements the `Rule` trait from `pot-core`. Rules currently receive raw source and re-parse internally; passing a pre-built `ParsedFile` is a planned optimisation.
- Two layers: novel checks (built-in, Layer 1) and delegated verification of existing tool configs (Layer 2).
- Parallel file processing via rayon. Call-graph construction (Rule 1) is lazy — built only when recursion checking is enabled.
- `.pot-cache/` stores content-hash caches to skip re-checking unchanged files.

## Build and Test

```
cargo build
cargo test --all
cargo clippy --all-targets -- -D warnings
scripts/check.sh          # Full self-compliance check: fmt, clippy, tests
```

## Conventions

- `#![deny(clippy::all, clippy::pedantic, clippy::nursery)]` in every crate.
- No `unwrap()` or `expect()` in non-test code — use `?` with `anyhow`/`thiserror`.
- Functions must be ≤60 lines (enforced by clippy `too_many_lines`).
- All public items must have doc comments (`#![warn(missing_docs)]`).
- `pot.toml` at the workspace root is the self-compliance config for this project.

## Rule Summary

| ID | Name | Layer |
|----|------|-------|
| POT001 | No Recursion | 1 — call-graph cycle detection |
| POT002 | Bounded Loops | 1 — heuristic loop analysis |
| POT003 | No Dynamic Allocation | 1 — Rust strict, Python/TS spirit |
| POT004 | Function Length | 1 + 2 — built-in count + delegated linter config |
| POT005 | Assertion Density | 1 — per-function assertion count |
| POT006 | Minimal Scope | 1 — global/nonlocal/static mut detection |
| POT007 | Check Return Values | 1 + 2 — discarded returns + delegated linter config |
| POT008 | Limit Metaprogramming | 1 — eval/exec/proc-macro patterns |
| POT009 | Restrict Indirection | 1 — chain depth, unsafe, any |
| POT010 | Strict Tooling | 2 — verify Clippy/Ruff/ESLint/mypy/tsconfig strictness |

## Diagnostic Format

Each diagnostic carries: `rule_id` (e.g. `"POT001"`), `severity` (`Deny`/`Warn`/`Info`), `message`, `file`, `span` (line/col), `language`, optional `suggestion`, and optional `related` info for multi-site violations (e.g. full recursion call chains).

## Error Handling Policy

- Parse errors: reported as warnings, file skipped for rule checks, processing continues.
- Missing linter configs (Layer 2): reported as POT010 violations.
- Missing external tools: info-level message, delegated checks skipped gracefully.
