//! Hands the compiler's own name to the program, so that a measurement can say what it was built with.
use std::process::Command;

fn main() {
    let rustc = std::env::var("RUSTC").expect("cargo names the compiler");
    let said = Command::new(rustc)
        .arg("-V")
        .output()
        .expect("the compiler answers");
    println!(
        "cargo::rustc-env=SPIKE_TOOLCHAIN={}",
        String::from_utf8_lossy(&said.stdout).trim()
    );
    println!("cargo::rerun-if-changed=build.rs");
}
