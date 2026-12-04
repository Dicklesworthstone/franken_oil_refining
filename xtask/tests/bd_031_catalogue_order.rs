//! BD-031 property test: the generated refusal catalogue does not depend on the order of the registry's rows. Run:
//! `cargo test -p xtask --test bd_031_catalogue_order`.
//!
//! The live `registries/refusals.toml` and `registries/aliases.toml` are split into their `[[...]]` blocks, the blocks
//! are shuffled under fixed seeds (rows, subcases, aliases and tombstones interleaved), and the real generator
//! (`scripts/registry/generate_refusals.py`) runs on each shuffled copy. The outputs must equal the output for the
//! unshuffled files line for line, except the two header lines recording the sources' sha256, which must differ
//! (otherwise the shuffle changed nothing). It needs `python3` with `tomllib` (3.11+); without it the test fails and
//! says so, rather than passing having checked nothing.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the repository root")
        .to_path_buf()
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The file's header (everything before the first `[[` line) and its `[[...]]` blocks, each block running to the next.
fn blocks(text: &str) -> (String, Vec<String>) {
    let (mut header, mut out) = (String::new(), Vec::<String>::new());
    for line in text.split_inclusive('\n') {
        if line.starts_with("[[") {
            out.push(String::new());
        }
        match out.last_mut() {
            Some(b) => b.push_str(line),
            None => header.push_str(line),
        }
    }
    (header, out)
}

/// `text` with its blocks in a seeded Fisher–Yates order. Every block ends in a newline after the shuffle.
fn shuffled(text: &str, seed: u64) -> String {
    let (header, mut b) = blocks(text);
    for x in &mut b {
        if !x.ends_with('\n') {
            x.push('\n');
        }
    }
    let mut r = Rng(seed);
    for i in (1..b.len()).rev() {
        let j = (r.next() % (i as u64 + 1)) as usize;
        b.swap(i, j);
    }
    header + &b.concat()
}

/// Generate the catalogue from `refusals` and `aliases` in a scratch root; returns its lines.
fn generate(tag: &str, refusals: &str, aliases: &str) -> Vec<String> {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd_031_order_{tag}"));
    let registries = scratch.join("registries");
    let out_dir = scratch.join("crates/forl-types/src");
    for d in [&registries, &out_dir] {
        std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("create {}: {e}", d.display()));
    }
    std::fs::write(registries.join("refusals.toml"), refusals).expect("write refusals.toml");
    std::fs::write(registries.join("aliases.toml"), aliases).expect("write aliases.toml");
    let o = Command::new("python3")
        .arg(root().join("scripts/registry/generate_refusals.py"))
        .arg("--root")
        .arg(&scratch)
        .output()
        .unwrap_or_else(|e| panic!("this test needs python3 with tomllib (3.11+): {e}"));
    assert!(
        o.status.success(),
        "{tag}: the generator failed ({:?}): {}",
        o.status.code(),
        String::from_utf8_lossy(&o.stderr)
    );
    let generated = std::fs::read_to_string(out_dir.join("refusal_catalogue_generated.rs"))
        .expect("the catalogue");
    generated.lines().map(str::to_owned).collect()
}

fn is_digest_line(l: &str) -> bool {
    l.starts_with("// refusals.toml sha256: ") || l.starts_with("// aliases.toml sha256: ")
}

#[test]
fn catalogue_is_independent_of_registry_row_order() {
    let refusals =
        std::fs::read_to_string(root().join("registries/refusals.toml")).expect("refusals.toml");
    let aliases =
        std::fs::read_to_string(root().join("registries/aliases.toml")).expect("aliases.toml");
    let (_, refusal_blocks) = blocks(&refusals);
    let (_, alias_blocks) = blocks(&aliases);
    assert!(
        refusal_blocks.len() > 200 && alias_blocks.len() > 10,
        "the live registry's blocks"
    );

    let base = generate("original", &refusals, &aliases);
    assert_eq!(
        base.iter().filter(|l| is_digest_line(l)).count(),
        2,
        "two digest lines"
    );
    for seed in [1u64, 0x31, 0xDEAD_BEEF] {
        let (r, a) = (
            shuffled(&refusals, seed),
            shuffled(&aliases, seed ^ 0xA11A5),
        );
        assert_ne!(
            blocks(&r).1,
            refusal_blocks,
            "seed {seed}: the shuffle moved the refusal blocks"
        );
        let got = generate(&format!("seed_{seed}"), &r, &a);
        assert_eq!(got.len(), base.len(), "seed {seed}: line count");
        let mut digests_differ = 0;
        for (n, (g, b)) in got.iter().zip(&base).enumerate() {
            if is_digest_line(b) {
                assert!(is_digest_line(g), "seed {seed}: line {n} is a digest line");
                digests_differ += usize::from(g != b);
            } else {
                assert_eq!(g, b, "seed {seed}: line {} differs", n + 1);
            }
        }
        assert_eq!(
            digests_differ, 2,
            "seed {seed}: both shuffled sources hash differently"
        );
        println!(
            "{{\"bead\":\"BD-031\",\"test\":\"catalogue_order\",\"seed\":{seed},\"lines\":{},\"refusal_blocks\":{},\"alias_blocks\":{}}}",
            got.len(),
            refusal_blocks.len(),
            alias_blocks.len()
        );
    }
}
