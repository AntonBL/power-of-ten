#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![warn(missing_docs)]

//! Power of Ten rule implementations.

/// Call graph construction and cycle detection for recursion analysis.
pub mod call_graph;

/// Rule POT001: no recursion (direct or indirect).
pub mod rule1_no_recursion;

/// Rule POT002: detect unbounded loops.
pub mod rule2_bounded_loops;

/// Rule POT004: enforce maximum function length.
pub mod rule4_function_length;

/// Rule POT005: minimum assertion density per function.
pub mod rule5_assertion_density;

/// Rule POT006: minimal scope — avoid module-level mutable state.
pub mod rule6_minimal_scope;

/// Rule POT008: limit metaprogramming patterns.
pub mod rule8_limit_metaprogramming;

/// Rule POT009: restrict indirection (deep chains, unsafe, any).
pub mod rule9_restrict_indirection;

/// Shared utility helpers used across multiple rules.
pub mod utils;

/// Return all available rules.
#[must_use]
pub fn all_rules() -> Vec<Box<dyn pot_core::rule::Rule>> {
    vec![
        Box::new(rule1_no_recursion::NoRecursionRule),
        Box::new(rule2_bounded_loops::BoundedLoopsRule),
        Box::new(rule4_function_length::FunctionLengthRule),
        Box::new(rule5_assertion_density::AssertionDensityRule),
        Box::new(rule6_minimal_scope::MinimalScopeRule),
        Box::new(rule8_limit_metaprogramming::LimitMetaprogrammingRule),
        Box::new(rule9_restrict_indirection::RestrictIndirectionRule),
    ]
}
