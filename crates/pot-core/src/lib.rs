#![deny(clippy::all, clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![deny(clippy::nursery)]
#![warn(missing_docs)]

//! Core types for the Power of Ten linter.

/// Diagnostic types: [`Severity`], [`Span`], [`Diagnostic`], and [`RelatedInfo`].
///
/// [`Severity`]: diagnostic::Severity
/// [`Span`]: diagnostic::Span
/// [`Diagnostic`]: diagnostic::Diagnostic
/// [`RelatedInfo`]: diagnostic::RelatedInfo
pub mod diagnostic;

/// The [`Language`] enum and associated helpers.
///
/// [`Language`]: language::Language
pub mod language;

/// Top-level configuration types: [`PotConfig`], [`ProjectConfig`], [`RulesConfig`].
///
/// [`PotConfig`]: config::PotConfig
/// [`ProjectConfig`]: config::ProjectConfig
/// [`RulesConfig`]: config::RulesConfig
pub mod config;

/// The [`Rule`] trait and the [`rule_metadata!`] macro.
///
/// [`Rule`]: rule::Rule
pub mod rule;
