//! Attestation module for signing validation results
//!
//! Provides DSSE envelope-based signing with Ed25519 keys for
//! cryptographic provenance of OpenAPI validation results.

use crate::fingerprint::FingerprintOutput;
use crate::report::ValidationReport;
use ed25519::signature::Verifier;
use ed25519::Signature;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use thiserror::Error;

// Import for base64 encoding
use base64::Engine as _;

/// Default signing key path
pub const DEFAULT_KEY_PATH: &str = "~/.oas-verify/signing-key.pem";

/// Attestation schema version
pub const ATTESTATION_VERSION: &str = "0.1.0";

/// Tool name
pub const TOOL_NAME: &str = "oas-verify";

/// DSSE payload type
pub const DSSE_PAYLOAD_TYPE: &str = "application/vnd.oas-verify.validation-report+json";

/// Errors that can occur during attestation
#[derive(Debug, Error)]
pub enum AttestationError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Key error: {0}")]
    Key(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Base64 encoding error: {0}")]
    Base64(#[from] base64::DecodeError),

    #[error("Signature error: {0}")]
    Signature(String),

    #[error("Invalid key format: {0}")]
    InvalidKeyFormat(String),

    #[error("Policy error: {0}")]
    Policy(String),
}

/// Signature policy for controlling which signers are trusted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignaturePolicy {
    /// Policy version (semver)
    pub version: String,
    /// Minimum trust tier for signature verification
    #[serde(default = "default_trust_level")]
    pub trust_level: String,
    /// List of trusted signers
    #[serde(default)]
    pub allowed_signers: Vec<AllowedSigner>,
}

fn default_trust_level() -> String {
    "standard".to_string()
}

/// A trusted signer in the policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllowedSigner {
    /// Signer identity - either public key hex (64 hex chars) or email address
    pub identity: String,
    /// Public key in PEM format or hex (optional if identity is hex key fingerprint)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    /// Email address for identity-based verification (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Human-readable signer name (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Roles assigned to this signer (for RBAC, optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    /// Expiration date for this signer trust (ISO 8601 format, optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
}

impl SignaturePolicy {
    /// Load signature policy from a file
    pub fn from_file(path: &str) -> Result<Self, AttestationError> {
        let expanded_path = expand_tilde(path);
        let path_buf = PathBuf::from(&expanded_path);

        let content = std::fs::read_to_string(&path_buf)
            .map_err(|e| AttestationError::Policy(format!("Failed to read policy file: {}", e)))?;

        let policy: SignaturePolicy = serde_json::from_str(&content)
            .map_err(|e| AttestationError::Policy(format!("Failed to parse policy JSON: {}", e)))?;

        // Validate policy version
        if policy.version != "0.1.0" {
            return Err(AttestationError::Policy(format!(
                "Unsupported policy version '{}'. Supported versions: 0.1.0",
                policy.version
            )));
        }

        Ok(policy)
    }

    /// Get set of allowed public key fingerprints (hex format)
    pub fn allowed_key_fingerprints(&self) -> HashSet<String> {
        let mut fingerprints = HashSet::new();
        for signer in &self.allowed_signers {
            // If identity is 64 hex chars, it's a public key fingerprint
            if is_hex_fingerprint(&signer.identity) {
                fingerprints.insert(signer.identity.to_lowercase());
            }
            // If public_key is provided and is hex, use that
            if let Some(pk) = &signer.public_key {
                if is_hex_fingerprint(pk) {
                    fingerprints.insert(pk.to_lowercase());
                }
            }
        }
        fingerprints
    }

    /// Check if a public key fingerprint is allowed
    pub fn is_key_allowed(&self, fingerprint: &str) -> bool {
        let fingerprint_lower = fingerprint.to_lowercase();
        self.allowed_key_fingerprints().contains(&fingerprint_lower)
    }

    /// Get signer name for a fingerprint (if available)
    pub fn signer_name_for_fingerprint(&self, fingerprint: &str) -> Option<String> {
        let fingerprint_lower = fingerprint.to_lowercase();
        for signer in &self.allowed_signers {
            if is_hex_fingerprint(&signer.identity) && signer.identity.to_lowercase() == fingerprint_lower {
                return signer.name.clone();
            }
            if let Some(pk) = &signer.public_key {
                if is_hex_fingerprint(pk) && pk.to_lowercase() == fingerprint_lower {
                    return signer.name.clone();
                }
            }
        }
        None
    }
}

/// Check if a string is a 64-character hex string (public key fingerprint)
pub fn is_hex_fingerprint(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// Attestation payload matching the schema in docs/attestation-schema.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationPayload {
    /// Attestation schema version (semver)
    pub version: String,
    /// Tool name
    pub tool: String,
    /// oas-verify release version
    pub tool_version: String,
    /// Torture Suite version (if available)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suite_version: Option<String>,
    /// Unix epoch seconds
    pub timestamp: u64,
    /// Subject identifier (document URI/filename)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Validation report
    pub validation_report: ValidationReportAttestation,
    /// Document fingerprint
    pub fingerprint: FingerprintAttestation,
    /// Optional policy evaluation results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<PolicyMetadata>,
    /// Attestation chain for full provenance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<AttestationChain>,
}

/// Validation report portion of attestation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReportAttestation {
    /// Overall outcome
    pub outcome: String,
    /// OpenAPI version
    pub oas_version: String,
    /// Summary counts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<SummaryAttestation>,
    /// List of issues
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub issues: Vec<IssueAttestation>,
}

/// Summary counts by severity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryAttestation {
    pub total: usize,
    pub error: usize,
    pub warn: usize,
    pub info: usize,
}

/// A single validation issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueAttestation {
    pub code: String,
    pub severity: String,
    pub json_pointer: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec_ref: Option<String>,
}

/// Fingerprint portion of attestation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintAttestation {
    /// SHA-256 of canonical document
    pub sha256: String,
    /// SHA-256 of surface model
    pub surface_sha256: String,
    /// Length of canonical JSON
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_length: Option<usize>,
    /// Per-operation hashes
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty", default)]
    pub operations: std::collections::BTreeMap<String, OperationAttestation>,
}

/// Per-operation fingerprint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationAttestation {
    pub sha256: String,
    pub method: String,
    pub path: String,
}

/// Policy metadata (optional)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_evaluated: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_passed: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_failed: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub violations: Option<Vec<serde_json::Value>>,
}

/// Complete attestation chain tracking provenance from spec to decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationChain {
    /// Chain schema version
    pub version: String,
    /// Spec fingerprint (document hash)
    pub spec_fingerprint: SpecFingerprintChain,
    /// Signature metadata (if signed)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<SignatureChain>,
    /// Policy evaluation results (if evaluated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_evaluation: Option<PolicyEvaluationChain>,
    /// Final decision with reasoning
    pub final_decision: FinalDecision,
    /// Chain hash (for integrity verification)
    pub chain_hash: String,
}

/// Spec fingerprint in the chain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecFingerprintChain {
    /// SHA-256 of canonical document
    pub document_sha256: String,
    /// SHA-256 of surface model
    pub surface_sha256: String,
    /// Document path/URI
    pub subject: String,
    /// OAS version
    pub oas_version: String,
    /// Byte length of canonical form
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_length: Option<usize>,
}

/// Signature metadata in the chain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureChain {
    /// Signer key fingerprint (hex)
    pub signer_key_fingerprint: String,
    /// Signing timestamp (Unix epoch)
    pub timestamp: u64,
    /// Signature hash (for verification)
    pub signature_hash: String,
    /// Signer name (if available)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer_name: Option<String>,
}

/// Policy evaluation in the chain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyEvaluationChain {
    /// Policy type (opa, custom)
    pub policy_type: String,
    /// Policy decision (allow/deny)
    pub decision: String,
    /// Rules evaluated count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_evaluated: Option<usize>,
    /// Rules passed count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_passed: Option<usize>,
    /// Rules failed count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_failed: Option<usize>,
    /// Evaluation duration (ms)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Violations (if any)
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub violations: Vec<PolicyViolation>,
}

/// Policy violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyViolation {
    /// Rule that was violated
    pub rule: String,
    /// Violation message
    pub message: String,
}

/// Final decision with reasoning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalDecision {
    /// Decision outcome (allow/deny)
    pub outcome: String,
    /// Human-readable reason
    pub reason: String,
    /// Decision timestamp
    pub timestamp: u64,
}

impl AttestationChain {
    /// Create a new attestation chain
    pub fn new(
        spec_fingerprint: SpecFingerprintChain,
        final_decision: FinalDecision,
    ) -> Self {
        let chain_hash = Self::compute_chain_hash(
            &spec_fingerprint,
            &None,
            &None,
            &final_decision,
        );

        Self {
            version: "0.1.0".to_string(),
            spec_fingerprint,
            signature: None,
            policy_evaluation: None,
            final_decision,
            chain_hash,
        }
    }

    /// Add signature to chain
    pub fn with_signature(mut self, signature: SignatureChain) -> Self {
        self.signature = Some(signature);
        self.chain_hash = Self::compute_chain_hash(
            &self.spec_fingerprint,
            &self.signature,
            &self.policy_evaluation,
            &self.final_decision,
        );
        self
    }

    /// Add policy evaluation to chain
    pub fn with_policy_evaluation(mut self, evaluation: PolicyEvaluationChain) -> Self {
        self.policy_evaluation = Some(evaluation);
        self.chain_hash = Self::compute_chain_hash(
            &self.spec_fingerprint,
            &self.signature,
            &self.policy_evaluation,
            &self.final_decision,
        );
        self
    }

    /// Compute chain hash for integrity verification
    fn compute_chain_hash(
        spec: &SpecFingerprintChain,
        sig: &Option<SignatureChain>,
        policy: &Option<PolicyEvaluationChain>,
        decision: &FinalDecision,
    ) -> String {
        use sha2::{Digest, Sha256};
        use std::collections::BTreeMap;

        // Create deterministic map for hashing - use owned Strings for timestamps
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        map.insert("spec_document".to_string(), spec.document_sha256.clone());
        map.insert("spec_surface".to_string(), spec.surface_sha256.clone());
        map.insert("spec_subject".to_string(), spec.subject.clone());
        map.insert("spec_version".to_string(), spec.oas_version.clone());

        if let Some(s) = sig {
            map.insert("sig_key".to_string(), s.signer_key_fingerprint.clone());
            map.insert("sig_hash".to_string(), s.signature_hash.clone());
            map.insert("sig_time".to_string(), s.timestamp.to_string());
        }

        if let Some(p) = policy {
            map.insert("policy_type".to_string(), p.policy_type.clone());
            map.insert("policy_decision".to_string(), p.decision.clone());
            map.insert("policy_outcome".to_string(), decision.outcome.clone());
        }

        map.insert("decision_outcome".to_string(), decision.outcome.clone());
        map.insert("decision_reason".to_string(), decision.reason.clone());
        map.insert("decision_time".to_string(), decision.timestamp.to_string());

        // Serialize deterministically
        let json = serde_json::to_string(&map).unwrap();
        let hash = Sha256::digest(json.as_bytes());
        format!("sha256:{}", hex::encode(hash))
    }

    /// Verify chain integrity
    pub fn verify_integrity(&self) -> bool {
        let computed_hash = Self::compute_chain_hash(
            &self.spec_fingerprint,
            &self.signature,
            &self.policy_evaluation,
            &self.final_decision,
        );
        computed_hash == self.chain_hash
    }

    /// Convert to JSON for display
    pub fn to_json_pretty(&self) -> Result<String, AttestationError> {
        serde_json::to_string_pretty(self)
            .map_err(|e| AttestationError::Serialization(e))
    }
}

/// DSSE envelope for signed attestations
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DsseEnvelope {
    /// Payload type identifier (DSSE spec uses camelCase)
    #[serde(alias = "payloadType")]
    pub payload_type: String,
    /// Base64-encoded payload
    pub payload: String,
    /// Signatures
    pub signatures: Vec<DsseSignature>,
}

/// A single DSSE signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DsseSignature {
    /// Optional key identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyid: Option<String>,
    /// Base64-encoded signature
    pub sig: String,
}

impl AttestationPayload {
    /// Create a new attestation payload from validation results
    pub fn new(
        tool_version: String,
        subject: Option<String>,
        validation_report: &ValidationReport,
        fingerprint: &FingerprintOutput,
    ) -> Self {
        let outcome = if validation_report.summary.by_level.error > 0 {
            "FAIL".to_string()
        } else {
            "PASS".to_string()
        };

        let summary = SummaryAttestation {
            total: validation_report.summary.total,
            error: validation_report.summary.by_level.error,
            warn: validation_report.summary.by_level.warn,
            info: validation_report.summary.by_level.info,
        };

        let issues: Vec<IssueAttestation> = validation_report
            .issues
            .iter()
            .map(|issue| IssueAttestation {
                code: issue.rule_id.clone(),
                severity: issue.level.to_string(),
                json_pointer: issue.json_pointer.clone(),
                message: issue.message.clone(),
                spec_ref: None,
            })
            .collect();

        let operations = fingerprint
            .operations
            .iter()
            .map(|(key, op)| {
                (
                    key.clone(),
                    OperationAttestation {
                        sha256: op.sha256.clone(),
                        method: op.method.clone(),
                        path: op.path.clone(),
                    },
                )
            })
            .collect();

        let fingerprint_attestation = FingerprintAttestation {
            sha256: fingerprint.document.sha256.clone(),
            surface_sha256: fingerprint.document.surface_sha256.clone(),
            byte_length: fingerprint.document.byte_length,
            operations,
        };

        let validation_attestation = ValidationReportAttestation {
            outcome,
            oas_version: validation_report.oas_version.clone(),
            summary: Some(summary),
            issues,
        };

        // Get current timestamp
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            version: ATTESTATION_VERSION.to_string(),
            tool: TOOL_NAME.to_string(),
            tool_version,
            suite_version: None,
            timestamp,
            subject,
            validation_report: validation_attestation,
            fingerprint: fingerprint_attestation,
            policy: None,
            chain: None,
        }
    }

    /// Attach attestation chain to payload
    pub fn with_chain(mut self, chain: AttestationChain) -> Self {
        self.chain = Some(chain);
        self
    }

    /// Convert to JSON bytes
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, AttestationError> {
        Ok(serde_json::to_vec(self)?)
    }
}

/// Build attestation chain from validation components
pub struct ChainBuilder {
    spec_fingerprint: Option<SpecFingerprintChain>,
    signature: Option<SignatureChain>,
    policy_evaluation: Option<PolicyEvaluationChain>,
    final_decision: Option<FinalDecision>,
}

impl ChainBuilder {
    /// Create a new chain builder
    pub fn new() -> Self {
        Self {
            spec_fingerprint: None,
            signature: None,
            policy_evaluation: None,
            final_decision: None,
        }
    }

    /// Add spec fingerprint from fingerprint output
    pub fn with_spec_fingerprint(mut self, fingerprint: &crate::fingerprint::FingerprintOutput, subject: String, oas_version: String) -> Self {
        self.spec_fingerprint = Some(SpecFingerprintChain {
            document_sha256: fingerprint.document.sha256.clone(),
            surface_sha256: fingerprint.document.surface_sha256.clone(),
            subject,
            oas_version,
            byte_length: fingerprint.document.byte_length,
        });
        self
    }

    /// Add signature from signing metadata
    pub fn with_signature(mut self, key_fingerprint: String, timestamp: u64, signature_hash: String, signer_name: Option<String>) -> Self {
        self.signature = Some(SignatureChain {
            signer_key_fingerprint: key_fingerprint,
            timestamp,
            signature_hash,
            signer_name,
        });
        self
    }

    /// Add policy evaluation from OPA decision
    pub fn with_policy_evaluation(mut self, decision: &crate::policy::opa::PolicyDecision) -> Self {
        let violations = decision.violations.iter().map(|v| PolicyViolation {
            rule: v.rule.clone(),
            message: v.message.clone(),
        }).collect();

        self.policy_evaluation = Some(PolicyEvaluationChain {
            policy_type: "opa".to_string(),
            decision: if decision.allow { "allow" } else { "deny" }.to_string(),
            rules_evaluated: None, // OPA doesn't expose this
            rules_passed: None,
            rules_failed: Some(decision.violations.len()),
            duration_ms: Some(decision.eval_duration_ms),
            violations,
        });
        self
    }

    /// Set final decision
    pub fn with_final_decision(mut self, outcome: String, reason: String) -> Self {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        self.final_decision = Some(FinalDecision {
            outcome,
            reason,
            timestamp,
        });
        self
    }

    /// Build the chain
    pub fn build(self) -> Result<AttestationChain, AttestationError> {
        let spec_fingerprint = self.spec_fingerprint.ok_or_else(|| {
            AttestationError::Policy("Spec fingerprint required".to_string())
        })?;

        let final_decision = self.final_decision.ok_or_else(|| {
            AttestationError::Policy("Final decision required".to_string())
        })?;

        let mut chain = AttestationChain::new(spec_fingerprint, final_decision);

        if let Some(sig) = self.signature {
            chain = chain.with_signature(sig);
        }

        if let Some(policy) = self.policy_evaluation {
            chain = chain.with_policy_evaluation(policy);
        }

        Ok(chain)
    }
}

impl Default for ChainBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Signing key pair (Ed25519)
#[derive(Clone)]
pub struct SigningKeyPair {
    /// Private signing key (32 bytes)
    pub signing_key: SigningKey,
    /// Public verifying key (32 bytes)
    pub verifying_key: VerifyingKey,
}

impl SigningKeyPair {
    /// Generate a new key pair
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut rand::rngs::OsRng);
        let verifying_key = signing_key.verifying_key();
        Self {
            signing_key,
            verifying_key,
        }
    }

    /// Load from PEM file
    pub fn from_pem_file(path: &Path) -> Result<Self, AttestationError> {
        let mut pem_str = std::fs::read_to_string(path)?;

        // Normalize line endings (handle Windows \r\n)
        pem_str = pem_str.replace('\r', "");

        // Parse PEM
        let pem = pem::parse(&pem_str).map_err(|e| AttestationError::Key(e.to_string()))?;

        // Verify it's the right type
        if pem.tag() != "OAS VERIFY PRIVATE KEY" {
            return Err(AttestationError::InvalidKeyFormat(format!(
                "Expected 'OAS VERIFY PRIVATE KEY', got '{}'",
                pem.tag()
            )));
        }

        // Ed25519 private key is 32 bytes
        let key_data = pem.contents();
        if key_data.len() != 32 {
            return Err(AttestationError::InvalidKeyFormat(format!(
                "Expected 32 bytes for private key, got {}",
                key_data.len()
            )));
        }

        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(key_data);

        let signing_key = SigningKey::from_bytes(&bytes);
        let verifying_key = signing_key.verifying_key();

        Ok(Self {
            signing_key,
            verifying_key,
        })
    }

    /// Save to PEM file
    pub fn to_pem_file(&self, path: &Path) -> Result<(), AttestationError> {
        let pem = pem::Pem::new(
            "OAS VERIFY PRIVATE KEY".to_string(),
            self.signing_key.to_bytes().to_vec(),
        );

        let pem_str = pem::encode(&pem);

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::write(path, pem_str)?;

        Ok(())
    }

    /// Get public key as hex string
    pub fn public_key_hex(&self) -> String {
        hex::encode(self.verifying_key.to_bytes())
    }
}

/// Sign an attestation payload and create a DSSE envelope
pub fn sign_attestation(
    payload: &AttestationPayload,
    key_pair: &SigningKeyPair,
    keyid: Option<String>,
) -> Result<DsseEnvelope, AttestationError> {
    // Serialize payload to JSON
    let payload_bytes = payload.to_json_bytes()?;

    // Sign the payload bytes
    let signature = key_pair.signing_key.sign(&payload_bytes);

    // Encode payload and signature as base64
    let engine = base64::engine::general_purpose::STANDARD;
    let payload_b64 = engine.encode(&payload_bytes);
    let sig_b64 = engine.encode(signature.to_bytes());

    Ok(DsseEnvelope {
        payload_type: DSSE_PAYLOAD_TYPE.to_string(),
        payload: payload_b64,
        signatures: vec![DsseSignature { keyid, sig: sig_b64 }],
    })
}

/// Generate a new signing key and save to file
pub fn generate_key(output_path: &Path) -> Result<SigningKeyPair, AttestationError> {
    let key_pair = SigningKeyPair::generate();
    key_pair.to_pem_file(output_path)?;

    // Set restrictive permissions
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(output_path)?.permissions();
        perms.set_mode(0o600);
        std::fs::set_permissions(output_path, perms)?;
    }

    Ok(key_pair)
}

/// Default trusted public key path
pub const DEFAULT_TRUSTED_KEY_DIR: &str = "~/.oas-verify/trusted-keys";

/// Expand tilde in path
pub fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home) = std::env::var("HOME").ok() {
            return path.replacen("~", &home, 1);
        }
    }
    path.to_string()
}

/// Load public key from PEM file
pub fn load_public_key(path: &Path) -> Result<VerifyingKey, AttestationError> {
    let mut pem_str = std::fs::read_to_string(path)?;

    // Normalize line endings (handle Windows \r\n)
    pem_str = pem_str.replace('\r', "");

    // Parse PEM
    let pem = pem::parse(&pem_str).map_err(|e| AttestationError::Key(e.to_string()))?;

    // Accept both public and private key PEMs (extract public from private)
    let key_bytes = if pem.tag() == "OAS VERIFY PUBLIC KEY" {
        // Public key PEM
        pem.contents()
    } else if pem.tag() == "OAS VERIFY PRIVATE KEY" {
        // Private key PEM - derive public key from it
        let private_bytes = pem.contents();
        if private_bytes.len() != 32 {
            return Err(AttestationError::InvalidKeyFormat(format!(
                "Expected 32 bytes for private key, got {}", private_bytes.len()
            )));
        }
        let mut seed = [0u8; 32];
        seed.copy_from_slice(private_bytes);
        let signing_key = SigningKey::from_bytes(&seed);
        return Ok(signing_key.verifying_key());
    } else {
        return Err(AttestationError::InvalidKeyFormat(format!(
            "Expected 'OAS VERIFY PUBLIC KEY' or 'OAS VERIFY PRIVATE KEY', got '{}'",
            pem.tag()
        )));
    };

    // Ed25519 public key is 32 bytes
    if key_bytes.len() != 32 {
        return Err(AttestationError::InvalidKeyFormat(format!(
            "Expected 32 bytes for public key, got {}",
            key_bytes.len()
        )));
    }

    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(key_bytes);

    VerifyingKey::from_bytes(&bytes)
        .map_err(|e| AttestationError::Key(format!("Invalid public key: {}", e)))
}

impl SigningKeyPair {
    /// Export public key as PEM
    pub fn export_public_key_pem(&self) -> String {
        let pem = pem::Pem::new(
            "OAS VERIFY PUBLIC KEY".to_string(),
            self.verifying_key.to_bytes().to_vec(),
        );
        pem::encode(&pem)
    }

    /// Save public key to file
    pub fn save_public_key_file(&self, path: &Path) -> Result<(), AttestationError> {
        let pem_str = self.export_public_key_pem();

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        std::fs::write(path, pem_str)?;

        Ok(())
    }
}

/// Verify an attestation envelope and return the payload
pub fn verify_attestation(
    envelope: &DsseEnvelope,
    verifying_key: &VerifyingKey,
) -> Result<AttestationPayload, AttestationError> {
    // Decode base64 payload
    let engine = base64::engine::general_purpose::STANDARD;
    let payload_bytes = engine.decode(&envelope.payload)?;

    // Verify signature
    if envelope.signatures.is_empty() {
        return Err(AttestationError::Signature(
            "No signatures found in envelope".to_string(),
        ));
    }

    // Check all signatures - at least one must verify
    let mut last_error = None;
    for sig in &envelope.signatures {
        let sig_bytes = engine.decode(&sig.sig)?;
        let signature = Signature::from_slice(&sig_bytes)
            .map_err(|e| AttestationError::Signature(format!("Invalid signature format: {}", e)))?;

        match verifying_key.verify(&payload_bytes, &signature) {
            Ok(()) => {
                // Signature verified - parse payload
                let payload: AttestationPayload = serde_json::from_slice(&payload_bytes)?;
                return Ok(payload);
            }
            Err(e) => {
                last_error = Some(AttestationError::Signature(format!("Signature verification failed: {}", e)));
            }
        }
    }

    // No signature verified
    Err(last_error.unwrap_or_else(|| {
        AttestationError::Signature("No valid signatures found".to_string())
    }))
}

/// Load attestation from file
pub fn load_attestation(path: &Path) -> Result<DsseEnvelope, AttestationError> {
    let content = std::fs::read_to_string(path)?;
    let envelope: DsseEnvelope = serde_json::from_str(&content)?;
    Ok(envelope)
}

/// Find trusted keys from directory
pub fn find_trusted_keys(dir: &Path) -> Result<Vec<VerifyingKey>, AttestationError> {
    let mut keys = Vec::new();

    if !dir.exists() {
        return Ok(keys);
    }

    let entries = std::fs::read_dir(dir)
        .map_err(|e| AttestationError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, e)))?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // Only try .pem files
        if path.extension().and_then(|s| s.to_str()) == Some("pem") {
            match load_public_key(&path) {
                Ok(key) => keys.push(key),
                Err(_) => {
                    // Skip invalid keys, don't fail
                    continue;
                }
            }
        }
    }

    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Verifier;

    #[test]
    fn test_attestation_payload_serialization() {
        let payload = AttestationPayload {
            version: "0.1.0".to_string(),
            tool: TOOL_NAME.to_string(),
            tool_version: "0.3.0".to_string(),
            suite_version: None,
            timestamp: 1736123456,
            subject: Some("test.yaml".to_string()),
            validation_report: ValidationReportAttestation {
                outcome: "PASS".to_string(),
                oas_version: "3.1".to_string(),
                summary: Some(SummaryAttestation {
                    total: 0,
                    error: 0,
                    warn: 0,
                    info: 0,
                }),
                issues: vec![],
            },
            fingerprint: FingerprintAttestation {
                sha256: "a".repeat(64),
                surface_sha256: "b".repeat(64),
                byte_length: Some(1024),
                operations: std::collections::BTreeMap::new(),
            },
            policy: None,
            chain: None,
        };

        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("\"version\":\"0.1.0\""));
        assert!(json.contains("\"tool\":\"oas-verify\""));
        assert!(json.contains("\"outcome\":\"PASS\""));
    }

    #[test]
    fn test_key_generation() {
        let key_pair = SigningKeyPair::generate();
        let public_hex = key_pair.public_key_hex();
        assert_eq!(public_hex.len(), 64); // 32 bytes = 64 hex chars
    }

    #[test]
    fn test_sign_and_verify() {
        let key_pair = SigningKeyPair::generate();

        let payload = AttestationPayload {
            version: "0.1.0".to_string(),
            tool: TOOL_NAME.to_string(),
            tool_version: "0.3.0".to_string(),
            suite_version: None,
            timestamp: 1736123456,
            subject: None,
            validation_report: ValidationReportAttestation {
                outcome: "PASS".to_string(),
                oas_version: "3.1".to_string(),
                summary: None,
                issues: vec![],
            },
            fingerprint: FingerprintAttestation {
                sha256: "a".repeat(64),
                surface_sha256: "b".repeat(64),
                byte_length: None,
                operations: std::collections::BTreeMap::new(),
            },
            policy: None,
            chain: None,
        };

        let envelope = sign_attestation(&payload, &key_pair, None).unwrap();

        assert_eq!(envelope.payload_type, DSSE_PAYLOAD_TYPE);
        assert!(!envelope.payload.is_empty());
        assert_eq!(envelope.signatures.len(), 1);
        assert!(!envelope.signatures[0].sig.is_empty());

        // Verify the signature
        let payload_bytes = payload.to_json_bytes().unwrap();
        let sig_bytes = base64::engine::general_purpose::STANDARD
            .decode(&envelope.signatures[0].sig)
            .unwrap();
        let signature = Signature::from_slice(&sig_bytes).unwrap();
        key_pair.verifying_key.verify(&payload_bytes, &signature).unwrap();
    }

    #[test]
    fn test_dsse_envelope_serialization() {
        let envelope = DsseEnvelope {
            payload_type: DSSE_PAYLOAD_TYPE.to_string(),
            payload: "eyJ2ZXJzaW9uIjoiMC4xLjAifQ".to_string(),
            signatures: vec![DsseSignature {
                keyid: None,
                sig: "c2lnbmF0dXJl".to_string(),
            }],
        };

        let json = serde_json::to_string(&envelope).unwrap();
        assert!(json.contains("\"payloadType\""));
        assert!(json.contains("\"payload\""));
        assert!(json.contains("\"signatures\""));
    }

    #[test]
    fn test_expand_tilde() {
        let home = std::env::var("HOME").unwrap();
        let expanded = expand_tilde("~/test/key.pem");
        assert!(expanded.starts_with(&home));
        assert!(expanded.ends_with("/test/key.pem"));
    }

    #[test]
    fn test_expand_tilde_no_tilde() {
        let path = "/absolute/path/key.pem";
        let expanded = expand_tilde(path);
        assert_eq!(expanded, path);
    }

    #[test]
    fn test_pem_with_windows_line_endings() {
        // Generate a key pair
        let key_pair = SigningKeyPair::generate();
        let original_public = key_pair.verifying_key;

        // Create a PEM string with Windows-style \r\n line endings
        let pem = pem::Pem::new(
            "OAS VERIFY PRIVATE KEY".to_string(),
            key_pair.signing_key.to_bytes().to_vec(),
        );
        let pem_unix = pem::encode(&pem);
        let pem_windows = pem_unix.replace('\n', "\r\n");

        // Create a temp file with Windows line endings
        let temp_dir = std::env::temp_dir();
        let key_path = temp_dir.join("test-windows-lineendings.pem");
        std::fs::write(&key_path, pem_windows.as_bytes()).unwrap();

        // Load the key back - should work despite \r\n line endings
        let loaded_pair = SigningKeyPair::from_pem_file(&key_path).unwrap();
        assert_eq!(loaded_pair.verifying_key.to_bytes(), original_public.to_bytes());

        // Clean up
        std::fs::remove_file(&key_path).unwrap();
    }

    #[test]
    fn test_load_public_key_with_windows_line_endings() {
        // Generate a key pair
        let key_pair = SigningKeyPair::generate();
        let original_public = key_pair.verifying_key;

        // Create a PEM string with Windows-style \r\n line endings
        let pem = pem::Pem::new(
            "OAS VERIFY PRIVATE KEY".to_string(),
            key_pair.signing_key.to_bytes().to_vec(),
        );
        let pem_unix = pem::encode(&pem);
        let pem_windows = pem_unix.replace('\n', "\r\n");

        // Create a temp file with Windows line endings
        let temp_dir = std::env::temp_dir();
        let key_path = temp_dir.join("test-public-windows-lineendings.pem");
        std::fs::write(&key_path, pem_windows.as_bytes()).unwrap();

        // Load the public key back - should work despite \r\n line endings
        let loaded_public = load_public_key(&key_path).unwrap();
        assert_eq!(loaded_public.to_bytes(), original_public.to_bytes());

        // Clean up
        std::fs::remove_file(&key_path).unwrap();
    }

    #[test]
    fn test_full_sign_verify_roundtrip_with_file_io() {
        // This test simulates the full CLI flow:
        // 1. Generate key and save to file
        // 2. Load key from file
        // 3. Sign with loaded key
        // 4. Load public key from file
        // 5. Verify signature

        let temp_dir = std::env::temp_dir();
        let key_path = temp_dir.join("test-roundtrip-key.pem");

        // Generate and save key (this may use \r\n line endings)
        let key_pair = generate_key(&key_path).unwrap();

        // Create a test payload
        let payload = AttestationPayload {
            version: "0.1.0".to_string(),
            tool: TOOL_NAME.to_string(),
            tool_version: "0.3.0".to_string(),
            suite_version: None,
            timestamp: 1736123456,
            subject: None,
            validation_report: ValidationReportAttestation {
                outcome: "PASS".to_string(),
                oas_version: "3.1".to_string(),
                summary: Some(SummaryAttestation {
                    total: 0,
                    error: 0,
                    warn: 0,
                    info: 0,
                }),
                issues: vec![],
            },
            fingerprint: FingerprintAttestation {
                sha256: "a".repeat(64),
                surface_sha256: "b".repeat(64),
                byte_length: None,
                operations: std::collections::BTreeMap::new(),
            },
            policy: None,
            chain: None,
        };

        // Sign the payload
        let envelope = sign_attestation(&payload, &key_pair, None).unwrap();

        // Load public key from file (should handle \r\n if present)
        let loaded_public = load_public_key(&key_path).unwrap();

        // Verify the signature
        let verified_payload = verify_attestation(&envelope, &loaded_public).unwrap();

        // Check that payload matches
        assert_eq!(verified_payload.version, payload.version);
        assert_eq!(verified_payload.tool, payload.tool);

        // Clean up
        std::fs::remove_file(&key_path).unwrap();
    }

    #[test]
    fn test_signature_policy_from_json() {
        let policy_json = r#"{
            "version": "0.1.0",
            "trust_level": "standard",
            "allowed_signers": [
                {
                    "identity": "d4a5e6f7890123456789012345678901234567890123456789012345678901234",
                    "name": "Alice Engineer"
                },
                {
                    "identity": "a1b2c3d4e5f6789012345678901234567890123456789012345678901234567890",
                    "public_key": "a1b2c3d4e5f6789012345678901234567890123456789012345678901234567890",
                    "name": "Bob Auditor",
                    "roles": ["auditor"]
                }
            ]
        }"#;

        let policy: SignaturePolicy = serde_json::from_str(policy_json).unwrap();
        assert_eq!(policy.version, "0.1.0");
        assert_eq!(policy.trust_level, "standard");
        assert_eq!(policy.allowed_signers.len(), 2);
        assert_eq!(policy.allowed_signers[0].name, Some("Alice Engineer".to_string()));
        assert_eq!(policy.allowed_signers[1].roles, Some(vec!["auditor".to_string()]));
    }

    #[test]
    fn test_signature_policy_allowed_fingerprints() {
        let policy = SignaturePolicy {
            version: "0.1.0".to_string(),
            trust_level: "standard".to_string(),
            allowed_signers: vec![
                AllowedSigner {
                    identity: "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa".to_string(),
                    public_key: None,
                    email: None,
                    name: Some("Key1".to_string()),
                    roles: None,
                    expires: None,
                },
                AllowedSigner {
                    identity: "user@example.com".to_string(),
                    public_key: Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string()),
                    email: Some("user@example.com".to_string()),
                    name: Some("Key2".to_string()),
                    roles: None,
                    expires: None,
                },
            ],
        };

        let fingerprints = policy.allowed_key_fingerprints();
        assert_eq!(fingerprints.len(), 2);
        assert!(fingerprints.contains("aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa"));
        assert!(fingerprints.contains("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn test_signature_policy_is_key_allowed() {
        let policy = SignaturePolicy {
            version: "0.1.0".to_string(),
            trust_level: "standard".to_string(),
            allowed_signers: vec![
                AllowedSigner {
                    identity: "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa".to_string(),
                    public_key: None,
                    email: None,
                    name: None,
                    roles: None,
                    expires: None,
                },
            ],
        };

        // Test case-insensitive matching
        assert!(policy.is_key_allowed("AAAA1111222233334444AAAA1111222233334444AAAA1111222233334444AAAA"));
        assert!(policy.is_key_allowed("aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa"));
        assert!(!policy.is_key_allowed("1111111111111111111111111111111111111111111111111111111111111111"));
    }

    #[test]
    fn test_signature_policy_empty_allowed_signers() {
        let policy = SignaturePolicy {
            version: "0.1.0".to_string(),
            trust_level: "none".to_string(),
            allowed_signers: vec![],
        };

        assert_eq!(policy.allowed_key_fingerprints().len(), 0);
        assert!(!policy.is_key_allowed("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn test_signature_policy_signer_name_for_fingerprint() {
        let policy = SignaturePolicy {
            version: "0.1.0".to_string(),
            trust_level: "standard".to_string(),
            allowed_signers: vec![
                AllowedSigner {
                    identity: "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa".to_string(),
                    public_key: None,
                    email: None,
                    name: Some("Alice Engineer".to_string()),
                    roles: None,
                    expires: None,
                },
                AllowedSigner {
                    identity: "user@example.com".to_string(),
                    public_key: Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string()),
                    email: Some("user@example.com".to_string()),
                    name: Some("Bob Auditor".to_string()),
                    roles: None,
                    expires: None,
                },
            ],
        };

        assert_eq!(
            policy.signer_name_for_fingerprint("AAAA1111222233334444AAAA1111222233334444AAAA1111222233334444AAAA"),
            Some("Alice Engineer".to_string())
        );
        assert_eq!(
            policy.signer_name_for_fingerprint("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
            Some("Bob Auditor".to_string())
        );
        assert!(policy.signer_name_for_fingerprint("fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210").is_none());
    }

    #[test]
    fn test_signature_policy_from_file_invalid_version() {
        let temp_dir = std::env::temp_dir();
        let policy_path = temp_dir.join("test-policy-invalid-version.json");

        let policy_json = r#"{
            "version": "0.2.0",
            "trust_level": "standard",
            "allowed_signers": []
        }"#;

        std::fs::write(&policy_path, policy_json).unwrap();

        let result = SignaturePolicy::from_file(policy_path.to_str().unwrap());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Unsupported policy version"));

        std::fs::remove_file(&policy_path).unwrap();
    }

    #[test]
    fn test_is_hex_fingerprint() {
        // Valid 64-char hex strings
        assert!(is_hex_fingerprint(&"a".repeat(64)));
        assert!(is_hex_fingerprint(&"0123456789abcdef".repeat(4)));

        // Invalid: wrong length
        assert!(!is_hex_fingerprint(&"a".repeat(32)));
        assert!(!is_hex_fingerprint(&"a".repeat(65)));

        // Invalid: non-hex characters
        assert!(!is_hex_fingerprint(&"abcd1234567890abcdef1234567890abcdef1234567890abcdef123456789g"));
        assert!(!is_hex_fingerprint("not-hex-at-all!!!"));

        // Valid: mixed case (use proper 64-char string)
        assert!(is_hex_fingerprint("AAAA1111222233334444AAAA1111222233334444AAAA1111222233334444AAAA"));
    }

    #[test]
    fn test_signature_policy_from_file() {
        let temp_dir = std::env::temp_dir();
        let policy_path = temp_dir.join("test-policy.json");

        let policy_json = r#"{
            "version": "0.1.0",
            "trust_level": "strict",
            "allowed_signers": [
                {
                    "identity": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                    "name": "Test Signer"
                }
            ]
        }"#;

        std::fs::write(&policy_path, policy_json).unwrap();

        let policy = SignaturePolicy::from_file(policy_path.to_str().unwrap()).unwrap();
        assert_eq!(policy.version, "0.1.0");
        assert_eq!(policy.trust_level, "strict");
        assert_eq!(policy.allowed_signers.len(), 1);

        std::fs::remove_file(&policy_path).unwrap();
    }

    // Attestation Chain Tests

    #[test]
    fn test_attestation_chain_creation() {
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);

        assert_eq!(chain.version, "0.1.0");
        assert_eq!(chain.spec_fingerprint.subject, "test.yaml");
        assert_eq!(chain.final_decision.outcome, "allow");
        assert!(chain.chain_hash.starts_with("sha256:"));
        assert!(chain.signature.is_none());
        assert!(chain.policy_evaluation.is_none());
    }

    #[test]
    fn test_attestation_chain_with_signature() {
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);

        let sig = SignatureChain {
            signer_key_fingerprint: "c".repeat(64),
            timestamp: 1736123456,
            signature_hash: "d".repeat(64),
            signer_name: Some("Test Signer".to_string()),
        };

        let chain_with_sig = chain.with_signature(sig);

        assert!(chain_with_sig.signature.is_some());
        assert_eq!(chain_with_sig.signature.as_ref().unwrap().signer_name, Some("Test Signer".to_string()));
    }

    #[test]
    fn test_attestation_chain_with_policy_evaluation() {
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);

        let policy_eval = PolicyEvaluationChain {
            policy_type: "opa".to_string(),
            decision: "allow".to_string(),
            rules_evaluated: Some(10),
            rules_passed: Some(10),
            rules_failed: Some(0),
            duration_ms: Some(50),
            violations: vec![],
        };

        let chain_with_policy = chain.with_policy_evaluation(policy_eval);

        assert!(chain_with_policy.policy_evaluation.is_some());
        assert_eq!(chain_with_policy.policy_evaluation.as_ref().unwrap().policy_type, "opa");
    }

    #[test]
    fn test_attestation_chain_integrity_verification() {
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);

        // Chain should pass integrity check
        assert!(chain.verify_integrity());
    }

    #[test]
    fn test_attestation_chain_serialization() {
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);

        // Test JSON serialization
        let json = serde_json::to_string(&chain).unwrap();
        assert!(json.contains("\"version\":\"0.1.0\""));
        assert!(json.contains("\"subject\":\"test.yaml\""));
        assert!(json.contains("\"outcome\":\"allow\""));

        // Test deserialization
        let deserialized: AttestationChain = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.spec_fingerprint.subject, "test.yaml");
        assert_eq!(deserialized.final_decision.outcome, "allow");
    }

    #[test]
    fn test_chain_builder() {
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);

        // Verify chain hash format
        assert!(chain.chain_hash.starts_with("sha256:"));
        assert_eq!(chain.chain_hash.len(), 7 + 64); // "sha256:" + 64 hex chars
    }

    #[test]
    fn test_attestation_payload_with_chain() {
        let payload = AttestationPayload {
            version: "0.1.0".to_string(),
            tool: TOOL_NAME.to_string(),
            tool_version: "0.3.0".to_string(),
            suite_version: None,
            timestamp: 1736123456,
            subject: Some("test.yaml".to_string()),
            validation_report: ValidationReportAttestation {
                outcome: "PASS".to_string(),
                oas_version: "3.1".to_string(),
                summary: None,
                issues: vec![],
            },
            fingerprint: FingerprintAttestation {
                sha256: "a".repeat(64),
                surface_sha256: "b".repeat(64),
                byte_length: None,
                operations: std::collections::BTreeMap::new(),
            },
            policy: None,
            chain: None,
        };

        // Attach a chain
        let spec_fingerprint = SpecFingerprintChain {
            document_sha256: "a".repeat(64),
            surface_sha256: "b".repeat(64),
            subject: "test.yaml".to_string(),
            oas_version: "3.1".to_string(),
            byte_length: Some(1024),
        };

        let final_decision = FinalDecision {
            outcome: "allow".to_string(),
            reason: "All checks passed".to_string(),
            timestamp: 1736123456,
        };

        let chain = AttestationChain::new(spec_fingerprint, final_decision);
        let payload_with_chain = payload.with_chain(chain);

        assert!(payload_with_chain.chain.is_some());
        assert_eq!(payload_with_chain.chain.as_ref().unwrap().final_decision.outcome, "allow");
    }
}
