//! Command line entry point for cxdec-tools.

use cxdec_tools::pipeline::{RecoveryOptions, run_recover};
use cxdec_tools::process::dump::{DumpOptions, dump_archives};
use std::path::PathBuf;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

enum Command {
    Recover(RecoveryOptions),
    Dump(DumpOptions),
}

// Runs the command-line entry point.
fn main() {
    init_logger();

    let command = match parse_args() {
        Ok(command) => command,
        Err(e) => {
            usage();
            error!("{e}");
            std::process::exit(2);
        }
    };

    if let Err(e) = run(command) {
        error!("{e}");
        std::process::exit(1);
    }
}

// Initializes tracing output from the environment filter.
fn init_logger() {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("cxdec_tools=info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .compact()
        .init();
}

// Handles run behavior.
fn run(command: Command) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        Command::Recover(args) => run_recover(args),
        Command::Dump(args) => run_dump(args),
    }
}

// Handles run dump behavior.
fn run_dump(args: DumpOptions) -> Result<(), Box<dyn std::error::Error>> {
    let summary = dump_archives(args)?;
    info!(
        archives = summary.archives,
        entries = summary.entries,
        written = summary.written,
        "summary"
    );
    Ok(())
}

// Parses args.
fn parse_args() -> Result<Command, String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        usage();
        std::process::exit(0);
    }

    if args.len() != 5 {
        return Err(format!("expected 5 arguments, got {}", args.len()));
    }

    let mode = args[0].as_str();
    let game = args[1].clone();
    let hash_domain = args[2].clone();
    let input_dir = PathBuf::from(&args[3]);
    let output = PathBuf::from(&args[4]);

    match mode {
        "recover" => Ok(Command::Recover(RecoveryOptions {
            input_dir,
            output,
            game,
            hash_domain,
        })),
        "dump" => Ok(Command::Dump(DumpOptions {
            resource_dir: input_dir,
            output,
            game,
        })),
        _ => Err(format!("unknown mode: {mode}")),
    }
}

// Prints command-line usage information.
fn usage() {
    eprintln!("cxdec-tools <mode> <game_name> <hash_domain> <input_dir> <output_dir>");
    eprintln!();
    eprintln!("mode: recover | dump");
    eprintln!("recover auto-detects the game EXE from <input_dir>");
    eprintln!();
    eprintln!("note: dump accepts the unified argument layout but does not use <hash_domain>");
}
