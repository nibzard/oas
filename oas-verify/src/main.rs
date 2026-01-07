use clap::{Parser, Subcommand};
use oas_verify::{
    VERSION,
    canonicalize,
    diff::{self, ChangeType},
    normalize::{detect_version, OasVersion, ParseVersionError},
    parse::load_file,
    policy::{MinSeverity, Policy, opa::*},
    report::ValidationReport,
    rules::{RuleRegistry, Severity},
    attestation::{self, AttestationPayload, SigningKeyPair, DEFAULT_KEY_PATH, DEFAULT_TRUSTED_KEY_DIR},
    sbom::{Sbom, SbomFormat},
    audit::{AuditWriter, AuditEvent, SpecInfo, ValidationInfo, PolicyInfo, FingerprintInfo, AuditQuery, OutputFormat, format_result, default_audit_log_path},
    rbac::{RbacEngine, Role, Permission},
    proxy::{ProxyConfig, ProxyServer, ProxyFileConfig, ViolationsReporter},
    mock::{MockServer, MockServerConfig, ResponseStrategy},
    ref_resolve::dependency_graph::{DependencyGraph, GraphNode, extract_dependencies},
};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;
use std::collections::HashMap;

#[derive(Parser)]
#[command(name = "oas-verify")]
#[command(about = "Standards-compliant OpenAPI validator", long_about = None)]
#[command(version = VERSION)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate an OpenAPI document
    Verify {
        /// Path to OpenAPI document (YAML or JSON)
        path: String,
        /// OAS version (default: auto-detect)
        #[arg(short, long, default_value = "auto")]
        oas_version: String,
        /// Output format
        #[arg(short, long, default_value = "text")]
        format: String,
        /// Treat warnings as errors
        #[arg(long)]
        strict: bool,
        /// Maximum $ref resolution depth (default: unlimited)
        #[arg(long, default_value = "0")]
        max_ref_depth: usize,
        /// Maximum $ref resolution count (default: unlimited)
        #[arg(long, default_value = "0")]
        max_ref_count: usize,
        /// Allow remote $ref matching pattern (e.g., "https://example.com/**")
        #[arg(long)]
        allow_remote_ref: Option<String>,
        /// Path to policy file (YAML or JSON)
        #[arg(long)]
        policy: Option<String>,
        /// Allow rules matching pattern (e.g., "OAS31.STRUCT.*")
        #[arg(long)]
        allow_rule: Vec<String>,
        /// Block rules matching pattern (e.g., "OAS31.INFO.*")
        #[arg(long)]
        block_rule: Vec<String>,
        /// Minimum severity level to report (error, warn, info)
        #[arg(long)]
        severity_level: Option<String>,
        /// Generate attestation signature
        #[arg(long)]
        sign: bool,
        /// Path to signing key (PEM format)
        #[arg(long)]
        key: Option<String>,
        /// Output path for attestation (.sigstore file)
        #[arg(long)]
        output: Option<String>,
        /// Require valid attestation signature (fail if missing or invalid)
        #[arg(long)]
        require_signature: bool,
        /// Path to attestation file (.sigstore) for verification
        #[arg(long)]
        attestation: Option<String>,
        /// Path to trusted public key (PEM format) for signature verification
        #[arg(long)]
        trusted_key: Option<String>,
        /// Path to allowed signers file (JSON format with allowed_signers array)
        #[arg(long)]
        allowed_signers: Option<String>,
        /// Path to attestation policy file (JSON format with signature trust rules)
        #[arg(long)]
        attestation_policy: Option<String>,
        /// Path to directory containing OPA policy (.wasm file)
        #[arg(long)]
        opa_policy: Option<String>,
        /// OPA policy entry point (default: oas_verify/allow)
        #[arg(long)]
        opa_entry: Option<String>,
        /// Path to external data file for OPA (JSON/YAML)
        #[arg(long)]
        opa_data: Option<String>,
        /// Continue validation even if OPA policy evaluation fails
        #[arg(long)]
        opa_continue_on_error: bool,
        /// Enable audit logging (optional path, default: ~/.oas-verify/audit.log)
        #[arg(long)]
        audit_log: Option<String>,
        /// Path to RBAC config file (JSON format with user roles)
        #[arg(long)]
        rbac_config: Option<String>,
        /// Require specific role for this operation (admin, contributor, auditor)
        #[arg(long)]
        require_role: Option<String>,
        /// User identity for RBAC checks (email or key fingerprint)
        #[arg(long)]
        user: Option<String>,
    },
    /// Output canonical JSON (RFC 8785)
    Canon {
        /// Path to OpenAPI document
        path: String,
    },
    /// Generate document fingerprint
    Fingerprint {
        /// Path to OpenAPI document
        path: String,
    },
    /// Run Torture Suite
    Suite {
        /// Path to Torture Suite directory
        #[arg(long)]
        suite_path: String,
    },
    /// Compare two OpenAPI documents for breaking changes
    Diff {
        /// Path to old OpenAPI document
        old_path: String,
        /// Path to new OpenAPI document
        new_path: String,
        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    /// Verify an attestation signature
    VerifyAttestation {
        /// Path to attestation file (.sigstore)
        attestation: String,
        /// Path to trusted public key (PEM format)
        #[arg(long)]
        key: Option<String>,
        /// Path to signature policy file with allowed signers
        #[arg(long)]
        allowed_signers: Option<String>,
        /// Path to attestation policy file (JSON format with signature trust rules)
        #[arg(long)]
        attestation_policy: Option<String>,
        /// Show attestation payload details
        #[arg(long)]
        show_payload: bool,
        /// Show attestation chain details
        #[arg(long)]
        show_chain: bool,
    },
    /// Generate Software Bill of Materials (SBOM)
    Sbom {
        /// Path to OpenAPI document
        path: String,
        /// SBOM format (spdx or cyclonedx)
        #[arg(short, long, default_value = "spdx")]
        format: String,
        /// Output path (default: stdout)
        #[arg(long)]
        output: Option<String>,
        /// OAS version (default: auto-detect)
        #[arg(short = 'v', long, default_value = "auto")]
        oas_version: String,
    },
    /// Query audit logs
    AuditLog {
        /// Query string (e.g., "spec-hash:<hash>" or "signer:<email>" or "type:validation cmd:verify")
        #[arg(long)]
        query: Option<String>,
        /// Path to audit log file (default: ~/.oas-verify/audit.log)
        #[arg(long)]
        log: Option<String>,
        /// Output format (text, json, jsonl)
        #[arg(short, long, default_value = "text")]
        format: String,
        /// Maximum number of results
        #[arg(short, long)]
        limit: Option<usize>,
        /// Reverse order (newest first)
        #[arg(long)]
        reverse: bool,
    },
    /// Start runtime validation proxy
    Proxy {
        /// Path to configuration file (YAML)
        #[arg(short, long)]
        config: Option<String>,
        /// Path to OpenAPI specification
        #[arg(long)]
        spec: Option<String>,
        /// Port to listen on (default: 8080)
        #[arg(long)]
        port: Option<u16>,
        /// Host to bind to (default: 127.0.0.1)
        #[arg(long)]
        host: Option<String>,
        /// Maximum request/response body size to buffer (default: 10MB)
        #[arg(long)]
        max_body_size: Option<usize>,
        /// Path to violations output file (default: violations.json)
        #[arg(long)]
        violations_output: Option<String>,
        /// Enable enforce mode (block non-compliant requests with 503)
        #[arg(long)]
        enforce: bool,
    },
    /// Watch spec file for changes and re-run validation
    Watch {
        /// Path to OpenAPI specification
        path: String,
        /// Also run Torture Suite on each change
        #[arg(long)]
        run_suite: bool,
        /// Exit with code 1 on validation failures
        #[arg(long)]
        fail_on_error: bool,
    },
    /// Install git pre-commit hook for OpenAPI validation
    InstallHook {
        /// Path to Torture Suite directory
        #[arg(long)]
        suite_path: Option<String>,
        /// Pattern for spec files to validate (glob)
        #[arg(long, default_value = "**/*.yaml")]
        spec_pattern: String,
        /// Hook types to install (pre-commit, pre-push)
        #[arg(long, default_value = "pre-commit")]
        hook_type: String,
    },
    /// Uninstall git hooks installed by oas-verify
    UninstallHook {
        /// Hook types to uninstall (pre-commit, pre-push, all)
        #[arg(long, default_value = "all")]
        hook_type: String,
    },
    /// Detect schema drift from traffic logs
    DriftDetect {
        /// Path to OpenAPI specification
        #[arg(long)]
        spec: String,
        /// Path to traffic log file (JSON lines)
        #[arg(long)]
        traffic_log: String,
        /// Output path for drift report
        #[arg(long)]
        output: String,
        /// Maximum allowed drift operations before failing (0 = no limit)
        #[arg(long, default_value = "0")]
        drift_threshold: usize,
    },
    /// Parse an Arazzo workflow description
    ParseArazzo {
        /// Path to Arazzo workflow file (YAML or JSON)
        path: String,
        /// Output format (text or json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    /// Execute an Arazzo workflow
    ExecWorkflow {
        /// Path to Arazzo workflow file (YAML or JSON)
        #[arg(short, long)]
        workflow: String,
        /// Workflow ID to execute
        #[arg(long)]
        workflow_id: Option<String>,
        /// Input parameters as JSON string
        #[arg(long)]
        inputs: Option<String>,
        /// Base URL for HTTP requests
        #[arg(long)]
        base_url: Option<String>,
        /// Maximum retry attempts for failed steps
        #[arg(long, default_value = "3")]
        max_retries: u32,
        /// Request timeout in milliseconds
        #[arg(long, default_value = "30000")]
        timeout: u64,
        /// Output format (text or json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    /// Generate cross-specification dependency graph
    Deps {
        /// Paths to OpenAPI/Arazzo documents
        paths: Vec<String>,
        /// Output format (text, dot, mermaid)
        #[arg(short, long, default_value = "text")]
        format: String,
        /// Include Arazzo workflow documents
        #[arg(long)]
        include_workflows: bool,
        /// Output path for graph (default: stdout)
        #[arg(long)]
        output: Option<String>,
        /// Detect and report circular dependencies
        #[arg(long)]
        check_cycles: bool,
    },
    /// Run Torture Suite on multi-spec dependency graph
    SuiteMulti {
        /// Path to main OpenAPI specification
        #[arg(long)]
        main: String,
        /// Path to Torture Suite directory
        #[arg(long)]
        suite_path: String,
        /// Include all dependent specs in validation
        #[arg(long)]
        include_deps: bool,
        /// Maximum dependency depth (0 = unlimited)
        #[arg(long, default_value = "0")]
        max_depth: usize,
        /// Output path for aggregated report
        #[arg(short, long)]
        output: Option<String>,
        /// Continue on validation failures
        #[arg(long)]
        continue_on_error: bool,
    },
    /// Start mock HTTP server from OpenAPI spec
    Mock {
        /// Path to OpenAPI specification
        #[arg(long)]
        spec: String,
        /// Port to listen on (default: 8080)
        #[arg(long, default_value = "8080")]
        port: u16,
        /// Host to bind to (default: 127.0.0.1)
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        /// Response generation strategy (example-first, schema-only, example-only)
        #[arg(long, default_value = "example-first")]
        strategy: String,
        /// Enable CORS headers
        #[arg(long)]
        cors: bool,
    },
}

/// Suite JSON output format (matches harness ValidationResult)
#[derive(Debug, Serialize, Deserialize)]
struct SuiteResult {
    /// Whether validation passed (no ERROR level issues)
    passed: bool,
    /// List of validation errors
    errors: Vec<SuiteError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SuiteError {
    rule_id: String,
    level: String,
    json_pointer: String,
    message: String,
}

/// Aggregated multi-spec suite result
#[derive(Debug, Serialize, Deserialize)]
struct MultiSpecSuiteResult {
    /// Summary across all specs
    summary: MultiSpecSummary,
    /// Per-spec results
    specs: Vec<SpecSuiteResult>,
}

/// Summary of multi-spec validation
#[derive(Debug, Serialize, Deserialize)]
struct MultiSpecSummary {
    /// Total number of specs validated
    total_specs: usize,
    /// Number of specs that passed
    passed_specs: usize,
    /// Number of specs that failed
    failed_specs: usize,
    /// Number of specs that were skipped
    skipped_specs: usize,
    /// Total number of test cases run
    total_tests: usize,
    /// Number of tests that passed
    passed_tests: usize,
    /// Number of tests that failed
    failed_tests: usize,
}

/// Result for a single spec
#[derive(Debug, Serialize, Deserialize)]
struct SpecSuiteResult {
    /// Path or URL to the spec
    spec_path: String,
    /// Whether validation passed
    passed: bool,
    /// Number of tests run
    total_tests: usize,
    /// Number of tests passed
    passed_tests: usize,
    /// Number of tests failed
    failed_tests: usize,
    /// Validation errors if any
    errors: Vec<String>,
    /// Dependency order (0 = first/leaf)
    order: usize,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Verify { path, oas_version, format, strict, max_ref_depth: _, max_ref_count: _, allow_remote_ref: _, policy, allow_rule, block_rule, severity_level, sign, key, output, require_signature, attestation, trusted_key, allowed_signers, attestation_policy, opa_policy, opa_entry, opa_data, opa_continue_on_error, audit_log, rbac_config, require_role, user } => {
            let path = Path::new(&path);

            // Helper function to output error result in suite-json format
            let output_error_result = |rule_id: &str, message: &str| {
                if format == "suite-json" {
                    let result = SuiteResult {
                        passed: false,
                        errors: vec![SuiteError {
                            rule_id: rule_id.to_string(),
                            level: "ERROR".to_string(),
                            json_pointer: "/".to_string(),
                            message: message.to_string(),
                        }],
                    };
                    match serde_json::to_string(&result) {
                        Ok(json) => println!("{}", json),
                        Err(e) => {
                            eprintln!("Error serializing output: {}", e);
                            std::process::exit(2);
                        }
                    }
                } else {
                    eprintln!("{}", message);
                }
                std::process::exit(1);
            };

            // Load the document
            let doc = match load_file(path) {
                Ok(doc) => doc,
                Err(e) => {
                    output_error_result("PARSE.ERROR", &format!("Error loading OpenAPI document: {}", e));
                    return;
                }
            };

            // Determine OAS version
            let version = if oas_version == "auto" {
                // Auto-detect version from document
                match detect_version(&doc) {
                    Ok(v) => v,
                    Err(e) => {
                        let msg = match e {
                            ParseVersionError::MissingOpenApiField => {
                                "root 'openapi' field is missing. Specify --oas-version or add the openapi field.".to_string()
                            }
                            ParseVersionError::InvalidFieldType => {
                                "root 'openapi' field must be a string.".to_string()
                            }
                            ParseVersionError::UnknownVersion(v) => {
                                format!("unsupported version '{}'. Supported versions are 3.0, 3.1, 3.2.", v)
                            }
                        };
                        output_error_result("OAS31.STRUCT.MISSING_OPENAPI", &msg);
                        return;
                    }
                }
            } else {
                // Parse explicit version
                match OasVersion::from_str(&oas_version) {
                    Ok(v) => v,
                    Err(_) => {
                        output_error_result("CLI.INVALID_VERSION", &format!("Invalid --oas-version '{}'. Supported versions are 3.0, 3.1, 3.2, or 'auto'.", oas_version));
                        return;
                    }
                }
            };

            // Run validation based on detected/specified version
            let registry = match version {
                OasVersion::V3_0 => RuleRegistry::new_oas30(),
                OasVersion::V3_1 => RuleRegistry::new_oas31(),
                OasVersion::V3_2 => RuleRegistry::new_oas32(),
            };

            // Build policy from CLI flags
            // Save the policy file path before shadowing
            let policy_file_path = policy.clone();

            let mut policy = if let Some(ref policy_path) = policy {
                match Policy::from_file(policy_path) {
                    Ok(p) => p,
                    Err(e) => {
                        output_error_result("POLICY.INVALID", &format!("Error loading policy file: {}", e));
                        return;
                    }
                }
            } else {
                Policy::new()
            };

            // Apply CLI flags that override policy file settings
            for pattern in &allow_rule {
                policy = policy.allow_rule(pattern.to_string());
            }
            for pattern in &block_rule {
                policy = policy.block_rule(pattern.to_string());
            }
            if let Some(ref level_str) = severity_level {
                let level = match level_str.to_lowercase().as_str() {
                    "error" => MinSeverity::Error,
                    "warn" => MinSeverity::Warn,
                    "info" => MinSeverity::Info,
                    _ => {
                        output_error_result("CLI.INVALID_SEVERITY", &format!("Invalid --severity-level '{}'. Use 'error', 'warn', or 'info'.", level_str));
                        return;
                    }
                };
                policy = policy.min_severity(level);
            }

            // Apply strict mode: convert WARN to ERROR in policy
            let policy = if strict {
                policy.min_severity(MinSeverity::Error)
            } else {
                policy
            };

            // Initialize audit writer if enabled
            let audit_writer = if let Some(ref log_path) = audit_log {
                match AuditWriter::new(PathBuf::from(log_path)) {
                    Ok(w) => Some(w),
                    Err(e) => {
                        eprintln!("Warning: Failed to initialize audit log: {}", e);
                        None
                    }
                }
            } else {
                None
            };

            // Initialize RBAC engine if configured
            let rbac_engine = if let Some(ref config_path) = rbac_config {
                match RbacEngine::from_file(config_path) {
                    Ok(engine) => Some(engine),
                    Err(e) => {
                        output_error_result("RBAC.CONFIG_ERROR", &format!("Error loading RBAC config: {}", e));
                        return;
                    }
                }
            } else {
                // Try auto-load from default path
                match RbacEngine::auto_load() {
                    Ok(engine) => {
                        if engine.config.users.is_empty() {
                            None // No config exists
                        } else {
                            Some(engine)
                        }
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to auto-load RBAC config: {}", e);
                        None
                    }
                }
            };

            // Perform RBAC check if role requirement is specified
            if let (Some(ref engine), Some(ref required_role_str)) = (&rbac_engine, &require_role) {
                let required_role = match Role::from_str(required_role_str) {
                    Ok(r) => r,
                    Err(_) => {
                        output_error_result("RBAC.INVALID_ROLE", &format!("Invalid role '{}'. Use: admin, contributor, auditor", required_role_str));
                        return;
                    }
                };

                // Determine user identity
                let user_id_owned = user.clone().unwrap_or_else(|| {
                    // Default to current user if not specified
                    std::env::var("USER").unwrap_or_else(|_| std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string()))
                });
                let user_id = user_id_owned.as_str();

                // Check if user has required role
                match engine.get_role(user_id) {
                    Ok(user_role) => {
                        // Check if user role meets requirement (role hierarchy: admin > contributor > auditor)
                        let role_ok = match (required_role, user_role) {
                            (Role::Auditor, _) => true, // Any role can meet auditor requirement
                            (Role::Contributor, Role::Admin | Role::Contributor) => true,
                            (Role::Contributor, Role::Auditor) => false,
                            (Role::Admin, Role::Admin) => true,
                            (Role::Admin, _) => false,
                        };

                        if !role_ok {
                            output_error_result("RBAC.ACCESS_DENIED", &format!(
                                "Access denied: user '{}' has role '{}' but operation requires role '{}'",
                                user_id, user_role, required_role
                            ));
                            return;
                        }
                    }
                    Err(_) => {
                        output_error_result("RBAC.USER_NOT_FOUND", &format!(
                            "Access denied: user '{}' not found in RBAC database",
                            user_id
                        ));
                        return;
                    }
                }
            }

            // Enforce permission-based RBAC for specific operations
            if let Some(ref engine) = rbac_engine {
                let user_id_owned = user.clone().unwrap_or_else(|| {
                    std::env::var("USER").unwrap_or_else(|_| std::env::var("USERNAME").unwrap_or_else(|_| "unknown".to_string()))
                });
                let user_id = user_id_owned.as_str();

                // Check sign permission
                if sign {
                    if let Err(e) = engine.require_permission(user_id, Permission::Sign) {
                        output_error_result("RBAC.PERMISSION_DENIED", &format!("Sign operation denied: {}", e));
                        return;
                    }
                }

                // Check configure_policy permission
                if !allow_rule.is_empty() || !block_rule.is_empty() {
                    if let Err(e) = engine.require_permission(user_id, Permission::ConfigurePolicy) {
                        output_error_result("RBAC.PERMISSION_DENIED", &format!("Policy configuration denied: {}", e));
                        return;
                    }
                }
            }

            let start_time = std::time::Instant::now();
            let issues = registry.validate_with_policy(&doc, &policy);
            let duration_ms = start_time.elapsed().as_millis() as u64;

            // Output results
            if format == "json" {
                match serde_json::to_string_pretty(&issues) {
                    Ok(json) => println!("{}", json),
                    Err(e) => {
                        eprintln!("Error serializing output: {}", e);
                        std::process::exit(2);
                    }
                }
            } else if format == "suite-json" {
                // Suite format: {passed: bool, errors: [...]}
                let passed = !issues.iter().any(|i| i.level == Severity::Error);
                let errors: Vec<SuiteError> = issues.iter().map(|i| SuiteError {
                    rule_id: i.rule_id.clone(),
                    level: format!("{}", i.level),
                    json_pointer: i.json_pointer.clone(),
                    message: i.message.clone(),
                }).collect();
                let result = SuiteResult { passed, errors };
                match serde_json::to_string(&result) {
                    Ok(json) => println!("{}", json),
                    Err(e) => {
                        eprintln!("Error serializing output: {}", e);
                        std::process::exit(2);
                    }
                }
            } else {
                // Text format
                if issues.is_empty() {
                    println!("✓ Validation passed - no issues found");
                } else {
                    println!("✗ Validation failed - {} issue(s) found:", issues.len());
                    for issue in &issues {
                        println!("  - [{}] {} at {}: {}", issue.level, issue.rule_id, issue.json_pointer, issue.message);
                    }
                }
            }

            // Handle signing if requested
            if sign {
                // Only sign if validation passed (no errors)
                let has_errors = issues.iter().any(|i| i.level == Severity::Error);
                if has_errors {
                    eprintln!("Cannot sign: validation failed with errors");
                    std::process::exit(1);
                }

                // Load or generate signing key
                let key_path = key.clone().unwrap_or_else(|| DEFAULT_KEY_PATH.to_string());
                let key_path_expanded = attestation::expand_tilde(&key_path);
                let key_path_buf = PathBuf::from(&key_path_expanded);

                let key_pair = if key_path_buf.exists() {
                    match SigningKeyPair::from_pem_file(&key_path_buf) {
                        Ok(k) => k,
                        Err(e) => {
                            eprintln!("Error loading signing key from {}: {}", key_path, e);
                            std::process::exit(2);
                        }
                    }
                } else {
                    eprintln!("Generating new signing key at {}", key_path);
                    match attestation::generate_key(&key_path_buf) {
                        Ok(k) => k,
                        Err(e) => {
                            eprintln!("Error generating signing key: {}", e);
                            std::process::exit(2);
                        }
                    }
                };

                // Generate ValidationReport
                let mut validation_report = ValidationReport::new(version.as_str().to_string());
                let validation_issues: Vec<oas_verify::rules::ValidationIssue> = issues.iter().map(|i| {
                    oas_verify::rules::ValidationIssue::new(
                        &i.rule_id,
                        i.level,
                        &i.json_pointer,
                        &i.message,
                    )
                }).collect();
                validation_report.add_issues(validation_issues);

                // Generate FingerprintOutput
                let fingerprint = match oas_verify::fingerprint::fingerprint_output_from_path(path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("Error generating fingerprint: {}", e);
                        std::process::exit(2);
                    }
                };

                // Create attestation payload
                let payload = AttestationPayload::new(
                    VERSION.to_string(),
                    Some(path.to_string_lossy().to_string()),
                    &validation_report,
                    &fingerprint,
                );

                // Sign the attestation
                let envelope = match attestation::sign_attestation(&payload, &key_pair, None) {
                    Ok(e) => e,
                    Err(e) => {
                        eprintln!("Error signing attestation: {}", e);
                        std::process::exit(2);
                    }
                };

                // Determine output path
                let output_path = if let Some(out) = output {
                    PathBuf::from(out)
                } else {
                    // Default to document name with .sigstore extension
                    let mut out_path = path.to_path_buf();
                    out_path.set_extension("sigstore");
                    out_path
                };

                // Write envelope to file
                match serde_json::to_string_pretty(&envelope) {
                    Ok(json) => {
                        if let Err(e) = std::fs::write(&output_path, json) {
                            eprintln!("Error writing attestation to {}: {}", output_path.display(), e);
                            std::process::exit(2);
                        }
                        eprintln!("Attestation written to {}", output_path.display());
                    }
                    Err(e) => {
                        eprintln!("Error serializing attestation: {}", e);
                        std::process::exit(2);
                    }
                }
            }

            // Handle signature verification if required
            if require_signature {
                // Load signature policy from --attestation-policy or --allowed-signers
                // --attestation-policy takes precedence if both provided
                let signature_policy = if let Some(policy_path) = attestation_policy {
                    match attestation::SignaturePolicy::from_file(&policy_path) {
                        Ok(p) => Some(p),
                        Err(e) => {
                            eprintln!("✗ Signature requirement failed: error loading attestation policy: {}", e);
                            std::process::exit(1);
                        }
                    }
                } else if let Some(policy_path) = allowed_signers {
                    match attestation::SignaturePolicy::from_file(&policy_path) {
                        Ok(p) => Some(p),
                        Err(e) => {
                            eprintln!("✗ Signature requirement failed: error loading signature policy: {}", e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    None
                };

                // Determine attestation path
                let attestation_path = if let Some(att_path) = attestation {
                    PathBuf::from(att_path)
                } else {
                    // Default to document name with .sigstore extension
                    let mut sig_path = path.to_path_buf();
                    sig_path.set_extension("sigstore");
                    sig_path
                };

                // Check if attestation file exists
                if !attestation_path.exists() {
                    eprintln!("✗ Signature requirement failed: attestation file not found at {}", attestation_path.display());
                    eprintln!("  Use --attestation to specify the path, or ensure a .sigstore file exists");
                    std::process::exit(1);
                }

                // Load attestation
                let envelope = match attestation::load_attestation(&attestation_path) {
                    Ok(e) => e,
                    Err(e) => {
                        eprintln!("✗ Signature requirement failed: error loading attestation: {}", e);
                        std::process::exit(1);
                    }
                };

                // Determine which key(s) to use for verification
                let verifying_keys = if let Some(key_path) = trusted_key {
                    // Load specific key
                    let expanded = attestation::expand_tilde(&key_path);
                    let path = PathBuf::from(expanded);
                    match attestation::load_public_key(&path) {
                        Ok(k) => vec![k],
                        Err(e) => {
                            eprintln!("✗ Signature requirement failed: error loading trusted key from {}: {}", key_path, e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    // Try trusted keys directory
                    let trusted_dir_expanded = attestation::expand_tilde(DEFAULT_TRUSTED_KEY_DIR);
                    let trusted_dir = PathBuf::from(trusted_dir_expanded);
                    match attestation::find_trusted_keys(&trusted_dir) {
                        Ok(keys) => {
                            if keys.is_empty() {
                                eprintln!("✗ Signature requirement failed: no trusted keys found in {}", trusted_dir.display());
                                eprintln!("  Use --trusted-key to specify a public key, or place keys in {}", DEFAULT_TRUSTED_KEY_DIR);
                                std::process::exit(1);
                            }
                            keys
                        }
                        Err(e) => {
                            eprintln!("✗ Signature requirement failed: error reading trusted keys directory: {}", e);
                            std::process::exit(1);
                        }
                    }
                };

                // Try to verify with each key
                let mut verified_payload = None;
                let mut verifying_key_used = None;
                for verifying_key in &verifying_keys {
                    match attestation::verify_attestation(&envelope, verifying_key) {
                        Ok(payload) => {
                            verified_payload = Some(payload);
                            verifying_key_used = Some(verifying_key);
                            break;
                        }
                        Err(_) => {
                            // Try next key
                            continue;
                        }
                    }
                }

                let payload = match verified_payload {
                    Some(p) => p,
                    None => {
                        eprintln!("✗ Signature requirement failed: invalid signature");
                        eprintln!("  Tried {} key(s)", verifying_keys.len());
                        std::process::exit(1);
                    }
                };

                // Check against signature policy allowlist if provided
                if let Some(policy) = &signature_policy {
                    let verifying_key = verifying_key_used.unwrap();
                    let key_fingerprint = hex::encode(verifying_key.to_bytes());

                    if !policy.is_key_allowed(&key_fingerprint) {
                        let signer_name = policy.signer_name_for_fingerprint(&key_fingerprint);
                        eprintln!("✗ Signature requirement failed: signer not in allowed_signers list");
                        eprintln!("  Key fingerprint: {}", &key_fingerprint[..16]);
                        if let Some(name) = signer_name {
                            eprintln!("  Signer name: {}", name);
                        }
                        eprintln!("  Use --allowed-signers to specify a policy file with trusted signers");
                        std::process::exit(1);
                    }

                    let signer_name = policy.signer_name_for_fingerprint(&key_fingerprint);
                    if let Some(name) = signer_name {
                        eprintln!("  Signer: {}", name);
                    }
                }

                // Verify the attestation matches the current document
                // Generate fingerprint for current document
                let current_fingerprint = match oas_verify::fingerprint::fingerprint_output_from_path(path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("✗ Signature requirement failed: error generating fingerprint: {}", e);
                        std::process::exit(1);
                    }
                };

                // Compare fingerprints
                if payload.fingerprint.sha256 != current_fingerprint.document.sha256 {
                    eprintln!("✗ Signature requirement failed: document fingerprint mismatch");
                    eprintln!("  Attested:    {}", &payload.fingerprint.sha256[..16]);
                    eprintln!("  Current:     {}", &current_fingerprint.document.sha256[..16]);
                    eprintln!("  The document has changed since it was attested");
                    std::process::exit(1);
                }

                // Signature verified successfully
                eprintln!("✓ Valid signature from attestation: {}", attestation_path.display());
                eprintln!("  Tool: {} v{}", payload.tool, payload.tool_version);
                eprintln!("  Outcome: {}", payload.validation_report.outcome);
            }

            // Handle OPA policy evaluation if specified
            if let Some(policy_dir) = opa_policy {
                let policy_dir_path = Path::new(&policy_dir);
                if !policy_dir_path.exists() {
                    eprintln!("✗ OPA policy directory not found: {}", policy_dir);
                    if !opa_continue_on_error {
                        std::process::exit(1);
                    }
                } else {
                    // Build OPA config
                    let entry_point = opa_entry.unwrap_or_else(|| "oas_verify/allow".to_string());

                    let mut opa_config = OpaConfig::new(policy_dir_path)
                        .entry_point(entry_point)
                        .continue_on_error(opa_continue_on_error);

                    // Load external data if provided
                    if let Some(data_path) = opa_data {
                        let data_path_expanded = Path::new(&data_path);
                        if data_path_expanded.exists() {
                            let content = match std::fs::read_to_string(data_path_expanded) {
                                Ok(c) => c,
                                Err(e) => {
                                    eprintln!("✗ Error reading OPA data file: {}", e);
                                    if !opa_continue_on_error {
                                        std::process::exit(1);
                                    }
                                    // Skip external data, continue without it
                                    String::new()
                                }
                            };

                            let external_data: HashMap<String, serde_json::Value> =
                                if data_path.ends_with(".yaml") || data_path.ends_with(".yml") {
                                    match serde_yaml::from_str(&content) {
                                        Ok(d) => d,
                                        Err(e) => {
                                            eprintln!("✗ Error parsing YAML data file: {}", e);
                                            if !opa_continue_on_error {
                                                std::process::exit(1);
                                            }
                                            HashMap::new()
                                        }
                                    }
                                } else {
                                    match serde_json::from_str(&content) {
                                        Ok(d) => d,
                                        Err(e) => {
                                            eprintln!("✗ Error parsing JSON data file: {}", e);
                                            if !opa_continue_on_error {
                                                std::process::exit(1);
                                            }
                                            HashMap::new()
                                        }
                                    }
                                };

                            opa_config = opa_config.external_data(external_data);
                        }
                    }

                    // Build policy context
                    let mut validation_report = ValidationReport::new(version.as_str().to_string());
                    let validation_issues: Vec<oas_verify::rules::ValidationIssue> = issues.iter().map(|i| {
                        oas_verify::rules::ValidationIssue::new(
                            &i.rule_id,
                            i.level,
                            &i.json_pointer,
                            &i.message,
                        )
                    }).collect();
                    validation_report.add_issues(validation_issues);

                    let mut policy_context = PolicyContext::from_report(&validation_report);
                    policy_context.environment = Some(EnvironmentInfo::detect());

                    // Add external data to context
                    if let Some(ref data) = opa_config.external_data {
                        policy_context = policy_context.with_external_data(data.clone());
                    }

                    // Run OPA evaluation (needs tokio runtime)
                    let runtime = match tokio::runtime::Runtime::new() {
                        Ok(r) => Some(r),
                        Err(e) => {
                            eprintln!("✗ Error creating async runtime for OPA: {}", e);
                            if !opa_continue_on_error {
                                std::process::exit(1);
                            }
                            None
                        }
                    };

                    if let Some(rt) = runtime {
                        match rt.block_on(async {
                            // Load OPA engine
                            let engine = OpaEngine::new(&opa_config).await?;
                            engine.evaluate(&policy_context).await
                        }) {
                            Ok(decision) => {
                                if decision.allow {
                                    eprintln!("✓ OPA policy passed: {}", decision.reason);
                                    if !decision.violations.is_empty() {
                                        eprintln!("  Note: {} violation(s) reported but policy allows", decision.violations.len());
                                    }
                                } else {
                                    eprintln!("✗ OPA policy denied: {}", decision.reason);
                                    for violation in &decision.violations {
                                        eprintln!("  - [{}] {}", violation.rule, violation.message);
                                    }
                                    if !opa_continue_on_error {
                                        std::process::exit(1);
                                    }
                                }
                                eprintln!("  Evaluated in {}ms", decision.eval_duration_ms);
                            }
                            Err(e) => {
                                eprintln!("✗ OPA policy evaluation failed: {}", e);
                                if !opa_continue_on_error {
                                    std::process::exit(1);
                                }
                            }
                        }
                    }
                }
            }

            // Write audit event if enabled
            if let Some(ref writer) = audit_writer {
                let outcome = if issues.iter().any(|i| i.level == Severity::Error) {
                    "FAIL".to_string()
                } else {
                    "PASS".to_string()
                };

                let error_count = issues.iter().filter(|i| i.level == Severity::Error).count();
                let warn_count = issues.iter().filter(|i| i.level == Severity::Warn).count();
                let info_count = issues.iter().filter(|i| i.level == Severity::Info).count();

                let mut event = AuditEvent::base(
                    VERSION.to_string(),
                    "verify".to_string(),
                    std::env::args().collect(),
                );

                // Add spec info
                let spec_info = SpecInfo {
                    path: path.to_string_lossy().to_string(),
                    fingerprint: FingerprintInfo {
                        sha256: "not_implemented".to_string(), // Will be computed if needed
                        surface_sha256: None,
                        byte_length: None,
                    },
                    oas_version: Some(version.as_str().to_string()),
                    title: None, // Could extract from doc
                    version: None, // Could extract from doc
                };

                let validation_info = ValidationInfo {
                    outcome,
                    duration_ms: Some(duration_ms),
                    summary: Some(oas_verify::SummaryInfo {
                        total: issues.len(),
                        error: error_count,
                        warn: warn_count,
                        info: info_count,
                    }),
                    rules_checked: None,
                    rules_passed: None,
                    rules_failed: None,
                    rules_skipped: None,
                };

                event = event
                    .with_spec(spec_info)
                    .with_validation(validation_info);

                // Add policy info if policy was used
                if !allow_rule.is_empty() || !block_rule.is_empty() || severity_level.is_some() || policy_file_path.is_some() {
                    let policy_info = PolicyInfo {
                        enabled: true,
                        policy_file: policy_file_path.clone(), // Use the saved policy file path
                        rules_allowed: Some(!allow_rule.is_empty().then_some(0).unwrap_or(usize::MAX)),
                        rules_blocked: Some(block_rule.len()),
                        allowed_signers: None,
                        key_required: None,
                        signature_valid: None,
                        signer_allowed: None,
                    };
                    event = event.with_policy(policy_info);
                }

                let _ = writer.write_event(event); // Ignore errors for audit logging
            }

            // Exit with appropriate error code
            // Exit code 0: No ERROR-level issues found
            // Exit code 1: ERROR-level issues exist
            let has_errors = issues.iter().any(|i| i.level == Severity::Error);
            if has_errors {
                std::process::exit(1);
            }
        }
        Commands::Canon { path } => {
            let path = Path::new(&path);

            // Load the document
            let doc = match load_file(path) {
                Ok(doc) => doc,
                Err(e) => {
                    eprintln!("Error loading OpenAPI document: {}", e);
                    std::process::exit(2);
                }
            };

            // Output canonical JSON (RFC 8785)
            let canonical = canonicalize::canonicalize(&doc);
            println!("{}", canonical);
        }
        Commands::Fingerprint { path } => {
            let path = Path::new(&path);

            // Generate fingerprint output
            let output = match oas_verify::fingerprint::fingerprint_output_from_path(path) {
                Ok(output) => output,
                Err(e) => {
                    eprintln!("Error generating fingerprint: {}", e);
                    std::process::exit(2);
                }
            };

            // Output as JSON
            match serde_json::to_string_pretty(&output) {
                Ok(json) => println!("{}", json),
                Err(e) => {
                    eprintln!("Error serializing fingerprint: {}", e);
                    std::process::exit(2);
                }
            }
        }
        Commands::Suite { suite_path } => {
            let suite_path = Path::new(&suite_path);

            // Call the harness binary
            let harness_path = suite_path.join("harness/target/debug/harness");
            let harness_bin = if harness_path.exists() {
                harness_path
            } else {
                // Try release build
                suite_path.join("harness/target/release/harness")
            };

            if !harness_bin.exists() {
                eprintln!(
                    "Harness binary not found at {}. Please build the harness first with: cd {} && cargo build --bin harness",
                    harness_bin.display(),
                    suite_path.join("harness").display()
                );
                std::process::exit(2);
            }

            // Find oas-verify binary to pass to harness
            let oas_verify_bin = std::env::current_exe()
                .unwrap_or_else(|_| PathBuf::from("oas-verify"));

            println!("Running torture suite from: {}", suite_path.display());
            println!("Using harness: {}", harness_bin.display());
            println!("Using validator: {}", oas_verify_bin.display());

            let status = match Command::new(&harness_bin)
                .arg("run")
                .arg("--validator")
                .arg(&oas_verify_bin)
                .current_dir(suite_path)
                .status()
            {
                Ok(status) => status,
                Err(e) => {
                    eprintln!("Error running harness: {}", e);
                    std::process::exit(2);
                }
            };

            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
        Commands::Diff { old_path, new_path, format } => {
            let old_path = Path::new(&old_path);
            let new_path = Path::new(&new_path);

            // Compare documents
            let result = match diff::diff_documents(old_path, new_path) {
                Ok(result) => result,
                Err(e) => {
                    eprintln!("Error comparing documents: {}", e);
                    std::process::exit(2);
                }
            };

            // Output results
            if format == "json" {
                // JSON output - serialize the result
                let json_output = serde_json::json!({
                    "operations_added": result.operations_added.iter().map(|op| op.as_str()).collect::<Vec<_>>(),
                    "operations_removed": result.operations_removed.iter().map(|op| op.as_str()).collect::<Vec<_>>(),
                    "operations_changed": result.operations_changed.iter().map(|op| serde_json::json!({
                        "operation_id": op.operation_id.as_str(),
                        "old_hash": op.old_hash,
                        "new_hash": op.new_hash,
                        "changes": op.changes.iter().map(|c| serde_json::json!({
                            "change_type": match c.change_type {
                                ChangeType::Breaking => "breaking",
                                ChangeType::Additive => "additive",
                                ChangeType::Neutral => "neutral",
                            },
                            "category": c.category,
                            "message": c.message,
                            "location": c.location,
                        })).collect::<Vec<_>>()
                    })).collect::<Vec<_>>(),
                    "fingerprint_comparison": {
                        "old_fingerprint": result.fingerprint_comparison.old_fingerprint,
                        "new_fingerprint": result.fingerprint_comparison.new_fingerprint,
                        "surface_identical": result.fingerprint_comparison.surface_identical,
                    },
                    "changes": result.changes.iter().map(|c| serde_json::json!({
                        "change_type": match c.change_type {
                            ChangeType::Breaking => "breaking",
                            ChangeType::Additive => "additive",
                            ChangeType::Neutral => "neutral",
                        },
                        "category": c.category,
                        "message": c.message,
                        "location": c.location,
                    })).collect::<Vec<_>>()
                });

                match serde_json::to_string_pretty(&json_output) {
                    Ok(json) => println!("{}", json),
                    Err(e) => {
                        eprintln!("Error serializing output: {}", e);
                        std::process::exit(2);
                    }
                }
            } else {
                // Text output - human-readable
                println!("OpenAPI Diff Report");
                println!("==================\n");

                // Summary
                println!("Summary:");
                println!("  Operations added: {}", result.operations_added.len());
                println!("  Operations removed: {}", result.operations_removed.len());
                println!("  Operations changed: {}", result.operations_changed.len());

                // Fingerprint comparison
                println!("\nFingerprint Comparison:");
                println!("  Old: {}", &result.fingerprint_comparison.old_fingerprint[..16]);
                println!("  New: {}", &result.fingerprint_comparison.new_fingerprint[..16]);
                if result.fingerprint_comparison.surface_identical {
                    println!("  Surface: Identical (only documentation changes)");
                } else {
                    println!("  Surface: Different (functional changes detected)");
                }

                // Operations added
                if !result.operations_added.is_empty() {
                    println!("\nOperations Added:");
                    for op in &result.operations_added {
                        println!("  + {}", op);
                    }
                }

                // Operations removed
                if !result.operations_removed.is_empty() {
                    println!("\nOperations Removed:");
                    for op in &result.operations_removed {
                        println!("  - {}", op);
                    }
                }

                // Operations changed
                if !result.operations_changed.is_empty() {
                    println!("\nOperations Changed:");
                    for op_change in &result.operations_changed {
                        println!("  ~ {}", op_change.operation_id);
                        for change in &op_change.changes {
                            let icon = match change.change_type {
                                ChangeType::Breaking => "✗",
                                ChangeType::Additive => "+",
                                ChangeType::Neutral => "~",
                            };
                            println!("    {} [{}] {}", icon, change.category, change.message);
                        }
                    }
                }

                // Changes summary
                let breaking_count = result.changes.iter().filter(|c| c.change_type == ChangeType::Breaking).count();
                let additive_count = result.changes.iter().filter(|c| c.change_type == ChangeType::Additive).count();

                if breaking_count > 0 {
                    println!("\n⚠ Found {} breaking change(s)", breaking_count);
                } else if additive_count > 0 {
                    println!("\n✓ No breaking changes ({} additive change(s))", additive_count);
                } else if result.operations_added.is_empty() && result.operations_removed.is_empty() && result.operations_changed.is_empty() {
                    println!("\n✓ No changes detected");
                }
            }
        }
        Commands::VerifyAttestation { attestation, key, allowed_signers, attestation_policy, show_payload, show_chain } => {
            let attestation_path = Path::new(&attestation);

            // Load signature policy from --attestation-policy or --allowed-signers
            // --attestation-policy takes precedence if both provided
            let signature_policy = if let Some(policy_path) = &attestation_policy {
                match attestation::SignaturePolicy::from_file(policy_path) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        eprintln!("Error loading attestation policy: {}", e);
                        std::process::exit(2);
                    }
                }
            } else if let Some(policy_path) = &allowed_signers {
                match attestation::SignaturePolicy::from_file(policy_path) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        eprintln!("Error loading signature policy: {}", e);
                        std::process::exit(2);
                    }
                }
            } else {
                None
            };

            // Load attestation
            let envelope = match attestation::load_attestation(attestation_path) {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("Error loading attestation: {}", e);
                    std::process::exit(1);
                }
            };

            // Determine which key(s) to use for verification
            let verifying_keys = if let Some(key_path) = key {
                // Load specific key
                let expanded = attestation::expand_tilde(&key_path);
                let path = PathBuf::from(expanded);
                match attestation::load_public_key(&path) {
                    Ok(k) => vec![k],
                    Err(e) => {
                        eprintln!("Error loading public key from {}: {}", key_path, e);
                        std::process::exit(2);
                    }
                }
            } else {
                // Try trusted keys directory
                let trusted_dir_expanded = attestation::expand_tilde(DEFAULT_TRUSTED_KEY_DIR);
                let trusted_dir = PathBuf::from(trusted_dir_expanded);
                match attestation::find_trusted_keys(&trusted_dir) {
                    Ok(keys) => {
                        if keys.is_empty() {
                            eprintln!("No trusted keys found in {}", trusted_dir.display());
                            eprintln!("Please specify a public key with --key or place keys in {}", DEFAULT_TRUSTED_KEY_DIR);
                            std::process::exit(2);
                        }
                        keys
                    }
                    Err(e) => {
                        eprintln!("Error reading trusted keys directory: {}", e);
                        std::process::exit(2);
                    }
                }
            };

            // Try to verify with each key
            let mut verified_payload = None;
            let mut verifying_key_used = None;
            for verifying_key in &verifying_keys {
                match attestation::verify_attestation(&envelope, verifying_key) {
                    Ok(payload) => {
                        verified_payload = Some(payload);
                        verifying_key_used = Some(verifying_key);
                        break;
                    }
                    Err(_) => {
                        // Try next key
                        continue;
                    }
                }
            }

            let payload = match verified_payload {
                Some(p) => p,
                None => {
                    eprintln!("✗ Signature verification failed");
                    eprintln!("Tried {} key(s)", verifying_keys.len());
                    std::process::exit(1);
                }
            };

            // Check against signature policy allowlist if provided
            if let Some(policy) = &signature_policy {
                let verifying_key = verifying_key_used.unwrap();
                let key_fingerprint = hex::encode(verifying_key.to_bytes());

                if !policy.is_key_allowed(&key_fingerprint) {
                    let signer_name = policy.signer_name_for_fingerprint(&key_fingerprint);
                    eprintln!("✗ Signer not in allowed_signers list");
                    eprintln!("  Key fingerprint: {}...", &key_fingerprint[..16]);
                    if let Some(name) = signer_name {
                        eprintln!("  Signer name: {}", name);
                    }
                    std::process::exit(1);
                }
            }

            // Success!
            println!("✓ Valid signature");

            // Show attestation details
            println!("\nAttestation Details:");
            println!("  Tool: {} v{}", payload.tool, payload.tool_version);
            if let Some(sv) = &payload.suite_version {
                println!("  Suite Version: {}", sv);
            }

            // Convert timestamp to readable format
            let datetime = std::time::UNIX_EPOCH + std::time::Duration::from_secs(payload.timestamp);
            if let Ok(datetime) = datetime.elapsed() {
                let secs = datetime.as_secs();
                if secs < 60 {
                    println!("  Timestamp: {} seconds ago", secs);
                } else if secs < 3600 {
                    println!("  Timestamp: {} minutes ago", secs / 60);
                } else if secs < 86400 {
                    println!("  Timestamp: {} hours ago", secs / 3600);
                } else {
                    println!("  Timestamp: {} days ago", secs / 86400);
                }
            }

            if let Some(subject) = &payload.subject {
                println!("  Subject: {}", subject);
            }

            println!("\nValidation Report:");
            println!("  Outcome: {}", payload.validation_report.outcome);
            println!("  OAS Version: {}", payload.validation_report.oas_version);

            if let Some(summary) = &payload.validation_report.summary {
                println!("  Issues: {} total, {} error, {} warn, {} info",
                    summary.total, summary.error, summary.warn, summary.info);
            }

            if !payload.validation_report.issues.is_empty() {
                println!("\n  Issues:");
                for issue in &payload.validation_report.issues {
                    println!("    - [{}] {} at {}: {}",
                        issue.severity, issue.code, issue.json_pointer, issue.message);
                }
            }

            println!("\nFingerprint:");
            println!("  SHA-256: {}", &payload.fingerprint.sha256[..16]);
            println!("  Surface SHA-256: {}", &payload.fingerprint.surface_sha256[..16]);
            if let Some(len) = payload.fingerprint.byte_length {
                println!("  Size: {} bytes", len);
            }
            if !payload.fingerprint.operations.is_empty() {
                println!("  Operations: {}", payload.fingerprint.operations.len());
            }

            if show_payload {
                println!("\nFull Payload:");
                match serde_json::to_string_pretty(&payload) {
                    Ok(json) => println!("{}", json),
                    Err(e) => {
                        eprintln!("Error serializing payload: {}", e);
                    }
                }
            }

            // Show attestation chain if requested and available
            if show_chain {
                if let Some(chain) = &payload.chain {
                    println!("\nAttestation Chain:");
                    println!("  Version: {}", chain.version);
                    println!("  Chain Hash: {}", &chain.chain_hash[..32]);

                    // Verify chain integrity
                    let integrity_ok = chain.verify_integrity();
                    println!("  Integrity: {}", if integrity_ok { "✓ OK" } else { "✗ BROKEN" });

                    println!("\n  Spec Fingerprint:");
                    println!("    Document SHA-256: {}", &chain.spec_fingerprint.document_sha256[..32]);
                    println!("    Surface SHA-256: {}", &chain.spec_fingerprint.surface_sha256[..32]);
                    println!("    Subject: {}", chain.spec_fingerprint.subject);
                    println!("    OAS Version: {}", chain.spec_fingerprint.oas_version);

                    if let Some(sig) = &chain.signature {
                        println!("\n  Signature:");
                        println!("    Key Fingerprint: {}", &sig.signer_key_fingerprint[..32]);
                        println!("    Timestamp: {}", sig.timestamp);
                        println!("    Signature Hash: {}", &sig.signature_hash[..32]);
                        if let Some(name) = &sig.signer_name {
                            println!("    Signer: {}", name);
                        }
                    }

                    if let Some(policy) = &chain.policy_evaluation {
                        println!("\n  Policy Evaluation:");
                        println!("    Type: {}", policy.policy_type);
                        println!("    Decision: {}", policy.decision);
                        if let Some(duration) = policy.duration_ms {
                            println!("    Duration: {}ms", duration);
                        }
                        if !policy.violations.is_empty() {
                            println!("    Violations:");
                            for v in &policy.violations {
                                println!("      - [{}] {}", v.rule, v.message);
                            }
                        }
                    }

                    println!("\n  Final Decision:");
                    println!("    Outcome: {}", chain.final_decision.outcome);
                    println!("    Reason: {}", chain.final_decision.reason);
                    println!("    Timestamp: {}", chain.final_decision.timestamp);
                } else {
                    println!("\nNo attestation chain found in payload.");
                }
            }
        }
        Commands::Sbom { path, format, output, oas_version } => {
            let path = Path::new(&path);

            // Load the document
            let doc = match load_file(path) {
                Ok(doc) => doc,
                Err(e) => {
                    eprintln!("Error loading OpenAPI document: {}", e);
                    std::process::exit(2);
                }
            };

            // Determine OAS version
            let version = if oas_version == "auto" {
                match detect_version(&doc) {
                    Ok(v) => v,
                    Err(e) => {
                        let msg = match e {
                            ParseVersionError::MissingOpenApiField => {
                                "root 'openapi' field is missing. Specify --oas-version or add the openapi field.".to_string()
                            }
                            ParseVersionError::InvalidFieldType => {
                                "root 'openapi' field must be a string.".to_string()
                            }
                            ParseVersionError::UnknownVersion(v) => {
                                format!("unsupported version '{}'. Supported versions are 3.0, 3.1, 3.2.", v)
                            }
                        };
                        eprintln!("{}", msg);
                        std::process::exit(1);
                    }
                }
            } else {
                match OasVersion::from_str(&oas_version) {
                    Ok(v) => v,
                    Err(_) => {
                        eprintln!("Invalid --oas-version '{}'. Supported versions are 3.0, 3.1, 3.2, or 'auto'.", oas_version);
                        std::process::exit(1);
                    }
                }
            };

            // Generate document hash (SHA-256 of canonical form)
            let canonical = canonicalize::canonicalize(&doc);
            let hash = sha2::Sha256::digest(canonical.as_bytes());
            let document_hash = hex::encode(hash);

            // Generate SBOM
            let sbom = match Sbom::from_document(
                &doc,
                path.to_string_lossy().to_string(),
                version.as_str().to_string(),
                document_hash,
                VERSION.to_string(),
            ) {
                Ok(sbom) => sbom,
                Err(e) => {
                    eprintln!("Error generating SBOM: {}", e);
                    std::process::exit(2);
                }
            };

            // Check for circular dependencies
            let cycles = sbom.check_circular_deps();
            if !cycles.is_empty() {
                eprintln!("Warning: Circular dependencies detected:");
                for cycle in &cycles {
                    eprintln!("  {}", cycle.join(" -> "));
                }
            }

            // Parse format
            let sbom_format = match format.to_lowercase().as_str() {
                "spdx" => SbomFormat::Spdx,
                "cyclonedx" => SbomFormat::CycloneDX,
                _ => {
                    eprintln!("Invalid format '{}'. Use 'spdx' or 'cyclonedx'.", format);
                    std::process::exit(1);
                }
            };

            // Serialize SBOM
            let sbom_json = match sbom.to_json(sbom_format) {
                Ok(json) => json,
                Err(e) => {
                    eprintln!("Error serializing SBOM: {}", e);
                    std::process::exit(2);
                }
            };

            // Write output
            if let Some(output_path) = output {
                if let Err(e) = std::fs::write(&output_path, sbom_json) {
                    eprintln!("Error writing SBOM to {}: {}", output_path, e);
                    std::process::exit(2);
                }
                eprintln!("SBOM written to {}", output_path);
            } else {
                println!("{}", sbom_json);
            }
        }
        Commands::AuditLog { query, log, format, limit, reverse } => {
            // Determine log path
            let log_path = if let Some(log) = log {
                PathBuf::from(log)
            } else {
                default_audit_log_path()
            };

            // Check if log exists
            if !log_path.exists() {
                eprintln!("No audit log found at {}", log_path.display());
                eprintln!("Enable audit logging with --audit-log when running other commands.");
                std::process::exit(1);
            }

            // Parse output format
            let output_format = match OutputFormat::from_str(&format) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            };

            // Build query
            let mut audit_query = if let Some(query_str) = query {
                match AuditQuery::parse_from_string(&query_str) {
                    Ok(q) => q,
                    Err(e) => {
                        eprintln!("Error parsing query: {}", e);
                        eprintln!("Valid query keys: type, cmd, spec, spec-hash, signer, outcome, after, before, limit");
                        eprintln!("Example: --query 'type:validation cmd:verify'");
                        std::process::exit(1);
                    }
                }
            } else {
                AuditQuery::new()
            };

            // Apply CLI overrides
            if let Some(limit) = limit {
                audit_query = audit_query.with_limit(limit);
            }
            if reverse {
                audit_query = audit_query.with_reverse(true);
            }

            // Execute query
            let result = match audit_query.execute(&log_path) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Error querying audit log: {}", e);
                    std::process::exit(2);
                }
            };

            // Output results
            let output = format_result(&result, &output_format);
            println!("{}", output);
        }
        Commands::Proxy { config, spec, port, host, max_body_size, violations_output, enforce } => {
            // Load config from file if provided
            let file_config = if let Some(config_path) = config {
                eprintln!("Loading proxy config from: {}", config_path);
                match ProxyFileConfig::from_file(&config_path) {
                    Ok(cfg) => Some(cfg),
                    Err(e) => {
                        eprintln!("Error loading config file: {}", e);
                        std::process::exit(2);
                    }
                }
            } else {
                None
            };

            // Determine final spec path (CLI arg overrides config file)
            let spec_path = if let Some(spec_val) = spec {
                spec_val
            } else if let Some(ref cfg) = file_config {
                match cfg.get_spec() {
                    Ok(s) => s.clone(),
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        eprintln!("Spec must be provided via --spec or in config file");
                        std::process::exit(2);
                    }
                }
            } else {
                eprintln!("Error: Spec path is required (use --spec or --config)");
                std::process::exit(2);
            };

            // Determine final settings (CLI args override config file)
            let final_host = host.or_else(|| file_config.as_ref().map(|c| c.get_host()))
                .unwrap_or_else(|| "127.0.0.1".to_string());
            let final_port = port.or_else(|| file_config.as_ref().map(|c| Some(c.get_port())).flatten())
                .unwrap_or(8080);
            let final_max_body_size = max_body_size.or_else(|| file_config.as_ref().map(|c| Some(c.get_max_body_size())).flatten())
                .unwrap_or(10 * 1024 * 1024);
            let final_enforce_mode = enforce || file_config.as_ref().map(|c| c.get_enforce()).unwrap_or(false);

            // Log configuration if file config was used
            if let Some(ref cfg) = file_config {
                if let Some(upstream) = cfg.get_upstream_target() {
                    eprintln!("Upstream target: {}", upstream);
                }
                if let Some(ref tls) = cfg.tls {
                    if tls.cert_path.is_some() {
                        eprintln!("TLS enabled: cert={}, key={}",
                            tls.cert_path.as_ref().unwrap(),
                            tls.key_path.as_ref().unwrap());
                    }
                }
                if let Some(ref logging) = cfg.logging {
                    eprintln!("Logging: level={}, format={}",
                        logging.level.as_ref().unwrap_or(&"info".to_string()),
                        logging.format.as_ref().unwrap_or(&"text".to_string()));
                }
            }

            // Load and validate the OpenAPI spec
            eprintln!("Loading OpenAPI spec from: {}", spec_path);
            let spec_path = Path::new(&spec_path);
            let doc = match load_file(spec_path) {
                Ok(doc) => doc,
                Err(e) => {
                    eprintln!("Error loading OpenAPI spec: {}", e);
                    std::process::exit(2);
                }
            };

            // Detect OAS version
            let version = match detect_version(&doc) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Error detecting OAS version: {}", e);
                    std::process::exit(2);
                }
            };

            eprintln!("Detected OAS version: {}", version.as_str());

            // Validate the spec
            let registry = match version {
                OasVersion::V3_0 => RuleRegistry::new_oas30(),
                OasVersion::V3_1 => RuleRegistry::new_oas31(),
                OasVersion::V3_2 => RuleRegistry::new_oas32(),
            };

            let issues = registry.validate(&doc);
            let has_errors = issues.iter().any(|i| i.level == Severity::Error);

            if has_errors {
                eprintln!("Warning: OpenAPI spec has validation errors:");
                for issue in &issues {
                    if issue.level == Severity::Error {
                        eprintln!("  - [{}] {} at {}: {}", issue.level, issue.rule_id, issue.json_pointer, issue.message);
                    }
                }
                eprintln!("Proxy will start, but validation may not work correctly.");
            } else {
                eprintln!("OpenAPI spec validation passed");
            }

            // Create proxy config
            let bind_addr = format!("{}:{}", final_host, final_port);
            let config = ProxyConfig {
                bind_addr,
                max_buffer_size: final_max_body_size,
                enforce_mode: final_enforce_mode,
            };

            // Create violations reporter
            let violations_path = violations_output.unwrap_or_else(|| "violations.json".to_string());
            let violations_path = PathBuf::from(&violations_path);
            let reporter = ViolationsReporter::new(violations_path.clone(), Some(10 * 1024 * 1024)); // 10MB max
            eprintln!("Violations will be written to: {}", violations_path.display());
            eprintln!("Enforce mode: {}", if final_enforce_mode { "enabled (blocking)" } else { "disabled (monitoring only)" });

            // Create proxy server with reporter
            let mut server = ProxyServer::new(config);
            server.set_violations_reporter(Some(reporter));

            eprintln!("Starting proxy server on {}:{}...", final_host, final_port);
            eprintln!("Press Ctrl+C to stop");

            // Setup signal handling for graceful shutdown
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("Error creating async runtime: {}", e);
                    std::process::exit(2);
                }
            };

            rt.block_on(async {
                // Create shutdown channel
                let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();

                // Spawn signal handler
                tokio::spawn(async move {
                    match tokio::signal::ctrl_c().await {
                        Ok(()) => {
                            eprintln!("\nReceived shutdown signal");
                            let _ = shutdown_tx.send(());
                        }
                        Err(e) => {
                            eprintln!("Error listening for shutdown signal: {}", e);
                        }
                    }
                });

                // Spawn proxy server
                let server_handle = tokio::spawn(async move {
                    // TODO: Implement actual proxy logic with statistics in task 15B
                    if let Err(e) = server.run().await {
                        eprintln!("Proxy server error: {}", e);
                    }
                });

                // Wait for shutdown signal
                let _ = shutdown_rx.await;

                // Cancel server task
                server_handle.abort();

                eprintln!("Proxy server stopped");
                eprintln!("Statistics:");
                eprintln!("  Requests captured: 0 (not yet implemented)");
                eprintln!("  Violations found: 0 (not yet implemented)");
                eprintln!("  Uptime: TBD (not yet implemented)");
            });
        }
        Commands::Watch { path, run_suite, fail_on_error } => {
            let spec_path = PathBuf::from(&path);

            if !spec_path.exists() {
                eprintln!("Error: spec file not found: {}", path);
                std::process::exit(2);
            }

            // Helper function to validate and optionally run suite
            let validate_and_report = |spec_path: &Path| -> bool {
                println!("\n=== Validating {} ===", spec_path.display());

                // Load and validate spec
                let doc = match load_file(spec_path) {
                    Ok(doc) => doc,
                    Err(e) => {
                        eprintln!("Error loading spec: {}", e);
                        return false;
                    }
                };

                let version = match detect_version(&doc) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("Error detecting version: {}", e);
                        return false;
                    }
                };

                let registry = match version {
                    OasVersion::V3_0 => RuleRegistry::new_oas30(),
                    OasVersion::V3_1 => RuleRegistry::new_oas31(),
                    OasVersion::V3_2 => RuleRegistry::new_oas32(),
                };

                let issues = registry.validate(&doc);
                let has_errors = issues.iter().any(|i| i.level == Severity::Error);

                if issues.is_empty() {
                    println!("✓ Validation passed");
                } else {
                    println!("✗ Validation found {} issue(s):", issues.len());
                    for issue in &issues {
                        println!("  [{}] {} at {}: {}", issue.level, issue.rule_id, issue.json_pointer, issue.message);
                    }
                }

                if !has_errors && run_suite {
                    println!("\n=== Running Torture Suite ===");
                    // Find suite path (default to ../oas-torture-suite)
                    let suite_path = PathBuf::from("../oas-torture-suite");
                    if suite_path.exists() {
                        let harness_path = suite_path.join("harness/target/debug/harness");
                        let harness_bin = if harness_path.exists() {
                            harness_path
                        } else {
                            suite_path.join("harness/target/release/harness")
                        };

                        if harness_bin.exists() {
                            let oas_verify_bin = std::env::current_exe()
                                .unwrap_or_else(|_| PathBuf::from("oas-verify"));

                            match Command::new(&harness_bin)
                                .arg("run")
                                .arg("--validator")
                                .arg(&oas_verify_bin)
                                .current_dir(&suite_path)
                                .status()
                            {
                                Ok(status) => {
                                    if status.success() {
                                        println!("✓ Torture Suite passed");
                                    } else {
                                        println!("✗ Torture Suite failed");
                                        return false;
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Warning: Could not run suite: {}", e);
                                }
                            }
                        } else {
                            eprintln!("Warning: Harness not found. Build with: cd ../oas-torture-suite/harness && cargo build");
                        }
                    } else {
                        eprintln!("Warning: Torture Suite not found at ../oas-torture-suite");
                    }
                }

                !has_errors
            };

            // Setup tokio runtime for file watching
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("Error creating async runtime: {}", e);
                    std::process::exit(2);
                }
            };

            rt.block_on(async {
                use notify::{RecursiveMode, Watcher, recommended_watcher, Event};
                use notify::event::EventKind as NotifyEventKind;
                use std::sync::mpsc;
                use std::time::Duration;

                // Create channel for file change events
                let (tx, rx) = mpsc::channel();

                // Initial validation
                let initial_valid = validate_and_report(&spec_path);
                if fail_on_error && !initial_valid {
                    eprintln!("\nInitial validation failed, exiting");
                    std::process::exit(1);
                }

                // Setup file watcher
                let mut watcher = recommended_watcher(move |res: Result<Event, _>| {
                    if let Ok(event) = res {
                        // Only process modify/create events (ignore metadata/access)
                        if matches!(event.kind, NotifyEventKind::Modify(_) | NotifyEventKind::Create(_)) {
                            let _ = tx.send(event.kind);
                        }
                    }
                }).unwrap();

                watcher.watch(&spec_path, RecursiveMode::NonRecursive)
                    .map_err(|e| {
                        eprintln!("Error watching file: {}", e);
                        std::process::exit(2);
                    })
                    .unwrap();

                println!("\nWatching... (Ctrl+C to stop)\n");

                // Handle shutdown signal
                let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();

                tokio::spawn(async move {
                    match tokio::signal::ctrl_c().await {
                        Ok(()) => {
                            println!("\nReceived shutdown signal");
                            let _ = shutdown_tx.send(());
                        }
                        Err(e) => {
                            eprintln!("Error listening for shutdown signal: {}", e);
                        }
                    }
                });

                // File change detection loop
                loop {
                    tokio::select! {
                        _ = &mut shutdown_rx => {
                            println!("Stopping watcher");
                            break;
                        }
                        _ = tokio::time::sleep(Duration::from_millis(100)) => {
                            // Check for file changes
                            if let Ok(kind) = rx.try_recv() {
                                println!("\n=== Change detected: {:?} ===", kind);
                                println!("File: {}", spec_path.display());

                                // Wait for file to be fully written
                                tokio::time::sleep(Duration::from_millis(100)).await;

                                let valid = validate_and_report(&spec_path);

                                if fail_on_error && !valid {
                                    eprintln!("\nValidation failed, exiting");
                                    std::process::exit(1);
                                }

                                println!("\nWatching... (Ctrl+C to stop)\n");
                            }
                        }
                    }
                }
            });
        }
        Commands::InstallHook { suite_path, spec_pattern, hook_type } => {
            // Find .git directory
            let git_dir = match std::process::Command::new("git")
                .args(["rev-parse", "--git-common-dir"])
                .output()
            {
                Ok(output) => {
                    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if path.is_empty() || !PathBuf::from(&path).exists() {
                        eprintln!("Error: Not in a git repository");
                        std::process::exit(2);
                    }
                    PathBuf::from(path)
                }
                Err(_) => {
                    eprintln!("Error: Not in a git repository (git command failed)");
                    std::process::exit(2);
                }
            };

            let hooks_dir = git_dir.join("hooks");

            // Create hooks directory if it doesn't exist
            if !hooks_dir.exists() {
                if let Err(e) = std::fs::create_dir_all(&hooks_dir) {
                    eprintln!("Error creating hooks directory: {}", e);
                    std::process::exit(2);
                }
            }

            // Determine suite path (available for future Torture Suite integration)
            let _suite_path = suite_path.unwrap_or_else(|| "../oas-torture-suite".to_string());

            // Get oas-verify binary path
            let oas_verify_bin = std::env::current_exe()
                .unwrap_or_else(|_| PathBuf::from("oas-verify"));

            // Create hook script
            let hook_script = format!(
                r#"#!/bin/bash
# oas-verify pre-commit hook
# Installed by: oas-verify install-hook
# To uninstall: oas-verify uninstall-hook

set -e

# Find changed spec files
SPECS=$(git diff --cached --name-only --diff-filter=ACM | grep -E '{}' || true)

if [ -z "$SPECS" ]; then
    # No spec files changed
    exit 0
fi

echo "oas-verify: Validating OpenAPI spec files..."
echo "$SPECS" | while read -r spec; do
    if [ -f "$spec" ]; then
        echo "  Checking $spec..."

        # Run validation
        if ! "{}" verify "$spec" --format json >/dev/null 2>&1; then
            echo "✗ Validation failed for $spec"
            echo "  Run 'oas-verify verify $spec' for details"
            exit 1
        fi
    fi
done

echo "✓ All OpenAPI specs validated"
exit 0
"#,
                spec_pattern.replace("*", ".*"),
                oas_verify_bin.display()
            );

            // Determine which hooks to install
            let hooks_to_install = if hook_type == "all" {
                vec!["pre-commit", "pre-push"]
            } else {
                vec![hook_type.as_str()]
            };

            // Install each hook
            for hook_name in hooks_to_install {
                let hook_path = hooks_dir.join(hook_name);

                // Check if hook already exists
                if hook_path.exists() {
                    let content = std::fs::read_to_string(&hook_path).unwrap_or_default();
                    if content.contains("oas-verify") {
                        eprintln!("Hook {} already installed (use oas-verify uninstall-hook to remove first)", hook_name);
                        continue;
                    } else {
                        eprintln!("Warning: Hook {} already exists, backing up to {}.oas-verify-backup", hook_name, hook_name);
                        std::fs::copy(&hook_path, format!("{}.oas-verify-backup", hook_path.display())).ok();
                    }
                }

                // Write hook script
                if let Err(e) = std::fs::write(&hook_path, &hook_script) {
                    eprintln!("Error writing hook {}: {}", hook_name, e);
                    std::process::exit(2);
                }

                // Make hook executable
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut perms = std::fs::metadata(&hook_path).unwrap().permissions();
                    perms.set_mode(0o755);
                    if let Err(e) = std::fs::set_permissions(&hook_path, perms) {
                        eprintln!("Warning: Could not set executable permissions: {}", e);
                    }
                }

                eprintln!("✓ Installed {} hook", hook_name);
            }

            eprintln!("\nGit hooks installed successfully!");
            eprintln!("Spec pattern: {}", spec_pattern);
            eprintln!("Hooks will run: oas-verify verify on matching files");
        }
        Commands::UninstallHook { hook_type } => {
            // Find .git directory
            let git_dir = match std::process::Command::new("git")
                .args(["rev-parse", "--git-common-dir"])
                .output()
            {
                Ok(output) => {
                    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if path.is_empty() || !PathBuf::from(&path).exists() {
                        eprintln!("Error: Not in a git repository");
                        std::process::exit(2);
                    }
                    PathBuf::from(path)
                }
                Err(_) => {
                    eprintln!("Error: Not in a git repository (git command failed)");
                    std::process::exit(2);
                }
            };

            let hooks_dir = git_dir.join("hooks");

            // Determine which hooks to uninstall
            let hooks_to_uninstall = if hook_type == "all" {
                vec!["pre-commit", "pre-push"]
            } else {
                vec![hook_type.as_str()]
            };

            let mut removed_count = 0;

            // Uninstall each hook
            for hook_name in hooks_to_uninstall {
                let hook_path = hooks_dir.join(hook_name);

                if !hook_path.exists() {
                    continue;
                }

                // Check if this is an oas-verify hook
                let content = std::fs::read_to_string(&hook_path).unwrap_or_default();
                if !content.contains("oas-verify") {
                    eprintln!("Skipping {}: not installed by oas-verify", hook_name);
                    continue;
                }

                // Remove hook
                if let Err(e) = std::fs::remove_file(&hook_path) {
                    eprintln!("Error removing hook {}: {}", hook_name, e);
                    continue;
                }

                eprintln!("✓ Removed {} hook", hook_name);
                removed_count += 1;

                // Check for backup file
                let backup_path = format!("{}.oas-verify-backup", hook_path.display());
                let backup_path_buf = PathBuf::from(&backup_path);
                if backup_path_buf.exists() {
                    eprintln!("  Backup found at {}", backup_path);
                    eprintln!("  To restore: mv {} {}", backup_path, hook_path.display());
                }
            }

            if removed_count == 0 {
                eprintln!("No oas-verify hooks found to remove");
            } else {
                eprintln!("\nUninstalled {} hook(s)", removed_count);
            }
        }
        Commands::DriftDetect { spec, traffic_log, output, drift_threshold } => {
            use oas_verify::proxy::DriftDetector;

            let spec_path = Path::new(&spec);
            let traffic_log_path = Path::new(&traffic_log);
            let output_path = Path::new(&output);

            // Load OpenAPI spec
            let doc = match load_file(spec_path) {
                Ok(doc) => doc,
                Err(e) => {
                    eprintln!("Error loading OpenAPI spec: {}", e);
                    std::process::exit(2);
                }
            };

            // Create drift detector
            let detector = DriftDetector::new();

            // Read traffic log
            let traffic_content = match std::fs::read_to_string(traffic_log_path) {
                Ok(content) => content,
                Err(e) => {
                    eprintln!("Error reading traffic log: {}", e);
                    std::process::exit(2);
                }
            };

            // Parse traffic log (JSON lines format)
            let mut processed_count = 0;
            for line in traffic_content.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }

                // Parse traffic entry
                if let Ok(entry) = serde_json::from_str::<serde_json::Value>(line) {
                    let method = entry.get("method").and_then(|m| m.as_str()).unwrap_or("GET");
                    let path = entry.get("path").and_then(|p| p.as_str()).unwrap_or("/");
                    let status = entry.get("status").and_then(|s| s.as_u64()).unwrap_or(200) as u16;
                    let operation_id = format!("{}_{}", method.to_lowercase(), path.replace("/", "_"));

                    // Extract response body if available
                    let response_body = entry.get("response").cloned();

                    // Find operation in spec
                    let response_schema = doc.pointer(&format!("/paths/{}/{}/responses/{}/content/application~1json/schema",
                        path.replace("/", "~1"), method.to_lowercase(), status));

                    detector.analyze_response(&operation_id, method, path, status, response_schema, response_body.as_ref());
                    processed_count += 1;
                }
            }

            eprintln!("Analyzed {} traffic entries", processed_count);

            // Generate drift report
            let report = detector.generate_report();

            // Count operations with drift
            let drifted_ops = report.operations.iter()
                .filter(|op| op.drift_count > 0)
                .count();

            eprintln!("Drift detected in {} operation(s)", drifted_ops);

            // Write report
            let report_json = match serde_json::to_string_pretty(&report) {
                Ok(json) => json,
                Err(e) => {
                    eprintln!("Error serializing report: {}", e);
                    std::process::exit(2);
                }
            };

            if let Err(e) = std::fs::write(output_path, report_json) {
                eprintln!("Error writing report: {}", e);
                std::process::exit(2);
            }

            eprintln!("Report written to {}", output_path.display());

            // Check drift threshold
            if drift_threshold > 0 && drifted_ops > drift_threshold {
                eprintln!("\n✗ Drift threshold exceeded: {} operations with drift (threshold: {})",
                    drifted_ops, drift_threshold);
                std::process::exit(1);
            }

            if drifted_ops > 0 {
                eprintln!("\nWarning: Schema drift detected in {} operation(s)", drifted_ops);
                for op in &report.operations {
                    if op.drift_count > 0 {
                        eprintln!("  - {} {} ({} drifts)", op.method, op.path, op.drift_count);
                    }
                }
            } else {
                eprintln!("\n✓ No schema drift detected");
            }
        }
        Commands::ParseArazzo { path, format } => {
            use oas_verify::arazzo::{load_arazzo_file, summarize_arazzo};

            let path = Path::new(&path);

            // Load and parse the Arazzo file
            let desc = match load_arazzo_file(path) {
                Ok(desc) => desc,
                Err(e) => {
                    eprintln!("Error loading Arazzo file: {}", e);
                    std::process::exit(2);
                }
            };

            // Generate summary
            let summary = summarize_arazzo(&desc);

            // Output based on format
            if format == "json" {
                match serde_json::to_string_pretty(&summary) {
                    Ok(json) => println!("{}", json),
                    Err(e) => {
                        eprintln!("Error serializing output: {}", e);
                        std::process::exit(2);
                    }
                }
            } else {
                // Text format
                println!("Arazzo Workflow Summary");
                println!("========================\n");
                println!("Title: {}", summary.title);
                println!("Version: {}", summary.version);
                println!("Arazzo Version: {}", summary.arazzo_version);
                println!("Sources: {}", summary.source_count);
                println!("Workflows: {}\n", summary.workflow_count);

                for workflow in &summary.workflows {
                    println!("Workflow: {}", workflow.workflow_id);
                    if let Some(ref summary_text) = workflow.summary {
                        println!("  Summary: {}", summary_text);
                    }
                    if !workflow.depends_on.is_empty() {
                        println!("  Depends on: {}", workflow.depends_on.join(", "));
                    }
                    println!("  Steps: {}", workflow.step_count);

                    for step in &workflow.steps {
                        println!("    - {}", step.step_id);
                        if let Some(ref desc) = step.description {
                            println!("      Description: {}", desc);
                        }
                        println!("      Target: {}", step.operation_target);
                        if step.parameter_count > 0 {
                            println!("      Parameters: {}", step.parameter_count);
                        }
                        if step.has_request_body {
                            println!("      Request body: yes");
                        }
                        if step.has_success_criteria {
                            println!("      Success criteria: yes");
                        }
                        if step.has_success_actions {
                            println!("      Success actions: yes");
                        }
                        if step.has_failure_actions {
                            println!("      Failure actions: yes");
                        }
                    }
                    println!();
                }
            }
        }
        Commands::ExecWorkflow { workflow, workflow_id, inputs, base_url, max_retries, timeout, format } => {
            use oas_verify::arazzo::{load_arazzo_file, WorkflowExecutor, SourceLoader, HttpClientConfig, ExecutionResult};
            use std::collections::HashMap;

            let path = Path::new(&workflow);

            // Load and parse the Arazzo file
            let arazzo_desc = match load_arazzo_file(path) {
                Ok(desc) => desc,
                Err(e) => {
                    eprintln!("Error loading Arazzo file: {}", e);
                    std::process::exit(2);
                }
            };

            // Parse input parameters
            let mut input_params: HashMap<String, serde_json::Value> = HashMap::new();
            if let Some(inputs_str) = inputs {
                match serde_json::from_str::<HashMap<String, serde_json::Value>>(&inputs_str) {
                    Ok(params) => input_params = params,
                    Err(e) => {
                        eprintln!("Error parsing inputs JSON: {}", e);
                        std::process::exit(2);
                    }
                }
            }

            // Determine which workflow to execute
            let target_workflow_id = workflow_id.unwrap_or_else(|| {
                if arazzo_desc.workflows.len() == 1 {
                    arazzo_desc.workflows[0].workflow_id.clone()
                } else {
                    eprintln!("Error: Arazzo file contains multiple workflows. Please specify --workflow-id");
                    std::process::exit(2);
                }
            });

            // Create source loader
            use oas_verify::arazzo::SourceLoaderConfig;
            let loader_config = SourceLoaderConfig::default();
            let source_loader = SourceLoader::new(loader_config);

            // Create executor with configuration
            let mut executor = WorkflowExecutor::new(arazzo_desc.clone(), source_loader);
            if let Some(base) = base_url {
                let mut config = HttpClientConfig::default();
                config.base_url = Some(base);
                config.timeout_ms = timeout;
                executor = executor.with_http_config(config);
            }
            executor = executor.with_max_retries(max_retries);

            // Execute the workflow
            let result: Result<ExecutionResult, _> = executor.execute_workflow(&target_workflow_id, input_params);

            match result {
                Ok(exec_result) => {
                    if format == "json" {
                        match serde_json::to_string_pretty(&exec_result) {
                            Ok(json) => println!("{}", json),
                            Err(e) => {
                                eprintln!("Error serializing output: {}", e);
                                std::process::exit(2);
                            }
                        }
                    } else {
                        // Text format
                        if exec_result.success {
                            println!("✓ Workflow executed successfully\n");
                            println!("Workflow: {}", target_workflow_id);
                            println!("Steps completed: {}", exec_result.step_results.len());

                            if !exec_result.outputs.is_empty() {
                                println!("\nOutputs:");
                                for (name, value) in &exec_result.outputs {
                                    println!("  {}: {}", name, value);
                                }
                            }

                            println!("\nStep Results:");
                            for step in &exec_result.step_results {
                                let status = if step.success { "✓" } else { "✗" };
                                println!("  {} {} - {}", status, step.step_id,
                                    step.status_code.map_or("N/A".to_string(), |c| c.to_string()));
                                if !step.outputs.is_empty() {
                                    for (name, value) in &step.outputs {
                                        println!("      {}: {}", name, value);
                                    }
                                }
                                if let Some(ref error) = step.error {
                                    println!("      Error: {}", error);
                                }
                            }
                        } else {
                            eprintln!("✗ Workflow execution failed");
                            if let Some(ref error) = exec_result.error {
                                eprintln!("Error: {}", error);
                            }
                            std::process::exit(1);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error executing workflow: {}", e);
                    std::process::exit(2);
                }
            }
        }
        Commands::Deps { paths, format, include_workflows: _, output, check_cycles } => {
            use oas_verify::ref_resolve::dependency_graph::{DependencyGraph, extract_dependencies};

            if paths.is_empty() {
                eprintln!("Error: At least one document path is required");
                eprintln!("Usage: oas-verify deps <path1> [<path2> ...]");
                std::process::exit(1);
            }

            let mut graph = DependencyGraph::new();

            // Load all documents and extract dependencies
            for path in &paths {
                let path_obj = Path::new(path);
                let doc_url = path.to_string();

                // Load the document
                let doc = match load_file(path_obj) {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("Error loading '{}': {}", path, e);
                        std::process::exit(2);
                    }
                };

                // Extract dependencies from this document
                if let Err(e) = extract_dependencies(&doc_url, &doc, &mut graph) {
                    eprintln!("Error extracting dependencies from '{}': {}", path, e);
                    std::process::exit(2);
                }
            }

            // Check for cycles if requested
            if check_cycles {
                let analyses = graph.analyze_cycles_with_suggestions();
                if !analyses.is_empty() {
                    eprintln!("\n⚠️  Circular dependencies detected: {}", analyses.len());
                    for (i, analysis) in analyses.iter().enumerate() {
                        eprintln!("\n┌─ Cycle {}", i + 1);
                        eprintln!("│");
                        eprintln!("│ Path: {}", analysis.cycle.iter()
                            .map(|n| n.label())
                            .collect::<Vec<_>>()
                            .join(" → "));
                        eprintln!("│");

                        // Show edges with ref types
                        for (j, edge) in analysis.edges.iter().enumerate() {
                            eprintln!("│   {}. {} --[{}]--> {}",
                                j + 1,
                                edge.from.label(),
                                edge.ref_type.as_str(),
                                edge.to.label()
                            );
                            if !edge.location.is_empty() {
                                eprintln!("│      @ {}", edge.location);
                            }
                        }
                        eprintln!("│");

                        // Show refactoring suggestions
                        eprintln!("│ 💡 Refactoring suggestions:");
                        for (j, suggestion) in analysis.suggestions.iter().enumerate() {
                            eprintln!("│");
                            eprintln!("│   {}. {}", j + 1, suggestion.title);
                            eprintln!("│      {}", suggestion.description);
                            if !suggestion.example.is_empty() {
                                eprintln!("│");
                                for line in suggestion.example.lines() {
                                    eprintln!("│      {}", line);
                                }
                            }
                        }
                        eprintln!("└─────────────────────────────────────────────────");
                    }
                    eprintln!();
                }
            }

            // Generate output
            let output_content = match format.as_str() {
                "dot" => graph.to_dot(),
                "mermaid" => graph.to_mermaid(),
                "text" => {
                    // Text format: show stats and edge list
                    let mut result = String::new();
                    let stats = graph.stats();

                    result.push_str("Dependency Graph Statistics\n");
                    result.push_str("===========================\n");
                    result.push_str(&format!("Total nodes: {}\n", stats.total_nodes));
                    result.push_str(&format!("OpenAPI specs: {}\n", stats.openapi_specs));
                    result.push_str(&format!("Arazzo workflows: {}\n", stats.arazzo_workflows));
                    result.push_str(&format!("Total edges: {}\n", stats.total_edges));
                    if stats.has_cycles {
                        result.push_str(&format!("Cycles detected: {}\n", stats.cycles));
                    }
                    result.push_str("\n");

                    // Show dependencies grouped by source
                    result.push_str("Dependencies:\n");
                    for node in graph.nodes() {
                        let deps = graph.dependencies(node);
                        if !deps.is_empty() {
                            result.push_str(&format!("  {} ->\n", node.url()));
                            for dep in deps {
                                result.push_str(&format!("    - {}\n", dep.url()));
                            }
                        }
                    }

                    // Show topological order if no cycles
                    if !stats.has_cycles {
                        if let Ok(order) = graph.topological_sort() {
                            result.push_str("\nTopological order:\n");
                            for (i, node) in order.iter().enumerate() {
                                result.push_str(&format!("  {}. {}\n", i + 1, node.url()));
                            }
                        }
                    }

                    result
                }
                _ => {
                    eprintln!("Error: Invalid format '{}'. Supported formats: text, dot, mermaid", format);
                    std::process::exit(1);
                }
            };

            // Write output
            if let Some(output_path) = output {
                if let Err(e) = std::fs::write(&output_path, output_content) {
                    eprintln!("Error writing to '{}': {}", output_path, e);
                    std::process::exit(2);
                }
                eprintln!("Dependency graph written to: {}", output_path);
            } else {
                println!("{}", output_content);
            }
        }
        Commands::SuiteMulti { main, suite_path, include_deps, max_depth: _, output, continue_on_error } => {
            let suite_path = Path::new(&suite_path);
            let main_path = Path::new(&main);

            println!("Multi-Spec Torture Suite Runner");
            println!("==============================");
            println!("Main spec: {}", main);
            println!("Suite path: {}", suite_path.display());
            println!();

            // Step 1: Load main spec and build dependency graph
            let mut graph = DependencyGraph::new();
            let main_doc = match load_file(main_path) {
                Ok(doc) => doc,
                Err(e) => {
                    eprintln!("Error loading main spec '{}': {}", main, e);
                    std::process::exit(2);
                }
            };

            // Extract dependencies from main spec
            let main_url = main.to_string();
            if let Err(e) = extract_dependencies(&main_url, &main_doc, &mut graph) {
                eprintln!("Error extracting dependencies from main spec: {}", e);
                std::process::exit(2);
            }

            // If include_deps is true, load dependent specs and extract their dependencies
            let mut all_specs: Vec<String> = vec![main.clone()];
            if include_deps {
                // Get all spec nodes from the graph
                let nodes: Vec<_> = graph.nodes().iter().cloned().collect();
                for node in nodes {
                    if let GraphNode::OpenApiSpec(url) = node {
                        if url != main_url {
                            // Try to load this dependent spec
                            let dep_path = Path::new(&url);
                            if dep_path.exists() {
                                match load_file(dep_path) {
                                    Ok(dep_doc) => {
                                        if let Err(e) = extract_dependencies(&url, &dep_doc, &mut graph) {
                                            eprintln!("Warning: Error extracting dependencies from '{}': {}", url, e);
                                        } else {
                                            all_specs.push(url.clone());
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("Warning: Could not load dependent spec '{}': {}", url, e);
                                    }
                                }
                            } else {
                                eprintln!("Warning: Dependent spec not found: {}", url);
                            }
                        }
                    }
                }
            }

            // Step 2: Check for cycles and get topological order
            let cycles = graph.detect_cycles();
            if !cycles.is_empty() {
                eprintln!("Error: Circular dependencies detected in the spec graph:");
                for (i, cycle) in cycles.iter().enumerate() {
                    eprintln!("  {}: {}", i + 1, cycle.iter()
                        .map(|n| n.label())
                        .collect::<Vec<_>>()
                        .join(" -> "));
                }
                eprintln!();
                eprintln!("Please resolve circular dependencies before running multi-spec validation.");
                eprintln!("Use 'oas-verify deps --check_cycles {}' for detailed analysis.", main);
                std::process::exit(2);
            }

            // Get topological order for validation
            let validation_order = match graph.topological_sort() {
                Ok(order) => order,
                Err(e) => {
                    eprintln!("Error: Could not determine validation order: {}", e);
                    std::process::exit(2);
                }
            };

            println!("Validation order ({} specs):", validation_order.len());
            for (i, node) in validation_order.iter().enumerate() {
                println!("  {}. {}", i + 1, node.label());
            }
            println!();

            // Step 3: Find oas-verify binary
            let oas_verify_bin = std::env::current_exe()
                .unwrap_or_else(|_| PathBuf::from("oas-verify"));

            // Step 4: Validate each spec in dependency order
            let mut spec_results: Vec<SpecSuiteResult> = Vec::new();
            let mut total_specs = 0;
            let mut passed_specs = 0;
            let mut failed_specs = 0;
            let mut skipped_specs = 0;
            let mut total_tests = 0;
            let mut passed_tests = 0;
            let mut failed_tests = 0;

            for (order, node) in validation_order.iter().enumerate() {
                if let GraphNode::OpenApiSpec(spec_url) = node {
                    total_specs += 1;
                    let spec_path = Path::new(spec_url);

                    println!("Validating spec {}/{}: {}",
                        order + 1,
                        validation_order.len(),
                        spec_url
                    );

                    // Check if spec file exists
                    if !spec_path.exists() {
                        eprintln!("  Warning: Spec file not found, skipping: {}", spec_url);
                        skipped_specs += 1;
                        spec_results.push(SpecSuiteResult {
                            spec_path: spec_url.clone(),
                            passed: false,
                            total_tests: 0,
                            passed_tests: 0,
                            failed_tests: 0,
                            errors: vec![format!("Spec file not found")],
                            order,
                        });
                        if !continue_on_error {
                            eprintln!("Error: Required spec not found. Use --continue-on-error to skip.");
                            std::process::exit(2);
                        }
                        continue;
                    }

                    // Run oas-verify verify on this spec
                    let output = Command::new(&oas_verify_bin)
                        .arg("verify")
                        .arg(spec_url)
                        .arg("--format")
                        .arg("json")
                        .output();

                    match output {
                        Ok(result) => {
                            let stdout = String::from_utf8_lossy(&result.stdout);
                            let stderr = String::from_utf8_lossy(&result.stderr);

                            // Parse validation output
                            if let Ok(report) = serde_json::from_str::<serde_json::Value>(&stdout) {
                                let issues = report["issues"].as_array();
                                let error_count = issues
                                    .map(|arr| arr.iter().filter(|i| {
                                        i["level"].as_str() == Some("ERROR")
                                    }).count())
                                    .unwrap_or(0);

                                total_tests += 1;
                                if error_count == 0 {
                                    passed_tests += 1;
                                    passed_specs += 1;
                                    println!("  ✓ Passed (no errors)");
                                } else {
                                    failed_tests += 1;
                                    failed_specs += 1;
                                    println!("  ✗ Failed ({} error(s))", error_count);
                                }

                                spec_results.push(SpecSuiteResult {
                                    spec_path: spec_url.clone(),
                                    passed: error_count == 0,
                                    total_tests: 1,
                                    passed_tests: if error_count == 0 { 1 } else { 0 },
                                    failed_tests: if error_count > 0 { 1 } else { 0 },
                                    errors: if error_count > 0 {
                                        issues.unwrap_or(&vec![])
                                            .iter()
                                            .filter_map(|i| i["message"].as_str().map(|s| s.to_string()))
                                            .collect()
                                    } else {
                                        vec![]
                                    },
                                    order,
                                });
                            } else {
                                // Could not parse output, assume failure
                                failed_specs += 1;
                                failed_tests += 1;
                                total_tests += 1;
                                println!("  ✗ Failed (could not parse validation output)");
                                spec_results.push(SpecSuiteResult {
                                    spec_path: spec_url.clone(),
                                    passed: false,
                                    total_tests: 1,
                                    passed_tests: 0,
                                    failed_tests: 1,
                                    errors: vec![stdout.to_string(), stderr.to_string()],
                                    order,
                                });
                            }

                            if !result.status.success() && !continue_on_error {
                                eprintln!("Error: Validation failed for spec: {}", spec_url);
                                std::process::exit(2);
                            }
                        }
                        Err(e) => {
                            failed_specs += 1;
                            failed_tests += 1;
                            total_tests += 1;
                            println!("  ✗ Failed (could not run validator: {})", e);
                            spec_results.push(SpecSuiteResult {
                                spec_path: spec_url.clone(),
                                passed: false,
                                total_tests: 1,
                                passed_tests: 0,
                                failed_tests: 1,
                                errors: vec![format!("Validator execution error: {}", e)],
                                order,
                            });

                            if !continue_on_error {
                                eprintln!("Error: Could not run validator for spec: {}", spec_url);
                                std::process::exit(2);
                            }
                        }
                    }

                    println!();
                }
            }

            // Step 5: Generate aggregated result
            let multi_result = MultiSpecSuiteResult {
                summary: MultiSpecSummary {
                    total_specs,
                    passed_specs,
                    failed_specs,
                    skipped_specs,
                    total_tests,
                    passed_tests,
                    failed_tests,
                },
                specs: spec_results,
            };

            // Step 6: Output results
            let result_json = match serde_json::to_string_pretty(&multi_result) {
                Ok(json) => json,
                Err(e) => {
                    eprintln!("Error serializing results: {}", e);
                    std::process::exit(2);
                }
            };

            if let Some(output_path) = output {
                if let Err(e) = std::fs::write(&output_path, result_json) {
                    eprintln!("Error writing to '{}': {}", output_path, e);
                    std::process::exit(2);
                }
                eprintln!("Results written to: {}", output_path);
            } else {
                println!("{}", result_json);
            }

            // Print summary
            println!();
            println!("Summary");
            println!("=======");
            println!("Specs: {} total, {} passed, {} failed, {} skipped",
                total_specs, passed_specs, failed_specs, skipped_specs
            );
            println!("Tests: {} total, {} passed, {} failed",
                total_tests, passed_tests, failed_tests
            );

            // Exit with error code if any specs failed
            if failed_specs > 0 && !continue_on_error {
                std::process::exit(1);
            }
        }
        Commands::Mock { spec, port, host, strategy, cors } => {
            let spec_path = Path::new(&spec);

            if !spec_path.exists() {
                eprintln!("Error: Spec file not found: {}", spec);
                std::process::exit(2);
            }

            // Load the OpenAPI spec
            let spec_value = match load_file(spec_path) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Error loading spec: {}", e);
                    std::process::exit(2);
                }
            };

            // Parse response strategy
            let response_strategy = match strategy.parse::<ResponseStrategy>() {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(2);
                }
            };

            // Build mock server configuration
            let config = MockServerConfig::new(spec)
                .with_host(host)
                .with_port(port)
                .with_strategy(response_strategy)
                .with_cors(cors);

            // Create and start the mock server
            let server = match MockServer::new(spec_value, config) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Error creating mock server: {}", e);
                    std::process::exit(2);
                }
            };

            // Run the server (this will block until interrupted)
            if let Err(e) = tokio::runtime::Runtime::new()
                .expect("Failed to create runtime")
                .block_on(server.run())
            {
                eprintln!("Server error: {}", e);
                std::process::exit(2);
            }
        }
    }
}
