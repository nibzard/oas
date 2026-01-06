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

        /// Output file for junit.xml (default: reports/junit.xml)
        #[arg(long, default_value = "reports/junit.xml")]
        junit: PathBuf,

        /// Stop on first test failure
        #[arg(long)]
        fail_fast: bool,

        /// Update expect.json with observed results (requires --i-know-what-im-doing)
        #[arg(long)]
        update_expect: bool,

        /// Required safety flag for --update-expect
        #[arg(long = "i-know-what-im-doing")]
        i_know_what_im_doing: bool,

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
        Commands::Run { root, oas, category, rule: _, output, failures, junit, fail_fast, update_expect, i_know_what_im_doing, validator } => {
            // Safety check for --update-expect
            if update_expect && !i_know_what_im_doing {
                eprintln!("Error: --update-expect requires --i-know-what-im-doing");
                eprintln!("This flag will overwrite expect.json files with observed results.");
                eprintln!("Use --i-know-what-im-doing to confirm you understand the risks.");
                std::process::exit(1);
            }

            let mut cases = oas_torture_harness::discover_test_cases(&root)?;

            // Apply filters
            if let Some(ref version) = oas {
                cases = filter_by_oas_version(cases, version);
            }

            if let Some(ref cat) = category {
                cases = filter_by_category(cases, cat);
            }

            println!("Running {} test cases...", cases.len());

            // Create validator adapter with provided path
            let validator_adapter = OasVerifyAdapter::new(validator, Vec::new());

            let mut results = Vec::new();
            let mut test_failures = Vec::new();
            let mut pass_count = 0;
            let mut fail_count = 0;
            let mut skipped_count = 0;
            let mut updated_expect_count = 0;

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

                // Update expect.json if --update-expect is set
                if update_expect {
                    let new_expectation = oas_torture_harness::Expectation {
                        outcome: if passed { "PASS".to_string() } else { "FAIL".to_string() },
                        errors: observed_errors.as_ref().map(|errs| errs.iter().map(|e| oas_torture_harness::ExpectedError {
                            rule_id: e.rule_id.clone(),
                            level: e.level.clone(),
                            json_pointer: e.json_pointer.clone(),
                            message_contains: Some(e.message.clone()),
                        }).collect()).unwrap_or_default(),
                    };

                    if let Err(e) = oas_torture_harness::write_expectation(case, &new_expectation) {
                        eprintln!("    Error writing expectation: {}", e);
                    } else {
                        println!("    Updated expect.json");
                        updated_expect_count += 1;
                    }
                }

                // Determine expected outcome (handle both upper and lowercase for compatibility)
                let expected_passed = expectation.outcome == "PASS" || expectation.outcome == "pass";
                let test_passed = passed == expected_passed;
                let skipped = false;

                println!("    Expected: {}", expectation.outcome);
                println!("    Observed: {}", if passed { "PASS" } else { "FAIL" });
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
                        observed_outcome: if passed { "PASS".to_string() } else { "FAIL".to_string() },
                        mismatch_type: "outcome_mismatch".to_string(),
                        expected_errors: if !expectation.errors.is_empty() {
                            Some(expectation.errors.clone())
                        } else {
                            None
                        },
                        observed_errors: observed_errors.clone(),
                    });

                    // Fail-fast: stop on first failure
                    if fail_fast {
                        eprintln!("\nFail-fast enabled: stopping after first failure");
                        break;
                    }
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

            // Print update-expect summary if applicable
            if update_expect {
                println!("Updated {} expect.json files", updated_expect_count);
            }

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

            // Write JUnit report
            if let Some(parent) = junit.parent() {
                std::fs::create_dir_all(parent)?;
            }
            oas_torture_harness::write_junit_report(&junit, &report)?;
            println!("JUnit report written to: {}", junit.display());

            // Exit with error code if there were failures
            if fail_count > 0 {
                std::process::exit(1);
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
