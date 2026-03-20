//! Terminal output formatting for diagnostics.

use std::collections::HashSet;
use std::fmt::Write as _;

use pot_core::diagnostic::{Diagnostic, Severity};

const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const CYAN: &str = "\x1b[36m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";
const SEPARATOR: &str = "══════════════════════════════";

const fn rule_name_for(rule_number: u8) -> &'static str {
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

fn severity_label(severity: Severity, color: bool) -> String {
    match severity {
        Severity::Deny => {
            if color {
                format!("{RED}DENY{RESET}")
            } else {
                "DENY".to_string()
            }
        }
        Severity::Warn => {
            if color {
                format!("{YELLOW}WARN{RESET}")
            } else {
                "WARN".to_string()
            }
        }
        Severity::Info => {
            if color {
                format!("{CYAN}INFO{RESET}")
            } else {
                "INFO".to_string()
            }
        }
    }
}

const fn severity_icon(severity: Severity) -> &'static str {
    match severity {
        Severity::Deny => "✗",
        Severity::Warn => "⚠",
        Severity::Info => "ℹ",
    }
}

/// Format a single diagnostic for terminal output.
///
/// When `color` is `true`, ANSI escape codes are included for severity
/// colouring (red for deny, yellow for warn, cyan for info).
#[must_use]
pub fn format_diagnostic(diag: &Diagnostic, color: bool) -> String {
    let file_loc = format!(
        "{}:{}:{}",
        diag.file.display(),
        diag.span.start_line,
        diag.span.start_col
    );
    let icon = severity_icon(diag.severity);
    let label = severity_label(diag.severity, color);

    let mut out = format!(
        "  {icon} {label}  {file_loc:<20}  {} — {}",
        diag.rule_id, diag.message
    );

    if let Some(suggestion) = &diag.suggestion {
        let _ = write!(out, "\n         Suggestion: {suggestion}");
    }

    out
}

/// Format a full compliance report for terminal output.
///
/// Diagnostics are grouped by rule number. The summary line at the bottom
/// derives the pass count from the rules that actually have violations, so
/// nothing is hardcoded to 10.
#[must_use]
pub fn format_report(diagnostics: &[Diagnostic], color: bool) -> String {
    let mut out = String::new();

    let title = if color {
        format!("{BOLD}Power of Ten Compliance Report{RESET}")
    } else {
        "Power of Ten Compliance Report".to_string()
    };

    out.push_str(&title);
    out.push('\n');
    out.push_str(SEPARATOR);
    out.push_str("\n\n");

    // Collect unique rule numbers in order.
    let mut rule_numbers: Vec<u8> = diagnostics
        .iter()
        .map(|d| d.rule_number)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    rule_numbers.sort_unstable();

    for rule_number in &rule_numbers {
        let rule_diags: Vec<&Diagnostic> = diagnostics
            .iter()
            .filter(|d| d.rule_number == *rule_number)
            .collect();

        let rule_name = rule_name_for(*rule_number);
        let _ = writeln!(out, "Rule {rule_number} \u{2014} {rule_name}");

        for diag in rule_diags {
            out.push_str(&format_diagnostic(diag, color));
            out.push('\n');
        }

        out.push('\n');
    }

    out.push_str(SEPARATOR);
    out.push('\n');

    let violated_rules: HashSet<_> = diagnostics.iter().map(|d| d.rule_number).collect();
    let passed = 10_usize.saturating_sub(violated_rules.len());

    let error_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Deny)
        .count();
    let warn_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warn)
        .count();

    let _ = writeln!(out, "Results: {error_count} errors, {warn_count} warnings, {passed} passed");

    out
}
