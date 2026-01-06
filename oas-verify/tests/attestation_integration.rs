//! Integration tests for attestation signing and verification
//!
//! Tests the full round-trip workflow:
//! - Generate signing key
//! - Validate OpenAPI document
//! - Sign validation output with --sign flag
//! - Verify attestation with verify-attestation command
//! - Assert signature matches and payload is intact

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

// Import for base64 decoding
use base64::Engine as _;

/// Helper struct for test setup
struct AttestationFixture {
    temp_dir: TempDir,
    openapi_path: PathBuf,
    key_path: PathBuf,
    attestation_path: PathBuf,
}

impl AttestationFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().unwrap();
        let openapi_path = temp_dir.path().join("openapi.yaml");
        let key_path = temp_dir.path().join("signing-key.pem");
        let attestation_path = temp_dir.path().join("attestation.sigstore");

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
        }
    }

    fn create_invalid_openapi(&self) -> PathBuf {
        let path = self.temp_dir.path().join("invalid-openapi.yaml");
        let content = r#"
openapi: 3.1.0
info:
  # Missing title and version
  description: "Invalid API"
paths:
  /users:
    get:
      operationId: getUsers
      # Missing responses
      summary: List users
"#;
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        path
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

        (stdout, output.status.code().unwrap_or(-1))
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

        (stdout, output.status.code().unwrap_or(-1))
    }

    fn read_attestation(&self) -> String {
        fs::read_to_string(&self.attestation_path).unwrap()
    }

    /// Generate a key pair using the attestation module directly
    fn generate_key_pair(&self) {
        use oas_verify::attestation::SigningKeyPair;
        let key_pair = SigningKeyPair::generate();
        key_pair.to_pem_file(&self.key_path).unwrap();
    }

    /// Load public key from the private key file
    fn get_public_key_pem(&self) -> String {
        use oas_verify::attestation::SigningKeyPair;
        let key_pair = SigningKeyPair::from_pem_file(&self.key_path).unwrap();
        key_pair.export_public_key_pem()
    }
}

#[test]
fn test_full_round_trip_valid_document() {
    let fixture = AttestationFixture::new();

    // Step 1: Generate signing key
    fixture.generate_key_pair();

    // Step 2: Run verify with --sign flag
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    // Verify command succeeded (exit code 0 since doc is valid)
    assert_eq!(exit_code, 0, "verify should succeed for valid document");

    // Step 3: Verify attestation file was created
    assert!(fixture.attestation_path.exists(), "attestation file should be created");

    // Step 4: Load and verify the attestation
    let (verify_output, verify_exit_code) = fixture.run_verify_attestation(
        &fixture.attestation_path,
        &["--key", fixture.key_path.to_str().unwrap()],
    );

    assert_eq!(verify_exit_code, 0, "attestation verification should succeed");
    assert!(verify_output.contains("Valid signature"));

    // Step 5: Verify attestation content
    let attestation_content = fixture.read_attestation();
    let attestation: serde_json::Value = serde_json::from_str(&attestation_content).unwrap();

    // Check DSSE envelope structure
    assert!(attestation["payloadType"].is_string());
    assert!(attestation["payload"].is_string());
    assert!(attestation["signatures"].is_array());
    assert_eq!(attestation["signatures"].as_array().unwrap().len(), 1);

    // Step 6: Decode and verify payload contains validation report
    let payload_b64 = attestation["payload"].as_str().unwrap();
    let payload_bytes = base64::engine::general_purpose::STANDARD
        .decode(payload_b64)
        .unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&payload_bytes).unwrap();

    assert_eq!(payload["tool"], "oas-verify");
    assert_eq!(payload["validation_report"]["outcome"], "PASS");
}

#[test]
fn test_sign_fails_for_invalid_document() {
    let fixture = AttestationFixture::new();
    let invalid_path = fixture.create_invalid_openapi();

    // Generate key
    fixture.generate_key_pair();

    // Try to sign the invalid document
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--", "verify"])
        .arg(invalid_path.to_str().unwrap())
        .args([
            "--sign",
            "--key",
            fixture.key_path.to_str().unwrap(),
            "--output",
            fixture.attestation_path.to_str().unwrap(),
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    let output = cmd.output().unwrap();
    let exit_code = output.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Verify should fail (exit code 1) due to errors
    assert_eq!(exit_code, 1, "verify should fail for invalid document");

    // Attestation should NOT be created for invalid documents
    assert!(!fixture.attestation_path.exists(), "attestation should NOT be created for invalid docs");
    assert!(stderr.contains("Cannot sign") || stderr.contains("validation failed"),
            "should indicate signing failed due to validation errors");
}

#[test]
fn test_key_auto_generation() {
    let fixture = AttestationFixture::new();

    // Run with --sign but no existing key (should auto-generate)
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--", "verify"])
        .arg(fixture.openapi_path.to_str().unwrap())
        .args([
            "--sign",
            "--key",
            fixture.key_path.to_str().unwrap(),
            "--output",
            fixture.attestation_path.to_str().unwrap(),
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    let output = cmd.output().unwrap();
    let exit_code = output.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should generate key and succeed
    assert_eq!(exit_code, 0, "verify should succeed with auto-generated key");
    assert!(fixture.key_path.exists(), "key should be auto-generated");
    assert!(fixture.attestation_path.exists(), "attestation should be created");
    assert!(stderr.contains("Generating new signing key"), "should indicate key generation");

    // Verify the attestation works with the auto-generated key
    let (_verify_output, verify_exit_code) = fixture.run_verify_attestation(
        &fixture.attestation_path,
        &["--key", fixture.key_path.to_str().unwrap()],
    );

    assert_eq!(verify_exit_code, 0, "verification should succeed with auto-generated key");
}

#[test]
fn test_verify_with_wrong_key_fails() {
    let fixture = AttestationFixture::new();

    // Create attestation with one key
    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    // Generate a different key
    let wrong_key_path = fixture.temp_dir.path().join("wrong-key.pem");
    use oas_verify::attestation::SigningKeyPair;
    let wrong_key_pair = SigningKeyPair::generate();
    wrong_key_pair.to_pem_file(&wrong_key_path).unwrap();

    // Try to verify with wrong key (should fail)
    let (_verify_output, verify_exit_code) = fixture.run_verify_attestation(
        &fixture.attestation_path,
        &["--key", wrong_key_path.to_str().unwrap()],
    );

    assert_ne!(verify_exit_code, 0, "verification should fail with wrong key");
}

#[test]
fn test_verify_tampered_attestation_fails() {
    let fixture = AttestationFixture::new();

    // Create attestation
    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    // Parse and tamper with the attestation
    let mut attestation: serde_json::Value = serde_json::from_str(&fixture.read_attestation()).unwrap();

    // Corrupt the signature by modifying the base64 string
    if let Some(signatures) = attestation["signatures"].as_array_mut() {
        if let Some(sig_obj) = signatures.first_mut() {
            if let Some(sig_str) = sig_obj["sig"].as_str() {
                // Replace part of the signature with random characters
                let corrupted = if sig_str.len() > 20 {
                    format!("{}XXXXXXXX{}", &sig_str[..10], &sig_str[10..])
                } else {
                    "CORRUPTED_SIGNATURE".to_string()
                };
                sig_obj["sig"] = serde_json::Value::String(corrupted);
            }
        }
    }

    // Write tampered attestation back
    fs::write(&fixture.attestation_path, serde_json::to_string_pretty(&attestation).unwrap()).unwrap();

    // Verification should fail
    let (_verify_output, verify_exit_code) = fixture.run_verify_attestation(
        &fixture.attestation_path,
        &["--key", fixture.key_path.to_str().unwrap()],
    );

    assert_ne!(verify_exit_code, 0, "verification should fail for tampered attestation");
}

#[test]
fn test_attestation_contains_required_fields() {
    let fixture = AttestationFixture::new();

    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    // Parse attestation and check all required fields
    let attestation_content = fixture.read_attestation();
    let attestation: serde_json::Value = serde_json::from_str(&attestation_content).unwrap();

    // Check DSSE envelope
    assert_eq!(attestation["payloadType"], "application/vnd.oas-verify.validation-report+json");
    assert!(attestation["payload"].is_string());
    assert!(attestation["signatures"].is_array());
    assert!(attestation["signatures"][0]["sig"].is_string());

    // Decode payload
    let payload_b64 = attestation["payload"].as_str().unwrap();
    let payload_bytes = base64::engine::general_purpose::STANDARD
        .decode(payload_b64)
        .unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&payload_bytes).unwrap();

    // Check required attestation fields
    assert!(payload["version"].is_string());
    assert_eq!(payload["tool"], "oas-verify");
    assert!(payload["tool_version"].is_string());
    assert!(payload["timestamp"].is_number());
    assert!(payload["validation_report"].is_object());
    assert!(payload["fingerprint"].is_object());

    // Check validation report structure
    let vr = &payload["validation_report"];
    assert!(vr["outcome"].is_string());
    assert!(vr["oas_version"].is_string());
    assert!(vr["summary"].is_object() || vr["issues"].is_array());

    // Check fingerprint structure
    let fp = &payload["fingerprint"];
    assert!(fp["sha256"].is_string());
    assert!(fp["surface_sha256"].is_string());
}

#[test]
fn test_fingerprint_embedded_in_attestation() {
    let fixture = AttestationFixture::new();

    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    // Parse attestation and check fingerprint
    let attestation_content = fixture.read_attestation();
    let attestation: serde_json::Value = serde_json::from_str(&attestation_content).unwrap();

    let payload_b64 = attestation["payload"].as_str().unwrap();
    let payload_bytes = base64::engine::general_purpose::STANDARD
        .decode(payload_b64)
        .unwrap();
    let payload: serde_json::Value = serde_json::from_slice(&payload_bytes).unwrap();

    // Check fingerprint fields
    let fp = &payload["fingerprint"];
    assert_eq!(fp["sha256"].as_str().unwrap().len(), 64); // SHA-256 hex
    assert_eq!(fp["surface_sha256"].as_str().unwrap().len(), 64);

    // Check operation fingerprints exist
    if let Some(operations) = fp["operations"].as_object() {
        for (_key, op) in operations {
            assert!(op["sha256"].is_string());
            assert!(op["method"].is_string());
            assert!(op["path"].is_string());
        }
    }
}

#[test]
fn test_verify_attestation_with_nonexistent_file() {
    let fixture = AttestationFixture::new();
    let nonexistent_path = fixture.temp_dir.path().join("nonexistent.sigstore");

    let (_output, exit_code) = fixture.run_verify_attestation(
        &nonexistent_path,
        &["--key", fixture.key_path.to_str().unwrap()],
    );

    assert_ne!(exit_code, 0, "should fail with nonexistent attestation file");
}

#[test]
fn test_verify_attestation_with_malformed_json() {
    let fixture = AttestationFixture::new();

    // Create a malformed JSON file
    let malformed_path = fixture.temp_dir.path().join("malformed.sigstore");
    fs::write(&malformed_path, b"{ this is not valid json }").unwrap();

    let (_output, exit_code) = fixture.run_verify_attestation(
        &malformed_path,
        &["--key", fixture.key_path.to_str().unwrap()],
    );

    assert_ne!(exit_code, 0, "should fail with malformed attestation");
}

#[test]
fn test_verify_attestation_missing_key_file() {
    let fixture = AttestationFixture::new();

    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    let nonexistent_key = fixture.temp_dir.path().join("nonexistent-key.pem");

    let (_output, exit_code) = fixture.run_verify_attestation(
        &fixture.attestation_path,
        &["--key", nonexistent_key.to_str().unwrap()],
    );

    assert_ne!(exit_code, 0, "should fail with missing key file");
}

#[test]
fn test_verify_attestation_without_key_option_uses_trusted_dir() {
    let fixture = AttestationFixture::new();

    // Generate key and create attestation
    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    // Create trusted-keys directory and add public key
    let trusted_dir = fixture.temp_dir.path().join(".oas-verify").join("trusted-keys");
    fs::create_dir_all(&trusted_dir).unwrap();

    let public_key_pem = fixture.get_public_key_pem();
    let public_key_path = trusted_dir.join("public-key.pem");
    fs::write(&public_key_path, public_key_pem).unwrap();

    // Verify without --key option (should use trusted-keys directory)
    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--quiet", "--", "verify-attestation"])
        .arg(fixture.attestation_path.to_str().unwrap())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .env("HOME", fixture.temp_dir.path().to_str().unwrap());

    let output = cmd.output().unwrap();
    let exit_code = output.status.code().unwrap_or(-1);

    // Should succeed using trusted key from directory
    assert_eq!(exit_code, 0, "verification should succeed with trusted-keys directory");
}

#[test]
fn test_verify_attestation_with_show_payload() {
    let fixture = AttestationFixture::new();

    fixture.generate_key_pair();
    let (_output, exit_code) = fixture.run_verify(&[
        "--sign",
        "--key",
        fixture.key_path.to_str().unwrap(),
        "--output",
        fixture.attestation_path.to_str().unwrap(),
    ]);

    assert_eq!(exit_code, 0);

    // Verify with --show-payload flag
    let (output, verify_exit_code) = fixture.run_verify_attestation(
        &fixture.attestation_path,
        &["--key", fixture.key_path.to_str().unwrap(), "--show-payload"],
    );

    assert_eq!(verify_exit_code, 0);
    assert!(output.contains("Full Payload:") || output.contains("\"tool\":"));
}
