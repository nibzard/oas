use clap::{Parser, Subcommand};
use oas_verify::{VERSION, report::ValidationReport};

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Verify { path, oas_version, format } => {
            println!("Validating: {} (OAS: {}, format: {})", path, oas_version, format);
            // TODO: Implement validation
            Ok(())
        }
        Commands::Canon { path } => {
            println!("Canonicalizing: {}", path);
            // TODO: Implement canonicalization
            Ok(())
        }
        Commands::Fingerprint { path } => {
            println!("Fingerprinting: {}", path);
            // TODO: Implement fingerprinting
            Ok(())
        }
        Commands::Suite { suite_path } => {
            println!("Running suite from: {}", suite_path);
            // TODO: Implement suite runner
            Ok(())
        }
    }
}
