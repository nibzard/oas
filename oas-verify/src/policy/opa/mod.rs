//! OPA (Open Policy Agent) integration for policy-as-code validation
//!
//! This module provides embedded OPA evaluation via WASM, enabling
//! sophisticated policy governance for OpenAPI validation.

use crate::report::ValidationReport;
use crate::attestation::AttestationPayload;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use std::path::Path;
use thiserror::Error;

pub mod context;
pub mod engine;

pub use context::{
    PolicyContext, SpecMetadata, ValidationSummary, AttestationInfo,
    EnvironmentInfo, UserInfo, DiffInfo,
};
pub use engine::{OpaEngine, PolicyDecision, PolicyViolation};

/// Errors that can occur during OPA policy evaluation
#[derive(Debug, Error)]
pub enum OpaError {
    #[error("Failed to load WASM module: {0}")]
    ModuleLoadError(String),

    #[error("Policy initialization failed: {0}")]
    InitializationError(String),

    #[error("Policy evaluation failed: {0}")]
    EvaluationError(String),

    #[error("Invalid policy entry point: {0}")]
    InvalidEntryPoint(String),

    #[error("Failed to build policy context: {0}")]
    ContextError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("No WASM module found in policy directory")]
    NoModuleFound,

    #[error("Multiple WASM modules found: {0}")]
    MultipleModules(String),
}

/// Result type for OPA operations
pub type OpaResult<T> = Result<T, OpaError>;

/// Configuration for OPA policy evaluation
#[derive(Debug, Clone)]
pub struct OpaConfig {
    /// Path to directory containing policy WASM module
    pub policy_dir: String,

    /// Entry point rule (default: "oas_verify/allow")
    pub entry_point: String,

    /// External data to pass to policies
    pub external_data: Option<HashMap<String, JsonValue>>,

    /// Continue validation even if policy evaluation fails
    pub continue_on_error: bool,
}

impl Default for OpaConfig {
    fn default() -> Self {
        Self {
            policy_dir: ".".to_string(),
            entry_point: "oas_verify/allow".to_string(),
            external_data: None,
            continue_on_error: false,
        }
    }
}

impl OpaConfig {
    /// Create a new OPA config with policy directory
    pub fn new<P: AsRef<Path>>(policy_dir: P) -> Self {
        Self {
            policy_dir: policy_dir.as_ref().to_string_lossy().to_string(),
            ..Default::default()
        }
    }

    /// Set the entry point rule
    pub fn entry_point(mut self, entry: impl Into<String>) -> Self {
        self.entry_point = entry.into();
        self
    }

    /// Set external data for policy evaluation
    pub fn external_data(mut self, data: HashMap<String, JsonValue>) -> Self {
        self.external_data = Some(data);
        self
    }

    /// Continue on error
    pub fn continue_on_error(mut self, value: bool) -> Self {
        self.continue_on_error = value;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opa_config_default() {
        let config = OpaConfig::default();
        assert_eq!(config.entry_point, "oas_verify/allow");
        assert_eq!(config.policy_dir, ".");
        assert!(config.external_data.is_none());
        assert!(!config.continue_on_error);
    }

    #[test]
    fn test_opa_config_builder() {
        let mut data = HashMap::new();
        data.insert("key".to_string(), JsonValue::String("value".to_string()));

        let config = OpaConfig::new("/policies")
            .entry_point("custom/rule")
            .external_data(data)
            .continue_on_error(true);

        assert_eq!(config.policy_dir, "/policies");
        assert_eq!(config.entry_point, "custom/rule");
        assert!(config.external_data.is_some());
        assert!(config.continue_on_error);
    }
}
