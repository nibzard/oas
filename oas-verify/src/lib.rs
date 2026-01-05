//! oas-verify: Standards-compliant OpenAPI Validator
//!
//! This library provides OpenAPI document validation with a focus on
//! normative requirements from the specification text.

pub mod parse;
pub mod normalize;
pub mod ref_resolve;
pub mod rules;
pub mod canonicalize;
pub mod fingerprint;
pub mod report;

/// Re-exports of common types
pub use rules::ValidationIssue;
pub use report::{ValidationReport, ReportFormat};

/// oas-verify version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
