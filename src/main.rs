//! Command line entry point for cxdec-tools.

use cxdec_tools::pipeline::{RecoveryOptions, run_recover};
use cxdec_tools::process::dump::{DumpOptions, dump_archives};
use std::path::PathBuf;
use tracing::info;
use tracing_subscriber::EnvFilter;

enum Command {
    Recover(RecoveryOptions),
    Dump(DumpOptions),
}

// Runs the command-line entry point.
fn main() {
    init_logger();
    let command = parse_args().unwrap();
    run(command).unwrap();
}

// Initializes tracing output from the environment filter.
fn init_logger() {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("cxdec_tools=info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_file(true)
        .with_line_number(true)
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
fn parse_args() -> Result<Command, Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        usage();
        std::process::exit(0);
    }

    if args.is_empty() {
        usage();
        return Err("missing mode".into());
    }

    let mode = args[0].as_str();
    match mode {
        "recover" if args.len() == 4 => {
            let hash_domain = args[1].clone();
            let input_dir = PathBuf::from(&args[2]);
            let output = PathBuf::from(&args[3]);
            Ok(Command::Recover(RecoveryOptions {
                input_dir,
                output,
                hash_domain,
            }))
        }
        "dump" if args.len() == 3 => {
            let resource_dir = PathBuf::from(&args[1]);
            let output = PathBuf::from(&args[2]);
            Ok(Command::Dump(DumpOptions {
                resource_dir,
                output,
            }))
        }
        "recover" => {
            usage();
            Err(format!("recover expects 3 arguments, got {}", args.len() - 1).into())
        }
        "dump" => {
            usage();
            Err(format!("dump expects 2 arguments, got {}", args.len() - 1).into())
        }
        _ => {
            usage();
            Err(format!("unknown mode: {mode}").into())
        }
    }
}

// Prints command-line usage information.
fn usage() {
    eprintln!("cxdec-tools recover <hash_domain> <input_dir> <output_dir>");
    eprintln!("cxdec-tools dump <input_dir> <output_dir>");
    eprintln!();
    eprintln!("mode: recover | dump");
    eprintln!("the Magalumina scheme is derived from the game EXE resources");
}
