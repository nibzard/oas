//! Audit event structures
//!
//! Defines all audit log event types matching the schema in docs/audit-log-schema.json

use serde::{Deserialize, Serialize};

/// Common fields present in all audit log events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    /// Unique event identifier (UUID v4)
    pub event_id: String,
    /// Unix epoch seconds (UTC)
    pub timestamp: u64,
    /// Event type
    #[serde(rename = "type")]
    pub event_type: EventType,
    /// SHA-256 hash of previous log entry
    pub prev_hash: String,
    /// SHA-256 hash of this entry
    pub this_hash: String,
    /// Audit log schema version (semver)
    pub version: String,
    /// oas-verify version
    pub cli_version: String,
    /// CLI command executed
    pub command: String,
    /// Full command-line arguments
    pub argv: Vec<String>,
    /// Current working directory
    pub cwd: String,
    /// Hostname where event occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Process ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// Git commit SHA (if in git repo)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_commit: Option<String>,
    /// Git branch name (if in git repo)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    /// OpenAPI spec information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<SpecInfo>,
    /// Validation information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<ValidationInfo>,
    /// Attestation information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attestation: Option<AttestationInfo>,
    /// Static policy gate information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<PolicyInfo>,
    /// OPA policy evaluation information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opa_policy: Option<OpaPolicyInfo>,
    /// Policy engine metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_engine: Option<PolicyEngineInfo>,
    /// Policy input data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_input: Option<PolicyInputInfo>,
    /// Policy decision result
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_decision: Option<PolicyDecisionInfo>,
    /// Signer information (for attestation creation)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer: Option<SignerInfo>,
    /// Attestation chain information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<ChainInfo>,
}

/// Event types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    /// Validation event (oas-verify verify)
    Validation,
    /// Attestation creation event (oas-verify verify --sign)
    AttestationCreation,
    /// Attestation verification event (oas-verify verify-attestation)
    AttestationVerification,
    /// Policy evaluation event (OPA)
    PolicyEvaluation,
}

/// OpenAPI specification information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecInfo {
    /// Path to OpenAPI file
    pub path: String,
    /// Document fingerprint
    pub fingerprint: FingerprintInfo,
    /// OpenAPI version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oas_version: Option<String>,
    /// API title from info field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// API version from info field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Document fingerprint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintInfo {
    /// SHA-256 of canonical document
    pub sha256: String,
    /// SHA-256 of surface model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_sha256: Option<String>,
    /// Canonical JSON size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_length: Option<usize>,
}

/// Validation execution information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationInfo {
    /// Overall validation outcome
    pub outcome: String,
    /// Validation duration in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Issue counts by severity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<SummaryInfo>,
    /// Number of rules evaluated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_checked: Option<usize>,
    /// Number of rules that passed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_passed: Option<usize>,
    /// Number of rules that failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_failed: Option<usize>,
    /// Number of rules skipped
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_skipped: Option<usize>,
}

/// Issue counts by severity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryInfo {
    pub total: usize,
    pub error: usize,
    pub warn: usize,
    pub info: usize,
}

/// Attestation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationInfo {
    /// Whether attestation is present
    #[serde(skip_serializing_if = "Option::is_none")]
    pub present: Option<bool>,
    /// Path to attestation file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Whether attestation signature is valid
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    /// Email of signer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_email: Option<String>,
    /// Key identifier from signature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_keyid: Option<String>,
    /// Unix epoch timestamp of attestation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,
    /// Output path (for creation)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_path: Option<String>,
    /// Key fingerprint used
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_fingerprint: Option<String>,
    /// Algorithm used
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<String>,
    /// Payload size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_size_bytes: Option<usize>,
}

/// Static policy gate information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyInfo {
    /// Whether policy gates are enabled
    pub enabled: bool,
    /// Path to policy file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_file: Option<String>,
    /// Number of rules allowed by policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_allowed: Option<usize>,
    /// Number of rules blocked by policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_blocked: Option<usize>,
    /// Allowed signers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_signers: Option<Vec<String>>,
    /// Key required
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_required: Option<bool>,
    /// Signature valid
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_valid: Option<bool>,
    /// Signer allowed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_allowed: Option<bool>,
}

/// OPA policy evaluation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpaPolicyInfo {
    /// Whether OPA policy evaluation is enabled
    pub enabled: bool,
    /// Directory containing .rego policies
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_dir: Option<String>,
    /// OPA entry rule evaluated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_rule: Option<String>,
    /// Policy decision
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    /// Human-readable explanation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Evaluation duration in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eval_duration_ms: Option<u64>,
    /// List of policy violations
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub violations: Vec<PolicyViolation>,
}

/// A policy violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyViolation {
    pub rule: String,
    pub message: String,
}

/// Policy engine metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyEngineInfo {
    /// Policy engine type (e.g., "opa")
    #[serde(rename = "type")]
    pub engine_type: String,
    /// Policy engine version
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Policy directory path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_dir: Option<String>,
    /// Entry rule evaluated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_rule: Option<String>,
}

/// Input passed to policy engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyInputInfo {
    /// Spec metadata passed to policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<serde_json::Value>,
    /// Validation results passed to policy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<serde_json::Value>,
    /// Environment context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<EnvironmentContext>,
}

/// Environment context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentContext {
    /// Git branch
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    /// Running in CI
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<bool>,
    /// Deployment tier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}

/// Policy evaluation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDecisionInfo {
    /// Policy decision result
    pub result: String,
    /// Human-readable explanation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Evaluation duration in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eval_duration_ms: Option<u64>,
    /// List of policy violations
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub violations: Vec<PolicyViolation>,
}

/// Signer information for attestation creation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignerInfo {
    /// Path to signing key
    pub key_path: String,
    /// Fingerprint of signing key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_fingerprint: Option<String>,
}

/// Attestation chain information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainInfo {
    /// Chain hash for integrity verification
    pub chain_hash: String,
    /// Whether chain integrity verified
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrity_verified: Option<bool>,
    /// Chain components present
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<ChainComponents>,
}

/// Chain components present
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainComponents {
    /// Spec fingerprint present
    pub spec: bool,
    /// Signature present
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<bool>,
    /// Policy evaluation present
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_evaluation: Option<bool>,
    /// Final decision present
    pub decision: bool,
}

impl AuditEvent {
    /// Generate a new event ID (UUID v4 format)
    pub fn generate_event_id() -> String {
        // Simple UUID-like format: "evt_" + 32 hex chars
        format!("evt_{:032x}", rand::random::<u128>())
    }

    /// Create a base validation event with common fields
    pub fn base(
        cli_version: String,
        command: String,
        argv: Vec<String>,
    ) -> Self {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let hostname = gethostname::gethostname()
            .to_str()
            .map(|s| s.to_string());

        let cwd = std::env::current_dir()
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| ".".to_string());

        // Get git info if available
        let (git_commit, git_branch) = get_git_info();

        Self {
            event_id: Self::generate_event_id(),
            timestamp,
            event_type: EventType::Validation,
            prev_hash: "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string(),
            this_hash: String::new(), // Will be computed during write
            version: crate::audit::AUDIT_LOG_VERSION.to_string(),
            cli_version,
            command,
            argv,
            cwd,
            hostname,
            pid: Some(std::process::id()),
            git_commit,
            git_branch,
            spec: None,
            validation: None,
            attestation: None,
            policy: None,
            opa_policy: None,
            policy_engine: None,
            policy_input: None,
            policy_decision: None,
            signer: None,
            chain: None,
        }
    }

    /// Set the spec information
    pub fn with_spec(mut self, spec: SpecInfo) -> Self {
        self.spec = Some(spec);
        self
    }

    /// Set the validation information
    pub fn with_validation(mut self, validation: ValidationInfo) -> Self {
        self.validation = Some(validation);
        self
    }

    /// Set the attestation information
    pub fn with_attestation(mut self, attestation: AttestationInfo) -> Self {
        self.attestation = Some(attestation);
        self
    }

    /// Set the policy information
    pub fn with_policy(mut self, policy: PolicyInfo) -> Self {
        self.policy = Some(policy);
        self
    }

    /// Set the OPA policy information
    pub fn with_opa_policy(mut self, opa_policy: OpaPolicyInfo) -> Self {
        self.opa_policy = Some(opa_policy);
        self
    }

    /// Set the signer information
    pub fn with_signer(mut self, signer: SignerInfo) -> Self {
        self.signer = Some(signer);
        self
    }

    /// Set event type
    pub fn with_event_type(mut self, event_type: EventType) -> Self {
        self.event_type = event_type;
        self
    }

    /// Set the chain information
    pub fn with_chain(mut self, chain: ChainInfo) -> Self {
        self.chain = Some(chain);
        self
    }
}

/// Get git commit and branch if in a git repository
fn get_git_info() -> (Option<String>, Option<String>) {
    let git_commit = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|s| s.trim().to_string());

    let git_branch = std::process::Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| s != "HEAD");

    (git_commit, git_branch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_id_generation() {
        let id1 = AuditEvent::generate_event_id();
        let id2 = AuditEvent::generate_event_id();
        assert_ne!(id1, id2);
        assert!(id1.starts_with("evt_"));
        assert_eq!(id1.len(), 4 + 32); // "evt_" + 32 hex chars
    }

    #[test]
    fn test_base_event_creation() {
        let event = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string(), "openapi.yaml".to_string()],
        );

        assert_eq!(event.cli_version, "0.1.0");
        assert_eq!(event.command, "verify");
        assert_eq!(event.argv.len(), 2);
        assert_eq!(event.event_type, EventType::Validation);
        assert!(event.timestamp > 0);
        assert!(event.pid.is_some());
    }

    #[test]
    fn test_event_serialization() {
        let event = AuditEvent::base(
            "0.1.0".to_string(),
            "verify".to_string(),
            vec!["verify".to_string()],
        );

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"event_id\""));
        assert!(json.contains("\"timestamp\""));
        assert!(json.contains("\"type\":\"validation\""));
    }

    #[test]
    fn test_event_deserialization() {
        let json = r#"{
            "event_id": "evt_0123456789abcdef0123456789abcdef",
            "timestamp": 1736123456,
            "type": "validation",
            "prev_hash": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "this_hash": "sha256:abc123",
            "version": "0.1.0",
            "cli_version": "0.1.0",
            "command": "verify",
            "argv": ["verify"],
            "cwd": "/home/user"
        }"#;

        let event: AuditEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.command, "verify");
        assert_eq!(event.event_type, EventType::Validation);
    }

    #[test]
    fn test_spec_info() {
        let spec = SpecInfo {
            path: "openapi.yaml".to_string(),
            fingerprint: FingerprintInfo {
                sha256: "a".repeat(64),
                surface_sha256: Some("b".repeat(64)),
                byte_length: Some(1024),
            },
            oas_version: Some("3.1".to_string()),
            title: Some("Test API".to_string()),
            version: Some("1.0.0".to_string()),
        };

        let json = serde_json::to_string(&spec).unwrap();
        assert!(json.contains("\"path\":\"openapi.yaml\""));
        assert!(json.contains("\"sha256\":\"aaaaaaaaaa"));
    }
}
