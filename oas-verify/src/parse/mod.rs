//! Parsing module - YAML/JSON to internal model

use serde_json::Value;
use thiserror::Error;

/// Parsed document node
pub type Node = Value;

/// Error type for this module
#[derive(Debug, Error)]
pub enum ParseError {
    #[error("YAML parsing error: {0}")]
    YamlError(String),

    #[error("JSON parsing error: {0}")]
    JsonError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Parse YAML string to JSON Value
pub fn yaml_to_json(yaml_str: &str) -> Result<Value, ParseError> {
    let yaml_value: serde_yaml::Value = serde_yaml::from_str(yaml_str)
        .map_err(|e| ParseError::YamlError(e.to_string()))?;

    // Convert YAML to JSON
    serde_json::to_value(&yaml_value)
        .map_err(|e| ParseError::JsonError(e.to_string()))
}

/// Parse JSON string to JSON Value
pub fn json_to_json(json_str: &str) -> Result<Value, ParseError> {
    serde_json::from_str(json_str)
        .map_err(|e| ParseError::JsonError(e.to_string()))
}

