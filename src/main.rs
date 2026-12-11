#![forbid(unsafe_code)]
use sigmaos_true::run;
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(run(&env::args().skip(1).collect::<Vec<_>>()) as u8)
}
