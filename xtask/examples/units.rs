//! Writes what forl-qty's one table of units gives (BD-043.1): `registries/units.toml`, and the table between the marks in
//! `crates/forl-qty/CONTRACT.md`. With `--check` it writes nothing. The files are those below
//! the current folder, or below `--root DIR`.
//!
//! Exits: 0 both are as the table says; 8 (`--check`) one is not; 5 a file cannot be read or written; 2 anything else.
#![forbid(unsafe_code)]

use std::process::exit;

const REGISTRY: &str = "registries/units.toml";
const CONTRACT: &str = "crates/forl-qty/CONTRACT.md";
const BEGIN: &str = "<!-- units: begin -->\n";
const END: &str = "<!-- units: end -->\n";

fn stop(code: i32, what: String) -> ! {
    eprintln!("units: {what}");
    exit(code)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (check, root) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => (false, "."),
        ["--check"] => (true, "."),
        ["--check", "--root", dir] => (true, dir),
        _ => stop(2, "usage: units [--check [--root DIR]]".into()),
    };
    if let Err(e) = std::env::set_current_dir(root) {
        stop(5, format!("{root}: {e}"));
    }
    let read = |path: &str| {
        std::fs::read_to_string(path).unwrap_or_else(|e| stop(5, format!("{path}: {e}")))
    };
    let contract = read(CONTRACT);
    let marked = contract
        .split_once(BEGIN)
        .and_then(|(before, rest)| Some((before, rest.split_once(END)?.1)));
    let Some((before, after)) = marked else {
        stop(2, format!("{CONTRACT} has no marks for the table"));
    };
    let table = forl_qty::contract_table();
    let mut stale = 0;
    for (path, text) in [
        (REGISTRY, forl_qty::registry_toml()),
        (CONTRACT, format!("{before}{BEGIN}{table}{END}{after}")),
    ] {
        // A registry that is not there yet is written, and is stale to `--check`.
        if std::fs::read_to_string(path).is_ok_and(|now| now == text) {
            println!("{path}: as the table says");
        } else if check {
            println!("{path}: not what crates/forl-qty/src/units.rs gives");
            stale += 1;
        } else {
            std::fs::write(path, text).unwrap_or_else(|e| stop(5, format!("{path}: {e}")));
            println!("{path}: written");
        }
    }
    if stale > 0 {
        exit(8);
    }
}
