//! The `covenant` binary. A thin shell over `covenant-engine`; no logic lives here.

use std::process::ExitCode;

use clap::{ArgAction, CommandFactory, FromArgMatches, Parser, Subcommand};
use covenant_engine::{EngineError, InitReport, LintReport, NewReport, ShowReport};
use covenant_model::PRODUCT_NAME;
use serde::Serialize;

#[derive(Parser)]
#[command(name = "covenant", disable_version_flag = true)]
struct Cli {
    /// Print version
    #[arg(short = 'V', long = "version", action = ArgAction::SetTrue)]
    version: bool,

    /// Print the typed, versioned JSON result instead of text
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Create covenant.toml, the obligations directory, .covenant/evidence/ and policy.toml
    Init,
    /// Scaffold an obligation file with every block and TODO placeholders
    New {
        /// Obligation id, dotted lowercase (e.g. sorted.insert_sorted)
        id: String,
        /// <language>:<module path>:<attribute>
        #[arg(long)]
        target: String,
    },
    /// Structural lint of all obligations, or of one
    Lint {
        /// Only report on this obligation
        id: Option<String>,
    },
    /// Print the parsed model and its contract hash
    Show {
        /// Obligation id
        id: String,
    },
}

fn command() -> clap::Command {
    Cli::command().about(format!(
        "{PRODUCT_NAME}: contract-first workspace for agent-assisted software engineering"
    ))
}

fn main() -> ExitCode {
    let matches = command().get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    if cli.version {
        println!("{PRODUCT_NAME} {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let Some(cmd) = cli.command else {
        let _ = command().print_help();
        return ExitCode::from(2);
    };
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(e) => {
            eprintln!("error: cannot read the current directory: {e}");
            return ExitCode::from(4);
        }
    };

    let json = cli.json;
    let result = match cmd {
        Command::Init => covenant_engine::init(&root).map(|r| print_init(&r, json)),
        Command::New { id, target } => {
            covenant_engine::new_obligation(&root, &id, &target).map(|r| print_new(&r, json))
        }
        Command::Lint { id } => {
            covenant_engine::lint(&root, id.as_deref()).map(|r| print_lint(&r, json))
        }
        Command::Show { id } => covenant_engine::show(&root, &id).map(|r| print_show(&r, json)),
    };
    match result {
        Ok(code) => code,
        Err(EngineError::Findings(report)) => print_lint(&report, json),
        Err(e) => {
            if json {
                print_json(&e.report());
            } else {
                eprintln!("error: {e}");
            }
            ExitCode::from(e.exit_code())
        }
    }
}

fn print_json<T: Serialize>(value: &T) {
    match serde_json::to_string_pretty(value) {
        Ok(text) => println!("{text}"),
        Err(e) => eprintln!("error: cannot serialize the result: {e}"),
    }
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("{n} {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn print_init(r: &InitReport, json: bool) -> ExitCode {
    if json {
        print_json(r);
    } else {
        for path in &r.created {
            println!("created  {path}");
        }
        for path in &r.existing {
            println!("exists   {path}");
        }
    }
    ExitCode::SUCCESS
}

fn print_new(r: &NewReport, json: bool) -> ExitCode {
    if json {
        print_json(r);
    } else {
        println!("created  {}", r.path);
    }
    ExitCode::SUCCESS
}

fn print_lint(r: &LintReport, json: bool) -> ExitCode {
    if json {
        print_json(r);
    } else {
        for d in &r.diagnostics {
            println!("{d}");
        }
        println!(
            "{}, {}, {}",
            plural(r.errors, "error"),
            plural(r.warnings, "warning"),
            plural(r.files, "file")
        );
    }
    if r.has_errors() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn print_show(r: &ShowReport, json: bool) -> ExitCode {
    if json {
        print_json(r);
        return ExitCode::SUCCESS;
    }
    let o = &r.obligation;
    let names = |v: Vec<&str>| {
        if v.is_empty() {
            "(none)".to_string()
        } else {
            v.join(", ")
        }
    };
    println!("id             {}", o.id);
    println!("file           {}", o.file);
    println!("target         {}", o.target);
    match &o.witness {
        Some(w) => println!("witness        {w}"),
        None => println!("witness        (none)"),
    }
    println!("tier           {}", o.tier);
    println!("contract_hash  {}", r.contract_hash);
    println!("signature      {}", o.signature);
    println!("requires       {} block(s)", o.requires.len());
    println!(
        "ensures        {}",
        names(o.ensures.iter().map(|c| c.name.as_str()).collect())
    );
    println!(
        "raises         {}",
        names(o.raises.iter().map(|c| c.name.as_str()).collect())
    );
    if o.modifies.is_nothing() {
        println!("modifies       nothing");
    } else {
        println!("modifies       {}", o.modifies.params.join(", "));
    }
    println!(
        "generators     {}",
        names(o.generators.0.keys().map(String::as_str).collect())
    );
    println!("helpers        {} block(s)", o.helpers.len());
    ExitCode::SUCCESS
}
