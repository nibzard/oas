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
        // Build command: oas-verify verify openapi.yaml --format json
        let mut cmd = Command::new(&self.binary_path);
        cmd.arg("verify")
            .arg(openapi_path)
            .arg("--format")
            .arg("json");

        for arg in &self.extra_args {
            cmd.arg(arg);
        }

        let output = cmd.output()
            .map_err(|e| AdapterError::ExecutionFailed(
                format!("Failed to run {}: {}", self.binary_path, e)
            ))?;

        // Parse JSON from stdout
        let stdout = String::from_utf8_lossy(&output.stdout);
        let report: OasVerifyReport = serde_json::from_str(&stdout)
            .map_err(|e| AdapterError::ParseError(
                format!("Failed to parse report JSON: {}", e)
            ))?;

        Ok(report_to_validation_result(report))
    }

    fn name(&self) -> &str {
        "oas-verify"
    }
}

/// oas-verify report JSON structure (array of ValidationIssue)
#[derive(Debug, serde::Deserialize)]
struct OasVerifyReport {
    #[serde(default)]
    issues: Vec<OasVerifyError>,
}

#[derive(Debug, serde::Deserialize)]
struct OasVerifyError {
    rule_id: String,
    level: String,
    json_pointer: String,
    message: String,
}

fn report_to_validation_result(report: OasVerifyReport) -> ValidationResult {
    // Determine if validation passed (no ERROR level issues)
    let passed = !report.issues.iter().any(|e| e.level == "ERROR");

    ValidationResult {
        passed,
        errors: report.issues.into_iter().map(|err| ValidationError {
            rule_id: err.rule_id,
            level: err.level,
            json_pointer: err.json_pointer,
            message: err.message,
        }).collect(),
    }
}
