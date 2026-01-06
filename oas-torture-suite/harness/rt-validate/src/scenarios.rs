//! Test scenarios for runtime validation
//!
//! Predefined scenarios for testing runtime validation features
//! including undefined operations, schema drift, deprecated usage,
//! and status code mismatches.

use serde::{Deserialize, Serialize};

use crate::proxy_client::ProxyRequest;

/// Outcome of a test scenario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScenarioOutcome {
    /// Scenario passed as expected
    Pass,
    /// Scenario failed unexpectedly
    Fail { reason: String },
    /// Scenario detected the expected violation
    ViolationDetected { violation_type: String },
}

/// Test scenario for runtime validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestScenario {
    pub name: String,
    pub description: String,
    pub rule_id: String,
    pub requests: Vec<ProxyRequest>,
    pub expected_outcome: ScenarioOutcome,
}

/// Predefined test scenarios
pub struct Scenarios;

impl Scenarios {
    /// Scenario: Call an undefined operation
    pub fn undefined_operation() -> TestScenario {
        TestScenario {
            name: "undefined-operation".to_string(),
            description: "Call an operation not defined in the OpenAPI spec".to_string(),
            rule_id: "OAS31.RUNTIME.UNDEFINED_OPERATION".to_string(),
            requests: vec![
                ProxyRequest {
                    method: reqwest::Method::GET,
                    path: "/api/undefined".to_string(),
                    query_params: None,
                    headers: None,
                    body: None,
                },
            ],
            expected_outcome: ScenarioOutcome::ViolationDetected {
                violation_type: "UNDEFINED_OPERATION".to_string(),
            },
        }
    }

    /// Scenario: Schema drift - extra field in response
    pub fn schema_drift_extra_field() -> TestScenario {
        TestScenario {
            name: "schema-drift-extra-field".to_string(),
            description: "Response contains field not defined in schema".to_string(),
            rule_id: "OAS31.RUNTIME.SCHEMA_DRIFT".to_string(),
            requests: vec![
                ProxyRequest {
                    method: reqwest::Method::GET,
                    path: "/api/users/1".to_string(),
                    query_params: None,
                    headers: None,
                    body: None,
                },
            ],
            expected_outcome: ScenarioOutcome::ViolationDetected {
                violation_type: "SCHEMA_DRIFT".to_string(),
            },
        }
    }

    /// Scenario: Schema drift - wrong field type
    pub fn schema_drift_wrong_type() -> TestScenario {
        TestScenario {
            name: "schema-drift-wrong-type".to_string(),
            description: "Response field has different type than schema".to_string(),
            rule_id: "OAS31.RUNTIME.SCHEMA_DRIFT".to_string(),
            requests: vec![
                ProxyRequest {
                    method: reqwest::Method::GET,
                    path: "/api/users/1".to_string(),
                    query_params: None,
                    headers: None,
                    body: None,
                },
            ],
            expected_outcome: ScenarioOutcome::ViolationDetected {
                violation_type: "SCHEMA_DRIFT".to_string(),
            },
        }
    }

    /// Scenario: Use deprecated field
    pub fn deprecated_field_usage() -> TestScenario {
        TestScenario {
            name: "deprecated-field-usage".to_string(),
            description: "Request contains field marked as deprecated".to_string(),
            rule_id: "OAS31.RUNTIME.DEPRECATED_USAGE".to_string(),
            requests: vec![
                ProxyRequest {
                    method: reqwest::Method::POST,
                    path: "/api/users".to_string(),
                    query_params: None,
                    headers: None,
                    body: Some(serde_json::json!({
                        "name": "John Doe",
                        "legacyField": "old value",
                    })),
                },
            ],
            expected_outcome: ScenarioOutcome::ViolationDetected {
                violation_type: "DEPRECATED_USAGE".to_string(),
            },
        }
    }

    /// Scenario: Undefined status code in response
    pub fn status_code_mismatch() -> TestScenario {
        TestScenario {
            name: "status-code-mismatch".to_string(),
            description: "Response returns status code not defined in spec".to_string(),
            rule_id: "OAS31.RUNTIME.STATUS_CODE_MISMATCH".to_string(),
            requests: vec![
                ProxyRequest {
                    method: reqwest::Method::GET,
                    path: "/api/users/1".to_string(),
                    query_params: None,
                    headers: None,
                    body: None,
                },
            ],
            expected_outcome: ScenarioOutcome::ViolationDetected {
                violation_type: "STATUS_CODE_MISMATCH".to_string(),
            },
        }
    }

    /// Scenario: Valid request (should pass)
    pub fn valid_request() -> TestScenario {
        TestScenario {
            name: "valid-request".to_string(),
            description: "Valid request matching the specification".to_string(),
            rule_id: "OAS31.RUNTIME.*".to_string(),
            requests: vec![
                ProxyRequest {
                    method: reqwest::Method::GET,
                    path: "/api/users".to_string(),
                    query_params: Some(vec![("limit".to_string(), "10".to_string())]),
                    headers: None,
                    body: None,
                },
            ],
            expected_outcome: ScenarioOutcome::Pass,
        }
    }

    /// Get all predefined scenarios
    pub fn all() -> Vec<TestScenario> {
        vec![
            Self::undefined_operation(),
            Self::schema_drift_extra_field(),
            Self::schema_drift_wrong_type(),
            Self::deprecated_field_usage(),
            Self::status_code_mismatch(),
            Self::valid_request(),
        ]
    }

    /// Get scenarios by rule ID
    pub fn by_rule(rule_id: &str) -> Vec<TestScenario> {
        Self::all()
            .into_iter()
            .filter(|s| s.rule_id == rule_id || rule_id.ends_with("*"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scenario_creation() {
        let scenario = Scenarios::undefined_operation();
        assert_eq!(scenario.name, "undefined-operation");
        assert_eq!(scenario.rule_id, "OAS31.RUNTIME.UNDEFINED_OPERATION");
        assert_eq!(scenario.requests.len(), 1);
    }

    #[test]
    fn test_all_scenarios() {
        let scenarios = Scenarios::all();
        assert!(!scenarios.is_empty());
    }

    #[test]
    fn test_filter_by_rule() {
        let scenarios = Scenarios::by_rule("OAS31.RUNTIME.SCHEMA_DRIFT");
        assert!(!scenarios.is_empty());
        for s in scenarios {
            assert!(s.rule_id.contains("SCHEMA_DRIFT") || s.rule_id.ends_with("*"));
        }
    }
}
