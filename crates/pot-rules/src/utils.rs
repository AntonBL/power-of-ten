use pot_core::language::Language;

/// Check if a function is a test function (shared across rules).
#[must_use]
pub fn is_test_function(name: &Option<String>, language: Language) -> bool {
    let Some(name) = name else { return false };
    match language {
        Language::Python => name.starts_with("test_") || name == "test",
        Language::Rust => false, // Would need attribute checking
        Language::TypeScript => name == "it" || name == "test" || name == "describe",
    }
}
