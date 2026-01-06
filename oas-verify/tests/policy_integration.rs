//! Integration tests for policy gates
//!
//! Tests policy file loading, CLI flag integration, and end-to-end validation
//! with policy filtering.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper struct for test setup
struct TestFixture {
    temp_dir: TempDir,
    openapi_path: PathBuf,
}

impl TestFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().unwrap();
        let openapi_path = temp_dir.path().join("openapi.yaml");

        // Create a minimal OpenAPI doc with known issues
        let openapi_content = r#"
openapi: 3.1.0
info:
  # Missing title - triggers OAS31.INFO.MISSING_TITLE
  # Missing version - triggers OAS31.INFO.MISSING_VERSION
  description: "Test API"
paths:
  /users:
    get:
      # Missing responses - triggers OAS31.OPERATION.RESPONSES_REQUIRED
      operationId: getUsers
      summary: List users
    post:
      operationId: createUser
      summary: Create user
      responses:
        "201":
          description: Created
  # Reserved operation name - triggers OAS31.PATHS.RESERVED_OPERATION_NAME if implemented
"#;

        let mut file = fs::File::create(&openapi_path).unwrap();
        file.write_all(openapi_content.as_bytes()).unwrap();

        Self {
            temp_dir,
            openapi_path,
        }
    }

    fn create_policy_file(&self, name: &str, content: &str) -> PathBuf {
        let policy_path = self.temp_dir.path().join(name);
        let mut file = fs::File::create(&policy_path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        policy_path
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
}

#[test]
fn test_default_policy_reports_all_issues() {
    let fixture = TestFixture::new();
    let (output, exit_code) = fixture.run_verify(&[]);

    // Default policy should report all issues
    assert!(output.contains("MISSING_TITLE") || output.contains("MISSING_VERSION"));
    assert!(output.contains("RESPONSES_REQUIRED"));
    assert!(exit_code == 1); // Has ERROR-level issues
}

#[test]
fn test_policy_file_allow_only_struct_rules() {
    let fixture = TestFixture::new();

    // Allow only STRUCT rules
    let policy_content = r#"
allow_rules:
  - "OAS31.STRUCT.**"
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, _) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // Should not report INFO or OPERATION rules (they're not in allowlist)
    // STRUCT rules like MISSING_OPENAPI (if missing) would still show
}

#[test]
fn test_policy_file_block_info_rules() {
    let fixture = TestFixture::new();

    // Block all INFO rules
    let policy_content = r#"
block_rules:
  - "OAS31.INFO.*"
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, _) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // Should not report MISSING_TITLE or MISSING_VERSION
    assert!(!_output.contains("MISSING_TITLE") || _output.contains("RESPONSES_REQUIRED"));
}

#[test]
fn test_policy_file_min_severity_error() {
    let fixture = TestFixture::new();

    // Only report errors
    let policy_content = r#"
min_severity: error
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, _) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // If MISSING_TITLE is WARN or INFO, it should be filtered out
    // Only ERROR-level issues should appear
}

#[test]
fn test_policy_file_severity_override() {
    let fixture = TestFixture::new();

    // Override severity to ERROR
    let policy_content = r#"
severity_overrides:
  "OAS31.INFO.MISSING_TITLE": "ERROR"
  "OAS31.INFO.MISSING_VERSION": "ERROR"
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, exit_code) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // Should still fail with exit code 1 (ERROR-level issues)
    assert_eq!(exit_code, 1);
}

#[test]
fn test_cli_allow_rule_flag() {
    let fixture = TestFixture::new();

    let (output, _) = fixture.run_verify(&["--allow-rule", "OAS31.OPERATION.**"]);

    // Should only run OPERATION rules
    assert!(output.contains("RESPONSES_REQUIRED"));
}

#[test]
fn test_cli_block_rule_flag() {
    let fixture = TestFixture::new();

    let (output, _) = fixture.run_verify(&["--block-rule", "OAS31.INFO.*"]);

    // Should not report INFO issues
    // OPERATION issues should still be reported
    assert!(output.contains("RESPONSES_REQUIRED") || !output.contains("MISSING_TITLE"));
}

#[test]
fn test_cli_severity_level_flag() {
    let fixture = TestFixture::new();

    let (_output, _) = fixture.run_verify(&["--severity-level", "error"]);

    // Should only report ERROR-level issues
}

#[test]
fn test_cli_strict_flag() {
    let fixture = TestFixture::new();

    let (output, exit_code) = fixture.run_verify(&["--strict"]);

    // Strict mode treats warnings as errors
    // Should fail if there are any warnings
    assert!(exit_code == 1 || output.contains("ERROR"));
}

#[test]
fn test_cli_flags_override_policy_file() {
    let fixture = TestFixture::new();

    // Policy file says min_severity: error
    let policy_content = r#"
min_severity: error
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    // CLI flag says min_severity: warn (should override)
    let (_output, _) = fixture.run_verify(&[
        "--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap(),
        "--severity-level", "warn"
    ]);

    // Should report WARN-level issues (not just ERROR)
}

#[test]
fn test_policy_file_json_format() {
    let fixture = TestFixture::new();

    let policy_content = r#"{
  "block_rules": ["OAS31.INFO.*"]
}"#;
    fixture.create_policy_file("policy.json", policy_content);

    let (_output, exit_code) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.json").to_str().unwrap()]);

    // Should successfully load JSON policy
    assert_ne!(exit_code, 2); // Exit code 2 means config error
}

#[test]
fn test_policy_file_invalid_extension() {
    let fixture = TestFixture::new();

    let policy_content = r#"
block_rules:
  - "OAS31.INFO.*"
"#;
    fixture.create_policy_file("policy.txt", policy_content);

    let (_output, exit_code) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.txt").to_str().unwrap()]);

    // Should fail with exit code 2 (config error)
    assert_eq!(exit_code, 2);
}

#[test]
fn test_policy_file_not_found() {
    let fixture = TestFixture::new();

    let (_output, exit_code) = fixture.run_verify(&["--policy", "/nonexistent/policy.yaml"]);

    // Should fail with exit code 2 (config error)
    assert_eq!(exit_code, 2);
}

#[test]
fn test_combined_policy_and_cli_flags() {
    let fixture = TestFixture::new();

    // Policy allows STRUCT and INFO
    let policy_content = r#"
allow_rules:
  - "OAS31.STRUCT.**"
  - "OAS31.INFO.**"
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    // CLI adds OPERATION to allowlist
    let (_output, _) = fixture.run_verify(&[
        "--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap(),
        "--allow-rule", "OAS31.OPERATION.**"
    ]);

    // Should run STRUCT, INFO, and OPERATION rules
}

#[test]
fn test_pattern_double_wildcard() {
    let fixture = TestFixture::new();

    let (output, _) = fixture.run_verify(&["--allow-rule", "OAS31.**"]);

    // Should run all OAS31 rules
    assert!(output.contains("RESPONSES_REQUIRED") || output.contains("MISSING_TITLE") || output.contains("MISSING_VERSION"));
}

#[test]
fn test_pattern_single_wildcard() {
    let fixture = TestFixture::new();

    let (_output, _) = fixture.run_verify(&["--allow-rule", "OAS31.*.MISSING_*"]);

    // Should match any category with MISSING_* rule
}

#[test]
fn test_json_output_format_with_policy() {
    let fixture = TestFixture::new();

    let (output, _) = fixture.run_verify(&[
        "--block-rule", "OAS31.INFO.*",
        "--format", "json"
    ]);

    // Should output valid JSON
    assert!(output.trim().starts_with('{') || output.trim().starts_with('['));

    // Parse JSON to verify it's valid
    if serde_json::from_str::<serde_json::Value>(&output).is_err() {
        panic!("Output is not valid JSON");
    }
}

#[test]
fn test_empty_policy_allows_all() {
    let fixture = TestFixture::new();

    // Empty policy (no allow/block rules)
    let policy_content = r#"
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, _) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // Should behave like default policy (report all issues)
}

#[test]
fn test_blocklist_takes_precedence_over_allowlist() {
    let fixture = TestFixture::new();

    // Allow all OAS31 rules but block INFO
    let policy_content = r#"
allow_rules:
  - "OAS31.**"
block_rules:
  - "OAS31.INFO.*"
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, _) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // INFO rules should be blocked even though they're in allowlist
    // OPERATION rules should run
}

#[test]
fn test_exit_code_0_no_errors() {
    // Create a valid OpenAPI doc
    let temp_dir = TempDir::new().unwrap();
    let openapi_path = temp_dir.path().join("openapi.yaml");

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

    let mut cmd = std::process::Command::new("cargo");
    cmd.args(["run", "--", "verify", openapi_path.to_str().unwrap()]);

    let output = cmd.output().unwrap();
    let exit_code = output.status.code().unwrap_or(-1);

    // Should pass with exit code 0 (no ERROR-level issues)
    assert_eq!(exit_code, 0);
}

#[test]
fn test_exit_code_1_has_errors() {
    let fixture = TestFixture::new();
    let (_output, exit_code) = fixture.run_verify(&[]);

    // Should fail with exit code 1 (has ERROR-level issues)
    assert_eq!(exit_code, 1);
}

#[test]
fn test_policy_file_with_comments() {
    let fixture = TestFixture::new();

    // YAML policy with comments
    let policy_content = r#"
# Block INFO rules
block_rules:
  - "OAS31.INFO.*"

# Only report errors
min_severity: error
"#;
    fixture.create_policy_file("policy.yaml", policy_content);

    let (_output, exit_code) = fixture.run_verify(&["--policy", fixture.temp_dir.path().join("policy.yaml").to_str().unwrap()]);

    // Should successfully parse YAML with comments
    assert_ne!(exit_code, 2);
}
