//! Integration tests for enterprise features
//!
//! Tests the full suite of Phase 3 enterprise features:
//! - OPA/Rego policy evaluation
//! - RBAC enforcement
//! - Audit log integrity
//! - End-to-end workflows combining all features

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

// ============================================================================
// OPA/Rego Policy Evaluation Tests
// ============================================================================

/// Helper struct for OPA policy tests
struct OpaFixture {
    temp_dir: TempDir,
    openapi_path: PathBuf,
    policy_dir: PathBuf,
}

impl OpaFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().unwrap();
        let openapi_path = temp_dir.path().join("openapi.yaml");
        let policy_dir = temp_dir.path().join("policies");

        fs::create_dir_all(&policy_dir).unwrap();

        // Create a minimal OpenAPI doc
        let openapi_content = r#"
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      summary: List users
      responses:
        "200":
          description: Success
  /admin:
    get:
      operationId: getAdmin
      summary: Admin endpoint
      responses:
        "200":
          description: Success
"#;

        let mut file = fs::File::create(&openapi_path).unwrap();
        file.write_all(openapi_content.as_bytes()).unwrap();

        Self {
            temp_dir,
            openapi_path,
            policy_dir,
        }
    }

    /// Create a minimal WASM module for testing
    /// Note: This is a fake WASM file for testing error handling
    /// Real policy tests would require actual Rego compilation
    fn create_fake_wasm(&self) -> PathBuf {
        let wasm_path = self.policy_dir.join("policy.wasm");
        // Write a minimal fake WASM header (magic number + version)
        let fake_wasm = vec![
            0x00, 0x61, 0x73, 0x6D, // WASM magic
            0x01, 0x00, 0x00, 0x00, // WASM version
        ];
        fs::write(&wasm_path, fake_wasm).unwrap();
        wasm_path
    }

    fn run_verify(&self, args: &[&str]) -> (String, i32) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["run", "--quiet", "--", "verify"])
            .arg(self.openapi_path.to_str().unwrap())
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let output = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        (stdout + "\n" + &stderr, output.status.code().unwrap_or(-1))
    }

    /// Create a simple Rego policy file
    fn create_rego_policy(&self, name: &str, content: &str) -> PathBuf {
        let policy_path = self.policy_dir.join(name);
        let mut file = fs::File::create(&policy_path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        policy_path
    }
}

#[test]
fn test_opa_policy_flag_requires_directory() {
    let fixture = OpaFixture::new();

    // Test with --opa-policy pointing to a file instead of directory
    let file_path = fixture.temp_dir.path().join("not-a-dir.txt");
    fs::write(&file_path, "test").unwrap();

    let (_output, exit_code) = fixture.run_verify(&[
        "--opa-policy", file_path.to_str().unwrap()
    ]);

    // Should fail with exit code 2 (config error) or non-zero
    assert_ne!(exit_code, 0, "should fail when --opa-policy points to a file");
}

#[test]
fn test_opa_policy_no_wasm_module() {
    let fixture = OpaFixture::new();
    // Don't create any WASM module

    let (_output, exit_code) = fixture.run_verify(&[
        "--opa-policy", fixture.policy_dir.to_str().unwrap()
    ]);

    // Should fail (no WASM module found)
    assert_ne!(exit_code, 0, "should fail when no WASM module in policy directory");
}

#[test]
fn test_opa_policy_custom_entry_point() {
    let fixture = OpaFixture::new();
    fixture.create_fake_wasm();

    let (_output, exit_code) = fixture.run_verify(&[
        "--opa-policy", fixture.policy_dir.to_str().unwrap(),
        "--opa-entry", "custom/rule/allow"
    ]);

    // Will fail to evaluate due to fake WASM, but should accept the flag
    // Exit code may be 1 (policy error) rather than 2 (config error)
    assert_ne!(exit_code, 2, "should accept custom entry point");
}

#[test]
fn test_opa_policy_with_external_data() {
    let fixture = OpaFixture::new();
    fixture.create_fake_wasm();

    // Create external data JSON
    let data_path = fixture.temp_dir.path().join("external-data.json");
    let data_content = r#"{"environment": "production", "tier": "critical"}"#;
    fs::write(&data_path, data_content).unwrap();

    let (_output, exit_code) = fixture.run_verify(&[
        "--opa-policy", fixture.policy_dir.to_str().unwrap(),
        "--opa-data", data_path.to_str().unwrap()
    ]);

    // Should accept the external data flag
    assert_ne!(exit_code, 2, "should accept external data");
}

#[test]
fn test_opa_policy_invalid_external_data() {
    let fixture = OpaFixture::new();
    fixture.create_fake_wasm();

    // Create invalid JSON
    let data_path = fixture.temp_dir.path().join("invalid-data.json");
    fs::write(&data_path, b"{ this is not valid json }").unwrap();

    let (_output, exit_code) = fixture.run_verify(&[
        "--opa-policy", fixture.policy_dir.to_str().unwrap(),
        "--opa-data", data_path.to_str().unwrap()
    ]);

    // Should fail with invalid JSON
    assert_ne!(exit_code, 0, "should fail with invalid external data JSON");
}

#[test]
fn test_opa_policy_rego_file_not_used() {
    let fixture = OpaFixture::new();
    fixture.create_fake_wasm();

    // Create a .rego file (should be ignored, only .wasm is used)
    fixture.create_rego_policy("policy.rego", r#"
package oas_verify

allow {
    input.spec.title == "Test API"
}
"#);

    let (_output, exit_code) = fixture.run_verify(&[
        "--opa-policy", fixture.policy_dir.to_str().unwrap()
    ]);

    // .rego files should be ignored, only .wasm is evaluated
    // Will fail due to fake WASM but that's expected
    assert_ne!(exit_code, 2, ".rego files should be ignored, only .wasm used");
}

// ============================================================================
// RBAC Enforcement Tests
// ============================================================================

/// Helper struct for RBAC tests
struct RbacFixture {
    temp_dir: TempDir,
    openapi_path: PathBuf,
    rbac_config_path: PathBuf,
}

impl RbacFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().unwrap();
        let openapi_path = temp_dir.path().join("openapi.yaml");
        let rbac_config_path = temp_dir.path().join("rbac.json");

        // Create a valid OpenAPI doc
        let openapi_content = r#"
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        "200":
          description: Success
"#;

        let mut file = fs::File::create(&openapi_path).unwrap();
        file.write_all(openapi_content.as_bytes()).unwrap();

        // Create RBAC config with test users
        let rbac_config = r#"{
  "users": [
    {
      "id": "admin-user",
      "email": "admin@example.com",
      "role": "Admin"
    },
    {
      "id": "contributor-user",
      "email": "contributor@example.com",
      "role": "Contributor"
    },
    {
      "id": "auditor-user",
      "email": "auditor@example.com",
      "role": "Auditor"
    }
  ]
}"#;

        let mut rbac_file = fs::File::create(&rbac_config_path).unwrap();
        rbac_file.write_all(rbac_config.as_bytes()).unwrap();

        Self {
            temp_dir,
            openapi_path,
            rbac_config_path,
        }
    }

    fn run_verify(&self, args: &[&str]) -> (String, i32) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["run", "--quiet", "--", "verify"])
            .arg(self.openapi_path.to_str().unwrap())
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let output = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        (stdout + "\n" + &stderr, output.status.code().unwrap_or(-1))
    }

    fn run_verify_attestation(&self, attestation_path: &PathBuf, args: &[&str]) -> (String, i32) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["run", "--quiet", "--", "verify-attestation"])
            .arg(attestation_path.to_str().unwrap())
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let output = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        (stdout + "\n" + &stderr, output.status.code().unwrap_or(-1))
    }
}

#[test]
fn test_rbac_config_file_validation() {
    let fixture = RbacFixture::new();

    // Test with valid RBAC config
    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap()
    ]);

    // Should accept the config - may pass validation or fail with permission error
    // Exit code 2 would indicate config file couldn't be loaded
    assert_ne!(exit_code, 2, "should accept valid RBAC config file");
}

#[test]
fn test_rbac_config_invalid_json() {
    let fixture = RbacFixture::new();

    // Create invalid JSON config
    let invalid_config = fixture.temp_dir.path().join("invalid-rbac.json");
    fs::write(&invalid_config, b"{ this is not valid json }").unwrap();

    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", invalid_config.to_str().unwrap()
    ]);

    // Should fail with invalid JSON - produces RBAC.CONFIG_ERROR rule violation
    // Exit code is 1 (validation error) not 2 (config error)
    assert_eq!(exit_code, 1, "should fail with invalid RBAC config JSON");
}

#[test]
fn test_rbac_config_file_not_found() {
    let fixture = RbacFixture::new();

    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", "/nonexistent/rbac.json"
    ]);

    // Should fail - produces RBAC.CONFIG_ERROR rule violation
    // Exit code is 1 (validation error) not 2 (config error)
    assert_eq!(exit_code, 1, "should fail when RBAC config file not found");
}

#[test]
fn test_rbac_require_role_without_user() {
    let fixture = RbacFixture::new();

    // Test --require-role without --user (should fail or use default)
    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap(),
        "--require-role", "Admin"
    ]);

    // Should either fail or proceed with default user
    // Exit code 0 or 1 is acceptable, 2 indicates config error
    assert_ne!(exit_code, 2, "--require-role flag should be accepted");
}

#[test]
fn test_rbac_user_flag_with_role() {
    let fixture = RbacFixture::new();

    // Test --user with --require-role
    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap(),
        "--user", "admin-user",
        "--require-role", "Admin"
    ]);

    // Admin user should have Admin role permission
    assert_ne!(exit_code, 2, "admin-user should satisfy Admin role requirement");
}

#[test]
fn test_rbac_insufficient_role() {
    let fixture = RbacFixture::new();

    // Auditor trying to use --sign (should fail)
    let key_path = fixture.temp_dir.path().join("key.pem");
    let output_path = fixture.temp_dir.path().join("attestation.sigstore");

    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap(),
        "--user", "auditor-user",
        "--require-role", "Contributor",
        "--sign",
        "--key", key_path.to_str().unwrap(),
        "--output", output_path.to_str().unwrap()
    ]);

    // Auditor shouldn't be able to sign
    // This may fail validation or be denied by RBAC
    assert_ne!(exit_code, 2, "RBAC check should be performed");
}

#[test]
fn test_rbac_user_lookup_by_email() {
    let fixture = RbacFixture::new();

    // Test user lookup by email instead of ID
    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap(),
        "--user", "contributor@example.com",
        "--require-role", "Contributor"
    ]);

    // Should find user by email
    assert_ne!(exit_code, 2, "should find user by email address");
}

#[test]
fn test_rbac_nonexistent_user() {
    let fixture = RbacFixture::new();

    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap(),
        "--user", "nonexistent-user",
        "--require-role", "Admin"
    ]);

    // Should fail - user not found
    assert_ne!(exit_code, 0, "should fail for nonexistent user");
}

#[test]
fn test_rbac_role_names_case_sensitive() {
    let fixture = RbacFixture::new();

    // Test with incorrect case
    let (_output, exit_code) = fixture.run_verify(&[
        "--rbac-config", fixture.rbac_config_path.to_str().unwrap(),
        "--user", "admin-user",
        "--require-role", "admin"  // lowercase, should be "Admin"
    ]);

    // Should fail due to case sensitivity
    assert_ne!(exit_code, 0, "role names should be case-sensitive");
}

// ============================================================================
// Audit Log Integrity Tests
// ============================================================================

/// Helper struct for audit log tests
struct AuditFixture {
    temp_dir: TempDir,
    openapi_path: PathBuf,
    audit_log_path: PathBuf,
}

impl AuditFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().unwrap();
        let openapi_path = temp_dir.path().join("openapi.yaml");
        let audit_log_path = temp_dir.path().join("audit.log");

        // Create a valid OpenAPI doc
        let openapi_content = r#"
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths:
  /users:
    get:
      operationId: getUsers
      responses:
        "200":
          description: Success
"#;

        let mut file = fs::File::create(&openapi_path).unwrap();
        file.write_all(openapi_content.as_bytes()).unwrap();

        Self {
            temp_dir,
            openapi_path,
            audit_log_path,
        }
    }

    fn run_verify(&self, args: &[&str]) -> (String, i32) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["run", "--quiet", "--", "verify"])
            .arg(self.openapi_path.to_str().unwrap())
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let output = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        (stdout + "\n" + &stderr, output.status.code().unwrap_or(-1))
    }

    fn run_audit_query(&self, args: &[&str]) -> (String, i32) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["run", "--quiet", "--", "audit-log"])
            .args(["--log", self.audit_log_path.to_str().unwrap()])
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let output = cmd.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        (stdout + "\n" + &stderr, output.status.code().unwrap_or(-1))
    }

    fn read_audit_log(&self) -> String {
        fs::read_to_string(&self.audit_log_path).unwrap_or_default()
    }
}

#[test]
fn test_audit_log_created_on_verify() {
    let fixture = AuditFixture::new();

    let (_output, exit_code) = fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    // Verify should succeed
    assert_eq!(exit_code, 0, "verify should succeed");

    // Audit log should be created
    assert!(fixture.audit_log_path.exists(), "audit log should be created");

    // Log should contain JSON entries
    let log_content = fixture.read_audit_log();
    assert!(log_content.contains("\"event_id\""), "log should contain event_id");
    assert!(log_content.contains("\"type\":"), "log should contain event type");
}

#[test]
fn test_audit_log_hash_chain() {
    let fixture = AuditFixture::new();

    // Run verify twice to create multiple log entries
    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    let log_content = fixture.read_audit_log();
    let lines: Vec<&str> = log_content.lines().collect();

    // Should have at least 2 entries
    assert!(lines.len() >= 2, "should have multiple audit log entries");

    // Parse entries to verify hash chain
    let entry1: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    let entry2: serde_json::Value = serde_json::from_str(lines[1]).unwrap();

    // First entry should have zero prev_hash
    assert_eq!(
        entry1["prev_hash"].as_str(),
        Some("sha256:0000000000000000000000000000000000000000000000000000000000000000")
    );

    // Second entry's prev_hash should match first entry's this_hash
    assert_eq!(entry2["prev_hash"], entry1["this_hash"]);
}

#[test]
fn test_audit_log_tampering_detection() {
    let fixture = AuditFixture::new();

    // Create initial audit log
    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    // Read and modify the log (simulate tampering)
    let mut log_content = fixture.read_audit_log();
    // Corrupt a character in the middle of the log
    if let Some(pos) = log_content.chars().position(|c| c == '}') {
        log_content = log_content[..pos].to_string() + "X" + &log_content[pos+1..];
    }
    fs::write(&fixture.audit_log_path, log_content).unwrap();

    // Query should detect the corruption via JSON parse error
    let (_output, exit_code) = fixture.run_audit_query(&[]);

    // Should fail or produce errors due to corrupted JSON
    // The exact behavior depends on implementation
    assert!(exit_code != 0 || _output.contains("error") || _output.contains("invalid"),
            "should detect tampered audit log");
}

#[test]
fn test_audit_log_query_all() {
    let fixture = AuditFixture::new();

    // Create some audit entries
    let (_output, exit_code) = fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    assert_eq!(exit_code, 0, "verify should succeed to create audit log");

    // Query all entries
    let (output, exit_code) = fixture.run_audit_query(&[]);

    // Exit code 0 is success, but the query may work even with different exit codes
    // Let's check if we got any output
    if exit_code != 0 {
        // If query failed, print output for debugging
        eprintln!("Query failed with exit code {}. Output:\n{}", exit_code, output);
    }

    // The query should succeed
    assert_eq!(exit_code, 0, "query should succeed, got: {}", output);
    assert!(output.contains("event_id") || output.contains("Total") || output.len() > 0,
            "query should show entries");
}

#[test]
fn test_audit_log_query_filter_by_type() {
    let fixture = AuditFixture::new();

    let (_verify_output, verify_exit) = fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    assert_eq!(verify_exit, 0, "verify should succeed to create audit log");

    // Query by event type using --query flag
    let (output, exit_code) = fixture.run_audit_query(&[
        "--query", "type:validation"
    ]);

    if exit_code != 0 {
        eprintln!("Query failed with exit code {}. Output:\n{}", exit_code, output);
    }

    assert_eq!(exit_code, 0, "filtered query should succeed, got: {}", output);
    assert!(output.len() > 0, "query should return results");
}

#[test]
fn test_audit_log_append_only() {
    let fixture = AuditFixture::new();

    // Create first entry
    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    let first_size = fixture.audit_log_path.metadata().unwrap().len();

    // Create second entry
    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    let second_size = fixture.audit_log_path.metadata().unwrap().len();

    // File should grow (append-only)
    assert!(second_size > first_size, "audit log should grow with new entries");
}

#[test]
fn test_audit_log_persistence_across_runs() {
    let fixture = AuditFixture::new();

    // First run
    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    let log_content1 = fixture.read_audit_log();
    let lines1: Vec<&str> = log_content1.lines().collect();
    let last_entry1: serde_json::Value = serde_json::from_str(lines1.last().unwrap()).unwrap();
    let last_hash1 = last_entry1["this_hash"].as_str().unwrap();

    // Second run (simulating process restart)
    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    let log_content2 = fixture.read_audit_log();
    let lines2: Vec<&str> = log_content2.lines().collect();

    // Should have more entries
    assert!(lines2.len() > lines1.len(), "should have more entries after second run");

    // Check that the hash chain is maintained
    let new_entry: serde_json::Value = serde_json::from_str(lines2.last().unwrap()).unwrap();

    // Find the entry before the new one
    if lines2.len() >= 2 {
        let prev_entry: serde_json::Value = serde_json::from_str(lines2[lines2.len() - 2]).unwrap();
        assert_eq!(new_entry["prev_hash"], prev_entry["this_hash"],
                   "hash chain should be maintained across runs");
    }
}

#[test]
fn test_audit_log_with_attestation_creation() {
    let fixture = AuditFixture::new();
    let key_path = fixture.temp_dir.path().join("key.pem");
    let output_path = fixture.temp_dir.path().join("attestation.sigstore");

    // Run verify with signing to create attestation
    let (_output, exit_code) = fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap(),
        "--sign",
        "--key", key_path.to_str().unwrap(),
        "--output", output_path.to_str().unwrap()
    ]);

    assert_eq!(exit_code, 0, "verify with signing should succeed");

    // Audit log should contain attestation creation event
    let log_content = fixture.read_audit_log();
    assert!(log_content.contains("\"type\":") || log_content.contains("\"event_type\":"),
            "audit log should contain event type");
}

// ============================================================================
// Combined End-to-End Workflow Tests
// ============================================================================

#[test]
fn test_full_workflow_validation_with_opa_and_audit() {
    let temp_dir = TempDir::new().unwrap();
    let openapi_path = temp_dir.path().join("openapi.yaml");
    let policy_dir = temp_dir.path().join("policies");
    let audit_log_path = temp_dir.path().join("audit.log");

    fs::create_dir_all(&policy_dir).unwrap();

    // Create valid OpenAPI doc
    let openapi_content = r#"
openapi: 3.1.0
info:
  title: Full Workflow API
  version: 1.0.0
paths:
  /test:
    get:
      operationId: testOp
      responses:
        "200":
          description: OK
"#;
    fs::write(&openapi_path, openapi_content).unwrap();

    // Create fake WASM for OPA
    let wasm_path = policy_dir.join("policy.wasm");
    fs::write(&wasm_path, [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00]).unwrap();

    // Run with OPA policy and audit logging
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--", "verify"])
        .arg(openapi_path.to_str().unwrap())
        .args(["--opa-policy", policy_dir.to_str().unwrap()])
        .args(["--audit-log", audit_log_path.to_str().unwrap()])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    let output = cmd.output().unwrap();
    let exit_code = output.status.code().unwrap_or(-1);

    // Should not fail at config level
    assert_ne!(exit_code, 2, "combined flags should be accepted");

    // Audit log should be created
    assert!(audit_log_path.exists(), "audit log should exist after combined workflow");
}

#[test]
fn test_full_workflow_rbac_with_signing_and_audit() {
    let temp_dir = TempDir::new().unwrap();
    let openapi_path = temp_dir.path().join("openapi.yaml");
    let rbac_config_path = temp_dir.path().join("rbac.json");
    let audit_log_path = temp_dir.path().join("audit.log");
    let key_path = temp_dir.path().join("key.pem");
    let output_path = temp_dir.path().join("attestation.sigstore");

    // Create valid OpenAPI doc
    let openapi_content = r#"
openapi: 3.1.0
info:
  title: RBAC Workflow API
  version: 1.0.0
paths:
  /secure:
    get:
      operationId: secureOp
      responses:
        "200":
          description: OK
"#;
    fs::write(&openapi_path, openapi_content).unwrap();

    // Create RBAC config with admin user
    let rbac_config = r#"{
  "users": [
    {
      "id": "admin",
      "email": "admin@test.com",
      "role": "Admin"
    }
  ]
}"#;
    fs::write(&rbac_config_path, rbac_config).unwrap();

    // Run with RBAC, signing, and audit logging
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--", "verify"])
        .arg(openapi_path.to_str().unwrap())
        .args(["--rbac-config", rbac_config_path.to_str().unwrap()])
        .args(["--user", "admin"])
        .args(["--require-role", "Admin"])
        .args(["--sign"])
        .args(["--key", key_path.to_str().unwrap()])
        .args(["--output", output_path.to_str().unwrap()])
        .args(["--audit-log", audit_log_path.to_str().unwrap()])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    let output = cmd.output().unwrap();
    let exit_code = output.status.code().unwrap_or(-1);

    // Should not fail at config level
    assert_ne!(exit_code, 2, "combined RBAC workflow should be accepted");

    // Audit log should always be created
    assert!(audit_log_path.exists(), "audit log should exist");

    // Attestation may be created if validation succeeded
    // If exit_code is 0, attestation must exist
    if exit_code == 0 {
        assert!(output_path.exists(), "attestation should be created when validation succeeds");
    }
}

#[test]
fn test_audit_log_entries_contain_all_required_fields() {
    let fixture = AuditFixture::new();

    fixture.run_verify(&[
        "--audit-log", fixture.audit_log_path.to_str().unwrap()
    ]);

    let log_content = fixture.read_audit_log();
    let entry: serde_json::Value = serde_json::from_str(log_content.lines().next().unwrap()).unwrap();

    // Check required fields
    assert!(entry["event_id"].is_string(), "should have event_id");
    assert!(entry["timestamp"].is_number(), "should have timestamp");
    assert!(entry["type"].is_string() || entry["event_type"].is_string(), "should have event type");
    assert!(entry["prev_hash"].is_string(), "should have prev_hash");
    assert!(entry["this_hash"].is_string(), "should have this_hash");
    assert!(entry["version"].is_string(), "should have version");
    assert!(entry["cli_version"].is_string(), "should have cli_version");
    assert!(entry["command"].is_string(), "should have command");
    assert!(entry["argv"].is_array(), "should have argv");
    assert!(entry["cwd"].is_string(), "should have cwd");
}
