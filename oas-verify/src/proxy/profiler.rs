//! Traffic profiling for runtime API analysis
//!
//! Records and analyzes observed operations, status codes, content-types,
//! and parameter usage to enable drift detection and coverage analysis.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};
use std::time::SystemTime;

/// Traffic profile recording observed API behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficProfile {
    /// Profile generation timestamp
    #[serde(rename = "generatedAt")]
    pub generated_at: String,
    /// Total number of requests observed
    pub total_requests: u64,
    /// Per-operation statistics
    pub operations: Vec<OperationStats>,
    /// Status code distribution across all requests
    pub status_codes: HashMap<String, u64>,
    /// Content-type distribution
    pub content_types: HashMap<String, u64>,
    /// Undefined operations (called but not in spec)
    pub undefined_operations: Vec<UndefinedOperation>,
}

/// Statistics for a single operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationStats {
    /// Operation ID from spec
    #[serde(rename = "operationId")]
    pub operation_id: String,
    /// HTTP method
    pub method: String,
    /// Path template
    pub path: String,
    /// Number of times this operation was called
    pub call_count: u64,
    /// Status code distribution for this operation
    pub status_codes: HashMap<String, u64>,
    /// Content-type distribution for requests
    pub request_content_types: HashMap<String, u64>,
    /// Content-type distribution for responses
    pub response_content_types: HashMap<String, u64>,
    /// Parameter usage statistics
    pub parameters: ParameterStats,
}

/// Parameter usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterStats {
    /// Path parameters and their usage
    pub path_params: HashMap<String, ParamUsage>,
    /// Query parameters and their usage
    pub query_params: HashMap<String, ParamUsage>,
}

/// Usage statistics for a single parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamUsage {
    /// Parameter name
    pub name: String,
    /// Number of times this parameter was provided
    pub usage_count: u64,
    /// Unique values observed (sampled, max 100)
    pub unique_values: Vec<String>,
    /// Most common value
    pub most_common: Option<String>,
}

/// Undefined operation (called but not in spec)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndefinedOperation {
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

/// Traffic profiler for recording API behavior
#[derive(Debug, Clone)]
pub struct TrafficProfiler {
    /// Internal profile state
    state: Arc<RwLock<ProfilerState>>,
    /// Maximum unique values to track per parameter
    max_unique_values: usize,
}

/// Internal profiler state
#[derive(Debug)]
struct ProfilerState {
    /// Total request count
    total_requests: u64,
    /// Operation statistics keyed by operation ID
    operations: HashMap<String, OperationProfile>,
    /// Undefined operations keyed by "METHOD:path"
    undefined_operations: HashMap<String, UndefinedOpState>,
    /// Global status code distribution
    status_codes: HashMap<String, u64>,
    /// Global content-type distribution
    content_types: HashMap<String, u64>,
    /// Start time
    start_time: SystemTime,
}

/// Internal operation profile state
#[derive(Debug)]
struct OperationProfile {
    operation_id: String,
    method: String,
    path: String,
    call_count: u64,
    status_codes: HashMap<String, u64>,
    request_content_types: HashMap<String, u64>,
    response_content_types: HashMap<String, u64>,
    path_params: HashMap<String, ParamState>,
    query_params: HashMap<String, ParamState>,
}

/// Internal parameter state
#[derive(Debug)]
struct ParamState {
    name: String,
    usage_count: u64,
    unique_values: HashSet<String>,
    value_counts: HashMap<String, u64>,
}

/// Internal undefined operation state
#[derive(Debug)]
struct UndefinedOpState {
    method: String,
    path: String,
    call_count: u64,
    first_seen: SystemTime,
    last_seen: SystemTime,
}

impl TrafficProfiler {
    /// Create a new traffic profiler
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(ProfilerState {
                total_requests: 0,
                operations: HashMap::new(),
                undefined_operations: HashMap::new(),
                status_codes: HashMap::new(),
                content_types: HashMap::new(),
                start_time: SystemTime::now(),
            })),
            max_unique_values: 100,
        }
    }

    /// Record a request/response pair
    ///
    /// # Arguments
    /// * `operation_id` - Operation ID from spec (None if undefined operation)
    /// * `method` - HTTP method
    /// * `path` - Request path
    /// * `path_template` - Path template from spec (e.g., "/users/{id}")
    /// * `status_code` - Response status code
    /// * `request_content_type` - Request content-type header
    /// * `response_content_type` - Response content-type header
    /// * `path_params` - Path parameter values
    /// * `query_params` - Query parameter values
    pub fn record_request(
        &self,
        operation_id: Option<&str>,
        method: &str,
        path: &str,
        path_template: Option<&str>,
        status_code: u16,
        request_content_type: Option<&str>,
        response_content_type: Option<&str>,
        path_params: &HashMap<String, String>,
        query_params: &HashMap<String, String>,
    ) {
        let mut state = self.state.write().unwrap();

        state.total_requests += 1;

        // Record status code
        let status_str = status_code.to_string();
        *state.status_codes.entry(status_str.clone()).or_insert(0) += 1;

        // Record content types
        if let Some(ct) = response_content_type {
            let ct_base = ct.split(';').next().unwrap_or(ct).to_string();
            *state.content_types.entry(ct_base).or_insert(0) += 1;
        }

        if let Some(op_id) = operation_id {
            // Defined operation - record in operations
            let op_profile = state.operations.entry(op_id.to_string()).or_insert_with(|| {
                OperationProfile {
                    operation_id: op_id.to_string(),
                    method: method.to_string(),
                    path: path_template.unwrap_or(path).to_string(),
                    call_count: 0,
                    status_codes: HashMap::new(),
                    request_content_types: HashMap::new(),
                    response_content_types: HashMap::new(),
                    path_params: HashMap::new(),
                    query_params: HashMap::new(),
                }
            });

            op_profile.call_count += 1;
            *op_profile.status_codes.entry(status_str).or_insert(0) += 1;

            if let Some(ct) = request_content_type {
                let ct_base = ct.split(';').next().unwrap_or(ct).to_string();
                *op_profile.request_content_types.entry(ct_base).or_insert(0) += 1;
            }

            if let Some(ct) = response_content_type {
                let ct_base = ct.split(';').next().unwrap_or(ct).to_string();
                *op_profile.response_content_types.entry(ct_base).or_insert(0) += 1;
            }

            // Record path parameters
            for (name, value) in path_params {
                let param = op_profile.path_params.entry(name.clone()).or_insert_with(|| {
                    ParamState {
                        name: name.clone(),
                        usage_count: 0,
                        unique_values: HashSet::new(),
                        value_counts: HashMap::new(),
                    }
                });
                param.usage_count += 1;
                if param.unique_values.len() < self.max_unique_values {
                    param.unique_values.insert(value.clone());
                }
                *param.value_counts.entry(value.clone()).or_insert(0) += 1;
            }

            // Record query parameters
            for (name, value) in query_params {
                let param = op_profile.query_params.entry(name.clone()).or_insert_with(|| {
                    ParamState {
                        name: name.clone(),
                        usage_count: 0,
                        unique_values: HashSet::new(),
                        value_counts: HashMap::new(),
                    }
                });
                param.usage_count += 1;
                if param.unique_values.len() < self.max_unique_values {
                    param.unique_values.insert(value.clone());
                }
                *param.value_counts.entry(value.clone()).or_insert(0) += 1;
            }
        } else {
            // Undefined operation
            let key = format!("{}:{}", method, path);
            let undef = state.undefined_operations.entry(key).or_insert_with(|| {
                UndefinedOpState {
                    method: method.to_string(),
                    path: path.to_string(),
                    call_count: 0,
                    first_seen: SystemTime::now(),
                    last_seen: SystemTime::now(),
                }
            });

            undef.call_count += 1;
            undef.last_seen = SystemTime::now();
        }
    }

    /// Generate a traffic profile report
    pub fn generate_profile(&self) -> TrafficProfile {
        let state = self.state.read().unwrap();

        let generated_at = humantime_to_rfc3339(SystemTime::now());

        let operations: Vec<OperationStats> = state
            .operations
            .values()
            .map(|op| OperationStats {
                operation_id: op.operation_id.clone(),
                method: op.method.clone(),
                path: op.path.clone(),
                call_count: op.call_count,
                status_codes: op.status_codes.clone(),
                request_content_types: op.request_content_types.clone(),
                response_content_types: op.response_content_types.clone(),
                parameters: ParameterStats {
                    path_params: convert_param_states(&op.path_params),
                    query_params: convert_param_states(&op.query_params),
                },
            })
            .collect();

        let undefined_operations: Vec<UndefinedOperation> = state
            .undefined_operations
            .values()
            .map(|undef| UndefinedOperation {
                method: undef.method.clone(),
                path: undef.path.clone(),
                call_count: undef.call_count,
                first_seen: humantime_to_rfc3339(undef.first_seen),
                last_seen: humantime_to_rfc3339(undef.last_seen),
            })
            .collect();

        TrafficProfile {
            generated_at,
            total_requests: state.total_requests,
            operations,
            status_codes: state.status_codes.clone(),
            content_types: state.content_types.clone(),
            undefined_operations,
        }
    }

    /// Export profile as JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let profile = self.generate_profile();
        serde_json::to_string_pretty(&profile)
    }

    /// Get total request count
    pub fn total_requests(&self) -> u64 {
        self.state.read().unwrap().total_requests
    }

    /// Get operation count
    pub fn operation_count(&self) -> usize {
        self.state.read().unwrap().operations.len()
    }

    /// Get undefined operation count
    pub fn undefined_operation_count(&self) -> usize {
        self.state.read().unwrap().undefined_operations.len()
    }

    /// Reset the profiler
    pub fn reset(&self) {
        let mut state = self.state.write().unwrap();
        *state = ProfilerState {
            total_requests: 0,
            operations: HashMap::new(),
            undefined_operations: HashMap::new(),
            status_codes: HashMap::new(),
            content_types: HashMap::new(),
            start_time: SystemTime::now(),
        };
    }
}

impl Default for TrafficProfiler {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert parameter states to usage stats
fn convert_param_states(states: &HashMap<String, ParamState>) -> HashMap<String, ParamUsage> {
    states
        .iter()
        .map(|(name, state)| {
            let most_common = state
                .value_counts
                .iter()
                .max_by_key(|(_, count)| *count)
                .map(|(value, _)| value.clone());

            let unique_values: Vec<String> = state
                .unique_values
                .iter()
                .take(100)
                .cloned()
                .collect();

            (
                name.clone(),
                ParamUsage {
                    name: state.name.clone(),
                    usage_count: state.usage_count,
                    unique_values,
                    most_common,
                },
            )
        })
        .collect()
}

/// Convert SystemTime to RFC3339 string
fn humantime_to_rfc3339(time: SystemTime) -> String {
    use std::time::UNIX_EPOCH;

    let duration = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = duration.as_secs();
    let nsecs = duration.subsec_nanos();

    // Format as RFC3339
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}Z",
        1970 + secs / 31556952, // Approximate year
        (secs % 31556952) / 2592000, // Approximate month
        (secs % 2592000) / 86400, // Day
        (secs % 86400) / 3600, // Hour
        (secs % 3600) / 60, // Minute
        secs % 60, // Second
        nsecs // Nanoseconds
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use serde_json::Value;

    #[test]
    fn test_profiler_creation() {
        let profiler = TrafficProfiler::new();
        assert_eq!(profiler.total_requests(), 0);
        assert_eq!(profiler.operation_count(), 0);
        assert_eq!(profiler.undefined_operation_count(), 0);
    }

    #[test]
    fn test_record_defined_operation() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("getUsers"),
            "GET",
            "/users",
            Some("/users"),
            200,
            None,
            Some("application/json"),
            &HashMap::new(),
            &{
                let mut m = HashMap::new();
                m.insert("limit".to_string(), "10".to_string());
                m
            },
        );

        assert_eq!(profiler.total_requests(), 1);
        assert_eq!(profiler.operation_count(), 1);
        assert_eq!(profiler.undefined_operation_count(), 0);
    }

    #[test]
    fn test_record_undefined_operation() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            None,
            "GET",
            "/undefined",
            None,
            404,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        assert_eq!(profiler.total_requests(), 1);
        assert_eq!(profiler.operation_count(), 0);
        assert_eq!(profiler.undefined_operation_count(), 1);
    }

    #[test]
    fn test_multiple_requests_same_operation() {
        let profiler = TrafficProfiler::new();

        for _ in 0..5 {
            profiler.record_request(
                Some("getUsers"),
                "GET",
                "/users",
                Some("/users"),
                200,
                None,
                Some("application/json"),
                &HashMap::new(),
                &HashMap::new(),
            );
        }

        assert_eq!(profiler.total_requests(), 5);
        assert_eq!(profiler.operation_count(), 1);

        let profile = profiler.generate_profile();
        assert_eq!(profile.operations.len(), 1);
        assert_eq!(profile.operations[0].call_count, 5);
    }

    #[test]
    fn test_parameter_tracking() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("getUserById"),
            "GET",
            "/users/123",
            Some("/users/{id}"),
            200,
            None,
            Some("application/json"),
            &{
                let mut m = HashMap::new();
                m.insert("id".to_string(), "123".to_string());
                m
            },
            &HashMap::new(),
        );

        let profile = profiler.generate_profile();
        assert_eq!(profile.operations.len(), 1);

        let params = &profile.operations[0].parameters;
        assert_eq!(params.path_params.len(), 1);
        assert!(params.path_params.contains_key("id"));
    }

    #[test]
    fn test_status_code_distribution() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("getUsers"),
            "GET",
            "/users",
            Some("/users"),
            200,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        profiler.record_request(
            Some("getUsers"),
            "GET",
            "/users",
            Some("/users"),
            404,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        let profile = profiler.generate_profile();
        assert_eq!(profile.operations[0].status_codes.get("200"), Some(&1));
        assert_eq!(profile.operations[0].status_codes.get("404"), Some(&1));
    }

    #[test]
    fn test_content_type_tracking() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("createUser"),
            "POST",
            "/users",
            Some("/users"),
            201,
            Some("application/json"),
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        let profile = profiler.generate_profile();
        assert_eq!(
            profile.operations[0].request_content_types.get("application/json"),
            Some(&1)
        );
        assert_eq!(
            profile.operations[0].response_content_types.get("application/json"),
            Some(&1)
        );
    }

    #[test]
    fn test_unique_parameter_values() {
        let profiler = TrafficProfiler::new();

        for i in 1..=10 {
            profiler.record_request(
                Some("getUserById"),
                "GET",
                &format!("/users/{}", i),
                Some("/users/{id}"),
                200,
                None,
                Some("application/json"),
                &{
                    let mut m = HashMap::new();
                    m.insert("id".to_string(), i.to_string());
                    m
                },
                &HashMap::new(),
            );
        }

        let profile = profiler.generate_profile();
        let id_param = &profile.operations[0].parameters.path_params["id"];
        assert_eq!(id_param.unique_values.len(), 10);
        assert_eq!(id_param.usage_count, 10);
    }

    #[test]
    fn test_most_common_parameter_value() {
        let profiler = TrafficProfiler::new();

        // Call with "active" 5 times
        for _ in 0..5 {
            profiler.record_request(
                Some("getUsers"),
                "GET",
                "/users",
                Some("/users"),
                200,
                None,
                Some("application/json"),
                &HashMap::new(),
                &{
                    let mut m = HashMap::new();
                    m.insert("status".to_string(), "active".to_string());
                    m
                },
            );
        }

        // Call with "inactive" 2 times
        for _ in 0..2 {
            profiler.record_request(
                Some("getUsers"),
                "GET",
                "/users",
                Some("/users"),
                200,
                None,
                Some("application/json"),
                &HashMap::new(),
                &{
                    let mut m = HashMap::new();
                    m.insert("status".to_string(), "inactive".to_string());
                    m
                },
            );
        }

        let profile = profiler.generate_profile();
        let status_param = &profile.operations[0].parameters.query_params["status"];
        assert_eq!(status_param.most_common, Some("active".to_string()));
    }

    #[test]
    fn test_reset() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("getUsers"),
            "GET",
            "/users",
            Some("/users"),
            200,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        assert_eq!(profiler.total_requests(), 1);

        profiler.reset();
        assert_eq!(profiler.total_requests(), 0);
        assert_eq!(profiler.operation_count(), 0);
    }

    #[test]
    fn test_json_export() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("getUsers"),
            "GET",
            "/users",
            Some("/users"),
            200,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        let json = profiler.to_json();
        assert!(json.is_ok());

        let parsed: Value = serde_json::from_str(&json.unwrap()).unwrap();
        assert_eq!(parsed["total_requests"], 1);
        assert_eq!(parsed["operations"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_global_status_distribution() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("op1"),
            "GET",
            "/op1",
            Some("/op1"),
            200,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        profiler.record_request(
            Some("op2"),
            "GET",
            "/op2",
            Some("/op2"),
            404,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        let profile = profiler.generate_profile();
        assert_eq!(profile.status_codes.get("200"), Some(&1));
        assert_eq!(profile.status_codes.get("404"), Some(&1));
    }

    #[test]
    fn test_global_content_type_distribution() {
        let profiler = TrafficProfiler::new();

        profiler.record_request(
            Some("op1"),
            "GET",
            "/op1",
            Some("/op1"),
            200,
            None,
            Some("application/json"),
            &HashMap::new(),
            &HashMap::new(),
        );

        profiler.record_request(
            Some("op2"),
            "GET",
            "/op2",
            Some("/op2"),
            200,
            None,
            Some("text/html"),
            &HashMap::new(),
            &HashMap::new(),
        );

        let profile = profiler.generate_profile();
        assert_eq!(profile.content_types.get("application/json"), Some(&1));
        assert_eq!(profile.content_types.get("text/html"), Some(&1));
    }
}
