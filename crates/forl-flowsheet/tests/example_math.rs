//! No example takes a power, a logarithm or an angle from the platform's own library (RC-33.76), and no file that an example shares with a test
//! does. Those of Linux and macOS differ in the last digit of some numbers, and so did 27 numbers of a day of the refinery. `xtask check-libm` asks
//! the same of the crates' libraries and reads neither examples nor tests. FrankenSim's functions (`forl_flowsheet::network::det`) give the same
//! digits on both.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The functions that `xtask check-libm` forbids in a library.
const PLATFORM: [&str; 26] = [
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "powi", "sin", "cos",
    "tan", "asin", "acos", "atan", "atan2", "sin_cos", "sinh", "cosh", "tanh", "asinh", "acosh",
    "atanh", "cbrt", "hypot",
];

/// Line from 1 and name of each platform function that the code calls or hands on.
fn from_the_platform(source: &str) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (row, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap();
        for name in PLATFORM {
            let called = code.contains(&format!(".{name}("));
            let handed_on = code.split(&format!("f64::{name}")).skip(1).any(|rest| {
                !rest.starts_with(|next: char| next.is_ascii_alphanumeric() || next == '_')
            });
            if called || handed_on {
                found.push((row + 1, name));
            }
        }
    }
    found
}

/// Every Rust file below a folder, and every file that one of them takes in by its path, such as a module that a test has too.
fn sources(folder: &Path, into: &mut BTreeSet<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|kind| kind == "rs") {
            taken_in(&path, into);
        }
    }
}

fn taken_in(path: &Path, into: &mut BTreeSet<PathBuf>) {
    let path = path.canonicalize().unwrap();
    if !into.insert(path.clone()) {
        return;
    }
    let folder = path.parent().unwrap();
    for line in std::fs::read_to_string(&path).unwrap().lines() {
        let other = line.trim().strip_prefix("#[path = \"");
        if let Some(other) = other.and_then(|rest| rest.strip_suffix("\"]")) {
            taken_in(&folder.join(other), into);
        }
    }
}

#[test]
fn no_example_uses_the_platforms_functions() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut examples = BTreeSet::new();
    // The refinery from crude is a library since RC-57, and `xtask check-libm` does not read that crate, because it is no kernel.
    let folders = [
        "forl-flowsheet/examples",
        "forl-unitops/examples",
        "forl-archetype/src",
    ];
    for folder in folders {
        sources(&crates.join(folder), &mut examples);
    }
    println!("number files: {}", examples.len());
    let shared = examples
        .iter()
        .filter(|path| path.ends_with("forl-archetype/src/site/crudes.rs"));
    assert_eq!(shared.count(), 1, "the refinery's crude is no longer read");
    for path in examples {
        let found = from_the_platform(&std::fs::read_to_string(&path).unwrap());
        assert!(found.is_empty(), "{}: {found:?}", path.display());
    }
}

#[test]
fn a_planted_function_is_found_and_frankensims_is_not() {
    let source = "let a = (x * 1.8).cbrt() / gravity;
let b = det::exp(det::ln(x) / 3.0);
// x.ln() in a comment
let c = all.map(f64::ln_1p);
let d = x.sqrt();
";
    assert_eq!(from_the_platform(source), vec![(1, "cbrt"), (4, "ln_1p")]);
}
