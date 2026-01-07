//! Response generation for mock server
//!
//! Generates mock HTTP responses from OpenAPI specifications.
//! Supports static examples, example objects, and schema-based generation.

use serde_json::{json, Value};
use std::collections::HashMap;

/// Response generator for mock endpoints
#[derive(Debug, Clone)]
pub enum ResponseGenerator {
    /// Static JSON response
    Static { status: u16, body: Value },
    /// Example from spec
    Example { status: u16, example: Value },
    /// Schema-based generation
    SchemaBased { status: u16, schema: Value },
    /// Not found (404)
    NotFound,
    /// Method not allowed (405)
    MethodNotAllowed,
}

impl ResponseGenerator {
    /// Create a static response generator
    pub fn static_response(status: u16, body: Value) -> Self {
        Self::Static { status, body }
    }

    /// Create an example response generator
    pub fn example(status: u16, example: Value) -> Self {
        Self::Example { status, example }
    }

    /// Create a schema-based response generator
    pub fn schema_based(status: u16, schema: Value) -> Self {
        Self::SchemaBased { status, schema }
    }

    /// Generate the response body
    pub fn generate_body(&self) -> Value {
        match self {
            Self::Static { body, .. } => body.clone(),
            Self::Example { example, .. } => example.clone(),
            Self::SchemaBased { schema, .. } => generate_example_from_schema(schema),
            Self::NotFound => json!({ "error": "Not found" }),
            Self::MethodNotAllowed => json!({ "error": "Method not allowed" }),
        }
    }

    /// Get the HTTP status code
    pub fn status(&self) -> u16 {
        match self {
            Self::Static { status, .. } => *status,
            Self::Example { status, .. } => *status,
            Self::SchemaBased { status, .. } => *status,
            Self::NotFound => 404,
            Self::MethodNotAllowed => 405,
        }
    }

    /// Get the content-type header
    pub fn content_type(&self) -> &'static str {
        "application/json"
    }
}

/// Generate an example value from a JSON Schema
///
/// This is a simple implementation that handles common schema types.
/// A production version would handle more complex schemas including
/// nested objects, arrays with items, oneOf, anyOf, allOf, etc.
pub fn generate_example_from_schema(schema: &Value) -> Value {
    match schema {
        // Boolean schema
        Value::Bool(b) => Value::Bool(*b),
        // String schema with type
        Value::Object(map) => {
            let type_ = map.get("type").and_then(|v| v.as_str());

            match type_ {
                Some("string") => {
                    // Check for enum
                    if let Some(enum_vals) = map.get("enum").and_then(|v| v.as_array()) {
                        if let Some(first) = enum_vals.first() {
                            return first.clone();
                        }
                    }
                    // Check for format
                    if let Some(format) = map.get("format").and_then(|v| v.as_str()) {
                        match format {
                            "email" => Value::String("user@example.com".to_string()),
                            "uri" | "url" => Value::String("https://example.com".to_string()),
                            "uuid" => Value::String("550e8400-e29b-41d4-a716-446655440000".to_string()),
                            "date" => Value::String("2024-01-01".to_string()),
                            "date-time" => Value::String("2024-01-01T00:00:00Z".to_string()),
                            "byte" => Value::String("VGhpcyBpcyBhIGJhc2U2NCBzdHJpbmc=".to_string()),
                            _ => Value::String("string".to_string()),
                        }
                    } else {
                        // Check for default
                        if let Some(default) = map.get("default") {
                            return default.clone();
                        }
                        // Check for example
                        if let Some(example) = map.get("example") {
                            return example.clone();
                        }
                        Value::String("string".to_string())
                    }
                }
                Some("number") | Some("float") | Some("double") => {
                    if let Some(default) = map.get("default") {
                        return default.clone();
                    }
                    if let Some(example) = map.get("example") {
                        return example.clone();
                    }
                    // Check for minimum/maximum
                    let min = map.get("minimum").and_then(|v| v.as_f64());
                    let max = map.get("maximum").and_then(|v| v.as_f64());
                    match (min, max) {
                        (Some(m), Some(_)) => Value::from(m),
                        (Some(m), None) => Value::from(m),
                        (None, Some(_)) => Value::from(0.0),
                        (None, None) => Value::from(0.0),
                    }
                }
                Some("integer") | Some("int32") | Some("int64") => {
                    if let Some(default) = map.get("default") {
                        return default.clone();
                    }
                    if let Some(example) = map.get("example") {
                        return example.clone();
                    }
                    Value::from(0)
                }
                Some("boolean") => {
                    if let Some(default) = map.get("default") {
                        return default.clone();
                    }
                    if let Some(example) = map.get("example") {
                        return example.clone();
                    }
                    Value::Bool(false)
                }
                Some("array") => {
                    if let Some(items) = map.get("items") {
                        let item_example = generate_example_from_schema(items);
                        Value::Array(vec![item_example])
                    } else {
                        Value::Array(vec![])
                    }
                }
                Some("object") => {
                    if let Some(props) = map.get("properties").and_then(|v| v.as_object()) {
                        let mut obj = serde_json::Map::new();
                        for (key, prop_schema) in props {
                            let value = generate_example_from_schema(prop_schema);
                            obj.insert(key.clone(), value);
                        }
                        Value::Object(obj)
                    } else {
                        Value::Object(serde_json::Map::new())
                    }
                }
                // Null type
                Some("null") => Value::Null,
                // No type specified - could be anything
                None => {
                    // Check for default
                    if let Some(default) = map.get("default") {
                        return default.clone();
                    }
                    // Check for example
                    if let Some(example) = map.get("example") {
                        return example.clone();
                    }
                    Value::Null
                }
                _ => Value::Null,
            }
        }
        // Array schema
        Value::Array(items) => {
            if let Some(first) = items.first() {
                vec![generate_example_from_schema(first)].into()
            } else {
                Value::Array(vec![])
            }
        }
        // Other values
        _ => Value::Null,
    }
}

/// Extract responses from an OpenAPI operation
pub fn extract_responses(operation: &Value) -> HashMap<String, ResponseInfo> {
    let mut responses = HashMap::new();

    if let Some(resp_obj) = operation.get("responses").and_then(|v| v.as_object()) {
        for (status_code, response) in resp_obj {
            // Get the first content type (usually application/json)
            let content = response.get("content");
            let content_type = content
                .and_then(|c| c.as_object())
                .and_then(|c| c.keys().next())
                .map(|s| s.clone());

            // Try to find an example
            let example = content
                .and_then(|c| c.as_object())
                .and_then(|c| c.values().next())
                .and_then(|media| {
                    // Check for example
                    if let Some(ex) = media.get("example") {
                        return Some(ex.clone());
                    }
                    // Check for examples (pick the first one)
                    if let Some(exs) = media.get("examples").and_then(|e| e.as_object()) {
                        if let Some((_, ex)) = exs.iter().next() {
                            if let Some(val) = ex.get("value") {
                                return Some(val.clone());
                            }
                        }
                    }
                    None
                });

            // Get schema for schema-based generation
            let schema = content
                .and_then(|c| c.as_object())
                .and_then(|c| c.values().next())
                .and_then(|media| media.get("schema").cloned());

            // Parse status code
            let status = match status_code.as_str() {
                "default" | "1XX" => 200,
                "2XX" => 200,
                "3XX" => 300,
                "4XX" => 400,
                "5XX" => 500,
                s => s.parse().unwrap_or(200),
            };

            responses.insert(status_code.clone(), ResponseInfo {
                status,
                content_type,
                example,
                schema,
            });
        }
    }

    responses
}

/// Information about a response from the OpenAPI spec
#[derive(Debug, Clone)]
pub struct ResponseInfo {
    /// HTTP status code
    pub status: u16,
    /// Content type (e.g., "application/json")
    pub content_type: Option<String>,
    /// Example value from the spec
    pub example: Option<Value>,
    /// JSON Schema for generating responses
    pub schema: Option<Value>,
}

impl ResponseInfo {
    /// Create a response generator from this response info
    pub fn to_generator(&self, strategy: super::ResponseStrategy) -> super::ResponseGenerator {
        match strategy {
            super::ResponseStrategy::ExampleOnly => {
                if let Some(example) = &self.example {
                    super::ResponseGenerator::example(self.status, example.clone())
                } else {
                    // No example available - return empty response
                    super::ResponseGenerator::static_response(self.status, Value::Object(serde_json::Map::new()))
                }
            }
            super::ResponseStrategy::SchemaOnly => {
                if let Some(schema) = &self.schema {
                    super::ResponseGenerator::schema_based(self.status, schema.clone())
                } else {
                    super::ResponseGenerator::static_response(self.status, Value::Object(serde_json::Map::new()))
                }
            }
            super::ResponseStrategy::ExampleFirst => {
                if let Some(example) = &self.example {
                    super::ResponseGenerator::example(self.status, example.clone())
                } else if let Some(schema) = &self.schema {
                    super::ResponseGenerator::schema_based(self.status, schema.clone())
                } else {
                    super::ResponseGenerator::static_response(self.status, Value::Object(serde_json::Map::new()))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_string_example() {
        let schema = json!({"type": "string"});
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::String("string".to_string()));
    }

    #[test]
    fn test_generate_number_example() {
        let schema = json!({"type": "number"});
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::from(0.0));
    }

    #[test]
    fn test_generate_integer_example() {
        let schema = json!({"type": "integer"});
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::from(0));
    }

    #[test]
    fn test_generate_boolean_example() {
        let schema = json!({"type": "boolean"});
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::Bool(false));
    }

    #[test]
    fn test_generate_array_example() {
        let schema = json!({
            "type": "array",
            "items": {"type": "string"}
        });
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, json!(["string"]));
    }

    #[test]
    fn test_generate_object_example() {
        let schema = json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "age": {"type": "integer"}
            }
        });
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, json!({"name": "string", "age": 0}));
    }

    #[test]
    fn test_generate_enum_example() {
        let schema = json!({
            "type": "string",
            "enum": ["active", "inactive", "pending"]
        });
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::String("active".to_string()));
    }

    #[test]
    fn test_format_email() {
        let schema = json!({"type": "string", "format": "email"});
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::String("user@example.com".to_string()));
    }

    #[test]
    fn test_format_uuid() {
        let schema = json!({"type": "string", "format": "uuid"});
        let example = generate_example_from_schema(&schema);
        assert_eq!(example, Value::String("550e8400-e29b-41d4-a716-446655440000".to_string()));
    }

    #[test]
    fn test_response_generator_status() {
        let gen = ResponseGenerator::static_response(201, json!({"id": 1}));
        assert_eq!(gen.status(), 201);
        assert_eq!(gen.content_type(), "application/json");
        assert_eq!(gen.generate_body(), json!({"id": 1}));
    }

    #[test]
    fn test_extract_responses_with_example() {
        let operation = json!({
            "responses": {
                "200": {
                    "content": {
                        "application/json": {
                            "example": {"message": "Hello"}
                        }
                    }
                }
            }
        });

        let responses = extract_responses(&operation);
        assert!(responses.contains_key("200"));
        let resp = &responses["200"];
        assert_eq!(resp.status, 200);
        assert_eq!(resp.content_type, Some("application/json".to_string()));
        assert_eq!(resp.example, Some(json!({"message": "Hello"})));
    }
}
