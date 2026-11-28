//! The `covenant` binary. A thin shell over `covenant-engine`; no logic lives here.

use clap::{ArgAction, CommandFactory, FromArgMatches, Parser};
use covenant_model::PRODUCT_NAME;

#[derive(Parser)]
#[command(name = "covenant", disable_version_flag = true)]
struct Cli {
    /// Print version
    #[arg(short = 'V', long = "version", action = ArgAction::SetTrue)]
    version: bool,
}

fn main() {
    let about =
        format!("{PRODUCT_NAME}: contract-first workspace for agent-assisted software engineering");
    let matches = Cli::command().about(about).get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    if cli.version {
        println!("{PRODUCT_NAME} {}", env!("CARGO_PKG_VERSION"));
    }
}
