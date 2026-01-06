use clap::{Parser, Subcommand};
use oas_verify::{
    VERSION,
    canonicalize,
    normalize::{detect_version, OasVersion, ParseVersionError},
    parse::load_file,
    rules::{RuleRegistry, Severity, ValidationIssue},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Verify { path, oas_version, format, strict, max_ref_depth: _, max_ref_count: _, allow_remote_ref: _ } => {
            let path = Path::new(&path);

            // Load the document
            let doc = match load_file(path) {
                Ok(doc) => doc,
                Err(e) => {
                    eprintln!("Error loading OpenAPI document: {}", e);
                    std::process::exit(2); // Configuration error: file not found or invalid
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
                                "OAS version detection failed: root 'openapi' field is missing. Specify --oas-version or add the openapi field.".to_string()
                            }
                            ParseVersionError::InvalidFieldType => {
                                "OAS version detection failed: root 'openapi' field must be a string.".to_string()
                            }
                            ParseVersionError::UnknownVersion(v) => {
                                format!("OAS version detection failed: unsupported version '{}'. Supported versions are 3.0, 3.1, 3.2.", v)
                            }
                        };
                        eprintln!("{}", msg);
                        std::process::exit(2); // Configuration error
                    }
                }
            } else {
                // Parse explicit version
                match OasVersion::from_str(&oas_version) {
                    Ok(v) => v,
                    Err(_) => {
                        eprintln!("Invalid --oas-version '{}'. Supported versions are 3.0, 3.1, 3.2, or 'auto'.", oas_version);
                        std::process::exit(2); // Configuration error
                    }
                }
            };

            // Run validation based on detected/specified version
            let registry = match version {
                OasVersion::V3_0 => RuleRegistry::new_oas30(),
                OasVersion::V3_1 => RuleRegistry::new_oas31(),
                OasVersion::V3_2 => {
                    eprintln!(
                        "OAS {} validation is not yet implemented. Only OAS 3.0 and 3.1 are currently supported.",
                        version.as_str()
                    );
                    std::process::exit(2); // Configuration error
                }
            };

            let issues = registry.validate(&doc);

            // Apply strict mode: convert WARN to ERROR
            let issues: Vec<ValidationIssue> = if strict {
                issues.into_iter().map(|mut issue| {
                    if issue.level == Severity::Warn {
                        issue.level = Severity::Error;
                    }
                    issue
                }).collect()
            } else {
                issues
            };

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
    }
}
