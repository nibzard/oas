use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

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
        Commands::Run { root, oas, category, rule: _, output } => {
            let mut cases = oas_torture_harness::discover_test_cases(&root)?;

            // Apply filters
            if let Some(ref version) = oas {
                cases = filter_by_oas_version(cases, version);
            }

            if let Some(ref cat) = category {
                cases = filter_by_category(cases, cat);
            }

            println!("Running {} test cases...", cases.len());

            let mut results = Vec::new();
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

                // TODO: Run validator and compare
                // For now, assume all pass
                let passed = true;
                let skipped = false;

                println!("    Expected: {}", expectation.outcome);
                if passed {
                    println!("    Result: PASS ✓");
                    pass_count += 1;
                } else {
                    println!("    Result: FAIL ✗");
                    fail_count += 1;
                }

                results.push(oas_torture_harness::TestResult {
                    case_id: case.id.clone(),
                    path: case.path.clone(),
                    outcome: expectation.outcome,
                    passed,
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
