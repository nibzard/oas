//! Deprecated field usage tracking
//!
//! Tracks usage of fields marked as deprecated in OpenAPI specifications.
//! Provides frequency counts and timeline data for trend analysis.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};

/// Report showing deprecated field usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeprecatedUsageReport {
    /// Report generation timestamp
    #[serde(rename = "generatedAt")]
    pub generated_at: String,
    /// Total number of requests analyzed
    pub total_requests: u64,
    /// Number of requests using deprecated fields
    pub deprecated_usage_count: u64,
    /// Per-field usage statistics
    pub fields: Vec<DeprecatedFieldStats>,
    /// Per-operation breakdown
    pub operations: Vec<OperationDeprecatedUsage>,
}

/// Statistics for a single deprecated field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeprecatedFieldStats {
    /// JSON path to the field (e.g., "/request/body/legacyField")
    pub path: String,
    /// Field name
    pub field_name: String,
    /// Parent operation ID
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// HTTP method
    pub method: String,
    /// Path template
    #[serde(rename = "pathTemplate")]
    pub path_template: String,
    /// Number of times this field was used
    pub usage_count: u64,
    /// Percentage of requests using this field
    pub usage_percentage: f64,
    /// Timeline data for trend analysis
    pub timeline: Vec<TimelineEntry>,
    /// Deprecation notice from spec (if available)
    pub deprecation_notice: Option<String>,
}

/// Deprecated usage for a single operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationDeprecatedUsage {
    /// Operation ID from spec
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// HTTP method
    pub method: String,
    /// Path template
    pub path: String,
    /// Total calls to this operation
    pub call_count: u64,
    /// Calls using deprecated fields
    pub deprecated_calls: u64,
    /// List of deprecated fields used
    pub deprecated_fields: Vec<String>,
}

/// Timeline entry for tracking usage over time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEntry {
    /// Timestamp of the bucket (ISO 8601)
    pub timestamp: String,
    /// Number of uses in this time bucket
    pub count: u64,
}

/// Internal tracker state
#[derive(Debug)]
struct TrackerState {
    /// Total request count
    total_requests: u64,
    /// Number of requests using deprecated fields
    deprecated_usage_count: u64,
    /// Per-field tracking data
    fields: HashMap<String, FieldTrackingState>,
    /// Per-operation tracking data
    operations: HashMap<String, OperationTrackingState>,
    /// Timeline bucket size in seconds
    bucket_size_secs: u64,
}

/// Internal field tracking state
#[derive(Debug)]
struct FieldTrackingState {
    path: String,
    field_name: String,
    operation_id: String,
    method: String,
    path_template: String,
    usage_count: u64,
    /// Timeline data: bucket_timestamp -> count
    timeline: HashMap<String, u64>,
    /// First seen timestamp
    first_seen: Option<String>,
    /// Last seen timestamp
    last_seen: Option<String>,
    /// Deprecation notice
    deprecation_notice: Option<String>,
}

/// Internal operation tracking state
#[derive(Debug)]
struct OperationTrackingState {
    operation_id: String,
    method: String,
    path_template: String,
    call_count: u64,
    deprecated_calls: u64,
    /// Set of deprecated fields used by this operation
    deprecated_fields: HashSet<String>,
}

/// Deprecated field usage tracker
#[derive(Debug, Clone)]
pub struct DeprecatedTracker {
    /// Internal tracker state
    state: Arc<RwLock<TrackerState>>,
    /// Maximum timeline entries to keep per field
    max_timeline_entries: usize,
}

impl DeprecatedTracker {
    /// Create a new deprecated field tracker
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(TrackerState {
                total_requests: 0,
                deprecated_usage_count: 0,
                fields: HashMap::new(),
                operations: HashMap::new(),
                bucket_size_secs: 3600, // 1 hour buckets
            })),
            max_timeline_entries: 168, // 7 days of hourly data
        }
    }

    /// Set timeline bucket size in seconds
    pub fn with_bucket_size(self, seconds: u64) -> Self {
        let mut state = self.state.write().unwrap();
        state.bucket_size_secs = seconds;
        drop(state);
        self
    }

    /// Set maximum timeline entries per field
    pub fn with_max_timeline_entries(mut self, max: usize) -> Self {
        self.max_timeline_entries = max;
        self
    }

    /// Analyze a request body for deprecated field usage
    ///
    /// # Arguments
    /// * `operation_id` - Operation ID from spec
    /// * `method` - HTTP method
    /// * `path` - Path template
    /// * `request_schema` - Schema from the OpenAPI spec for the request body
    /// * `request_body` - Actual request body JSON
    pub fn analyze_request(
        &self,
        operation_id: &str,
        method: &str,
        path: &str,
        request_schema: Option<&Value>,
        request_body: Option<&Value>,
    ) {
        let mut state = self.state.write().unwrap();
        state.total_requests += 1;

        let operation_id_owned = operation_id.to_string();
        let method_owned = method.to_string();
        let path_owned = path.to_string();

        {
            let op_state = state.operations.entry(operation_id_owned.clone()).or_insert_with(|| {
                OperationTrackingState {
                    operation_id: operation_id_owned.clone(),
                    method: method_owned.clone(),
                    path_template: path_owned.clone(),
                    call_count: 0,
                    deprecated_calls: 0,
                    deprecated_fields: HashSet::new(),
                }
            });
            op_state.call_count += 1;
        };

        // Only analyze if we have both schema and body
        let (schema, body) = match (request_schema, request_body) {
            (Some(s), Some(b)) => (s, b),
            _ => return,
        };

        let current_time = self.timestamp_now();
        let current_bucket = self.get_time_bucket(&current_time);

        // Analyze for deprecated fields
        let deprecated_fields = self.find_deprecated_fields(
            body,
            schema,
            "/request/body".to_string(),
            &mut HashSet::new(),
        );

        if !deprecated_fields.is_empty() {
            state.deprecated_usage_count += 1;
        }

        // Track each deprecated field
        for (field_path, field_name, deprecation_notice) in deprecated_fields {
            // Update operation state
            if let Some(op_state) = state.operations.get_mut(&operation_id_owned) {
                op_state.deprecated_calls += 1;
                op_state.deprecated_fields.insert(field_path.clone());
            }

            let field_key = format!("{}:{}", operation_id_owned, field_path);
            let field_state = state.fields.entry(field_key.clone()).or_insert_with(|| {
                FieldTrackingState {
                    path: field_path.clone(),
                    field_name: field_name.clone(),
                    operation_id: operation_id_owned.clone(),
                    method: method_owned.clone(),
                    path_template: path_owned.clone(),
                    usage_count: 0,
                    timeline: HashMap::new(),
                    first_seen: Some(current_time.clone()),
                    last_seen: None,
                    deprecation_notice: deprecation_notice.clone(),
                }
            });

            field_state.usage_count += 1;
            field_state.last_seen = Some(current_time.clone());

            // Update timeline
            *field_state.timeline.entry(current_bucket.clone()).or_insert(0) += 1;

            // Prune old timeline entries if needed
            if field_state.timeline.len() > self.max_timeline_entries {
                let keys_to_remove: Vec<_> = field_state.timeline
                    .keys()
                    .filter(|k| {
                        let mut all_keys: Vec<_> = field_state.timeline.keys().collect();
                        all_keys.sort();
                        let pos = all_keys.iter().position(|x| x == k).unwrap_or(0);
                        pos < all_keys.len() - self.max_timeline_entries
                    })
                    .cloned()
                    .collect();

                for key in keys_to_remove {
                    field_state.timeline.remove(&key);
                }
            }
        }
    }

    /// Find deprecated fields in a value
    fn find_deprecated_fields(
        &self,
        value: &Value,
        schema: &Value,
        path: String,
        visited: &mut HashSet<String>,
    ) -> Vec<(String, String, Option<String>)> {
        // Prevent infinite recursion for circular refs
        if !visited.insert(path.clone()) {
            return Vec::new();
        }

        let mut result = Vec::new();

        // Check if this schema is deprecated
        let is_deprecated = schema.get("deprecated")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        if is_deprecated {
            // Extract field name from path
            let field_name = path.rsplit('/').next().unwrap_or("unknown").to_string();
            let deprecation_notice = schema.get("description")
                .or_else(|| schema.get("x-deprecationNotice"))
                .and_then(|v| v.as_str())
                .map(String::from);

            result.push((path.clone(), field_name, deprecation_notice));
        }

        match value {
            Value::Object(obj) => {
                // Get properties from schema
                let properties = schema.get("properties").and_then(|v| v.as_object());

                if let Some(props) = properties {
                    for (key, val) in obj {
                        let field_path = format!("{}/{}", path, key);
                        if let Some(field_schema) = props.get(key) {
                            // Recursively analyze the field
                            let field_results = self.find_deprecated_fields(
                                val,
                                field_schema,
                                field_path,
                                visited,
                            );
                            result.extend(field_results);
                        }
                    }
                }
            }
            Value::Array(arr) => {
                // Analyze array items
                if let Some(items_schema) = schema.get("items") {
                    for (i, item) in arr.iter().enumerate() {
                        let item_path = format!("{}/[{}]", path, i);
                        let item_results = self.find_deprecated_fields(
                            item,
                            items_schema,
                            item_path,
                            visited,
                        );
                        result.extend(item_results);
                    }
                }
            }
            _ => {
                // Primitive types - no recursion needed
            }
        }

        visited.remove(&path);
        result
    }

    /// Get time bucket key for a given timestamp
    fn get_time_bucket(&self, timestamp: &str) -> String {
        // Simple implementation: truncate to hour
        // Format: 2024-01-15T12:00:00Z
        if let Some(rest) = timestamp.strip_prefix("2024-") {
            if let Some(min_part) = rest.find(':') {
                // Keep up to the hour
                let bucket = format!("2024-{}:00:00Z", &rest[..min_part]);
                return bucket;
            }
        }
        // Fallback: return timestamp as-is
        timestamp.to_string()
    }

    /// Generate a deprecated usage report
    pub fn generate_report(&self) -> DeprecatedUsageReport {
        let state = self.state.read().unwrap();

        let generated_at = self.timestamp_now();
        let total_requests = state.total_requests;
        let deprecated_usage_count = state.deprecated_usage_count;

        // Build field statistics
        let mut fields: Vec<DeprecatedFieldStats> = state
            .fields
            .values()
            .map(|f| {
                let usage_percentage = if total_requests > 0 {
                    (f.usage_count as f64 / total_requests as f64) * 100.0
                } else {
                    0.0
                };

                // Convert timeline to sorted entries
                let mut timeline_entries: Vec<TimelineEntry> = f.timeline
                    .iter()
                    .map(|(ts, count)| TimelineEntry {
                        timestamp: ts.clone(),
                        count: *count,
                    })
                    .collect();
                timeline_entries.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

                DeprecatedFieldStats {
                    path: f.path.clone(),
                    field_name: f.field_name.clone(),
                    operation_id: f.operation_id.clone(),
                    method: f.method.clone(),
                    path_template: f.path_template.clone(),
                    usage_count: f.usage_count,
                    usage_percentage,
                    timeline: timeline_entries,
                    deprecation_notice: f.deprecation_notice.clone(),
                }
            })
            .collect();

        // Sort by usage count (descending)
        fields.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));

        // Build operation statistics
        let mut operations: Vec<OperationDeprecatedUsage> = state
            .operations
            .values()
            .map(|op| {
                let mut deprecated_fields: Vec<String> = op.deprecated_fields
                    .iter()
                    .cloned()
                    .collect();
                deprecated_fields.sort();

                OperationDeprecatedUsage {
                    operation_id: op.operation_id.clone(),
                    method: op.method.clone(),
                    path: op.path_template.clone(),
                    call_count: op.call_count,
                    deprecated_calls: op.deprecated_calls,
                    deprecated_fields,
                }
            })
            .collect();

        operations.sort_by(|a, b| a.operation_id.cmp(&b.operation_id));

        DeprecatedUsageReport {
            generated_at,
            total_requests,
            deprecated_usage_count,
            fields,
            operations,
        }
    }

    /// Export report as JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let report = self.generate_report();
        serde_json::to_string_pretty(&report)
    }

    /// Get total request count
    pub fn total_requests(&self) -> u64 {
        self.state.read().unwrap().total_requests
    }

    /// Get number of fields being tracked
    pub fn field_count(&self) -> usize {
        self.state.read().unwrap().fields.len()
    }

    /// Get operation count
    pub fn operation_count(&self) -> usize {
        self.state.read().unwrap().operations.len()
    }

    /// Get deprecated usage count
    pub fn deprecated_usage_count(&self) -> u64 {
        self.state.read().unwrap().deprecated_usage_count
    }

    /// Reset the tracker
    pub fn reset(&self) {
        let mut state = self.state.write().unwrap();
        *state = TrackerState {
            total_requests: 0,
            deprecated_usage_count: 0,
            fields: HashMap::new(),
            operations: HashMap::new(),
            bucket_size_secs: state.bucket_size_secs,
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

impl Default for DeprecatedTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_tracker_creation() {
        let tracker = DeprecatedTracker::new();
        assert_eq!(tracker.total_requests(), 0);
        assert_eq!(tracker.field_count(), 0);
        assert_eq!(tracker.deprecated_usage_count(), 0);
    }

    #[test]
    fn test_detect_deprecated_field() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "legacyField": {
                    "type": "string",
                    "deprecated": true,
                    "description": "Use newField instead"
                },
                "newField": {
                    "type": "string"
                }
            }
        });

        let body = json!({
            "legacyField": "old value",
            "newField": "new value"
        });

        tracker.analyze_request(
            "updateData",
            "POST",
            "/data",
            Some(&schema),
            Some(&body),
        );

        assert_eq!(tracker.total_requests(), 1);
        assert_eq!(tracker.deprecated_usage_count(), 1);
        assert_eq!(tracker.field_count(), 1);
    }

    #[test]
    fn test_no_deprecated_fields() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "field1": {"type": "string"},
                "field2": {"type": "integer"}
            }
        });

        let body = json!({
            "field1": "value",
            "field2": 123
        });

        tracker.analyze_request(
            "createResource",
            "POST",
            "/resources",
            Some(&schema),
            Some(&body),
        );

        assert_eq!(tracker.total_requests(), 1);
        assert_eq!(tracker.deprecated_usage_count(), 0);
        assert_eq!(tracker.field_count(), 0);
    }

    #[test]
    fn test_multiple_deprecated_fields() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "oldField1": {
                    "type": "string",
                    "deprecated": true
                },
                "oldField2": {
                    "type": "string",
                    "deprecated": true
                },
                "currentField": {
                    "type": "string"
                }
            }
        });

        let body = json!({
            "oldField1": "a",
            "oldField2": "b",
            "currentField": "c"
        });

        tracker.analyze_request(
            "legacyOperation",
            "POST",
            "/legacy",
            Some(&schema),
            Some(&body),
        );

        assert_eq!(tracker.deprecated_usage_count(), 1);
        assert_eq!(tracker.field_count(), 2);
    }

    #[test]
    fn test_nested_deprecated_field() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "data": {
                    "type": "object",
                    "properties": {
                        "nested": {
                            "type": "object",
                            "properties": {
                                "deprecatedNested": {
                                    "type": "string",
                                    "deprecated": true
                                }
                            }
                        }
                    }
                }
            }
        });

        let body = json!({
            "data": {
                "nested": {
                    "deprecatedNested": "value"
                }
            }
        });

        tracker.analyze_request(
            "nestedOp",
            "POST",
            "/nested",
            Some(&schema),
            Some(&body),
        );

        assert_eq!(tracker.field_count(), 1);
        let report = tracker.generate_report();
        assert_eq!(report.fields[0].path, "/request/body/data/nested/deprecatedNested");
    }

    #[test]
    fn test_deprecated_array_items() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "deprecatedItem": {
                        "type": "string",
                        "deprecated": true
                    }
                }
            }
        });

        let body = json!([
            {"deprecatedItem": "value1"},
            {"deprecatedItem": "value2"}
        ]);

        tracker.analyze_request(
            "arrayOp",
            "POST",
            "/array",
            Some(&schema),
            Some(&body),
        );

        // Should detect deprecated fields in array items
        assert!(tracker.field_count() >= 1);
    }

    #[test]
    fn test_usage_frequency_tracking() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "deprecatedField": {
                    "type": "string",
                    "deprecated": true
                }
            }
        });

        // Make 10 requests, 5 using deprecated field
        for i in 0..10 {
            let body = if i % 2 == 0 {
                Some(json!({"deprecatedField": "value"}))
            } else {
                Some(json!({}))
            };

            tracker.analyze_request(
                "testOp",
                "POST",
                "/test",
                Some(&schema),
                body.as_ref(),
            );
        }

        assert_eq!(tracker.total_requests(), 10);
        assert_eq!(tracker.deprecated_usage_count(), 5);

        let report = tracker.generate_report();
        assert_eq!(report.fields.len(), 1);
        assert_eq!(report.fields[0].usage_count, 5);
        assert!((report.fields[0].usage_percentage - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_timeline_tracking() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "deprecatedField": {
                    "type": "string",
                    "deprecated": true
                }
            }
        });

        let body = json!({"deprecatedField": "value"});

        tracker.analyze_request(
            "testOp",
            "POST",
            "/test",
            Some(&schema),
            Some(&body),
        );

        let report = tracker.generate_report();
        assert_eq!(report.fields.len(), 1);
        // Timeline should have at least one entry
        assert!(!report.fields[0].timeline.is_empty());
    }

    #[test]
    fn test_deprecation_notice() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "legacyField": {
                    "type": "string",
                    "deprecated": true,
                    "description": "Use newField instead. Will be removed in v2.0"
                }
            }
        });

        let body = json!({"legacyField": "value"});

        tracker.analyze_request(
            "testOp",
            "POST",
            "/test",
            Some(&schema),
            Some(&body),
        );

        let report = tracker.generate_report();
        assert_eq!(report.fields.len(), 1);
        assert!(report.fields[0].deprecation_notice.is_some());
        assert!(report.fields[0].deprecation_notice.as_ref().unwrap().contains("newField"));
    }

    #[test]
    fn test_multiple_operations() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "deprecatedField": {
                    "type": "string",
                    "deprecated": true
                }
            }
        });

        let body = json!({"deprecatedField": "value"});

        tracker.analyze_request("op1", "POST", "/op1", Some(&schema), Some(&body));
        tracker.analyze_request("op2", "GET", "/op2", Some(&schema), Some(&body));

        let report = tracker.generate_report();
        assert_eq!(report.operations.len(), 2);
        assert!(report.operations.iter().all(|op| op.deprecated_calls == 1));
    }

    #[test]
    fn test_json_export() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "deprecatedField": {
                    "type": "string",
                    "deprecated": true
                }
            }
        });

        let body = json!({"deprecatedField": "value"});

        tracker.analyze_request(
            "testOp",
            "POST",
            "/test",
            Some(&schema),
            Some(&body),
        );

        let json = tracker.to_json();
        assert!(json.is_ok());

        let parsed: Value = serde_json::from_str(&json.unwrap()).unwrap();
        assert_eq!(parsed["total_requests"], 1);
        assert_eq!(parsed["deprecated_usage_count"], 1);
    }

    #[test]
    fn test_reset() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "deprecatedField": {
                    "type": "string",
                    "deprecated": true
                }
            }
        });

        let body = json!({"deprecatedField": "value"});

        tracker.analyze_request(
            "testOp",
            "POST",
            "/test",
            Some(&schema),
            Some(&body),
        );

        assert_eq!(tracker.total_requests(), 1);

        tracker.reset();
        assert_eq!(tracker.total_requests(), 0);
        assert_eq!(tracker.field_count(), 0);
        assert_eq!(tracker.deprecated_usage_count(), 0);
    }

    #[test]
    fn test_custom_bucket_size() {
        let tracker = DeprecatedTracker::new()
            .with_bucket_size(60); // 1 minute buckets

        // Verify bucket size is set
        let state = tracker.state.read().unwrap();
        assert_eq!(state.bucket_size_secs, 60);
    }

    #[test]
    fn test_custom_max_timeline_entries() {
        let tracker = DeprecatedTracker::new()
            .with_max_timeline_entries(100);

        assert_eq!(tracker.max_timeline_entries, 100);
    }

    #[test]
    fn test_operation_deprecated_fields_list() {
        let tracker = DeprecatedTracker::new();

        let schema = json!({
            "type": "object",
            "properties": {
                "deprecated1": {
                    "type": "string",
                    "deprecated": true
                },
                "deprecated2": {
                    "type": "string",
                    "deprecated": true
                }
            }
        });

        let body = json!({
            "deprecated1": "a",
            "deprecated2": "b"
        });

        tracker.analyze_request(
            "testOp",
            "POST",
            "/test",
            Some(&schema),
            Some(&body),
        );

        let report = tracker.generate_report();
        assert_eq!(report.operations.len(), 1);
        assert_eq!(report.operations[0].deprecated_fields.len(), 2);
        assert!(report.operations[0].deprecated_fields.contains(&"/request/body/deprecated1".to_string()));
        assert!(report.operations[0].deprecated_fields.contains(&"/request/body/deprecated2".to_string()));
    }

    #[test]
    fn test_no_schema_or_body() {
        let tracker = DeprecatedTracker::new();

        // No schema, no body
        tracker.analyze_request("testOp", "POST", "/test", None, None);
        assert_eq!(tracker.total_requests(), 1);
        assert_eq!(tracker.deprecated_usage_count(), 0);

        // Schema but no body
        let schema = json!({"type": "object"});
        tracker.analyze_request("testOp", "POST", "/test", Some(&schema), None);
        assert_eq!(tracker.total_requests(), 2);
        assert_eq!(tracker.deprecated_usage_count(), 0);
    }
}
