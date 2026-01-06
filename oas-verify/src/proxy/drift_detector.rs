//! Schema drift detection for response field analysis
//!
//! Detects when actual API responses deviate from OpenAPI specifications:
//! - Type mismatches (e.g., spec says `string` but response returns `number`)
//! - Missing required fields in responses
//! - Extra undefined fields not present in spec schema

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

/// Schema drift report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftReport {
    /// Report generation timestamp
    #[serde(rename = "generatedAt")]
    pub generated_at: String,
    /// Total number of responses analyzed
    pub total_responses: u64,
    /// Number of responses with detected drift
    pub drifted_responses: u64,
    /// Per-operation drift details
    pub operations: Vec<OperationDrift>,
}

/// Drift detected for a single operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationDrift {
    /// Operation ID from spec
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// HTTP method
    pub method: String,
    /// Path template
    pub path: String,
    /// Number of times this operation was called
    pub call_count: u64,
    /// Number of calls with detected drift
    pub drift_count: u64,
    /// Type mismatches detected
    pub type_mismatches: Vec<TypeMismatch>,
    /// Missing required fields detected
    pub missing_fields: Vec<MissingField>,
    /// Extra undefined fields detected
    pub extra_fields: Vec<ExtraField>,
}

/// Type mismatch between spec and actual response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeMismatch {
    /// JSON path to the field (e.g., "/response/body/data/id")
    pub path: String,
    /// Expected type from spec
    pub expected_type: String,
    /// Actual type observed in response
    pub actual_type: String,
    /// Number of times this mismatch was observed
    pub count: u64,
    /// Sample of the violating value
    pub sample: Option<serde_json::Value>,
}

/// Missing required field in response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissingField {
    /// JSON path to the missing field
    pub path: String,
    /// Field name
    pub field_name: String,
    /// Number of times this field was missing
    pub count: u64,
}

/// Extra undefined field in response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraField {
    /// JSON path to the extra field
    pub path: String,
    /// Field name
    pub field_name: String,
    /// Number of times this extra field appeared
    pub count: u64,
    /// Sample of the extra value
    pub sample: Option<serde_json::Value>,
}

/// Result of analyzing a value for drift
#[derive(Debug)]
struct DriftAnalysisResult {
    /// Type mismatches: (path, (expected_type, actual_type, sample))
    type_mismatches: Vec<(String, (String, String, serde_json::Value))>,
    /// Missing required fields: (path, field_name)
    missing_fields: Vec<(String, String)>,
    /// Extra undefined fields: (path, field_name, sample)
    extra_fields: Vec<(String, String, serde_json::Value)>,
}

/// Schema drift detector
#[derive(Debug, Clone)]
pub struct DriftDetector {
    /// Internal detector state
    state: Arc<RwLock<DetectorState>>,
    /// Maximum samples to keep per violation
    max_samples: usize,
}

/// Internal detector state
#[derive(Debug)]
struct DetectorState {
    /// Total response count
    total_responses: u64,
    /// Operation drift data keyed by operation ID
    operations: HashMap<String, OperationDriftState>,
}

/// Internal operation drift state
#[derive(Debug)]
struct OperationDriftState {
    operation_id: String,
    method: String,
    path: String,
    call_count: u64,
    drift_count: u64,
    /// Type mismatches by JSON path
    type_mismatches: HashMap<String, TypeMismatchState>,
    /// Missing fields by JSON path
    missing_fields: HashMap<String, MissingFieldState>,
    /// Extra fields by JSON path
    extra_fields: HashMap<String, ExtraFieldState>,
}

/// Internal type mismatch state
#[derive(Debug)]
struct TypeMismatchState {
    path: String,
    expected_type: String,
    actual_type: String,
    count: u64,
    samples: Vec<serde_json::Value>,
}

/// Internal missing field state
#[derive(Debug)]
struct MissingFieldState {
    path: String,
    field_name: String,
    count: u64,
}

/// Internal extra field state
#[derive(Debug)]
struct ExtraFieldState {
    path: String,
    field_name: String,
    count: u64,
    samples: Vec<serde_json::Value>,
}

impl DriftDetector {
    /// Create a new drift detector
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(DetectorState {
                total_responses: 0,
                operations: HashMap::new(),
            })),
            max_samples: 10,
        }
    }

    /// Analyze a response against its schema for drift
    ///
    /// # Arguments
    /// * `operation_id` - Operation ID from spec
    /// * `method` - HTTP method
    /// * `path` - Path template
    /// * `status_code` - Response status code
    /// * `response_schema` - Schema from the OpenAPI spec for this response
    /// * `response_body` - Actual response body JSON
    pub fn analyze_response(
        &self,
        operation_id: &str,
        method: &str,
        path: &str,
        _status_code: u16,
        response_schema: Option<&Value>,
        response_body: Option<&Value>,
    ) {
        let mut state = self.state.write().unwrap();
        state.total_responses += 1;

        let op_state = state.operations.entry(operation_id.to_string()).or_insert_with(|| {
            OperationDriftState {
                operation_id: operation_id.to_string(),
                method: method.to_string(),
                path: path.to_string(),
                call_count: 0,
                drift_count: 0,
                type_mismatches: HashMap::new(),
                missing_fields: HashMap::new(),
                extra_fields: HashMap::new(),
            }
        });

        op_state.call_count += 1;
        let mut has_drift = false;

        // Only analyze if we have both schema and body
        if let (Some(schema), Some(body)) = (response_schema, response_body) {
            // Analyze for drift
            let drift_result = self.analyze_value_for_drift(
                body,
                schema,
                "/response/body".to_string(),
                &mut HashSet::new(),
            );

            // Record type mismatches
            for (path, (expected_type, actual_type, sample)) in drift_result.type_mismatches {
                has_drift = true;
                let mismatch = op_state.type_mismatches
                    .entry(path.clone())
                    .or_insert_with(|| TypeMismatchState {
                        path,
                        expected_type,
                        actual_type,
                        count: 0,
                        samples: Vec::new(),
                    });
                mismatch.count += 1;
                if mismatch.samples.len() < self.max_samples {
                    mismatch.samples.push(sample);
                }
            }

            // Record missing fields
            for (path, field_name) in drift_result.missing_fields {
                has_drift = true;
                let missing = op_state.missing_fields
                    .entry(path.clone())
                    .or_insert_with(|| MissingFieldState {
                        path,
                        field_name,
                        count: 0,
                    });
                missing.count += 1;
            }

            // Record extra fields
            for (path, field_name, sample) in drift_result.extra_fields {
                has_drift = true;
                let extra = op_state.extra_fields
                    .entry(path.clone())
                    .or_insert_with(|| ExtraFieldState {
                        path,
                        field_name,
                        count: 0,
                        samples: Vec::new(),
                    });
                extra.count += 1;
                if extra.samples.len() < self.max_samples {
                    extra.samples.push(sample);
                }
            }
        }

        if has_drift {
            op_state.drift_count += 1;
        }
    }

    /// Analyze a value for schema drift
    fn analyze_value_for_drift(
        &self,
        value: &Value,
        schema: &Value,
        path: String,
        visited: &mut HashSet<String>,
    ) -> DriftAnalysisResult {
        // Prevent infinite recursion for circular refs
        if !visited.insert(path.clone()) {
            return DriftAnalysisResult {
                type_mismatches: Vec::new(),
                missing_fields: Vec::new(),
                extra_fields: Vec::new(),
            };
        }

        let mut result = DriftAnalysisResult {
            type_mismatches: Vec::new(),
            missing_fields: Vec::new(),
            extra_fields: Vec::new(),
        };

        // Handle schema references (simplified - full $ref resolution would go here)
        let effective_schema = if let Some(_ref) = schema.get("$ref") {
            // For now, we'll skip $ref resolution in drift detection
            // A full implementation would resolve the reference
            schema
        } else {
            schema
        };

        // Get expected type from schema
        let expected_type = effective_schema.get("type").and_then(|v| v.as_str());

        match value {
            Value::Null => {
                // Check if null is allowed
                if let Some(type_val) = expected_type {
                    if type_val != "null" {
                        // Check if nullable is true (OAS 3.0) or if null is in type array (OAS 3.1)
                        let nullable = effective_schema.get("nullable")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);

                        let is_null_in_type = if let Some(type_arr) = effective_schema.get("type").and_then(|v| v.as_array()) {
                            type_arr.iter().any(|t| t.as_str() == Some("null"))
                        } else {
                            false
                        };

                        if !nullable && !is_null_in_type {
                            result.type_mismatches.push((
                                path.clone(),
                                (expected_type.unwrap_or("unknown").to_string(), "null".to_string(), value.clone()),
                            ));
                        }
                    }
                }
            }
            Value::Bool(_) => {
                if let Some(type_val) = expected_type {
                    if type_val != "boolean" && !self.is_type_in_array(effective_schema, "boolean") {
                        result.type_mismatches.push((
                            path.clone(),
                            (type_val.to_string(), "boolean".to_string(), value.clone()),
                        ));
                    }
                }
            }
            Value::Number(n) => {
                if let Some(type_val) = expected_type {
                    let is_integer = n.is_i64();
                    if type_val == "integer" && !is_integer {
                        result.type_mismatches.push((
                            path.clone(),
                            ("integer".to_string(), "number".to_string(), value.clone()),
                        ));
                    } else if type_val == "string" {
                        result.type_mismatches.push((
                            path.clone(),
                            ("string".to_string(), "number".to_string(), value.clone()),
                        ));
                    } else if type_val == "boolean" {
                        result.type_mismatches.push((
                            path.clone(),
                            ("boolean".to_string(), "number".to_string(), value.clone()),
                        ));
                    } else if type_val == "array" || type_val == "object" {
                        result.type_mismatches.push((
                            path.clone(),
                            (type_val.to_string(), "number".to_string(), value.clone()),
                        ));
                    }
                }
            }
            Value::String(_) => {
                if let Some(type_val) = expected_type {
                    if type_val != "string" && !self.is_type_in_array(effective_schema, "string") {
                        result.type_mismatches.push((
                            path.clone(),
                            (type_val.to_string(), "string".to_string(), value.clone()),
                        ));
                    }
                }
            }
            Value::Array(arr) => {
                if let Some(type_val) = expected_type {
                    if type_val != "array" && !self.is_type_in_array(effective_schema, "array") {
                        result.type_mismatches.push((
                            path.clone(),
                            (type_val.to_string(), "array".to_string(), value.clone()),
                        ));
                    }
                }

                // Analyze array items
                if let Some(items_schema) = effective_schema.get("items") {
                    for (i, item) in arr.iter().enumerate() {
                        let item_path = format!("{}/[{}]", path, i);
                        let item_result = self.analyze_value_for_drift(
                            item,
                            items_schema,
                            item_path,
                            visited,
                        );
                        result.type_mismatches.extend(item_result.type_mismatches);
                        result.missing_fields.extend(item_result.missing_fields);
                        result.extra_fields.extend(item_result.extra_fields);
                    }
                }
            }
            Value::Object(obj) => {
                if let Some(type_val) = expected_type {
                    if type_val != "object" && !self.is_type_in_array(effective_schema, "object") {
                        result.type_mismatches.push((
                            path.clone(),
                            (type_val.to_string(), "object".to_string(), value.clone()),
                        ));
                    }
                }

                // Get properties from schema
                let properties = effective_schema.get("properties").and_then(|v| v.as_object());
                let required_set: HashSet<String> = effective_schema
                    .get("required")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_str()).map(String::from).collect())
                    .unwrap_or_default();

                // Check for missing required fields
                if properties.is_some() {
                    for required_field in &required_set {
                        if !obj.contains_key(required_field) {
                            result.missing_fields.push((
                                format!("{}/{}", path, required_field),
                                required_field.clone(),
                            ));
                        }
                    }
                }

                // Check for extra fields and analyze existing fields
                if let Some(props) = properties {
                    for (key, val) in obj {
                        let field_path = format!("{}/{}", path, key);
                        if let Some(field_schema) = props.get(key) {
                            // Field is defined - analyze it
                            let field_result = self.analyze_value_for_drift(
                                val,
                                field_schema,
                                field_path,
                                visited,
                            );
                            result.type_mismatches.extend(field_result.type_mismatches);
                            result.missing_fields.extend(field_result.missing_fields);
                            result.extra_fields.extend(field_result.extra_fields);
                        } else {
                            // Field is not defined in schema
                            result.extra_fields.push((
                                field_path,
                                key.clone(),
                                val.clone(),
                            ));
                        }
                    }
                } else {
                    // No properties defined - all fields are extra
                    for (key, val) in obj {
                        result.extra_fields.push((
                            format!("{}/{}", path, key),
                            key.clone(),
                            val.clone(),
                        ));
                    }
                }

                // Handle additionalProperties
                if !effective_schema.get("additionalProperties")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true) {
                    // additionalProperties is false - all undefined fields are violations
                    // This is already handled above
                }
            }
        }

        visited.remove(&path);
        result
    }

    /// Check if a type is in a type array (OAS 3.1 style)
    fn is_type_in_array(&self, schema: &Value, type_name: &str) -> bool {
        if let Some(type_arr) = schema.get("type").and_then(|v| v.as_array()) {
            type_arr.iter().any(|t| t.as_str() == Some(type_name))
        } else {
            false
        }
    }

    /// Generate a drift report
    pub fn generate_report(&self) -> DriftReport {
        let state = self.state.read().unwrap();

        let generated_at = self.timestamp_now();
        let total_responses = state.total_responses;

        let mut drifted_responses = 0u64;

        let operations: Vec<OperationDrift> = state
            .operations
            .values()
            .map(|op| {
                drifted_responses += op.drift_count;

                let type_mismatches: Vec<TypeMismatch> = op.type_mismatches
                    .values()
                    .map(|tm| TypeMismatch {
                        path: tm.path.clone(),
                        expected_type: tm.expected_type.clone(),
                        actual_type: tm.actual_type.clone(),
                        count: tm.count,
                        sample: tm.samples.first().cloned(),
                    })
                    .collect();

                let missing_fields: Vec<MissingField> = op.missing_fields
                    .values()
                    .map(|mf| MissingField {
                        path: mf.path.clone(),
                        field_name: mf.field_name.clone(),
                        count: mf.count,
                    })
                    .collect();

                let extra_fields: Vec<ExtraField> = op.extra_fields
                    .values()
                    .map(|ef| ExtraField {
                        path: ef.path.clone(),
                        field_name: ef.field_name.clone(),
                        count: ef.count,
                        sample: ef.samples.first().cloned(),
                    })
                    .collect();

                OperationDrift {
                    operation_id: op.operation_id.clone(),
                    method: op.method.clone(),
                    path: op.path.clone(),
                    call_count: op.call_count,
                    drift_count: op.drift_count,
                    type_mismatches,
                    missing_fields,
                    extra_fields,
                }
            })
            .collect();

        DriftReport {
            generated_at,
            total_responses,
            drifted_responses,
            operations,
        }
    }

    /// Export report as JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let report = self.generate_report();
        serde_json::to_string_pretty(&report)
    }

    /// Get total response count
    pub fn total_responses(&self) -> u64 {
        self.state.read().unwrap().total_responses
    }

    /// Get operation count
    pub fn operation_count(&self) -> usize {
        self.state.read().unwrap().operations.len()
    }

    /// Reset the detector
    pub fn reset(&self) {
        let mut state = self.state.write().unwrap();
        *state = DetectorState {
            total_responses: 0,
            operations: HashMap::new(),
        };
    }

    /// Get current timestamp as RFC3339
    fn timestamp_now(&self) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};

        let now = SystemTime::now();
        let duration = now.duration_since(UNIX_EPOCH).unwrap_or_default();
        let secs = duration.as_secs();

        // Simple RFC3339 formatting
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
            1970 + secs / 31556952,
            (secs % 31556952) / 2592000,
            (secs % 2592000) / 86400,
            (secs % 86400) / 3600,
            (secs % 3600) / 60,
            secs % 60
        )
    }
}

impl Default for DriftDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_detector_creation() {
        let detector = DriftDetector::new();
        assert_eq!(detector.total_responses(), 0);
        assert_eq!(detector.operation_count(), 0);
    }

    #[test]
    fn test_type_mismatch_detection() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "name": {"type": "string"}
            },
            "required": ["id", "name"]
        });

        let response = json!({
            "id": "not-an-integer",  // Type mismatch
            "name": "John"
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert_eq!(report.total_responses, 1);
        assert_eq!(report.operations.len(), 1);
        assert!(!report.operations[0].type_mismatches.is_empty());
    }

    #[test]
    fn test_missing_required_field() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "name": {"type": "string"},
                "email": {"type": "string"}
            },
            "required": ["id", "name"]
        });

        let response = json!({
            "id": 123
            // "name" is missing - required field
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert_eq!(report.operations.len(), 1);
        assert!(!report.operations[0].missing_fields.is_empty());
        assert_eq!(report.operations[0].missing_fields[0].field_name, "name");
    }

    #[test]
    fn test_extra_undefined_field() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "name": {"type": "string"}
            }
        });

        let response = json!({
            "id": 123,
            "name": "John",
            "secret_field": "value"  // Not in schema
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert_eq!(report.operations.len(), 1);
        assert!(!report.operations[0].extra_fields.is_empty());
        assert_eq!(report.operations[0].extra_fields[0].field_name, "secret_field");
    }

    #[test]
    fn test_nested_object_drift() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "user": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "integer"},
                        "profile": {
                            "type": "object",
                            "properties": {
                                "age": {"type": "integer"}
                            }
                        }
                    }
                }
            }
        });

        let response = json!({
            "user": {
                "id": "123",  // Type mismatch
                "profile": {
                    "age": "thirty"  // Type mismatch
                }
            }
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert_eq!(report.operations.len(), 1);
        assert!(report.operations[0].type_mismatches.len() >= 2);
    }

    #[test]
    fn test_array_item_drift() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "id": {"type": "integer"},
                    "name": {"type": "string"}
                },
                "required": ["id", "name"]
            }
        });

        let response = json!([
            {"id": 1, "name": "Alice"},
            {"id": "not-int", "name": "Bob"},  // Type mismatch
            {"id": 3}  // Missing required "name"
        ]);

        detector.analyze_response(
            "listUsers",
            "GET",
            "/users",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert_eq!(report.operations.len(), 1);
        // Should detect type mismatch in array item
        assert!(!report.operations[0].type_mismatches.is_empty() ||
                !report.operations[0].missing_fields.is_empty());
    }

    #[test]
    fn test_no_drift() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"},
                "name": {"type": "string"}
            },
            "required": ["id"]
        });

        let response = json!({
            "id": 123,
            "name": "John"
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert_eq!(report.total_responses, 1);
        assert_eq!(report.drifted_responses, 0);
        assert!(report.operations[0].type_mismatches.is_empty());
        assert!(report.operations[0].missing_fields.is_empty());
        assert!(report.operations[0].extra_fields.is_empty());
    }

    #[test]
    fn test_multiple_operations() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"}
            }
        });

        // First operation
        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&json!({"id": "invalid"})),
        );

        // Second operation
        detector.analyze_response(
            "getPosts",
            "GET",
            "/posts",
            200,
            Some(&schema),
            Some(&json!({"id": 123})),
        );

        let report = detector.generate_report();
        assert_eq!(report.total_responses, 2);
        assert_eq!(report.operations.len(), 2);

        // Check that one operation has drift and one doesn't
        let drift_counts: Vec<u64> = report.operations.iter().map(|op| op.drift_count).collect();
        assert!(drift_counts.contains(&1));
        assert!(drift_counts.contains(&0));
    }

    #[test]
    fn test_json_export() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"}
            }
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&json!({"id": "invalid"})),
        );

        let json = detector.to_json();
        assert!(json.is_ok());

        let parsed: Value = serde_json::from_str(&json.unwrap()).unwrap();
        assert_eq!(parsed["total_responses"], 1);
        assert_eq!(parsed["operations"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_reset() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "id": {"type": "integer"}
            }
        });

        detector.analyze_response(
            "getUser",
            "GET",
            "/users/{id}",
            200,
            Some(&schema),
            Some(&json!({"id": "invalid"})),
        );

        assert_eq!(detector.total_responses(), 1);

        detector.reset();
        assert_eq!(detector.total_responses(), 0);
        assert_eq!(detector.operation_count(), 0);
    }

    #[test]
    fn test_number_vs_integer_type_mismatch() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "count": {"type": "integer"}
            }
        });

        let response = json!({
            "count": 12.5  // Float instead of integer
        });

        detector.analyze_response(
            "getCount",
            "GET",
            "/count",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert!(!report.operations[0].type_mismatches.is_empty());
    }

    #[test]
    fn test_boolean_vs_string_mismatch() {
        let detector = DriftDetector::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "active": {"type": "boolean"}
            }
        });

        let response = json!({
            "active": "true"  // String instead of boolean
        });

        detector.analyze_response(
            "getStatus",
            "GET",
            "/status",
            200,
            Some(&schema),
            Some(&response),
        );

        let report = detector.generate_report();
        assert!(!report.operations[0].type_mismatches.is_empty());
    }
}
