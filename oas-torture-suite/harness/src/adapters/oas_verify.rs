//! oas-verify validator adapter

use std::path::Path;
use std::process::Command;
use super::ValidatorAdapter;
use super::validator::{ValidationResult, AdapterError, ValidationError};

/// Adapter for oas-verify validator
pub struct OasVerifyAdapter {
    /// Path to oas-verify binary
    binary_path: String,
    /// Additional args to pass to oas-verify
    extra_args: Vec<String>,
}

impl OasVerifyAdapter {
    /// Create a new oas-verify adapter
    ///
    /// # Arguments
    /// * `binary_path` - Path to oas-verify binary (default: "oas-verify")
    /// * `extra_args` - Additional CLI arguments to pass
    pub fn new(binary_path: String, extra_args: Vec<String>) -> Self {
        Self {
            binary_path,
            extra_args,
        }
    }

    /// Create adapter with default binary path
    pub fn default_path() -> Self {
        Self::new("oas-verify".to_string(), Vec::new())
    }
}

impl ValidatorAdapter for OasVerifyAdapter {
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError> {
        // Build command: oas-verify verify openapi.yaml --format suite-json
        let mut cmd = Command::new(&self.binary_path);
        cmd.arg("verify")
            .arg(openapi_path)
            .arg("--format")
            .arg("suite-json");

        for arg in &self.extra_args {
            cmd.arg(arg);
        }

        let output = cmd.output()
            .map_err(|e| AdapterError::ExecutionFailed(
                format!("Failed to run {}: {}", self.binary_path, e)
            ))?;

        // Parse JSON from stdout - now directly in harness ValidationResult format
        let stdout = String::from_utf8_lossy(&output.stdout);
        let result: ValidationResult = serde_json::from_str(&stdout)
            .map_err(|e| AdapterError::ParseError(
                format!("Failed to parse report JSON: {}", e)
            ))?;

        Ok(result)
    }

    fn name(&self) -> &str {
        "oas-verify"
    }
}
