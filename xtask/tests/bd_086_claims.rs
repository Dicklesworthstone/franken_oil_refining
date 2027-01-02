//! BD-086: `xtask check-forl-claims` over real files. The repository's own registers, claims and tracker pass. A copy with one
//! planted fault ends with exit 8 and the rule's id, or with exit 5 when a file does not load. `--import` takes a gate's
//! record to the end of the file of runs byte for byte.
//!
//! What green does not prove: that any gate was run. The rules themselves are tested in `crates/forl-vv/tests/bd_086.rs`.
//!
//! Run: `cargo test -p xtask --features vv --test bd_086_claims`.
#![cfg(feature = "vv")]

#[path = "support/scratch.rs"]
mod scratch;

use scratch::Scratch;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const FILES: [&str; 8] = [
    "forl-claims.json",
    "registries/crates.toml",
    "registries/gate_runs.toml",
    "registries/gates.toml",
    "registries/milestones.toml",
    "registries/oracles.toml",
    "evidence/BD-024/gate_run_ref.json",
    "evidence/BD-024/gate_run_ref-25f1337.json",
];
const RUNS: &str = "registries/gate_runs.toml";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The tracker export: `$FORL_BD024_ISSUES` (relative to the repository root), else `.beads/issues.jsonl`, as BD-024's
/// tests read it.
fn issues() -> String {
    let named = std::env::var("FORL_BD024_ISSUES");
    let path = repo().join(named.unwrap_or_else(|_| ".beads/issues.jsonl".into()));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A folder with copies of the files that the command reads.
struct Copy(Scratch);

impl Copy {
    fn new(name: &str) -> Self {
        let root = Scratch::in_target(&format!("bd_086_claims-{name}"));
        for file in FILES {
            let to = root.join(file);
            std::fs::create_dir_all(to.parent().expect("a parent")).expect("a folder");
            std::fs::copy(repo().join(file), to).unwrap_or_else(|e| panic!("{file}: {e}"));
        }
        std::fs::create_dir_all(root.join(".beads")).expect("a folder");
        std::fs::write(root.join(".beads/issues.jsonl"), issues()).expect("the tracker's export");
        Self(root)
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    }

    fn edit(&self, file: &str, change: impl Fn(&str) -> String) {
        let (before, path) = (self.read(file), self.0.join(file));
        let after = change(&before);
        assert_ne!(after, before, "the planted edit of {file} changed nothing");
        std::fs::write(path, after).expect("write");
    }

    /// The exit code and the lines that the command printed.
    fn run(&self, args: &[&str]) -> (i32, Vec<Value>) {
        let done = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["check-forl-claims", "--root"])
            .arg(&*self.0)
            .args(args)
            .output()
            .expect("run xtask");
        let said = String::from_utf8(done.stdout).expect("text");
        let lines = said.lines().map(|l| serde_json::from_str(l).expect(l));
        (done.status.code().expect("an exit code"), lines.collect())
    }

    /// The rules that the command found broken, beside its exit code.
    fn finds(&self, args: &[&str]) -> (i32, Vec<String>) {
        let (code, lines) = self.run(args);
        let ids = lines.iter().filter_map(|l| l["lint_id"].as_str());
        (code, ids.map(str::to_string).collect())
    }
}

fn digest(root: &Path, file: &str) -> String {
    let bytes = std::fs::read(root.join(file)).expect("read");
    forl_types::Digest32::of_content(&bytes).to_string()
}

#[test]
fn the_repository_passes_and_names_every_row() {
    let (code, lines) = Copy::new("live").run(&["--json"]);
    let last = lines.last().expect("a summary");
    assert_eq!(
        (code, last["findings"].as_u64()),
        (0, Some(0)),
        "{lines:#?}"
    );
    let rows: Vec<&Value> = lines.iter().filter(|l| l["kind"] == "row").collect();
    assert_eq!(last["rows"].as_u64(), Some(rows.len() as u64));
    let g_qty = rows
        .iter()
        .find(|r| r["gates"][0] == "G-QTY-01")
        .expect("G-QTY-01's row");
    assert_eq!(g_qty["owners"][0], "forl-qty");
    // Nobody has cited a run yet.
    assert_eq!(
        (&g_qty["state"], &last["green"]),
        (&"Ungated".into(), &0.into())
    );
    // Beads that say a threshold in their own words are counted, so that nobody takes the pass for more than it is.
    assert!(
        last["copies_judged"].as_u64() > Some(100) && last["own_words"].as_u64() > Some(0),
        "{last}"
    );
}

#[test]
fn each_planted_fault_is_exit_8_with_its_rule() {
    let row = |name: &str| {
        let fixture = repo().join("tests/fixtures/bd_086").join(name);
        let text = std::fs::read_to_string(fixture).expect(name);
        let all: Value = serde_json::from_str(&text).expect(name);
        all["rows"][0].clone()
    };
    let with = |name: &str| {
        let extra = row(name);
        move |text: &str| {
            let mut claims: Value = serde_json::from_str(text).expect("the claims");
            claims["rows"]
                .as_array_mut()
                .expect("rows")
                .push(extra.clone());
            claims.to_string()
        }
    };
    let copy = Copy::new("honest-row");
    copy.edit("forl-claims.json", with("honest_m0_row.json"));
    assert_eq!(copy.finds(&[]), (0, Vec::new()));

    let copy = Copy::new("m3-row");
    copy.edit("forl-claims.json", with("planted_m3_row.json"));
    assert_eq!(copy.finds(&[]), (8, vec!["claims/early-row".to_string()]));

    // The producer of a gate that is due already loses its label.
    let copy = Copy::new("no-producer");
    copy.edit(".beads/issues.jsonl", |t| {
        t.replace("\"gate:G-WS-01\"", "\"no-gate\"")
    });
    let (code, ids) = copy.finds(&[]);
    assert_eq!(code, 8);
    assert!(
        !ids.is_empty() && ids.iter().all(|id| id.starts_with("gate/")),
        "{ids:?}"
    );

    // Its bead copies the gate's 10⁶ records as 10⁵.
    let copy = Copy::new("drift");
    copy.edit(".beads/issues.jsonl", |t| {
        let lines = t.lines().map(|line| {
            let own = line.contains("\"gate:G-STORE-01\"");
            if own {
                line.replace("10⁶-record chain", "10⁵-record chain")
            } else {
                line.to_string()
            }
        });
        lines.collect::<Vec<_>>().join("\n") + "\n"
    });
    assert_eq!(
        copy.finds(&[]),
        (8, vec!["lpred/other-numbers".to_string()])
    );

    // A run that was on file is gone.
    let copy = Copy::new("lost-run");
    let before = copy.0.join("before.toml");
    std::fs::copy(repo().join(RUNS), &before).expect("copy");
    let before = before.to_str().expect("a path").to_string();
    assert_eq!(copy.finds(&["--before", &before]), (0, Vec::new()));
    copy.edit(RUNS, |t| {
        let last = t.rfind("[[run]]").expect("a run");
        t[..last].to_string()
    });
    assert_eq!(
        copy.finds(&["--before", &before]),
        (8, vec!["gate_runs/append-only".to_string()])
    );
}

#[test]
fn a_file_that_does_not_load_is_902_and_exit_5() {
    let copy = Copy::new("claims-902");
    copy.edit("forl-claims.json", |t| t.replacen("\"qoi\"", "\"qio\"", 1));
    let (code, lines) = copy.run(&[]);
    assert_eq!(
        (code, lines[0]["code"].as_u64()),
        (5, Some(902)),
        "{lines:?}"
    );
    assert_eq!(lines[0]["subcase"], "registry_load_rejected");

    let copy = Copy::new("early-gate");
    let late = "id = \"G-RET-06\"\nsection = \"66.9\"\nphase = \"M1\"\nphase_text = \"M1\"";
    copy.edit("registries/gates.toml", |t| {
        t.replace(late, &late.replace("\"M1\"", "\"M0\""))
    });
    assert_eq!(
        copy.finds(&[]),
        (5, vec!["gates/before-its-slice".to_string()])
    );

    assert_eq!(copy.run(&["--no-such-flag"]).0, 2);
}

/// BD-093: the oracle register is held to the milestones and to the gates, and the beads are held to it. The rules have their
/// tests in `crates/forl-vv/tests/bd_093.rs`; here the command has to ask for each of them.
#[test]
fn the_oracles_go_through_the_command() {
    const ORACLES: &str = "registries/oracles.toml";
    let (_, lines) = Copy::new("oracles").run(&[]);
    let last = lines.last().expect("a summary");
    assert_eq!(last["oracles"].as_u64(), Some(42), "{last}");
    assert!(last["schedules_judged"].as_u64() > Some(20), "{last}");
    assert!(last["schedules_passed_over"].as_u64().is_some(), "{last}");
    // The command has the register at hand when it reads the claims: ORC-07 is known, ORC-40 is not.
    let named = |id: &str| {
        let copy = Copy::new(id);
        let refs = format!("\"corpus_refs\": [\"{id}\"], \"wording\":");
        copy.edit("forl-claims.json", |t| t.replacen("\"wording\":", &refs, 1));
        copy.finds(&[])
    };
    assert_eq!(named("ORC-07"), (0, vec![]));
    assert_eq!(named("ORC-40"), (8, vec!["claims/unknown-oracle".into()]));
    let finds = |name: &str, file: &str, old: &str, new: &str| {
        let copy = Copy::new(name);
        copy.edit(file, |t| t.replacen(old, new, 1));
        copy.finds(&[])
    };
    let one = |code: i32, id: &str| (code, vec![id.to_string()]);
    let m1 = "{ gate = \"G-SUB-THERMO\", arm = \"M1\", phase = \"M1\", scope = \"SourceOnly\" },";
    let both = format!("{m1}\n  {}", m1.replace("SourceOnly", "Executable"));
    let found = finds("dual-scope", ORACLES, m1, &both);
    assert_eq!(found, one(5, "oracles/dual-scope"));
    let (own, early) = ("crates = [\"forl-qty\"]", "crates = [\"forl-assay\"]");
    let found = finds("early-crate", ORACLES, own, early);
    assert_eq!(found, one(5, "oracles/before-its-crate"));
    let m9 = m1.replace("arm = \"M1\"", "arm = \"M9\"");
    let found = finds("strange-arm", ORACLES, m1, &m9);
    assert_eq!(found, one(8, "lpred/unregistered-arm"));
    // BD-326 gives ORC-18 another schedule than its row does.
    let said = "ORC-18 is `SourceVerified`, not `Executable` before G-SUB-THERMO's M2 arm";
    let other = said.replace("M2", "M1");
    let found = finds("other-schedule", ".beads/issues.jsonl", said, &other);
    assert_eq!(found, one(8, "lpred/other-schedule"));
}

#[test]
fn an_import_is_byte_for_byte_and_happens_once() {
    let copy = Copy::new("import");
    let source = "evidence/BD-024/gate_run_ref-25f1337.json";
    // Week 0's first record alone, and then the last one after it.
    copy.edit(RUNS, |t| {
        let second = t.match_indices("[[run]]").nth(1).expect("a second run").0;
        t[..second].to_string()
    });
    let before = copy.read(RUNS);
    let named = format!("{source}={}", digest(&copy.0, source));
    let (code, lines) = copy.run(&["--import", &named]);
    assert_eq!(
        (code, &lines[0]["runs_before"], &lines[0]["runs_after"]),
        (0, &1.into(), &2.into())
    );
    let after = copy.read(RUNS);
    assert!(
        after.starts_with(&before),
        "the earlier rows keep their bytes"
    );
    assert!(
        after.contains(&copy.read(source)),
        "the record stands there as it was written"
    );
    let (code, _) = copy.run(&["--import", &named]);
    assert_eq!(
        (code, copy.read(RUNS)),
        (0, after.clone()),
        "a second import changes nothing"
    );

    // A run of a statistical gate is taken in once it names its study. An arm that nobody registered is not taken in at all.
    let run = copy.read(source);
    let study = format!("\"study_decl\": \"{}\", ", "5".repeat(64));
    let statistical = run.replace("\"G-WS-01\"", "\"G-M0-FIDELITY\"");
    assert_ne!(statistical, run);
    let declared = statistical.replacen('{', &format!("{{{study}"), 1);
    let unknown = run.replacen("\"arm\": null", "\"arm\": \"nowhere\"", 1);
    assert_ne!(unknown, run);
    let import = |name: &str, record: &str| {
        let file = format!("evidence/BD-024/{name}.json");
        std::fs::write(copy.0.join(&file), record).expect("write");
        let (code, lines) = copy.run(&["--import", &format!("{file}={}", digest(&copy.0, &file))]);
        (code, lines[0].clone())
    };
    let (code, line) = import("undeclared", &statistical);
    assert_eq!((code, line["code"].as_u64()), (3, Some(715)), "{line}");
    assert_eq!(line["subcase"], "operating_characteristic_undeclared");
    let (code, line) = import("unknown", &unknown);
    assert_eq!(
        (code, &line["lint_id"]),
        (8, &"lpred/unregistered-arm".into()),
        "{line}"
    );
    assert_eq!(copy.read(RUNS), after, "neither was taken in");
    let (code, line) = import("declared", &declared);
    assert_eq!((code, line["runs_after"].as_u64()), (0, Some(3)), "{line}");
    let after = copy.read(RUNS);

    // One byte of the record is flipped: the digest is not its own, and nothing is written.
    copy.edit(source, |t| t.replacen("25f1337", "25f1338", 1));
    let (code, lines) = copy.run(&["--import", &named]);
    assert_eq!(
        (code, lines[0]["code"].as_u64()),
        (8, Some(505)),
        "{lines:?}"
    );
    assert_eq!(lines[0]["subcase"], "digest_mismatch");
    assert_eq!(copy.read(RUNS), after);
}
