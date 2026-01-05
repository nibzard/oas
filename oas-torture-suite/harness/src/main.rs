use clap::{Parser, Subcommand};
use std::path::PathBuf;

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
    },
    /// Discover test cases without running
    Discover {
        /// Root directory to search for test cases (default: cases/)
        #[arg(short, long, default_value = "cases")]
        root: PathBuf,
    },
}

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
        Commands::Run { root, oas, category, rule: _ } => {
            let mut cases = oas_torture_harness::discover_test_cases(&root)?;

            // Apply filters
            if let Some(version) = oas {
                cases = filter_by_oas_version(cases, &version);
            }

            if let Some(cat) = category {
                cases = filter_by_category(cases, &cat);
            }

            println!("Running {} test cases...", cases.len());

            for case in &cases {
                println!("  - {} ({})", case.id, case.path.display());

                // Load expectation
                match oas_torture_harness::load_expectation(case) {
                    Ok(expect) => {
                        println!("    Expected: {}", expect.outcome);
                    }
                    Err(e) => {
                        eprintln!("    Error loading expectation: {}", e);
                    }
                }

                // TODO: Run validator and compare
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
