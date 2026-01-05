//! Rule engine module

use serde_json::Value as JsonValue;

/// Validation issue (error, warning, or info)
#[derive(Debug, Clone, serde::Serialize)]
pub struct ValidationIssue {
    pub rule_id: String,
    pub level: Severity,
    pub json_pointer: String,
    pub message: String,
}

/// Severity level
#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Error,
    Warn,
    Info,
}
