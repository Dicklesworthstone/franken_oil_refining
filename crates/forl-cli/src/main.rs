//! `forl`: FORL's finished parts, called by name (RC-58). `forl` alone says what there is.
#![forbid(unsafe_code)]

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let answer = forl_cli::answer(&args);
    // Whoever reads may stop early, as `head` does. That is no failure of ours.
    let _ = std::io::stdout().write_all(answer.out.as_bytes());
    let _ = std::io::stderr().write_all(answer.err.as_bytes());
    ExitCode::from(answer.exit)
}
