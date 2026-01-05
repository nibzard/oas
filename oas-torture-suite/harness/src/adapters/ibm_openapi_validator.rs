//! IBM OpenAPI Validator adapter

use std::path::Path;
use std::process::Command;
use serde::Deserialize;
use super::ValidatorAdapter;
use super::validator::{ValidationResult, ValidationError, AdapterError};

/// IBM OpenAPI Validator JSON output structure
#[derive(Debug, Deserialize)]
struct IbmValidatorOutput {
    #[serde(default)]
    error: SeverityResults,
    #[serde(default)]
    warning: SeverityResults,
    #[serde(default)]
    info: SeverityResults,
    #[serde(default)]
    hint: SeverityResults,
}

/// Results for a specific severity level
#[derive(Debug, Deserialize, Default)]
struct SeverityResults {
    #[serde(default)]
    results: Vec<IbmViolation>,
}

/// A single violation from IBM OpenAPI Validator
#[derive(Debug, Deserialize)]
struct IbmViolation {
    message: String,
    path: Vec<String>,
    rule: String,
    #[serde(default)]
    line: usize,
}

/// Adapter for IBM OpenAPI Validator
pub struct IbmOpenapiValidatorAdapter {
    /// Path to ibm-openapi-validator binary (lint-openapi)
    binary_path: String,
    /// Additional args to pass to the validator
    extra_args: Vec<String>,
}

impl IbmOpenapiValidatorAdapter {
    /// Create a new IBM OpenAPI Validator adapter
    ///
    /// # Arguments
    /// * `binary_path` - Path to lint-openapi binary (default: "lint-openapi")
    /// * `extra_args` - Additional CLI arguments to pass
    pub fn new(binary_path: String, extra_args: Vec<String>) -> Self {
        Self {
            binary_path,
            extra_args,
        }
    }

    /// Create adapter with default binary path
    pub fn default_path() -> Self {
        Self::new("lint-openapi".to_string(), Vec::new())
    }

    /// Convert IBM path array to JSON pointer
    ///
    /// IBM uses path like ["paths", "/users", "get", "summary"]
    /// We need "#/paths/~1users/get/summary"
    fn path_to_json_pointer(path: &[String]) -> String {
        if path.is_empty() {
            return "#".to_string();
        }

        let escaped: Vec<String> = path
            .iter()
            .map(|segment| {
                // Escape ~ and / per RFC 6901
                segment.replace('~', "~0").replace('/', "~1")
            })
            .collect();

        format!("#/{}", escaped.join("/"))
    }

    /// Map IBM severity level to our level
    fn map_severity(ibm_severity: &str) -> String {
        match ibm_severity {
            "error" => "error",
            "warning" => "warning",
            "info" => "info",
            "hint" => "info",
            _ => "error",
        }
        .to_string()
    }
}

impl ValidatorAdapter for IbmOpenapiValidatorAdapter {
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError> {
        // Build command: lint-openapi -j openapi.yaml
        let mut cmd = Command::new(&self.binary_path);
        cmd.arg("-j")  // JSON output
            .arg(openapi_path);

        for arg in &self.extra_args {
            cmd.arg(arg);
        }

        let output = cmd.output()
            .map_err(|e| AdapterError::ExecutionFailed(
                format!("Failed to run {}: {}", self.binary_path, e)
            ))?;

        // Check if validator ran successfully
        if !output.status.success() {
            // IBM validator returns non-zero even for validation errors
            // We should still try to parse the output
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.is_empty() && !stderr.contains("error") {
                // If stderr has content but doesn't look like validation errors,
                // it might be a execution error
                return Err(AdapterError::ExecutionFailed(
                    format!("{} failed: {}", self.binary_path, stderr)
                ));
            }
        }

        // Parse JSON from stdout
        let stdout = String::from_utf8_lossy(&output.stdout);
        let ibm_output: IbmValidatorOutput = serde_json::from_str(&stdout)
            .map_err(|e| AdapterError::ParseError(
                format!("Failed to parse IBM validator JSON: {}", e)
            ))?;

        // Convert IBM violations to our ValidationError format
        let mut errors = Vec::new();

        // Determine if validation passed (no errors, warnings are OK)
        let error_count = ibm_output.error.results.len();

        // Process errors
        for violation in ibm_output.error.results {
            errors.push(ValidationError {
                rule_id: violation.rule.clone(),
                level: Self::map_severity("error"),
                json_pointer: Self::path_to_json_pointer(&violation.path),
                message: violation.message.clone(),
            });
        }

        // Process warnings
        for violation in ibm_output.warning.results {
            errors.push(ValidationError {
                rule_id: violation.rule.clone(),
                level: Self::map_severity("warning"),
                json_pointer: Self::path_to_json_pointer(&violation.path),
                message: violation.message.clone(),
            });
        }

        // Process info and hint (map to info level)
        for violation in ibm_output.info.results {
            errors.push(ValidationError {
                rule_id: violation.rule.clone(),
                level: Self::map_severity("info"),
                json_pointer: Self::path_to_json_pointer(&violation.path),
                message: violation.message.clone(),
            });
        }

        for violation in ibm_output.hint.results {
            errors.push(ValidationError {
                rule_id: violation.rule.clone(),
                level: Self::map_severity("hint"),
                json_pointer: Self::path_to_json_pointer(&violation.path),
                message: violation.message.clone(),
            });
        }

        // Determine if validation passed (no errors, warnings are OK)
        let passed = error_count == 0;

        Ok(ValidationResult { passed, errors })
    }

    fn name(&self) -> &str {
        "ibm-openapi-validator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_to_json_pointer() {
        // Simple path
        let path = vec![
            "paths".to_string(),
            "/users".to_string(),
            "get".to_string(),
            "summary".to_string(),
        ];
        let pointer = IbmOpenapiValidatorAdapter::path_to_json_pointer(&path);
        assert_eq!(pointer, "#/paths/~1users/get/summary");

        // Empty path
        let empty: Vec<String> = vec![];
        let pointer = IbmOpenapiValidatorAdapter::path_to_json_pointer(&empty);
        assert_eq!(pointer, "#");

        // Path with special characters
        let path = vec![
            "paths".to_string(),
            "/a/b".to_string(),
            "get".to_string(),
        ];
        let pointer = IbmOpenapiValidatorAdapter::path_to_json_pointer(&path);
        assert_eq!(pointer, "#/paths/~1a~1b/get");
    }

    #[test]
    fn test_map_severity() {
        assert_eq!(IbmOpenapiValidatorAdapter::map_severity("error"), "error");
        assert_eq!(IbmOpenapiValidatorAdapter::map_severity("warning"), "warning");
        assert_eq!(IbmOpenapiValidatorAdapter::map_severity("info"), "info");
        assert_eq!(IbmOpenapiValidatorAdapter::map_severity("hint"), "info");
        assert_eq!(IbmOpenapiValidatorAdapter::map_severity("unknown"), "error");
    }

    #[test]
    fn test_default_path() {
        let adapter = IbmOpenapiValidatorAdapter::default_path();
        assert_eq!(adapter.binary_path, "lint-openapi");
        assert!(adapter.extra_args.is_empty());
    }

    #[test]
    fn test_new_with_args() {
        let adapter = IbmOpenapiValidatorAdapter::new(
            "custom-lint-openapi".to_string(),
            vec!["--config".to_string(), "my-config.yaml".to_string()]
        );
        assert_eq!(adapter.binary_path, "custom-lint-openapi");
        assert_eq!(adapter.extra_args.len(), 2);
    }

    #[test]
    fn test_name() {
        let adapter = IbmOpenapiValidatorAdapter::default_path();
        assert_eq!(adapter.name(), "ibm-openapi-validator");
    }
}
