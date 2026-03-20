//! Power of Ten linter CLI.

mod check;
mod discover;
mod init;

use clap::{Parser, Subcommand, ValueEnum};

/// Output format for diagnostics.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    /// Human-readable terminal output with colours.
    Terminal,
    /// Machine-readable JSON output.
    Json,
}

#[derive(Parser)]
#[command(name = "pot", about = "Power of Ten linter — safety-critical code checker")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run Power of Ten compliance checks.
    Check {
        /// Only run specific rules (comma-separated numbers).
        #[arg(long, value_delimiter = ',')]
        rule: Option<Vec<u8>>,
        /// Only check a specific language (python, rust, typescript).
        #[arg(long)]
        lang: Option<String>,
        /// Output format.
        #[arg(long, value_enum, default_value_t = OutputFormat::Terminal)]
        format: OutputFormat,
        /// Directory to check (default: current directory).
        #[arg(default_value = ".")]
        path: String,
    },
    /// Initialize Power of Ten compliance in this project.
    Init {
        /// Override language detection (comma-separated).
        #[arg(long, value_delimiter = ',')]
        lang: Option<Vec<String>>,
        /// Fix existing configs to match Power of Ten.
        #[arg(long)]
        fix: bool,
        /// Directory to initialize (default: current directory).
        #[arg(default_value = ".")]
        path: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Check {
            rule,
            lang,
            format,
            path,
        } => {
            check::run(&path, rule, lang, format);
        }
        Commands::Init { lang, fix, path } => {
            init::run(&path, lang, fix);
        }
    }
}
