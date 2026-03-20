use pot_core::diagnostic::{Diagnostic, Severity, Span};
use pot_core::language::Language;
use pot_diagnostic::terminal::format_diagnostic;

#[test]
fn format_deny_diagnostic() {
    let diag = Diagnostic::new(
        "POT001",
        1,
        "src/main.rs".as_ref(),
        Span { start_line: 10, start_col: 5, end_line: 10, end_col: 15 },
        Severity::Deny,
        "Direct recursion detected: foo() calls itself".to_string(),
    )
    .with_language(Language::Rust);
    let output = format_diagnostic(&diag, false);
    assert!(output.contains("POT001"));
    assert!(output.contains("DENY"));
    assert!(output.contains("src/main.rs:10:5"));
    assert!(output.contains("Direct recursion"));
}

#[test]
fn format_warn_diagnostic() {
    let diag = Diagnostic::new(
        "POT005",
        5,
        "src/lib.py".as_ref(),
        Span { start_line: 20, start_col: 1, end_line: 30, end_col: 1 },
        Severity::Warn,
        "validate() has 0 assertions (minimum: 2)".to_string(),
    )
    .with_language(Language::Python);
    let output = format_diagnostic(&diag, false);
    assert!(output.contains("WARN"));
    assert!(output.contains("POT005"));
}

#[test]
fn format_report_counts() {
    let diags = vec![
        Diagnostic::new(
            "POT001",
            1,
            "a.rs".as_ref(),
            Span { start_line: 1, start_col: 1, end_line: 1, end_col: 1 },
            Severity::Deny,
            "error".to_string(),
        )
        .with_language(Language::Rust),
        Diagnostic::new(
            "POT005",
            5,
            "b.py".as_ref(),
            Span { start_line: 1, start_col: 1, end_line: 1, end_col: 1 },
            Severity::Warn,
            "warning".to_string(),
        )
        .with_language(Language::Python),
    ];
    let output = pot_diagnostic::terminal::format_report(&diags, false);
    assert!(output.contains("1 errors"));
    assert!(output.contains("1 warnings"));
}
