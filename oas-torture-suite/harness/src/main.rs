use clap::{Parser, Subcommand};
use std::path::PathBuf;
use oas_torture_harness::adapters::OasVerifyAdapter;
use oas_torture_harness::adapters::validator::ValidatorAdapter;

#[derive(Parser)]
#[command(name = "harness")]
#[command(about = "Torture Suite test runner", long_about = None)]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Discover and run test cases
    Run {
        /// Root directory to search for test cases (default: cases/)
        #[arg(short, long, default_value = "cases")]
        root: PathBuf,

        /// Filter by OAS version
        #[arg(long)]
        oas: Option<String>,

        /// Filter by category
        #[arg(long)]
        category: Option<String>,

        /// Filter by rule ID
        #[arg(long)]
        rule: Option<String>,

        /// Output file for summary.json (default: reports/summary.json)
        #[arg(long, default_value = "reports/summary.json")]
        output: PathBuf,

        /// Output file for failures.json (default: reports/failures.json)
        #[arg(long, default_value = "reports/failures.json")]
        failures: PathBuf,

        /// Path to oas-verify binary (default: oas-verify)
        #[arg(long, default_value = "oas-verify")]
        validator: String,
    },
    /// Discover test cases without running
    Discover {
        /// Root directory to search for test cases (default: cases/)
        #[arg(short, long, default_value = "cases")]
        root: PathBuf,
    },
}

const SUITE_NAME: &str = "oas-torture-suite";
const SUITE_VERSION: &str = "0.1.0";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Discover { root } => {
            let cases = oas_torture_harness::discover_test_cases(&root)?;

            println!("Discovered {} test cases:", cases.len());
            for case in &cases {
                println!("  - {} ({})", case.id, case.path.display());
            }

            Ok(())
        }
        Commands::Run { root, oas, category, rule: _, output, failures, validator: _ } => {
            let mut cases = oas_torture_harness::discover_test_cases(&root)?;

            // Apply filters
            if let Some(ref version) = oas {
                cases = filter_by_oas_version(cases, version);
            }

            if let Some(ref cat) = category {
                cases = filter_by_category(cases, cat);
            }

            println!("Running {} test cases...", cases.len());

            // Create validator adapter
            let validator_adapter = OasVerifyAdapter::default_path();

            let mut results = Vec::new();
            let mut test_failures = Vec::new();
            let mut pass_count = 0;
            let mut fail_count = 0;
            let mut skipped_count = 0;

            for case in &cases {
                println!("  - {} ({})", case.id, case.path.display());

                // Load expectation
                let expectation = match oas_torture_harness::load_expectation(case) {
                    Ok(expect) => expect,
                    Err(e) => {
                        eprintln!("    Error loading expectation: {}", e);
                        skipped_count += 1;
                        continue;
                    }
                };

                // Find OpenAPI file
                let openapi_path = case.path.join("openapi.yaml");
                let openapi_path = if openapi_path.exists() {
                    openapi_path
                } else {
                    case.path.join("openapi.json")
                };

                // Run validator
                let result = validator_adapter.validate(&openapi_path);
                let (passed, validator_errors) = match result {
                    Ok(r) => (r.passed, Some(r.errors)),
                    Err(e) => {
                        eprintln!("    Validation error: {}", e);
                        skipped_count += 1;
                        continue;
                    }
                };

                // Convert validator errors to observed errors
                let observed_errors: Option<Vec<oas_torture_harness::ObservedError>> =
                    validator_errors.map(|errs| errs.into_iter().map(|e| oas_torture_harness::ObservedError {
                        rule_id: e.rule_id,
                        level: e.level,
                        json_pointer: e.json_pointer,
                        message: e.message,
                    }).collect());

                // Determine expected outcome
                let expected_passed = expectation.outcome == "pass";
                let test_passed = passed == expected_passed;
                let skipped = false;

                println!("    Expected: {}", expectation.outcome);
                println!("    Observed: {}", if passed { "pass" } else { "fail" });
                if test_passed {
                    println!("    Result: PASS ✓");
                    pass_count += 1;
                } else {
                    println!("    Result: FAIL ✗");
                    fail_count += 1;

                    // Add to failures report
                    test_failures.push(oas_torture_harness::TestFailure {
                        case_id: case.id.clone(),
                        path: case.path.clone(),
                        expected_outcome: expectation.outcome.clone(),
                        observed_outcome: if passed { "pass".to_string() } else { "fail".to_string() },
                        mismatch_type: "outcome_mismatch".to_string(),
                        expected_errors: if !expectation.errors.is_empty() {
                            Some(expectation.errors.clone())
                        } else {
                            None
                        },
                        observed_errors: observed_errors.clone(),
                    });
                }

                results.push(oas_torture_harness::TestResult {
                    case_id: case.id.clone(),
                    path: case.path.clone(),
                    outcome: expectation.outcome,
                    passed: test_passed,
                    skipped,
                });
            }

            // Create summary report
            let total = pass_count + fail_count;
            let summary = oas_torture_harness::Summary {
                suite_version: SUITE_VERSION.to_string(),
                suite_name: SUITE_NAME.to_string(),
                total,
                pass: pass_count,
                fail: fail_count,
                skipped: skipped_count,
                filter_oas: oas,
                filter_category: category,
                filter_rule: None,
            };

            let report = oas_torture_harness::SummaryReport {
                summary,
                results,
            };

            // Ensure output directory exists
            if let Some(parent) = output.parent() {
                std::fs::create_dir_all(parent)?;
            }

            // Write summary report
            oas_torture_harness::write_summary_report(&output, &report)?;
            println!("\nSummary written to: {}", output.display());
            println!("  Total: {}, Pass: {}, Fail: {}, Skipped: {}",
                total, pass_count, fail_count, skipped_count);

            // Write failures report if any failures
            if !test_failures.is_empty() {
                // Ensure failures output directory exists
                if let Some(parent) = failures.parent() {
                    std::fs::create_dir_all(parent)?;
                }

                let failures_report = oas_torture_harness::FailuresReport {
                    suite_version: SUITE_VERSION.to_string(),
                    suite_name: SUITE_NAME.to_string(),
                    validator_name: validator_adapter.name().to_string(),
                    total_failures: test_failures.len(),
                    failures: test_failures,
                };

                oas_torture_harness::write_failures_report(&failures, &failures_report)?;
                println!("Failures written to: {}", failures.display());
            }

            Ok(())
        }
    }
}

fn filter_by_oas_version(cases: Vec<oas_torture_harness::TestCase>, version: &str) -> Vec<oas_torture_harness::TestCase> {
    cases.into_iter()
        .filter(|case| {
            match oas_torture_harness::load_tags(case) {
                Ok(tags) => tags.oas_version == version,
                Err(_) => false,
            }
        })
        .collect()
}

fn filter_by_category(cases: Vec<oas_torture_harness::TestCase>, category: &str) -> Vec<oas_torture_harness::TestCase> {
    cases.into_iter()
        .filter(|case| {
            match oas_torture_harness::load_tags(case) {
                Ok(tags) => tags.category.as_deref() == Some(category),
                Err(_) => false,
            }
        })
        .collect()
}
