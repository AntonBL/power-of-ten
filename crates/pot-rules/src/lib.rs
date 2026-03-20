#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![warn(missing_docs)]

//! Power of Ten rule implementations.

/// Rule POT004: enforce maximum function length.
pub mod rule4_function_length;

/// Rule POT005: minimum assertion density per function.
pub mod rule5_assertion_density;

/// Shared utility helpers used across multiple rules.
pub mod utils;

/// Return all available rules.
#[must_use]
pub fn all_rules() -> Vec<Box<dyn pot_core::rule::Rule>> {
    vec![
        Box::new(rule4_function_length::FunctionLengthRule),
        Box::new(rule5_assertion_density::AssertionDensityRule),
    ]
}
