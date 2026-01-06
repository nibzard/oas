//! Spec coverage analysis
//!
//! Compares captured traffic profile against OpenAPI spec operations to identify
//! undefined operations (called but not in spec) and unused operations (in spec but never called).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use crate::proxy::matcher::PathTemplate;

/// Coverage report comparing spec operations vs observed traffic
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageReport {
    /// Report generation timestamp
    #[serde(rename = "generatedAt")]
    pub generated_at: String,
    /// Total number of operations defined in spec
    #[serde(rename = "totalDefined")]
    pub total_defined: usize,
    /// Total number of operations called in traffic
    #[serde(rename = "totalCalled")]
    pub total_called: usize,
    /// Coverage percentage (called / defined)
    #[serde(rename = "coveragePercentage")]
    pub coverage_percentage: f64,
    /// Operations defined in spec but never called
    pub unused_operations: Vec<DefinedOperation>,
    /// Operations called in traffic but not defined in spec
    pub undefined_operations: Vec<UndefinedOperationCoverage>,
    /// Operations that were called (subset of defined)
    pub called_operations: Vec<OperationCoverage>,
}

/// An operation defined in the OpenAPI spec
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinedOperation {
    /// Operation ID from spec (if present)
    #[serde(rename = "operationId")]
    pub operation_id: Option<String>,
    /// HTTP method
    pub method: String,
    /// Path template
    pub path: String,
    /// Summary from spec (if present)
    pub summary: Option<String>,
    /// Description from spec (if present)
    pub description: Option<String>,
}

/// Coverage statistics for a called operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationCoverage {
    /// Operation ID from spec (if present)
    #[serde(rename = "operationId")]
    pub operation_id: Option<String>,
    /// HTTP method
    pub method: String,
    /// Path template
    pub path: String,
    /// Number of times this operation was called
    pub call_count: u64,
    /// Percentage of total calls
    pub call_percentage: f64,
}

/// Undefined operation (called but not in spec)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndefinedOperationCoverage {
    /// HTTP method
    pub method: String,
    /// Path that was called
    pub path: String,
    /// Number of times called
    pub call_count: u64,
    /// First seen timestamp
    pub first_seen: String,
    /// Last seen timestamp
    pub last_seen: String,
}

/// Coverage analyzer for comparing spec vs traffic
#[derive(Debug, Clone)]
pub struct CoverageAnalyzer {
    /// Defined operations extracted from spec
    defined_ops: HashMap<String, DefinedOperation>,
}

impl CoverageAnalyzer {
    /// Create a new coverage analyzer from path templates
    pub fn new(path_templates: &[PathTemplate]) -> Self {
        let mut defined_ops = HashMap::new();

        for template in path_templates {
            for (method, operation) in &template.methods {
                // Extract operationId, summary, description
                let operation_id = operation.get("operationId")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                let summary = operation.get("summary")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                let description = operation.get("description")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                // Create unique key: method:path (lowercase method)
                let key = format!("{}:{}", method, template.template);

                defined_ops.insert(key, DefinedOperation {
                    operation_id,
                    method: method.clone(),
                    path: template.template.clone(),
                    summary,
                    description,
                });
            }
        }

        Self { defined_ops }
    }

    /// Generate coverage report comparing spec vs traffic profile
    pub fn analyze(
        &self,
        traffic_profile: &crate::proxy::profiler::TrafficProfile,
    ) -> CoverageReport {
        use std::collections::HashMap;

        let generated_at = Self::current_timestamp();
        let total_defined = self.defined_ops.len();

        // Track which defined operations were called
        let mut called_defined: HashSet<String> = HashSet::new();
        let mut call_counts: HashMap<String, u64> = HashMap::new();
        let mut total_calls = 0u64;

        // Process operations from traffic profile
        for op in &traffic_profile.operations {
            let key = format!("{}:{}", op.method, op.path);
            call_counts.insert(key.clone(), op.call_count);
            total_calls += op.call_count;

            // Mark this defined operation as called
            if self.defined_ops.contains_key(&key) {
                called_defined.insert(key);
            }
        }

        let total_called = called_defined.len();
        let coverage_percentage = if total_defined > 0 {
            (total_called as f64 / total_defined as f64) * 100.0
        } else {
            0.0
        };

        // Find unused operations (defined but never called)
        let unused_operations: Vec<DefinedOperation> = self.defined_ops
            .iter()
            .filter(|(key, _)| !called_defined.contains(*key))
            .map(|(_, op)| op.clone())
            .collect();

        // Build called operations with coverage stats
        let mut called_operations: Vec<OperationCoverage> = called_defined
            .iter()
            .filter_map(|key| {
                let defined = self.defined_ops.get(key)?;
                let call_count = *call_counts.get(key).unwrap_or(&0);
                let call_percentage = if total_calls > 0 {
                    (call_count as f64 / total_calls as f64) * 100.0
                } else {
                    0.0
                };

                Some(OperationCoverage {
                    operation_id: defined.operation_id.clone(),
                    method: defined.method.clone(),
                    path: defined.path.clone(),
                    call_count,
                    call_percentage,
                })
            })
            .collect();

        // Sort by call count descending
        called_operations.sort_by(|a, b| b.call_count.cmp(&a.call_count));

        // Convert undefined operations from traffic profile
        let undefined_operations: Vec<UndefinedOperationCoverage> = traffic_profile
            .undefined_operations
            .iter()
            .map(|undef| UndefinedOperationCoverage {
                method: undef.method.clone(),
                path: undef.path.clone(),
                call_count: undef.call_count,
                first_seen: undef.first_seen.clone(),
                last_seen: undef.last_seen.clone(),
            })
            .collect();

        // Sort unused operations by path for readability
        let mut unused_operations = unused_operations;
        unused_operations.sort_by(|a, b| a.path.cmp(&b.path));

        CoverageReport {
            generated_at,
            total_defined,
            total_called,
            coverage_percentage,
            unused_operations,
            undefined_operations,
            called_operations,
        }
    }

    /// Export coverage report as JSON
    pub fn to_json(&self, traffic_profile: &crate::proxy::profiler::TrafficProfile) -> Result<String, serde_json::Error> {
        let report = self.analyze(traffic_profile);
        serde_json::to_string_pretty(&report)
    }

    /// Get current timestamp as RFC3339 string
    fn current_timestamp() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};

        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();

        let secs = duration.as_secs();
        let nsecs = duration.subsec_nanos();

        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}Z",
            1970 + secs / 31556952,
            (secs % 31556952) / 2592000,
            (secs % 2592000) / 86400,
            (secs % 86400) / 3600,
            (secs % 3600) / 60,
            secs % 60,
            nsecs
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proxy::profiler::{TrafficProfile, OperationStats, UndefinedOperation};
    use std::collections::HashMap;

    fn create_test_analyzer() -> CoverageAnalyzer {
        use crate::proxy::matcher::{PathTemplate, PathSegment};
        use serde_json::json;

        let templates = vec![
            PathTemplate {
                template: "/users".to_string(),
                segments: vec![
                    PathSegment::Literal("users".to_string()),
                ],
                methods: {
                    let mut m = HashMap::new();
                    let get_op = json!({
                        "operationId": "getUsers",
                        "summary": "List all users",
                        "responses": {"200": {"description": "OK"}}
                    });
                    m.insert("get".to_string(), get_op);

                    let post_op = json!({
                        "operationId": "createUser",
                        "summary": "Create a new user",
                        "responses": {"201": {"description": "Created"}}
                    });
                    m.insert("post".to_string(), post_op);
                    m
                },
            },
            PathTemplate {
                template: "/users/{id}".to_string(),
                segments: vec![
                    PathSegment::Literal("users".to_string()),
                    PathSegment::Parameter("id".to_string()),
                ],
                methods: {
                    let mut m = HashMap::new();
                    let get_op = json!({
                        "operationId": "getUserById",
                        "summary": "Get user by ID",
                        "responses": {"200": {"description": "OK"}}
                    });
                    m.insert("get".to_string(), get_op);

                    let delete_op = json!({
                        "operationId": "deleteUser",
                        "summary": "Delete a user",
                        "description": "Permanently delete a user account",
                        "responses": {"204": {"description": "No Content"}}
                    });
                    m.insert("delete".to_string(), delete_op);
                    m
                },
            },
            PathTemplate {
                template: "/posts".to_string(),
                segments: vec![
                    PathSegment::Literal("posts".to_string()),
                ],
                methods: {
                    let mut m = HashMap::new();
                    let get_op = json!({
                        "operationId": "listPosts",
                        "summary": "List all posts",
                        "responses": {"200": {"description": "OK"}}
                    });
                    m.insert("get".to_string(), get_op);
                    m
                },
            },
        ];

        CoverageAnalyzer::new(&templates)
    }

    fn create_test_traffic_profile() -> TrafficProfile {
        TrafficProfile {
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            total_requests: 100,
            operations: vec![
                OperationStats {
                    operation_id: "getUsers".to_string(),
                    method: "get".to_string(),
                    path: "/users".to_string(),
                    call_count: 50,
                    status_codes: HashMap::new(),
                    request_content_types: HashMap::new(),
                    response_content_types: HashMap::new(),
                    parameters: crate::proxy::profiler::ParameterStats {
                        path_params: HashMap::new(),
                        query_params: HashMap::new(),
                    },
                },
                OperationStats {
                    operation_id: "getUserById".to_string(),
                    method: "get".to_string(),
                    path: "/users/{id}".to_string(),
                    call_count: 40,
                    status_codes: HashMap::new(),
                    request_content_types: HashMap::new(),
                    response_content_types: HashMap::new(),
                    parameters: crate::proxy::profiler::ParameterStats {
                        path_params: HashMap::new(),
                        query_params: HashMap::new(),
                    },
                },
                OperationStats {
                    operation_id: "deleteUser".to_string(),
                    method: "delete".to_string(),
                    path: "/users/{id}".to_string(),
                    call_count: 10,
                    status_codes: HashMap::new(),
                    request_content_types: HashMap::new(),
                    response_content_types: HashMap::new(),
                    parameters: crate::proxy::profiler::ParameterStats {
                        path_params: HashMap::new(),
                        query_params: HashMap::new(),
                    },
                },
            ],
            status_codes: HashMap::new(),
            content_types: HashMap::new(),
            undefined_operations: vec![
                UndefinedOperation {
                    method: "post".to_string(),
                    path: "/admin/users".to_string(),
                    call_count: 5,
                    first_seen: "2024-01-01T00:00:00Z".to_string(),
                    last_seen: "2024-01-01T01:00:00Z".to_string(),
                },
            ],
        }
    }

    #[test]
    fn test_coverage_analyzer_creation() {
        let analyzer = create_test_analyzer();
        assert_eq!(analyzer.defined_ops.len(), 5);
    }

    #[test]
    fn test_coverage_report_generation() {
        let analyzer = create_test_analyzer();
        let profile = create_test_traffic_profile();

        let report = analyzer.analyze(&profile);

        // Total defined: GET /users, POST /users, GET /users/{id}, DELETE /users/{id}, GET /posts
        assert_eq!(report.total_defined, 5);

        // Total called: GET /users, GET /users/{id}, DELETE /users/{id}
        assert_eq!(report.total_called, 3);

        // Coverage: 3/5 = 60%
        assert!((report.coverage_percentage - 60.0).abs() < 0.01);

        // Unused: POST /users (createUser), GET /posts (listPosts)
        assert_eq!(report.unused_operations.len(), 2);
        assert!(report.unused_operations.iter().any(|op| op.operation_id == Some("createUser".to_string())));
        assert!(report.unused_operations.iter().any(|op| op.operation_id == Some("listPosts".to_string())));

        // Undefined: POST /admin/users
        assert_eq!(report.undefined_operations.len(), 1);
        assert_eq!(report.undefined_operations[0].path, "/admin/users");

        // Called operations
        assert_eq!(report.called_operations.len(), 3);
    }

    #[test]
    fn test_call_percentages() {
        let analyzer = create_test_analyzer();
        let profile = create_test_traffic_profile();

        let report = analyzer.analyze(&profile);

        // Total calls: 50 + 40 + 10 = 100
        let get_users = report.called_operations
            .iter()
            .find(|op| op.operation_id == Some("getUsers".to_string()))
            .unwrap();
        assert!((get_users.call_percentage - 50.0).abs() < 0.01);

        let get_user_by_id = report.called_operations
            .iter()
            .find(|op| op.operation_id == Some("getUserById".to_string()))
            .unwrap();
        assert!((get_user_by_id.call_percentage - 40.0).abs() < 0.01);
    }

    #[test]
    fn test_empty_traffic_profile() {
        let analyzer = create_test_analyzer();
        let empty_profile = TrafficProfile {
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            total_requests: 0,
            operations: vec![],
            status_codes: HashMap::new(),
            content_types: HashMap::new(),
            undefined_operations: vec![],
        };

        let report = analyzer.analyze(&empty_profile);

        assert_eq!(report.total_called, 0);
        assert_eq!(report.coverage_percentage, 0.0);
        assert_eq!(report.called_operations.len(), 0);
        assert_eq!(report.unused_operations.len(), 5);
    }

    #[test]
    fn test_json_export() {
        let analyzer = create_test_analyzer();
        let profile = create_test_traffic_profile();

        let json = analyzer.to_json(&profile);
        assert!(json.is_ok());

        let parsed: serde_json::Value = serde_json::from_str(&json.unwrap()).unwrap();
        assert_eq!(parsed["totalDefined"], 5);
        assert_eq!(parsed["totalCalled"], 3);
        assert!((parsed["coveragePercentage"].as_f64().unwrap() - 60.0).abs() < 0.01);
    }

    #[test]
    fn test_operation_without_operation_id() {
        use crate::proxy::matcher::{PathTemplate, PathSegment};
        use serde_json::json;

        let templates = vec![
            PathTemplate {
                template: "/health".to_string(),
                segments: vec![PathSegment::Literal("health".to_string())],
                methods: {
                    let mut m = HashMap::new();
                    let get_op = json!({
                        "summary": "Health check endpoint",
                        "responses": {"200": {"description": "OK"}}
                    });
                    m.insert("get".to_string(), get_op);
                    m
                },
            },
        ];

        let analyzer = CoverageAnalyzer::new(&templates);
        assert_eq!(analyzer.defined_ops.len(), 1);

        let health_op = &analyzer.defined_ops["get:/health"];
        assert_eq!(health_op.operation_id, None);
        assert_eq!(health_op.summary, Some("Health check endpoint".to_string()));
    }
}
