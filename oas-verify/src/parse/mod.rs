//! Parsing module - YAML/JSON to internal model

use serde_json::Value;
use std::path::Path;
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

    #[error("Unknown file format: {0}")]
    UnknownFormat(String),
}

/// Detect file format from extension
pub fn detect_format(path: &Path) -> Result<Format, ParseError> {
    let extension = path.extension()
        .and_then(|e| e.to_str())
        .ok_or_else(|| ParseError::UnknownFormat(path.display().to_string()))?;

    match extension.to_lowercase().as_str() {
        "yaml" | "yml" => Ok(Format::Yaml),
        "json" => Ok(Format::Json),
        _ => Err(ParseError::UnknownFormat(path.display().to_string())),
    }
}

/// File format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Yaml,
    Json,
}

/// Load and parse a file (YAML or JSON) based on its extension
pub fn load_file(path: &Path) -> Result<Value, ParseError> {
    let content = std::fs::read_to_string(path)?;

    match detect_format(path)? {
        Format::Yaml => yaml_to_json(&content),
        Format::Json => json_to_json(&content),
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_yaml_to_json_simple() {
        let yaml = r#"
name: "test"
count: 42
items:
  - one
  - two
"#;
        let result = yaml_to_json(yaml).unwrap();
        assert_eq!(result["name"], "test");
        assert_eq!(result["count"], 42);
        assert_eq!(result["items"][0], "one");
    }

    #[test]
    fn test_json_to_json_simple() {
        let json = r#"{"name": "test", "count": 42}"#;
        let result = json_to_json(json).unwrap();
        assert_eq!(result["name"], "test");
        assert_eq!(result["count"], 42);
    }

    #[test]
    fn test_detect_format_yaml() {
        assert_eq!(detect_format(Path::new("test.yaml")).unwrap(), Format::Yaml);
        assert_eq!(detect_format(Path::new("test.yml")).unwrap(), Format::Yaml);
        assert_eq!(detect_format(Path::new("test.YAML")).unwrap(), Format::Yaml);
    }

    #[test]
    fn test_detect_format_json() {
        assert_eq!(detect_format(Path::new("test.json")).unwrap(), Format::Json);
        assert_eq!(detect_format(Path::new("test.JSON")).unwrap(), Format::Json);
    }

    #[test]
    fn test_detect_format_unknown() {
        assert!(detect_format(Path::new("test.txt")).is_err());
        assert!(detect_format(Path::new("test")).is_err());
    }

    #[test]
    fn test_load_file_yaml() {
        let temp_file = NamedTempFile::with_suffix(".yaml").unwrap();
        let path = temp_file.path();
        std::fs::write(path, "name: \"test\"\ncount: 42").unwrap();

        let result = load_file(path).unwrap();
        assert_eq!(result["name"], "test");
        assert_eq!(result["count"], 42);
    }

    #[test]
    fn test_load_file_json() {
        let temp_file = NamedTempFile::with_suffix(".json").unwrap();
        let path = temp_file.path();
        std::fs::write(path, r#"{"name": "test", "count": 42}"#).unwrap();

        let result = load_file(path).unwrap();
        assert_eq!(result["name"], "test");
        assert_eq!(result["count"], 42);
    }
}

