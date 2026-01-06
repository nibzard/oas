//! Policy gates module
//!
//! Allows teams to enforce custom validation rules and policies through:
//! - Custom rule sets (team-specific policies)
//! - Allowlist/blocklist for patterns
//! - Severity tuning
//! - OPA/Rego policies (enterprise feature)

pub mod opa;

use crate::rules::Severity;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

/// Errors that can occur when loading or applying policies
#[derive(Debug, Error)]
pub enum PolicyError {
    #[error("Failed to read policy file: {0}")]
    ReadError(#[from] std::io::Error),

    #[error("Failed to parse policy file: {0}")]
    ParseError(String),

    #[error("Invalid rule pattern: {0}")]
    InvalidPattern(String),
}

/// Policy configuration for controlling rule execution
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    /// List of rule ID patterns to allow (empty = allow all)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub allow_rules: Vec<String>,

    /// List of rule ID patterns to block (empty = block none)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub block_rules: Vec<String>,

    /// Minimum severity level to report
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_severity: Option<MinSeverity>,

    /// Per-rule severity overrides
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub severity_overrides: HashMap<String, SeverityOverride>,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            allow_rules: Vec::new(),
            block_rules: Vec::new(),
            min_severity: None,
            severity_overrides: HashMap::new(),
        }
    }
}

/// Minimum severity level for reporting
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MinSeverity {
    Error,
    Warn,
    Info,
}

/// Severity override for a specific rule
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SeverityOverride {
    Error,
    Warn,
    Info,
}

impl Policy {
    /// Create a new default policy (allows all rules)
    pub fn new() -> Self {
        Self::default()
    }

    /// Load policy from a YAML or JSON file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, PolicyError> {
        let path = path.as_ref();
        let content = fs::read_to_string(path)?;

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let policy = match extension {
            "yaml" | "yml" => {
                serde_yaml::from_str(&content)
                    .map_err(|e| PolicyError::ParseError(format!("YAML parse error: {}", e)))?
            }
            "json" => {
                serde_json::from_str(&content)
                    .map_err(|e| PolicyError::ParseError(format!("JSON parse error: {}", e)))?
            }
            _ => {
                return Err(PolicyError::ParseError(format!(
                    "Unsupported file extension: .{}. Use .yaml, .yml, or .json",
                    extension
                )))
            }
        };

        Ok(policy)
    }

    /// Add an allow rule pattern
    pub fn allow_rule(mut self, pattern: String) -> Self {
        self.allow_rules.push(pattern);
        self
    }

    /// Add a block rule pattern
    pub fn block_rule(mut self, pattern: String) -> Self {
        self.block_rules.push(pattern);
        self
    }

    /// Set minimum severity level
    pub fn min_severity(mut self, severity: MinSeverity) -> Self {
        self.min_severity = Some(severity);
        self
    }

    /// Add a severity override for a specific rule
    pub fn severity_override(mut self, rule_id: String, severity: SeverityOverride) -> Self {
        self.severity_overrides.insert(rule_id, severity);
        self
    }

    /// Check if a rule should be executed based on policy
    pub fn should_run_rule(&self, rule_id: &str) -> bool {
        // Check blocklist first (blocked rules never run)
        for pattern in &self.block_rules {
            if self.matches_pattern(rule_id, pattern) {
                return false;
            }
        }

        // If allowlist is empty, allow all non-blocked rules
        if self.allow_rules.is_empty() {
            return true;
        }

        // Check allowlist (rule must match at least one pattern)
        for pattern in &self.allow_rules {
            if self.matches_pattern(rule_id, pattern) {
                return true;
            }
        }

        false
    }

    /// Get severity override for a rule (if any)
    pub fn get_severity_override(&self, rule_id: &str) -> Option<Severity> {
        self.severity_overrides
            .get(rule_id)
            .map(|override_val| match override_val {
                SeverityOverride::Error => Severity::Error,
                SeverityOverride::Warn => Severity::Warn,
                SeverityOverride::Info => Severity::Info,
            })
    }

    /// Check if an issue should be reported based on minimum severity
    pub fn should_report_issue(&self, severity: Severity) -> bool {
        match self.min_severity {
            None => true,
            Some(MinSeverity::Error) => severity == Severity::Error,
            Some(MinSeverity::Warn) => matches!(severity, Severity::Error | Severity::Warn),
            Some(MinSeverity::Info) => true,
        }
    }

    /// Match a rule ID against a glob-style pattern
    ///
    /// Patterns support:
    /// - `*` matches any sequence of characters within a segment
    /// - `**` matches across segments (e.g., "OAS31.**" matches all OAS31 rules)
    /// - Exact matches
    fn matches_pattern(&self, rule_id: &str, pattern: &str) -> bool {
        // Fast path: exact match
        if rule_id == pattern {
            return true;
        }

        // Convert glob pattern to regex
        let regex_pattern = pattern
            // Handle ** first (before * and before escaping dots)
            .replace("**", "\x01WSTR\x01")
            // Escape dots
            .replace('.', r"\.")
            // Replace * (matches within segments)
            .replace('*', r"[^.]*")
            // Now restore ** to .*
            .replace("\x01WSTR\x01", ".*");

        match regex::Regex::new(&format!("^{}$", regex_pattern)) {
            Ok(re) => re.is_match(rule_id),
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_policy_allows_all() {
        let policy = Policy::new();
        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
        assert!(policy.should_run_rule("OAS31.INFO.MISSING_TITLE"));
        assert!(policy.should_report_issue(Severity::Error));
        assert!(policy.should_report_issue(Severity::Warn));
        assert!(policy.should_report_issue(Severity::Info));
    }

    #[test]
    fn test_allow_rules() {
        let policy = Policy::new()
            .allow_rule("OAS31.STRUCT.*".to_string());

        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_PATHS"));
        assert!(!policy.should_run_rule("OAS31.INFO.MISSING_TITLE"));
    }

    #[test]
    fn test_block_rules() {
        let policy = Policy::new()
            .block_rule("OAS31.INFO.*".to_string());

        assert!(!policy.should_run_rule("OAS31.INFO.MISSING_TITLE"));
        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
    }

    #[test]
    fn test_allow_and_block_combined() {
        let policy = Policy::new()
            .allow_rule("OAS31.**".to_string())
            .block_rule("OAS31.INFO.*".to_string());

        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
        assert!(!policy.should_run_rule("OAS31.INFO.MISSING_TITLE"));
        assert!(!policy.should_run_rule("OAS30.STRUCT.MISSING_INFO"));
    }

    #[test]
    fn test_exact_match() {
        let policy = Policy::new()
            .allow_rule("OAS31.STRUCT.MISSING_INFO".to_string());

        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
        assert!(!policy.should_run_rule("OAS31.STRUCT.MISSING_PATHS"));
    }

    #[test]
    fn test_min_severity_error() {
        let policy = Policy::new()
            .min_severity(MinSeverity::Error);

        assert!(policy.should_report_issue(Severity::Error));
        assert!(!policy.should_report_issue(Severity::Warn));
        assert!(!policy.should_report_issue(Severity::Info));
    }

    #[test]
    fn test_min_severity_warn() {
        let policy = Policy::new()
            .min_severity(MinSeverity::Warn);

        assert!(policy.should_report_issue(Severity::Error));
        assert!(policy.should_report_issue(Severity::Warn));
        assert!(!policy.should_report_issue(Severity::Info));
    }

    #[test]
    fn test_severity_override() {
        let policy = Policy::new()
            .severity_override("OAS31.STRUCT.MISSING_INFO".to_string(), SeverityOverride::Warn);

        assert_eq!(
            policy.get_severity_override("OAS31.STRUCT.MISSING_INFO"),
            Some(Severity::Warn)
        );
        assert_eq!(
            policy.get_severity_override("OAS31.STRUCT.MISSING_PATHS"),
            None
        );
    }

    #[test]
    fn test_pattern_wildcard_single_segment() {
        let policy = Policy::new()
            .allow_rule("OAS31.*.MISSING_INFO".to_string());

        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
        assert!(policy.should_run_rule("OAS31.INFO.MISSING_INFO"));
        assert!(!policy.should_run_rule("OAS31.STRUCT.MISSING_PATHS"));
    }

    #[test]
    fn test_pattern_double_wildcard_multi_segment() {
        let policy = Policy::new()
            .allow_rule("OAS31.**".to_string());

        assert!(policy.should_run_rule("OAS31.STRUCT.MISSING_INFO"));
        assert!(policy.should_run_rule("OAS31.INFO.MISSING_TITLE"));
        assert!(policy.should_run_rule("OAS31.OPERATION.RESPONSES_REQUIRED"));
        assert!(!policy.should_run_rule("OAS30.STRUCT.MISSING_INFO"));
    }
}
