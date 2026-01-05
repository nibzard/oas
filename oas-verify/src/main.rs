use clap::{Parser, Subcommand};
use oas_verify::{
    VERSION,
    canonicalize,
    normalize::{detect_version, OasVersion, ParseVersionError},
    parse::load_file,
    ref_resolve::RemoteRefAllowlist,
    rules::{RuleRegistry, Severity, ValidationIssue},
};
use serde::{Deserialize, Serialize};
use std::path::Path;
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Verify { path, oas_version, format, strict, max_ref_depth: _, max_ref_count: _, allow_remote_ref: _ } => {
            let path = Path::new(&path);

            // Load the document
            let doc = load_file(path)?;

            // Determine OAS version
            let version = if oas_version == "auto" {
                // Auto-detect version from document
                detect_version(&doc).map_err(|e| {
                    match e {
                        ParseVersionError::MissingOpenApiField => {
                            format!("OAS version detection failed: root 'openapi' field is missing. Specify --oas-version or add the openapi field.")
                        }
                        ParseVersionError::InvalidFieldType => {
                            format!("OAS version detection failed: root 'openapi' field must be a string.")
                        }
                        ParseVersionError::UnknownVersion(v) => {
                            format!("OAS version detection failed: unsupported version '{}'. Supported versions are 3.0, 3.1, 3.2.", v)
                        }
                    }
                })?
            } else {
                // Parse explicit version
                OasVersion::from_str(&oas_version).map_err(|_| {
                    format!("Invalid --oas-version '{}'. Supported versions are 3.0, 3.1, 3.2, or 'auto'.", oas_version)
                })?
            };

            // Run validation based on detected/specified version
            let registry = match version {
                OasVersion::V3_1 => RuleRegistry::new_oas31(),
                _ => {
                    return Err(format!(
                        "OAS {} validation is not yet implemented. Only OAS 3.1 is currently supported.",
                        version.as_str()
                    ).into());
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
                println!("{}", serde_json::to_string_pretty(&issues)?);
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
                println!("{}", serde_json::to_string(&result)?);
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

            // Exit with error code if validation failed
            if !issues.is_empty() {
                std::process::exit(1);
            }

            Ok(())
        }
        Commands::Canon { path } => {
            let path = Path::new(&path);

            // Load the document
            let doc = load_file(path)?;

            // Output canonical JSON (RFC 8785)
            let canonical = canonicalize::canonicalize(&doc);
            println!("{}", canonical);

            Ok(())
        }
        Commands::Fingerprint { path } => {
            let path = Path::new(&path);

            // Generate fingerprint output
            let output = oas_verify::fingerprint::fingerprint_output_from_path(path)?;

            // Output as JSON
            println!("{}", serde_json::to_string_pretty(&output)?);

            Ok(())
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
                return Err(format!(
                    "Harness binary not found at {}. Please build the harness first with: cd {} && cargo build --bin harness",
                    harness_bin.display(),
                    suite_path.join("harness").display()
                ).into());
            }

            println!("Running torture suite from: {}", suite_path.display());
            println!("Using harness: {}", harness_bin.display());

            let status = Command::new(&harness_bin)
                .arg("run")
                .current_dir(suite_path)
                .status()?;

            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }

            Ok(())
        }
    }
}
