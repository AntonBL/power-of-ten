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
