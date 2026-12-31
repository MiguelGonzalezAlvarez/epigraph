//! CLI binary entrypoint for `epigraph`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use epigraph::cli::{parse_args, run_command};

fn main() -> ExitCode {
    let args = std::env::args().skip(1);
    let command = match parse_args(args) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("error: {}", err.message);
            return ExitCode::from(err.exit_code() as u8);
        }
    };

    match run_command(command) {
        Ok(output) => {
            if output.ends_with('\n') {
                print!("{output}");
            } else {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {}", err.message);
            ExitCode::from(err.exit_code() as u8)
        }
    }
}
