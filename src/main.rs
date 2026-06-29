mod lib;

use std::env;
use std::process::ExitCode;

use crate::lib::{parse_args, run, KsortError};

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(error.exit_code())
        }
    }
}

fn execute() -> Result<(), KsortError> {
    let config = parse_args(env::args().skip(1))?;
    let output = run(&config)?;
    print!("{output}");
    Ok(())
}
