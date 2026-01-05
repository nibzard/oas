//! Generic validator adapter interface

use std::path::Path;
use serde::{Deserialize, Serialize};

/// Result of running a validator on a test case
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether validation passed (no errors)
    pub passed: bool,
    /// List of validation errors
    pub errors: Vec<ValidationError>,
}

/// A single validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    /// Rule ID that was violated
    pub rule_id: String,
    /// Error level (error, warning, etc.)
    pub level: String,
    /// JSON pointer to the invalid location
    pub json_pointer: String,
    /// Human-readable error message
    pub message: String,
}

/// Adapter trait for running different OpenAPI validators
pub trait ValidatorAdapter: Send + Sync {
    /// Run the validator on an OpenAPI file
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError>;

    /// Get the name of this validator
    fn name(&self) -> &str;
}

/// Errors from validator adapters
#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    #[error("Validator execution failed: {0}")]
    ExecutionFailed(String),

    #[error("Failed to parse validator output: {0}")]
    ParseError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
