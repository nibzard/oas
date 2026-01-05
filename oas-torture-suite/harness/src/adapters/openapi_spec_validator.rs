//! openapi-spec-validator adapter (Python)

use std::path::Path;
use std::process::Command;
use super::ValidatorAdapter;
use super::validator::{ValidationResult, ValidationError, AdapterError};

/// Adapter for openapi-spec-validator (Python)
pub struct OpenapiSpecValidatorAdapter {
    /// Path to openapi-spec-validator binary
    binary_path: String,
    /// Additional args to pass to openapi-spec-validator
    extra_args: Vec<String>,
}

impl OpenapiSpecValidatorAdapter {
    /// Create a new openapi-spec-validator adapter
    ///
    /// # Arguments
    /// * `binary_path` - Path to openapi-spec-validator binary (default: "openapi-spec-validator")
    /// * `extra_args` - Additional CLI arguments to pass
    pub fn new(binary_path: String, extra_args: Vec<String>) -> Self {
        Self {
            binary_path,
            extra_args,
        }
    }

    /// Create adapter with default binary path
    pub fn default_path() -> Self {
        Self::new("openapi-spec-validator".to_string(), Vec::new())
    }

    /// Parse openapi-spec-validator output to ValidationResult
    ///
    /// openapi-spec-validator output format:
    /// - On success: no output
    /// - On error: prints errors to stdout/stderr with line/col info
    ///
    /// Example error output:
    ///   'openapi' is a required property
    ///   Failed validating 'required' in schema:
    ///       {'properties': {...}, 'required': ['openapi', 'info', 'paths'], ...}
    ///   On instance:
    ///       {}
    ///
    /// We extract the first line of each error block as the error message.
    fn parse_output(&self, stdout: &str, stderr: &str, exit_code: i32) -> Result<ValidationResult, AdapterError> {
        let output = if !stdout.is_empty() { stdout } else { stderr };

        // Parse error messages
        let errors = self.extract_errors(output, exit_code);

        Ok(ValidationResult {
            passed: errors.is_empty(),
            errors,
        })
    }

    /// Extract structured errors from openapi-spec-validator output
    fn extract_errors(&self, output: &str, exit_code: i32) -> Vec<ValidationError> {
        if exit_code == 0 {
            return Vec::new();
        }

        let mut errors = Vec::new();

        // Split output by double newlines (each error block)
        for block in output.split("\n\n") {
            let block = block.trim();
            if block.is_empty() {
                continue;
            }

            // Extract first line as message
            let lines: Vec<&str> = block.lines().collect();
            if lines.is_empty() {
                continue;
            }

            let message = lines[0].trim().to_string();

            // Try to extract more structured info
            // openapi-spec-validator doesn't provide rule IDs, so we use a generic one
            errors.push(ValidationError {
                rule_id: "SPEC_VALIDATION_ERROR".to_string(),
                level: "error".to_string(),
                json_pointer: "/".to_string(), // openapi-spec-validator doesn't provide JSON pointers
                message,
            });
        }

        // If we couldn't parse any errors from blocks but exit code is non-zero, add generic error
        if errors.is_empty() {
            errors.push(ValidationError {
                rule_id: "SPEC_VALIDATION_ERROR".to_string(),
                level: "error".to_string(),
                json_pointer: "/".to_string(),
                message: output.trim().to_string(),
            });
        }

        errors
    }
}

impl ValidatorAdapter for OpenapiSpecValidatorAdapter {
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError> {
        // Build command: openapi-spec-validator openapi.yaml
        let mut cmd = Command::new(&self.binary_path);
        cmd.arg(openapi_path);

        for arg in &self.extra_args {
            cmd.arg(arg);
        }

        let output = cmd.output()
            .map_err(|e| AdapterError::ExecutionFailed(
                format!("Failed to run {}: {}", self.binary_path, e)
            ))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        self.parse_output(&stdout, &stderr, output.status.code().unwrap_or(-1))
    }

    fn name(&self) -> &str {
        "openapi-spec-validator"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_success() {
        let adapter = OpenapiSpecValidatorAdapter::default_path();
        let result = adapter.parse_output("", "", 0).unwrap();
        assert!(result.passed);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_parse_error_with_message() {
        let adapter = OpenapiSpecValidatorAdapter::default_path();
        // openapi-spec-validator outputs error message followed by details
        // We only extract the first line of each error block
        let output = "'openapi' is a required property\n\nFailed validating";
        let result = adapter.parse_output(output, "", 1).unwrap();
        assert!(!result.passed);
        // This will create 2 errors because the split finds 2 blocks
        assert_eq!(result.errors.len(), 2);
        assert_eq!(result.errors[0].rule_id, "SPEC_VALIDATION_ERROR");
        assert!(result.errors[0].message.contains("'openapi' is a required property"));
    }

    #[test]
    fn test_extract_errors_from_multiple_blocks() {
        let adapter = OpenapiSpecValidatorAdapter::default_path();
        let output = "'openapi' is a required property\n\n'info' is a required property";
        let errors = adapter.extract_errors(output, 1);
        assert_eq!(errors.len(), 2);
        assert!(errors[0].message.contains("'openapi'"));
        assert!(errors[1].message.contains("'info'"));
    }

    #[test]
    fn test_adapter_name() {
        let adapter = OpenapiSpecValidatorAdapter::default_path();
        assert_eq!(adapter.name(), "openapi-spec-validator");
    }
}
