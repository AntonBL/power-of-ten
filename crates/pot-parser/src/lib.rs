#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![warn(missing_docs)]

//! Multi-language parser for the Power of Ten linter.
//!
//! Uses tree-sitter to parse Python, Rust, and TypeScript into a common
//! [`ParsedFile`] representation. A single table-driven adapter handles all
//! languages — no per-language copy-paste.

pub mod adapter;
pub mod language_spec;

use anyhow::Result;
use pot_core::language::Language;

/// Parsed file — functions own their calls, assertions, and loops.
pub struct ParsedFile {
    /// The language of the parsed source.
    pub language: Language,
    /// The original source text.
    pub source: String,
    /// Top-level functions found in the file.
    pub functions: Vec<FunctionInfo>,
}

impl ParsedFile {
    /// Iterate over all calls in every function.
    pub fn all_calls(&self) -> impl Iterator<Item = &CallInfo> {
        self.functions.iter().flat_map(|f| &f.calls)
    }
    /// Iterate over all assertions in every function.
    pub fn all_assertions(&self) -> impl Iterator<Item = &AssertionInfo> {
        self.functions.iter().flat_map(|f| &f.assertions)
    }
    /// Iterate over all loops in every function.
    pub fn all_loops(&self) -> impl Iterator<Item = &LoopInfo> {
        self.functions.iter().flat_map(|f| &f.loops)
    }
}

/// Information about a single function definition.
#[derive(Debug, Clone)]
pub struct FunctionInfo {
    /// Function name, if it has one (e.g. arrow functions may not).
    pub name: Option<String>,
    /// 1-based start line.
    pub start_line: usize,
    /// 1-based end line.
    pub end_line: usize,
    /// Byte offset of the start.
    pub start_byte: usize,
    /// Byte offset of the end.
    pub end_byte: usize,
    /// Function calls made inside this function's body.
    pub calls: Vec<CallInfo>,
    /// Assertions found inside this function's body.
    pub assertions: Vec<AssertionInfo>,
    /// Loops found inside this function's body.
    pub loops: Vec<LoopInfo>,
}

/// Information about a loop construct.
#[derive(Debug, Clone)]
pub struct LoopInfo {
    /// What kind of loop (`for`, `while`, `loop`).
    pub kind: LoopKind,
    /// 1-based start line.
    pub start_line: usize,
    /// 1-based end line.
    pub end_line: usize,
    /// Whether the loop has a bounded condition (false for `while True`, `loop`, etc.).
    pub has_bounded_condition: bool,
}

/// The kind of loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopKind {
    /// A `for` loop.
    For,
    /// A `while` loop.
    While,
    /// Rust's `loop` (infinite loop).
    Loop,
}

/// Information about a function/method call.
#[derive(Debug, Clone)]
pub struct CallInfo {
    /// The callee expression text (e.g. `"foo"`, `"self.bar"`).
    pub callee: String,
    /// 1-based line number.
    pub start_line: usize,
    /// Whether this is a method call (callee contains `.`).
    pub is_method_call: bool,
}

/// Information about an assertion.
#[derive(Debug, Clone)]
pub struct AssertionInfo {
    /// The kind of assertion.
    pub kind: AssertionKind,
    /// 1-based line number.
    pub start_line: usize,
    /// Whether the assertion is trivially true (e.g. `assert True`).
    pub is_trivially_true: bool,
}

/// The kind of assertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssertionKind {
    /// Plain `assert` (Python keyword or function call).
    Assert,
    /// `assert_eq` / `assert_ne` style.
    AssertEq,
    /// `debug_assert` (Rust).
    DebugAssert,
    /// `raise` (Python).
    Raise,
    /// `throw new Error(...)` (TypeScript).
    ThrowError,
    /// Guard clause that returns early.
    GuardReturn,
}

/// Parse `source` written in `language` and return a [`ParsedFile`].
///
/// # Errors
///
/// Returns an error if tree-sitter cannot parse the source.
pub fn parse(source: &str, language: Language) -> Result<ParsedFile> {
    let spec = language_spec::spec_for(language);
    adapter::parse_with_spec(source, language, &spec)
}
