//! The `xtask` binary. Usage: `cargo run -p xtask -- help`.
#![forbid(unsafe_code)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(xtask::cli::run(&args));
}
