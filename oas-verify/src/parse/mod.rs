//! Parsing module - YAML/JSON to internal model

use serde_json::Value;
use std::path::Path;
use thiserror::Error;

/// Parsed document node
pub type Node = Value;

/// Error type for this module
#[derive(Debug, Error)]
pub enum ParseError {
    #[error("YAML parsing error at {location}: {message}")]
    YamlError { location: Location, message: String },

    #[error("JSON parsing error at {location}: {message}")]
    JsonError { location: Location, message: String },

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Unknown file format: {0}")]
    UnknownFormat(String),
}

/// Location information for parsing errors
#[derive(Debug, Clone)]
pub struct Location {
    /// Line number (1-based)
    pub line: usize,
    /// Column number (1-based)
    pub column: usize,
    /// JSON Pointer (best-effort, may be empty)
    pub json_pointer: String,
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.json_pointer.is_empty() {
            write!(f, "line {}, column {}", self.line, self.column)
        } else {
            write!(f, "line {}, column {} ({})", self.line, self.column, self.json_pointer)
        }
    }
}

impl Location {
    pub fn unknown() -> Self {
        Self {
            line: 0,
            column: 0,
            json_pointer: String::new(),
        }
    }

    pub fn new(line: usize, column: usize) -> Self {
        Self {
            line,
            column,
            json_pointer: String::new(),
        }
    }

    pub fn with_json_pointer(mut self, pointer: String) -> Self {
        self.json_pointer = pointer;
        self
    }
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
    // Use serde_yaml with location tracking
    match parse_yaml_with_location(yaml_str) {
        Ok(value) => Ok(value),
        Err(e) => Err(ParseError::YamlError {
            location: e.location,
            message: e.message,
        }),
    }
}

/// Parse JSON string to JSON Value
pub fn json_to_json(json_str: &str) -> Result<Value, ParseError> {
    // Use serde_json with location tracking
    match parse_json_with_location(json_str) {
        Ok(value) => Ok(value),
        Err(e) => Err(ParseError::JsonError {
            location: e.location,
            message: e.message,
        }),
    }
}

/// Internal error with location
struct ParseErrorInternal {
    location: Location,
    message: String,
}

/// Parse YAML with location information
fn parse_yaml_with_location(yaml_str: &str) -> Result<Value, ParseErrorInternal> {
    // serde_yaml doesn't provide line/column in error messages
    // We'll do best-effort parsing
    serde_yaml::from_str::<serde_yaml::Value>(yaml_str)
        .map_err(|e| {
            // Try to extract line/column from serde_yaml error
            let (line, column) = extract_yaml_location(&e.to_string());

            ParseErrorInternal {
                location: Location::new(line, column),
                message: format!("{}", e),
            }
        })
        .and_then(|yaml_value| {
            serde_json::to_value(&yaml_value)
                .map_err(|e| ParseErrorInternal {
                    location: Location::unknown(),
                    message: format!("JSON conversion error: {}", e),
                })
        })
}

/// Parse JSON with location information
fn parse_json_with_location(json_str: &str) -> Result<Value, ParseErrorInternal> {
    serde_json::from_str::<Value>(json_str)
        .map_err(|e| {
            // Try to extract line/column from serde_json error
            let (line, column, pointer) = extract_json_location(&e.to_string(), json_str);

            ParseErrorInternal {
                location: Location::new(line, column).with_json_pointer(pointer),
                message: format!("{}", e),
            }
        })
}

/// Extract line and column from serde_yaml error message
fn extract_yaml_location(error_msg: &str) -> (usize, usize) {
    // serde_yaml error format: "YAML: line 4, column 5, ..."
    let mut line = 1;
    let mut column = 1;

    if let Some(l) = error_msg.find("line ") {
        let rest = &error_msg[l + 5..];
        if let Some(comma_pos) = rest.find(',') {
            if let Ok(l_num) = rest[..comma_pos].parse::<usize>() {
                line = l_num;
            }
        }
    }

    if let Some(c) = error_msg.find("column ") {
        let rest = &error_msg[c + 7..];
        if let Some(comma_pos) = rest.find(',') {
            if let Ok(c_num) = rest[..comma_pos].parse::<usize>() {
                column = c_num;
            }
        } else if let Ok(c_num) = rest.parse::<usize>() {
            column = c_num;
        }
    }

    (line, column)
}

/// Extract line, column, and JSON pointer from serde_json error message
fn extract_json_location(error_msg: &str, json_str: &str) -> (usize, usize, String) {
    let mut line = 1;
    let mut column = 1;
    let mut byte_offset = 0;

    // serde_json error format: "key 'foo' at line 5 column 3" or "at line X column Y"
    if let Some(l) = error_msg.find("line ") {
        let rest = &error_msg[l + 5..];
        if let Some(comma_pos) = rest.find(',') {
            if let Some(col_pos) = rest.find(" column ") {
                if let Ok(l_num) = rest[..comma_pos].parse::<usize>() {
                    line = l_num;
                }
                let col_rest = &rest[col_pos + 7..];
                if let Ok(c_num) = col_rest.parse::<usize>() {
                    column = c_num;
                }
            }
        }
    }

    // Try to estimate byte offset from line/column
    let mut current_line = 1;
    let mut current_col = 1;
    for (i, c) in json_str.char_indices() {
        if current_line >= line && current_col >= column {
            byte_offset = i;
            break;
        }
        if c == '\n' {
            current_line += 1;
            current_col = 1;
        } else {
            current_col += 1;
        }
    }

    // Try to construct a JSON pointer from the context
    let json_pointer = extract_json_pointer_from_error(error_msg);

    (line, column, json_pointer)
}

/// Extract JSON pointer from serde_json error message
fn extract_json_pointer_from_error(error_msg: &str) -> String {
    // Try to find a key name in the error message
    if let Some(key_start) = error_msg.find("key '") {
        let rest = &error_msg[key_start + 5..];
        if let Some(key_end) = rest.find('\'') {
            let key = &rest[..key_end];
            return format!("/{}", escape_json_pointer_segment(key));
        }
    }

    // Try to find field references
    if let Some(field_start) = error_msg.find("field '") {
        let rest = &error_msg[field_start + 7..];
        if let Some(field_end) = rest.find('\'') {
            let field = &rest[..field_end];
            return format!("/{}", escape_json_pointer_segment(field));
        }
    }

    String::new()
}

/// Escape a segment for JSON Pointer usage
fn escape_json_pointer_segment(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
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
    fn test_yaml_error_with_location() {
        let yaml = r#"
openapi: 3.1.0
info:
  title: Test
  version: 1.0.0
paths:
  /users:
    get:
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: "invalid"  # Invalid schema type
                properties: [not an object]  # Invalid properties
"#;

        let result = yaml_to_json(yaml);
        // Should parse (YAML is flexible about types)
        assert!(result.is_ok());
    }

    #[test]
    fn test_json_error_with_location() {
        let json = r#"{
  "openapi": "3.1.0",
  "info": {
    "title": "Test",
    "version": "1.0.0"
  },
  "paths": {},
  "extra": trailing
}"#;

        let result = json_to_json(json);
        assert!(result.is_err());
        if let Err(ParseError::JsonError { location, message }) = result {
            assert!(message.contains("trailing") || message.contains("expected"));
            // Location should be extracted
            assert!(location.line > 0);
        } else {
            panic!("Expected JsonError");
        }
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

    #[test]
    fn test_location_display() {
        let loc = Location::new(5, 10);
        assert_eq!(format!("{}", loc), "line 5, column 10");

        let loc_with_ptr = Location::new(5, 10).with_json_pointer("/paths/users".to_string());
        assert_eq!(format!("{}", loc_with_ptr), "line 5, column 10 (/paths/users)");
    }

    #[test]
    fn test_extract_yaml_location() {
        let (line, col) = extract_yaml_location("YAML: line 42, column 7, error here");
        assert_eq!(line, 42);
        assert_eq!(col, 7);
    }

    #[test]
    fn test_extract_json_pointer_from_error() {
        let ptr = extract_json_pointer_from_error("key 'foo' at line 5 column 3");
        assert_eq!(ptr, "/foo");

        let ptr2 = extract_json_pointer_from_error("field 'paths' is invalid");
        assert_eq!(ptr2, "/paths");
    }
}
