//! OPA policy evaluation engine
//!
//! Handles loading WASM modules and evaluating Rego policies.

use super::{context::PolicyContext, OpaConfig, OpaError, OpaResult};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

/// Policy evaluation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDecision {
    /// Whether the policy allows the operation
    pub allow: bool,

    /// Reason for the decision
    pub reason: String,

    /// Policy ID/rule that made the decision
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_id: Option<String>,

    /// Violations (if denied)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub violations: Vec<PolicyViolation>,

    /// Evaluation duration in milliseconds
    pub eval_duration_ms: u64,
}

/// Individual policy violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyViolation {
    /// Rule that was violated
    pub rule: String,

    /// Human-readable message
    pub message: String,

    /// Additional context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<JsonObject>,
}

type JsonObject = HashMap<String, JsonValue>;

/// OPA policy engine
pub struct OpaEngine {
    /// WASM module bytes
    module_bytes: Vec<u8>,

    /// Policy data
    data: HashMap<String, JsonValue>,

    /// Entry point rule
    entry_point: String,
}

impl OpaEngine {
    /// Create a new OPA engine from a configuration
    pub async fn new(config: &OpaConfig) -> OpaResult<Self> {
        let policy_dir = Path::new(&config.policy_dir);

        // Find the WASM module
        let module_path = Self::find_wasm_module(policy_dir)?;

        // Load the module
        let module_bytes = tokio::fs::read(&module_path)
            .await
            .map_err(|e| OpaError::ModuleLoadError(format!("Failed to read {}: {}", module_path.display(), e)))?;

        // Load policy data if present
        let data = Self::load_policy_data(policy_dir).await?;

        Ok(Self {
            module_bytes,
            data,
            entry_point: config.entry_point.clone(),
        })
    }

    /// Find the WASM module in the policy directory
    fn find_wasm_module(dir: &Path) -> OpaResult<std::path::PathBuf> {
        let entries = fs::read_dir(dir)
            .map_err(|e| OpaError::ModuleLoadError(format!("Failed to read directory: {}", e)))?;

        let mut wasm_files = Vec::new();

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                if ext == "wasm" {
                    wasm_files.push(path);
                }
            }
        }

        match wasm_files.len() {
            0 => Err(OpaError::NoModuleFound),
            1 => Ok(wasm_files.into_iter().next().unwrap()),
            _ => {
                let names = wasm_files.iter()
                    .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(OpaError::MultipleModules(names))
            }
        }
    }

    /// Load policy data from data.json or data.yaml
    async fn load_policy_data(dir: &Path) -> OpaResult<HashMap<String, JsonValue>> {
        let data_json = dir.join("data.json");
        let data_yaml = dir.join("data.yaml");

        let data = if data_json.exists() {
            let content = tokio::fs::read_to_string(&data_json).await?;
            serde_json::from_str(&content)?
        } else if data_yaml.exists() {
            let content = tokio::fs::read_to_string(&data_yaml).await?;
            serde_yaml::from_str(&content)
                .map_err(|e| OpaError::InitializationError(format!("Failed to parse data.yaml: {}", e)))?
        } else {
            HashMap::new()
        };

        Ok(data)
    }

    /// Evaluate a policy against a context
    pub async fn evaluate(&self, ctx: &PolicyContext) -> OpaResult<PolicyDecision> {
        let start = Instant::now();

        // Build the input JSON
        let input = ctx.to_json_value()
            .map_err(|e| OpaError::ContextError(format!("Failed to serialize context: {}", e)))?;

        // Convert to HashMap for opa-wasm
        let input_map = Self::json_to_hashmap(&input)?;

        // Create WASM runtime
        let mut config = opa_wasm::wasmtime::Config::new();
        config.async_support(true);
        let engine = opa_wasm::wasmtime::Engine::new(&config)
            .map_err(|e| OpaError::InitializationError(format!("Failed to create WASM engine: {}", e)))?;

        let module = opa_wasm::wasmtime::Module::new(&engine, &self.module_bytes)
            .map_err(|e| OpaError::InitializationError(format!("Failed to load WASM module: {}", e)))?;

        let mut store = opa_wasm::wasmtime::Store::new(&engine, ());

        // Create runtime and evaluate
        let runtime = opa_wasm::Runtime::new(&mut store, &module).await
            .map_err(|e| OpaError::InitializationError(format!("Failed to initialize runtime: {}", e)))?;

        let policy = runtime.with_data(&mut store, &self.data).await
            .map_err(|e| OpaError::InitializationError(format!("Failed to set policy data: {}", e)))?;

        // Evaluate the entry point
        let result: JsonValue = policy.evaluate(&mut store, &self.entry_point, &input_map).await
            .map_err(|e| OpaError::EvaluationError(format!("Policy evaluation failed: {}", e)))?;

        let duration = start.elapsed().as_millis() as u64;

        // Parse the result
        Self::parse_result(result, duration)
    }

    /// Convert JsonValue to HashMap<String, JsonValue>
    fn json_to_hashmap(value: &JsonValue) -> OpaResult<HashMap<String, JsonValue>> {
        match value {
            JsonValue::Object(map) => {
                let mut result = HashMap::new();
                for (k, v) in map {
                    result.insert(k.clone(), v.clone());
                }
                Ok(result)
            }
            _ => Err(OpaError::ContextError("Input must be a JSON object".to_string())),
        }
    }

    /// Parse the evaluation result into a PolicyDecision
    fn parse_result(result: JsonValue, duration: u64) -> OpaResult<PolicyDecision> {
        // Result can be:
        // 1. A boolean: true -> allow, false -> deny
        // 2. An object with allow/reason/violations

        match result {
            JsonValue::Bool(allow) => {
                Ok(PolicyDecision {
                    allow,
                    reason: if allow {
                        "Policy satisfied".to_string()
                    } else {
                        "Policy denied".to_string()
                    },
                    policy_id: None,
                    violations: Vec::new(),
                    eval_duration_ms: duration,
                })
            }
            JsonValue::Object(obj) => {
                let allow = obj.get("allow")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                let reason = obj.get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or(if allow { "Policy satisfied" } else { "Policy denied" })
                    .to_string();

                let policy_id = obj.get("policy_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                let violations = obj.get("violations")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| Self::parse_violation(v))
                            .collect()
                    })
                    .unwrap_or_default();

                Ok(PolicyDecision {
                    allow,
                    reason,
                    policy_id,
                    violations,
                    eval_duration_ms: duration,
                })
            }
            _ => {
                // Default: treat truthy values as allow
                let allow = !result.is_null()
                    && !result.as_bool().map(|b| !b).unwrap_or(false);

                Ok(PolicyDecision {
                    allow,
                    reason: if allow {
                        "Policy satisfied".to_string()
                    } else {
                        "Policy denied".to_string()
                    },
                    policy_id: None,
                    violations: Vec::new(),
                    eval_duration_ms: duration,
                })
            }
        }
    }

    /// Parse a violation from JSON
    fn parse_violation(value: &JsonValue) -> Option<PolicyViolation> {
        let obj = value.as_object()?;

        let rule = obj.get("rule")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let message = obj.get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("No message")
            .to_string();

        let context = obj.get("context")
            .and_then(|v| v.as_object())
            .map(|obj| {
                obj.iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.clone())))
                    .collect()
            });

        Some(PolicyViolation {
            rule,
            message,
            context,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_wasm_module_none() {
        let dir = tempfile::tempdir().unwrap();
        let result = OpaEngine::find_wasm_module(dir.path());
        assert!(matches!(result, Err(OpaError::NoModuleFound)));
    }

    #[test]
    fn test_find_wasm_module_single() {
        let dir = tempfile::tempdir().unwrap();
        let wasm_path = dir.path().join("policy.wasm");
        fs::write(&wasm_path, b"fake wasm").unwrap();

        let result = OpaEngine::find_wasm_module(dir.path()).unwrap();
        assert_eq!(result, wasm_path);
    }

    #[test]
    fn test_find_wasm_module_multiple() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("policy1.wasm"), b"fake1").unwrap();
        fs::write(dir.path().join("policy2.wasm"), b"fake2").unwrap();

        let result = OpaEngine::find_wasm_module(dir.path());
        assert!(matches!(result, Err(OpaError::MultipleModules(_))));
    }

    #[test]
    fn test_parse_result_bool() {
        let result = OpaEngine::parse_result(JsonValue::Bool(true), 5).unwrap();
        assert!(result.allow);
        assert_eq!(result.reason, "Policy satisfied");
        assert_eq!(result.eval_duration_ms, 5);
    }

    #[test]
    fn test_parse_result_object() {
        let json = r#"{
            "allow": false,
            "reason": "Breaking changes detected",
            "policy_id": "no-breaking-changes",
            "violations": [
                {
                    "rule": "breaking_change",
                    "message": "Payment endpoint removed"
                }
            ]
        }"#;

        let value: JsonValue = serde_json::from_str(json).unwrap();
        let result = OpaEngine::parse_result(value, 10).unwrap();

        assert!(!result.allow);
        assert_eq!(result.reason, "Breaking changes detected");
        assert_eq!(result.policy_id, Some("no-breaking-changes".to_string()));
        assert_eq!(result.violations.len(), 1);
        assert_eq!(result.violations[0].rule, "breaking_change");
        assert_eq!(result.violations[0].message, "Payment endpoint removed");
    }

    #[test]
    fn test_json_to_hashmap() {
        let json = r#"{"key": "value", "nested": {"a": 1}}"#;
        let value: JsonValue = serde_json::from_str(json).unwrap();

        let result = OpaEngine::json_to_hashmap(&value).unwrap();
        assert_eq!(result.get("key").unwrap(), &JsonValue::String("value".to_string()));
        assert!(result.get("nested").is_some());
    }

    #[test]
    fn test_json_to_hashmap_invalid() {
        let value = JsonValue::String("not an object".to_string());
        assert!(OpaEngine::json_to_hashmap(&value).is_err());
    }
}
