//! Redocly CLI adapter

use std::path::Path;
use std::process::Command;
use serde::Deserialize;
use super::ValidatorAdapter;
use super::validator::{ValidationResult, ValidationError, AdapterError};

/// Redocly CLI JSON output structure
#[derive(Debug, Deserialize)]
struct RedoclyOutput {
    #[serde(default)]
    totals: RedoclyTotals,
    #[serde(default)]
    problems: Vec<RedoclyProblem>,
}

/// Summary statistics from Redocly
#[derive(Debug, Deserialize, Default)]
struct RedoclyTotals {
    #[serde(default)]
    errors: u32,
    #[serde(default)]
    warnings: u32,
    #[serde(default)]
    ignored: u32,
}

/// A single problem from Redocly CLI
#[derive(Debug, Deserialize)]
struct RedoclyProblem {
    #[serde(rename = "ruleId")]
    rule_id: String,
    severity: String,
    message: String,
    #[serde(default)]
    suggest: Vec<String>,
    location: Vec<RedoclyLocation>,
}

/// Location information for a problem
#[derive(Debug, Deserialize)]
struct RedoclyLocation {
    source: RedoclySource,
    pointer: String,
}

/// Source file reference
#[derive(Debug, Deserialize)]
struct RedoclySource {
    #[serde(rename = "ref")]
    ref_path: String,
}

/// Adapter for Redocly CLI
pub struct RedoclyAdapter {
    /// Path to redocly binary
    binary_path: String,
    /// Additional args to pass to the validator
    extra_args: Vec<String>,
}

impl RedoclyAdapter {
    /// Create a new Redocly adapter
    ///
    /// # Arguments
    /// * `binary_path` - Path to redocly binary (default: "redocly")
    /// * `extra_args` - Additional CLI arguments to pass
    pub fn new(binary_path: String, extra_args: Vec<String>) -> Self {
        Self {
            binary_path,
            extra_args,
        }
    }

    /// Create adapter with default binary path
    pub fn default_path() -> Self {
        Self::new("redocly".to_string(), Vec::new())
    }

    /// Map Redocly severity level to our level
    fn map_severity(redocly_severity: &str) -> String {
        match redocly_severity {
            "error" => "error",
            "warn" | "warning" => "warning",
            "info" => "info",
            _ => "error",
        }
        .to_string()
    }
}

impl ValidatorAdapter for RedoclyAdapter {
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError> {
        // Build command: redocly lint openapi.yaml --format json
        let mut cmd = Command::new(&self.binary_path);
        cmd.arg("lint")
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

        // Check if validator ran successfully
        if !output.status.success() {
            // Redocly returns non-zero even for validation errors
            // We should still try to parse the output
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.is_empty() && !stderr.contains("error") && !stderr.contains("failed") {
                // If stderr has content but doesn't look like validation errors,
                // it might be a execution error
                return Err(AdapterError::ExecutionFailed(
                    format!("{} failed: {}", self.binary_path, stderr)
                ));
            }
        }

        // Parse JSON from stdout
        let stdout = String::from_utf8_lossy(&output.stdout);
        let redocly_output: RedoclyOutput = serde_json::from_str(&stdout)
            .map_err(|e| AdapterError::ParseError(
                format!("Failed to parse Redocly JSON: {}", e)
            ))?;

        // Convert Redocly problems to our ValidationError format
        let mut errors = Vec::new();

        for problem in redocly_output.problems {
            // Extract the first location's pointer (Redocly may have multiple locations)
            let json_pointer = problem
                .location
                .first()
                .map(|loc| loc.pointer.clone())
                .unwrap_or_else(|| "#".to_string());

            errors.push(ValidationError {
                rule_id: problem.rule_id.clone(),
                level: Self::map_severity(&problem.severity),
                json_pointer,
                message: problem.message.clone(),
            });
        }

        // Determine if validation passed (no errors, warnings are OK)
        let passed = redocly_output.totals.errors == 0;

        Ok(ValidationResult { passed, errors })
    }

    fn name(&self) -> &str {
        "redocly"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_severity() {
        assert_eq!(RedoclyAdapter::map_severity("error"), "error");
        assert_eq!(RedoclyAdapter::map_severity("warn"), "warning");
        assert_eq!(RedoclyAdapter::map_severity("warning"), "warning");
        assert_eq!(RedoclyAdapter::map_severity("info"), "info");
        assert_eq!(RedoclyAdapter::map_severity("unknown"), "error");
    }

    #[test]
    fn test_default_path() {
        let adapter = RedoclyAdapter::default_path();
        assert_eq!(adapter.binary_path, "redocly");
        assert!(adapter.extra_args.is_empty());
    }

    #[test]
    fn test_new_with_args() {
        let adapter = RedoclyAdapter::new(
            "custom-redocly".to_string(),
            vec!["--config".to_string(), "my-config.yaml".to_string()]
        );
        assert_eq!(adapter.binary_path, "custom-redocly");
        assert_eq!(adapter.extra_args.len(), 2);
    }

    #[test]
    fn test_name() {
        let adapter = RedoclyAdapter::default_path();
        assert_eq!(adapter.name(), "redocly");
    }

    #[test]
    fn test_redocly_output_parsing() {
        let json = r##"{
            "totals": {
                "errors": 1,
                "warnings": 2,
                "ignored": 0
            },
            "version": "1.7.0",
            "problems": [
                {
                    "ruleId": "spec",
                    "severity": "error",
                    "message": "Property 'operationIds' is not expected here.",
                    "suggest": ["operationId"],
                    "location": [
                        {
                            "source": {"ref": "openapi.yaml"},
                            "pointer": "#/paths/~1users/get/operationIds"
                        }
                    ]
                },
                {
                    "ruleId": "operation-operationId",
                    "severity": "warn",
                    "message": "Operation object should contain 'operationId' field.",
                    "suggest": [],
                    "location": [
                        {
                            "source": {"ref": "openapi.yaml"},
                            "pointer": "#/paths/~1users/get"
                        }
                    ]
                }
            ]
        }"##;

        let output: RedoclyOutput = serde_json::from_str(json).unwrap();
        assert_eq!(output.totals.errors, 1);
        assert_eq!(output.totals.warnings, 2);
        assert_eq!(output.problems.len(), 2);

        // Check first problem
        let problem1 = &output.problems[0];
        assert_eq!(problem1.rule_id, "spec");
        assert_eq!(problem1.severity, "error");
        assert_eq!(problem1.message, "Property 'operationIds' is not expected here.");
        assert_eq!(problem1.location.len(), 1);
        assert_eq!(problem1.location[0].pointer, "#/paths/~1users/get/operationIds");

        // Check second problem
        let problem2 = &output.problems[1];
        assert_eq!(problem2.rule_id, "operation-operationId");
        assert_eq!(problem2.severity, "warn");
    }
}
