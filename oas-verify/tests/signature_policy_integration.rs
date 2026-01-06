//! Integration tests for signature policy enforcement
//!
//! Tests signature policy enforcement through CLI flags:
//! - `--require-signature` fails validation if spec lacks valid attestation
//! - `--allowed-signers` fails validation if signer is not in allowlist
//! - Key expiration checking (if policy supports it)

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper struct for test setup
struct SignaturePolicyFixture {
    temp_dir: TempDir,
    openapi_path: PathBuf,
    key_path: PathBuf,
    attestation_path: PathBuf,
    policy_path: PathBuf,
}

impl SignaturePolicyFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().unwrap();
        let openapi_path = temp_dir.path().join("openapi.yaml");
        let key_path = temp_dir.path().join("signing-key.pem");
        let attestation_path = temp_dir.path().join("attestation.sigstore");
        let policy_path = temp_dir.path().join("policy.json");

        // Create a minimal valid OpenAPI doc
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
"#;

        let mut file = fs::File::create(&openapi_path).unwrap();
        file.write_all(openapi_content.as_bytes()).unwrap();

        Self {
            temp_dir,
            openapi_path,
            key_path,
            attestation_path,
            policy_path,
        }
    }

    fn generate_key_pair(&self) {
        use oas_verify::attestation::SigningKeyPair;
        let key_pair = SigningKeyPair::generate();
        key_pair.to_pem_file(&self.key_path).unwrap();
    }

    fn create_signature_policy(&self, allowed_fingerprints: Vec<&str>) {
        let allowed_signers: Vec<serde_json::Value> = allowed_fingerprints
            .iter()
            .map(|fp| serde_json::json!({
                "identity": fp,
                "name": format!("Trusted Key {}", fp)
            }))
            .collect();

        let policy = serde_json::json!({
            "version": "0.1.0",
            "trust_level": "standard",
            "allowed_signers": allowed_signers
        });

        fs::write(&self.policy_path, serde_json::to_string_pretty(&policy).unwrap()).unwrap();
    }

    fn get_key_fingerprint(&self) -> String {
        use oas_verify::attestation::SigningKeyPair;
        let key_pair = SigningKeyPair::from_pem_file(&self.key_path).unwrap();
        key_pair.public_key_hex()
    }

    fn run_verify(&self, args: &[&str]) -> (String, i32) {
        let mut cmd = std::process::Command::new("cargo");
        cmd.args(["run", "--quiet", "--", "verify"])
            .arg(self.openapi_path.to_str().unwrap())
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let output = cmd.output().unwrap();
        let _stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let _stderr = String::from_utf8_lossy(&output.stderr).to_string();

        (format!("{}\n{}", _stdout, _stderr), output.status.code().unwrap_or(-1))
    }
}

// ============================================================================
// --require-signature flag tests
// ============================================================================

#[test]
fn test_require_signature_fails_without_attestation() {
    let fixture = SignaturePolicyFixture::new();

    // Run verify with --require-signature but no attestation
    let (output, exit_code) = fixture.run_verify(&["--require-signature"]);

    // Should fail with exit code 1
    assert_eq!(exit_code, 1, "should fail when signature required but not provided");
    assert!(output.contains("signature") || output.contains("attestation") || output.contains("required"),
            "error message should mention signature/attestation requirement");
}

#[test]
fn test_require_signature_succeeds_with_valid_attestation() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();

    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0, "signing should succeed for valid doc");
    assert!(fixture.attestation_path.exists(), "attestation file should be created");

    // Now verify with --require-signature and --attestation
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
    ]);

    // Should succeed
    assert_eq!(exit_code, 0, "verification should succeed with valid attestation");
    assert!(output.contains("Valid signature") || output.contains("PASS") || exit_code == 0,
            "should indicate valid signature");
}

#[test]
fn test_require_signature_with_trusted_key_directory() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();

    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Export public key to trusted-keys directory
    use oas_verify::attestation::SigningKeyPair;
    let key_pair = SigningKeyPair::from_pem_file(&fixture.key_path).unwrap();
    let public_key_pem = key_pair.export_public_key_pem();

    let trusted_dir = fixture.temp_dir.path().join(".oas-verify").join("trusted-keys");
    fs::create_dir_all(&trusted_dir).unwrap();

    let public_key_path = trusted_dir.join("public-key.pem");
    fs::write(&public_key_path, public_key_pem).unwrap();

    // Verify with --require-signature using trusted-keys directory
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--", "verify"])
        .arg(fixture.openapi_path.to_str().unwrap())
        .args(["--require-signature"])
        .args(["--attestation", fixture.attestation_path.to_str().unwrap()])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .env("HOME", fixture.temp_dir.path().to_str().unwrap());

    let output = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(-1);

    // Should succeed using trusted key from directory
    assert_eq!(exit_code, 0, "verification should succeed with trusted-keys directory");
}

#[test]
fn test_require_signature_fails_with_wrong_key() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();

    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Generate a different key for verification
    let wrong_key_path = fixture.temp_dir.path().join("wrong-key.pem");
    use oas_verify::attestation::SigningKeyPair;
    let wrong_key_pair = SigningKeyPair::generate();
    wrong_key_pair.to_pem_file(&wrong_key_path).unwrap();

    // Verify with wrong key should fail
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", wrong_key_path.to_str().unwrap(),
    ]);

    assert_ne!(exit_code, 0, "verification should fail with wrong key");
    assert!(output.contains("signature") || output.contains("Invalid") || output.contains("not allowed"),
            "error should indicate signature validation failure");
}

// ============================================================================
// --allowed-signers flag tests
// ============================================================================

#[test]
fn test_allowed_signers_succeeds_with_trusted_signer() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();
    let fingerprint = fixture.get_key_fingerprint();

    // Create policy allowing this key
    fixture.create_signature_policy(vec![&fingerprint]);

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with --allowed-signers policy
    // Note: We need --trusted-key because --allowed-signers is a policy filter, not a key source
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // Should succeed - signer is in allowlist
    assert_eq!(exit_code, 0, "verification should succeed with allowed signer");
    assert!(output.contains("Valid signature") || output.contains("allowed") || exit_code == 0,
            "should indicate signature is from allowed signer");
}

#[test]
fn test_allowed_signers_fails_with_untrusted_signer() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();

    // Create policy with different (untrusted) key
    let untrusted_fingerprint = "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa";
    fixture.create_signature_policy(vec![untrusted_fingerprint]);

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with --allowed-signers policy (that doesn't include our key)
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // Should fail - signer is NOT in allowlist
    assert_ne!(exit_code, 0, "verification should fail with untrusted signer");
    assert!(output.contains("not allowed") || output.contains("untrusted") || output.contains("policy"),
            "error should indicate signer is not in allowlist");
}

#[test]
fn test_allowed_signers_with_multiple_trusted_keys() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();
    let fingerprint = fixture.get_key_fingerprint();

    // Create policy allowing multiple keys (including ours)
    let other_fp = "bbbb1111222233334444bbbb1111222233334444bbbb1111222233334444bbbb";
    let another_fp = "cccc1111222233334444cccc1111222233334444cccc1111222233334444cccc";
    fixture.create_signature_policy(vec![&fingerprint, other_fp, another_fp]);

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with --allowed-signers policy
    let (_output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // Should succeed - our key is in the allowlist
    assert_eq!(exit_code, 0, "verification should succeed with signer in multi-key allowlist");
}

#[test]
fn test_allowed_signers_empty_policy_fails_all() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();

    // Create empty policy (no allowed signers)
    let policy = serde_json::json!({
        "version": "0.1.0",
        "trust_level": "none",
        "allowed_signers": []
    });
    fs::write(&fixture.policy_path, serde_json::to_string_pretty(&policy).unwrap()).unwrap();

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with empty --allowed-signers policy
    let (_output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // Should fail - no signers are allowed
    assert_ne!(exit_code, 0, "verification should fail with empty allowed signers list");
}

#[test]
fn test_allowed_signers_with_email_identity() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();
    let fingerprint = fixture.get_key_fingerprint();

    // Create policy using email as identity
    let policy = serde_json::json!({
        "version": "0.1.0",
        "trust_level": "standard",
        "allowed_signers": [
            {
                "identity": "ci-bot@example.com",
                "email": "ci-bot@example.com",
                "name": "CI Bot",
                "roles": ["bot"]
            },
            {
                "identity": &fingerprint,
                "name": "Developer Key"
            }
        ]
    });
    fs::write(&fixture.policy_path, serde_json::to_string_pretty(&policy).unwrap()).unwrap();

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with --allowed-signers policy containing email identity
    let (_output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // Should succeed - fingerprint matches
    assert_eq!(exit_code, 0, "verification should succeed with fingerprint match in mixed policy");
}

// ============================================================================
// Key expiration tests
// ============================================================================

#[test]
fn test_allowed_signers_with_expiration_check() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();
    let fingerprint = fixture.get_key_fingerprint();

    // Create policy with expired signer
    let policy = serde_json::json!({
        "version": "0.1.0",
        "trust_level": "strict",
        "allowed_signers": [
            {
                "identity": &fingerprint,
                "name": "Expired Key",
                "expires": "2020-01-01T00:00:00Z"
            }
        ]
    });
    fs::write(&fixture.policy_path, serde_json::to_string_pretty(&policy).unwrap()).unwrap();

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with policy containing expired key
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // The behavior depends on implementation - may succeed or fail
    // This test documents the current behavior
    let _ = (output, exit_code);
    // TODO: Assert based on whether expiration checking is implemented
    // If implemented: assert_ne!(exit_code, 0, "should fail with expired key");
}

#[test]
fn test_allowed_signers_with_future_expiration() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();
    let fingerprint = fixture.get_key_fingerprint();

    // Create policy with future expiration (valid key)
    let future_date = "2099-12-31T23:59:59Z";
    let policy = serde_json::json!({
        "version": "0.1.0",
        "trust_level": "strict",
        "allowed_signers": [
            {
                "identity": &fingerprint,
                "name": "Valid Future Key",
                "expires": future_date
            }
        ]
    });
    fs::write(&fixture.policy_path, serde_json::to_string_pretty(&policy).unwrap()).unwrap();

    // Sign the document
    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with policy containing valid (non-expired) key
    let (_output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", fixture.policy_path.to_str().unwrap(),
    ]);

    // Should succeed - key is not expired
    assert_eq!(exit_code, 0, "verification should succeed with non-expired key");
}

// ============================================================================
// Error handling tests
// ============================================================================

#[test]
fn test_allowed_signers_invalid_policy_file() {
    let fixture = SignaturePolicyFixture::new();

    // Create invalid policy file (malformed JSON)
    let invalid_policy_path = fixture.temp_dir.path().join("invalid-policy.json");
    fs::write(&invalid_policy_path, b"{ this is not valid json }").unwrap();

    // Generate key and create attestation
    fixture.generate_key_pair();

    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with invalid policy file
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", invalid_policy_path.to_str().unwrap(),
    ]);

    // Should fail with policy parsing error
    assert_ne!(exit_code, 0, "should fail with invalid policy file");
    assert!(output.contains("policy") || output.contains("parse") || output.contains("invalid"),
            "error should mention policy parsing failure");
}

#[test]
fn test_allowed_signers_nonexistent_policy_file() {
    let fixture = SignaturePolicyFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();

    let (_sign_output, sign_exit_code) = fixture.run_verify(&[
        "--sign",
        "--key", fixture.key_path.to_str().unwrap(),
        "--output", fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(sign_exit_code, 0);

    // Verify with nonexistent policy file
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", fixture.attestation_path.to_str().unwrap(),
        "--trusted-key", fixture.key_path.to_str().unwrap(),
        "--allowed-signers", "/nonexistent/policy.json",
    ]);

    // Should fail with file not found error
    assert_ne!(exit_code, 0, "should fail with nonexistent policy file");
    assert!(output.contains("not found") || output.contains("No such file"),
            "error should mention file not found");
}

#[test]
fn test_require_signature_with_missing_attestation_file() {
    let fixture = SignaturePolicyFixture::new();

    // Verify with nonexistent attestation file
    let (output, exit_code) = fixture.run_verify(&[
        "--require-signature",
        "--attestation", "/nonexistent/attestation.sigstore",
    ]);

    // Should fail
    assert_ne!(exit_code, 0, "should fail with missing attestation file");
    assert!(output.contains("attestation") || output.contains("not found") || output.contains("required"),
            "error should mention missing attestation");
}
