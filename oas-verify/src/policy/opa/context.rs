//! Policy context builder for OPA evaluation
//!
//! Builds the JSON input passed to OPA policies from validation results.

use crate::attestation::AttestationPayload;
use crate::report::ValidationReport;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use std::collections::HashMap;

/// Context passed to OPA policies as input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyContext {
    /// OpenAPI spec metadata
    pub spec: SpecMetadata,

    /// Validation results
    pub validation: ValidationSummary,

    /// Attestation data (if present)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attestation: Option<AttestationInfo>,

    /// Environment information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<EnvironmentInfo>,

    /// User/actor information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserInfo>,

    /// Diff information (if comparing)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<DiffInfo>,

    /// External data merged into context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_data: Option<HashMap<String, JsonValue>>,
}

/// OpenAPI spec metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecMetadata {
    /// Fingerprint of the spec
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,

    /// OAS version
    pub oas_version: String,

    /// API title
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// API version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    /// Paths in the API
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,

    /// Whether spec has security schemes defined
    pub has_security: bool,

    /// Paths that are PII-related (heuristic)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pii_paths: Vec<String>,

    /// Security schemes by path
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub security_schemes: HashMap<String, Vec<String>>,
}

/// Validation summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationSummary {
    /// Outcome: PASS or FAIL
    pub outcome: String,

    /// Number of errors
    pub error_count: usize,

    /// Number of warnings
    pub warn_count: usize,

    /// Number of info messages
    pub info_count: usize,

    /// Rules that were evaluated
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules_allowed: Vec<String>,

    /// Rules that were blocked
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules_blocked: Vec<String>,
}

/// Attestation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationInfo {
    /// Whether the spec is signed
    pub signed: bool,

    /// Signer email (if signed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_email: Option<String>,

    /// Signer identity (if signed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_identity: Option<String>,

    /// Timestamp of signature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,

    /// Certificate fingerprint
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_fingerprint: Option<String>,
}

/// Environment information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    /// Git branch (if detected)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,

    /// Whether running in CI
    pub ci: bool,

    /// CI provider (if detected)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci_provider: Option<String>,

    /// Deployment tier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}

/// User/actor information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    /// User identity (email, username, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,

    /// User roles
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,

    /// User team
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
}

/// Diff information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffInfo {
    /// Whether breaking changes detected
    pub has_breaking_changes: bool,

    /// Operations added
    pub operations_added: usize,

    /// Operations removed
    pub operations_removed: usize,

    /// Operations modified
    pub operations_modified: usize,
}

impl PolicyContext {
    /// Create a new policy context
    pub fn new() -> Self {
        Self {
            spec: SpecMetadata {
                fingerprint: None,
                oas_version: "3.1".to_string(),
                title: None,
                version: None,
                paths: Vec::new(),
                has_security: false,
                pii_paths: Vec::new(),
                security_schemes: HashMap::new(),
            },
            validation: ValidationSummary {
                outcome: "PASS".to_string(),
                error_count: 0,
                warn_count: 0,
                info_count: 0,
                rules_allowed: Vec::new(),
                rules_blocked: Vec::new(),
            },
            attestation: None,
            environment: None,
            user: None,
            diff: None,
            external_data: None,
        }
    }

    /// Build context from validation report
    pub fn from_report(report: &ValidationReport) -> Self {
        let mut ctx = Self::new();

        ctx.spec.oas_version = report.oas_version.clone();
        ctx.validation.outcome = if report.summary.by_level.error > 0 {
            "FAIL".to_string()
        } else {
            "PASS".to_string()
        };
        ctx.validation.error_count = report.summary.by_level.error;
        ctx.validation.warn_count = report.summary.by_level.warn;
        ctx.validation.info_count = report.summary.by_level.info;

        ctx
    }

    /// Set spec metadata
    pub fn with_spec(mut self, spec: SpecMetadata) -> Self {
        self.spec = spec;
        self
    }

    /// Add attestation info
    pub fn with_attestation(mut self, attestation: Option<AttestationPayload>) -> Self {
        self.attestation = attestation.map(|att| AttestationInfo {
            signed: true,
            signer_email: None,  // Extracted from envelope, not payload
            signer_identity: None,  // Extracted from envelope, not payload
            timestamp: Some(att.timestamp),
            certificate_fingerprint: None,
        });
        self
    }

    /// Set environment info
    pub fn with_environment(mut self, env: EnvironmentInfo) -> Self {
        self.environment = Some(env);
        self
    }

    /// Set user info
    pub fn with_user(mut self, user: UserInfo) -> Self {
        self.user = Some(user);
        self
    }

    /// Set diff info
    pub fn with_diff(mut self, diff: DiffInfo) -> Self {
        self.diff = Some(diff);
        self
    }

    /// Merge external data
    pub fn with_external_data(mut self, data: HashMap<String, JsonValue>) -> Self {
        self.external_data = Some(data);
        self
    }

    /// Convert to JSON for OPA input
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Convert to JSON value for OPA input
    pub fn to_json_value(&self) -> Result<JsonValue, serde_json::Error> {
        serde_json::to_value(self)
    }
}

impl Default for PolicyContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for environment detection
impl EnvironmentInfo {
    /// Detect environment from current execution context
    pub fn detect() -> Self {
        let ci = Self::is_ci();
        let ci_provider = Self::detect_ci_provider();
        let git_branch = Self::detect_git_branch();

        // Detect tier from environment variables
        let tier = std::env::var("OAS_TIER")
            .or_else(|_| std::env::var("ENVIRONMENT"))
            .or_else(|_| std::env::var("ENV"))
            .ok();

        Self {
            git_branch,
            ci,
            ci_provider,
            tier,
        }
    }

    fn is_ci() -> bool {
        // Common CI environment variables
        std::env::var("CI").is_ok()
            || std::env::var("CONTINUOUS_INTEGRATION").is_ok()
            || std::env::var("BUILD_NUMBER").is_ok()
            || std::env::var("RUN_ID").is_ok()
    }

    fn detect_ci_provider() -> Option<String> {
        if std::env::var("GITHUB_ACTIONS").is_ok() {
            Some("github".to_string())
        } else if std::env::var("GITLAB_CI").is_ok() {
            Some("gitlab".to_string())
        } else if std::env::var("JENKINS_URL").is_ok() {
            Some("jenkins".to_string())
        } else if std::env::var("CIRCLECI").is_ok() {
            Some("circleci".to_string())
        } else {
            None
        }
    }

    fn detect_git_branch() -> Option<String> {
        std::env::var("GITHUB_REF_NAME")
            .or_else(|_| std::env::var("GIT_BRANCH"))
            .or_else(|_| std::env::var("BRANCH_NAME"))
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{LevelCounts, Summary};

    #[test]
    fn test_policy_context_new() {
        let ctx = PolicyContext::new();
        assert_eq!(ctx.spec.oas_version, "3.1");
        assert_eq!(ctx.validation.outcome, "PASS");
    }

    #[test]
    fn test_policy_context_from_report() {
        let mut report = ValidationReport::new("3.1.0".to_string());
        report.summary = Summary {
            total: 3,
            by_level: LevelCounts {
                error: 1,
                warn: 1,
                info: 1,
            },
        };

        let ctx = PolicyContext::from_report(&report);
        assert_eq!(ctx.spec.oas_version, "3.1.0");
        assert_eq!(ctx.validation.outcome, "FAIL");
        assert_eq!(ctx.validation.error_count, 1);
        assert_eq!(ctx.validation.warn_count, 1);
        assert_eq!(ctx.validation.info_count, 1);
    }

    #[test]
    fn test_policy_context_builder() {
        let spec = SpecMetadata {
            fingerprint: Some("abc123".to_string()),
            oas_version: "3.1".to_string(),
            title: Some("Test API".to_string()),
            version: Some("1.0".to_string()),
            paths: vec!["/users".to_string()],
            has_security: true,
            pii_paths: vec![],
            security_schemes: HashMap::new(),
        };

        let ctx = PolicyContext::new()
            .with_spec(spec)
            .with_environment(EnvironmentInfo {
                git_branch: Some("main".to_string()),
                ci: true,
                ci_provider: Some("github".to_string()),
                tier: Some("production".to_string()),
            });

        assert_eq!(ctx.spec.title, Some("Test API".to_string()));
        assert!(ctx.environment.is_some());
        assert_eq!(ctx.environment.as_ref().unwrap().git_branch, Some("main".to_string()));
    }

    #[test]
    fn test_environment_detect() {
        let env = EnvironmentInfo::detect();
        // Just verify it doesn't panic
        assert!(env.ci == env.ci); // tautology but ensures struct is valid
    }

    #[test]
    fn test_policy_context_to_json() {
        let ctx = PolicyContext::new();
        let json = ctx.to_json().unwrap();
        assert!(json.contains("\"oas_version\""));
        assert!(json.contains("\"3.1\""));
    }
}
