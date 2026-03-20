//! Core check logic: load rules, process files in parallel, emit diagnostics.

use std::path::Path;

use pot_core::diagnostic::Diagnostic;
use pot_core::rule::Rule;
use pot_rules::all_rules;
use rayon::prelude::*;

use crate::discover;
use crate::OutputFormat;

/// Run the check command against `path`, applying optional filters.
pub fn run(
    path: &str,
    rule_filter: Option<Vec<u8>>,
    lang_filter: Option<String>,
    format: OutputFormat,
) {
    let root = Path::new(path);
    let files = discover::discover_files(root, lang_filter.as_deref());

    if files.is_empty() {
        eprintln!("No source files found in {}", root.display());
        return;
    }

    let all = all_rules();

    // Filter rules if specific rule numbers were requested.
    let rules: Vec<&dyn Rule> = if let Some(ref filter) = rule_filter {
        all.iter()
            .filter(|r| filter.contains(&r.rule_number()))
            .map(|r| r.as_ref())
            .collect()
    } else {
        all.iter().map(|r| r.as_ref()).collect()
    };

    // Use default config (pot.toml loading is a future task).
    let config = pot_core::config::RulesConfig::default();

    // Process files in parallel.
    let diagnostics: Vec<Diagnostic> = files
        .par_iter()
        .flat_map(|(file_path, language)| {
            let source = match std::fs::read_to_string(file_path) {
                Ok(s) => s,
                Err(_) => return vec![],
            };

            let mut file_diags = Vec::new();
            for rule in &rules {
                if rule.applicable_languages().contains(language) {
                    file_diags.extend(rule.check_source(&source, file_path, *language, &config));
                }
            }
            file_diags
        })
        .collect();

    // Output results.
    match format {
        OutputFormat::Terminal => {
            let report = pot_diagnostic::terminal::format_report(&diagnostics, true);
            print!("{report}");
        }
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(&diagnostics).unwrap_or_default();
            println!("{json}");
        }
    }

    // Exit with error code if any deny-level diagnostics exist.
    let has_errors = diagnostics
        .iter()
        .any(|d| d.severity == pot_core::diagnostic::Severity::Deny);
    if has_errors {
        std::process::exit(1);
    }
}
