//! BD-281: which core closure FORL builds on. The rule is `forl_vv::selection`, and `xtask select-closure` puts it to the
//! records of both hosts. Run: `cargo test -p xtask --test bd_281`, and with `--features vv` for the command's own cases.
//!
//! The dispositions are BD-040's own file, the gates are the live register, and the records have the lines that the
//! end-to-end runs of BD-039 and BD-281.1 print. Their results are written here, so that one of them can be wrong.
//!
//! What green does not prove: that the gate is passed. That takes `scripts/e2e/bd_281_core_select.sh` on both hosts.

use forl_registry::RegistrySchema;
use forl_registry::schemas::{GateVerdict, Gates, GatesRows, RunRecord};
use forl_types::Digest32;
use forl_vv::selection::{CLAUSES, Evidence, HOSTS, Kill, Route, Selection, select};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const DISPOSITIONS: &str = include_str!("../../evidence/BD-040/disposition.jsonl");
/// A worker that is claimed with four slices. One of them gave other results on one host.
const WORKER: &str = include_str!("../../tests/fixtures/bd_281/f_tool_claim.jsonl");
/// The FrankenSim revision that FORL pins, and one whose leaf closure failed (BD-028).
const PINNED: &str = "3a08c110133de5a4a1ea29dd11e98ae9df349c22";
const FAILED: &str = "fe92bd766af5ffedab969b0bf1e93c4e378bac6e";
const REVISION: &str = "1111111111111111111111111111111111111111";

/// What a planted case does to a sound input.
type Change<T> = dyn Fn(&mut T);

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn gates() -> GatesRows {
    let text = std::fs::read(repo().join("registries/gates.toml")).expect("the gate register");
    Gates::parse(&text).expect("the gate register")
}

const TOOLCHAIN: &str = "nightly-2026-08-31";

fn lock(frankensim: &str, state: &str) -> String {
    let head = format!("state = \"{state}\"\nfrankensim = \"{frankensim}\"\n");
    let main =
        format!("  {{ closure = \"main\", toolchain = \"{TOOLCHAIN}\", profile = \"\" }},\n");
    format!("schema = \"forl.stack-lock.v1\"\n{head}\nclosure = [\n{main}]\n")
}

/// The two records of a host whose every clause holds, each a list of lines.
fn runs(lock: &str, host: &str) -> [Vec<Value>; 2] {
    let stack = Digest32::of_content(lock.as_bytes()).to_string();
    let bound = |more: Value| {
        let mut line = json!({"kind": "preflight", "mode": "committed", "stack": stack});
        let more = more.as_object().expect("an object").clone();
        line.as_object_mut().expect("an object").extend(more);
        line
    };
    let clause = |name: Value, control: &str| json!({"kind": "clause", "clause": name, "control": control, "holds": true});
    let mut gate = vec![bound(
        json!({"host": host, "revision": REVISION, "ts_utc": "2026-12-31T10:00:00Z"}),
    )];
    for name in [
        "locked_smoke",
        "one_asupersync",
        "no_legacy_or_mutable_path",
        "fs_qty_monitored",
    ] {
        gate.push(clause(name.into(), "honest"));
        gate.push(clause(name.into(), "planted"));
    }
    gate.push(json!({"kind": "end", "ts_utc": "2026-12-31T10:20:00Z"}));
    let mut runtime = vec![bound(json!({}))];
    for number in 1..=4 {
        runtime.push(clause(number.into(), "honest"));
        runtime.push(clause(number.into(), "planted"));
    }
    [gate, runtime]
}

fn text(lines: &[Value]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// The texts of a host's records as a run that came to its end leaves them: the first one says so, and names the others.
fn sealed(records: &[Vec<Value>]) -> Vec<String> {
    let mut texts: Vec<String> = records
        .iter()
        .filter(|r| !r.is_empty())
        .map(|r| text(r))
        .collect();
    let others = texts.iter().skip(1).enumerate();
    let others: serde_json::Map<String, Value> = others
        .map(|(i, r)| {
            let digest = Digest32::of_content(r.as_bytes()).to_string();
            (format!("record {i}"), digest.into())
        })
        .collect();
    if let Some(first) = texts.first_mut() {
        *first += &text(&[json!({"kind": "complete", "records": others})]);
    }
    texts
}

/// The decision over both hosts, after `change` has gone over the records of the second one, and `after` over their texts.
fn decide_after(
    lock: &str,
    dispositions: &str,
    change: impl Fn(&mut [Vec<Value>; 2]),
    after: impl Fn(&mut Vec<String>),
) -> Result<Selection, String> {
    let mut of = BTreeMap::new();
    for (i, host) in HOSTS.iter().enumerate() {
        let mut records = runs(lock, host);
        if i == 1 {
            change(&mut records);
        }
        let mut texts = sealed(&records);
        if i == 1 {
            after(&mut texts);
        }
        of.insert(host.to_string(), texts);
    }
    select(Evidence {
        lock,
        dispositions,
        runs: &of,
    })
}

fn decide(change: impl Fn(&mut [Vec<Value>; 2])) -> Result<Selection, String> {
    decide_after(&lock(PINNED, "committed"), DISPOSITIONS, change, |_| {})
}

/// What the record of a gate's run on one host says.
fn verdict_on_file(selected: &Selection, host: &str, file: &str) -> Option<GateVerdict> {
    let records = selected.records(&gates()).expect("the records");
    let path = format!("{host}/{file}");
    let record = records.iter().find(|(p, _)| *p == path).expect("a record");
    RunRecord::read(&record.1).expect("a run").verdict
}

const G_SUB: &str = "run_g_sub_resolve.json";
const INT_AS: &str = "run_int_as_001.json";

/// Whether a line of a record is about this clause, by its name or by its number.
fn is_about(line: &Value, clause: &str) -> bool {
    let numbered = [
        "lost_response",
        "drain",
        "cancellation",
        "no_stale_publication",
    ];
    let number = numbered.iter().position(|c| *c == clause).map(|i| i + 1);
    line["clause"] == clause || number.is_some_and(|n| line["clause"] == n)
}

/// The clauses that a run answers. BD-028's receipt answers the ninth.
fn tried() -> impl Iterator<Item = &'static str> {
    CLAUSES.into_iter().filter(|c| *c != "leaf_compile_receipt")
}

#[test]
fn every_clause_on_both_hosts_passes_on_the_direct_path() {
    let selected = decide(|_| {}).expect("a decision");
    assert_eq!(selected.verdict(), GateVerdict::Pass);
    assert_eq!(selected.route, Route::Direct);
    assert_eq!(selected.kill, Kill::NotFired);
    assert!(selected.faults.is_empty());

    let records = selected.records(&gates()).expect("the records");
    let named = |end: &str| {
        let of = records.iter().filter(move |(path, _)| path.ends_with(end));
        of.map(|(_, text)| RunRecord::read(text).unwrap_or_else(|e| panic!("{e:?}")))
            .collect::<Vec<_>>()
    };
    for (gate, end) in [
        ("G-SUB-RESOLVE", "/run_g_sub_resolve.json"),
        ("INT-AS-001", "/run_int_as_001.json"),
    ] {
        let of = named(end);
        assert_eq!(of.len(), 2, "one run of {gate} for each host");
        for run in &of {
            assert_eq!((run.gate.as_str(), &run.arm), (gate, &None));
            assert_eq!(run.verdict, Some(GateVerdict::Pass));
            assert_eq!(run.predicate, gates().predicate_digest(gate));
            assert_eq!(run.revision, REVISION);
            // BD-028's receipt for the host and the two records.
            assert_eq!(run.inputs.len(), 3);
        }
        assert_eq!(of[0].scope, of[1].scope, "the path and the lock");
        assert_ne!(of[0].configuration, of[1].configuration, "the host");
    }
    let closure = records.iter().find(|r| r.0 == "selected_closure.json");
    let closure: Value = serde_json::from_str(&closure.expect("a receipt").1).expect("JSON");
    assert_eq!(closure["frankensim"], PINNED);
    assert_eq!(closure["toolchain"], TOOLCHAIN);
    assert_eq!(closure["failed_receipt"], Value::Null);
    assert_eq!(closure["path"], "direct");
    let stack = Digest32::of_content(lock(PINNED, "committed").as_bytes());
    assert_eq!(closure["stack_lock"], stack.to_string());
    assert_eq!(closure["hosts"][1]["host_scope"], "native");
}

#[test]
fn a_clause_that_no_run_judged_is_pending_and_never_a_pass() {
    for clause in tried() {
        let selected = decide(|records| {
            for record in records {
                record.retain(|line| !is_about(line, clause));
            }
        });
        let selected = selected.expect(clause);
        assert_eq!(selected.verdict(), GateVerdict::Pending, "{clause}");
        assert_eq!(selected.hosts[0].verdict(), GateVerdict::Pass);
        assert_eq!(selected.hosts[1].clause(clause), None);
    }
    // A planted defect that was caught says nothing about the honest case.
    for clause in tried() {
        let selected = decide(|records| {
            for record in records {
                record.retain(|line| !(is_about(line, clause) && line["control"] == "honest"));
            }
        });
        let selected = selected.expect(clause);
        assert_eq!(selected.verdict(), GateVerdict::Pending, "{clause}");
    }
    // A host without any run, and a disposition that says nothing about the pinned revision.
    let selected = decide(|records| records.iter_mut().for_each(Vec::clear)).expect("a decision");
    assert_eq!(selected.verdict(), GateVerdict::Pending);
    let own = selected.records(&gates()).expect("the records");
    assert!(!own.iter().any(|(path, _)| path.starts_with(HOSTS[1])));
    // The first host has shown everything. Its records alone are no pass of a gate that is about both.
    assert_eq!(selected.hosts[0].verdict(), GateVerdict::Pass);
    for file in [G_SUB, INT_AS] {
        assert_eq!(
            verdict_on_file(&selected, HOSTS[0], file),
            Some(GateVerdict::Pending)
        );
    }
    let lock = lock(REVISION, "committed");
    let on = Evidence {
        lock: &lock,
        dispositions: DISPOSITIONS,
        runs: &BTreeMap::new(),
    };
    let selected = select(on).expect("a decision");
    assert_eq!(
        (&selected.route, selected.kill),
        (&Route::Open, Kill::Pending)
    );
}

/// Every clause holds in all of these, and still the runs did not come to their end.
#[test]
fn a_run_that_did_not_come_to_its_end_is_no_pass() {
    let lock = lock(PINNED, "committed");
    let cut = |texts: &mut Vec<String>| {
        let end = texts[0].find("{\"kind\":\"complete\"").expect("the end");
        texts[0].truncate(end);
    };
    let stopped = decide_after(&lock, DISPOSITIONS, |_| {}, cut).expect("a decision");
    // A step without a clause that did not hold, such as BD-039's run or the refusal of a changed lock.
    let failed =
        decide(|r| r[0].push(json!({"name": "a changed lock is refused", "holds": false})));
    for selected in [stopped, failed.expect("a decision")] {
        for clause in CLAUSES {
            assert_eq!(selected.hosts[1].clause(clause), Some(true), "{clause}");
        }
        assert_eq!(selected.hosts[1].verdict(), GateVerdict::Pending);
        assert_eq!(selected.verdict(), GateVerdict::Pending);
        for (host, file) in [(0, G_SUB), (0, INT_AS), (1, G_SUB), (1, INT_AS)] {
            let said = verdict_on_file(&selected, HOSTS[host], file);
            assert_eq!(said, Some(GateVerdict::Pending), "{host} {file}");
        }
    }
    // The end names the other records as they were. One of another run does not fit it, nor does one that is missing.
    let changes: [(&str, &Change<Vec<String>>); 5] = [
        ("an older record", &|t| t[1] += "{\"kind\": \"note\"}\n"),
        ("a record is missing", &|t| t.truncate(1)),
        ("a record more", &|t| t.push(t[1].clone() + "{}\n")),
        ("a line after the end", &|t| {
            t[0] += "{\"kind\": \"note\"}\n"
        }),
        ("a digest that is none", &|t| {
            let digest = Digest32::of_content(t[1].as_bytes()).to_string();
            t[0] = t[0].replace(&digest, "the usual");
        }),
    ];
    for (what, change) in changes {
        let said = decide_after(&lock, DISPOSITIONS, |_| {}, change).expect_err(what);
        assert!(said.starts_with(HOSTS[1]), "{what}: {said}");
    }
}

#[test]
fn a_clause_that_does_not_hold_fails_the_gate() {
    for clause in tried() {
        for control in ["honest", "planted"] {
            let selected = decide(|records| {
                for line in records.iter_mut().flatten() {
                    if is_about(line, clause) && line["control"] == control {
                        line["holds"] = false.into();
                    }
                }
            });
            let selected = selected.expect(clause);
            assert_eq!(selected.verdict(), GateVerdict::Fail, "{clause}, {control}");
            // The leaf crates did build. It is another clause that fails, so the kill rule has not fired.
            assert_eq!(selected.kill, Kill::NotFired);
        }
    }
    // INT-AS-001 reads pending when its one clause fails (§66.2).
    let selected = decide(|records| records[0][3]["holds"] = false.into()).expect("a decision");
    assert_eq!(selected.hosts[1].clause("one_asupersync"), Some(false));
    for (file, verdict) in [(G_SUB, GateVerdict::Fail), (INT_AS, GateVerdict::Pending)] {
        assert_eq!(verdict_on_file(&selected, HOSTS[1], file), Some(verdict));
        let other = verdict_on_file(&selected, HOSTS[0], file);
        assert_eq!(other, Some(GateVerdict::Pending), "{file}");
    }
}

#[test]
fn a_record_that_is_not_bound_to_the_committed_lock_is_no_evidence() {
    let changes: [(&str, &Change<[Vec<Value>; 2]>); 11] = [
        ("another lock", &|r| {
            let other = Digest32::of_content(b"another lock");
            r[1][0]["stack"] = other.to_string().into()
        }),
        ("the candidate", &|r| r[1][0]["mode"] = "candidate".into()),
        ("no first line", &|r| {
            r[0].remove(0);
        }),
        ("another commit", &|r| {
            r[1][0]["revision"] = "2".repeat(40).into()
        }),
        ("the other host's run", &|r| {
            r[0][0]["host"] = HOSTS[0].into()
        }),
        ("no host", &|r| r[0][0]["host"] = Value::Null),
        ("half a commit", &|r| r[0][0]["revision"] = "1111111".into()),
        ("no commit", &|r| r[0][0]["revision"] = "unknown".into()),
        ("an unknown clause", &|r| {
            r[0][1]["clause"] = "warm_smoke".into()
        }),
        ("a fifth runtime clause", &|r| r[1][1]["clause"] = 5.into()),
        ("no result", &|r| r[0][1]["holds"] = Value::Null),
    ];
    for (what, change) in changes {
        let said = decide(change).expect_err(what);
        assert!(said.starts_with(HOSTS[1]), "{what}: {said}");
    }
    // Two hosts that judged different commits.
    let said = decide(|r| r[0][0]["revision"] = "2".repeat(40).into()).expect_err("two commits");
    assert!(said.contains("different commits"), "{said}");
    // A candidate is never selected.
    let candidate = lock(PINNED, "candidate");
    let on = Evidence {
        lock: &candidate,
        dispositions: DISPOSITIONS,
        runs: &BTreeMap::new(),
    };
    assert!(select(on).is_err());
    // The leaf crates were tried on one toolchain, and the lock is for another.
    let moved = lock(PINNED, "committed").replace(TOOLCHAIN, "nightly-2026-12-01");
    let said = decide_after(&moved, DISPOSITIONS, |_| {}, |_| {}).expect_err("another toolchain");
    assert!(said.contains("nightly-2026-12-01"), "{said}");
}

/// BD-040's word on the pinned revision names two receipts. They are on file and say what it says.
#[test]
fn the_leaf_receipts_are_on_file() {
    let word = DISPOSITIONS
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"));
    let mut word = word.filter(|w: &Value| w["fs_revision"] == PINNED);
    let word = word.next_back().expect("a word on the pinned revision");
    for (arch, file) in [
        (
            "aarch64",
            "dsr-aarch64/C-3a08c11013/receipt-C-aarch64-apple-darwin.jsonl",
        ),
        (
            "x86_64",
            "rch-x86_64/C-3a08c11013/receipt-C-x86_64-unknown-linux-gnu.jsonl",
        ),
    ] {
        let receipt = std::fs::read(repo().join("evidence/BD-028").join(file)).expect(file);
        let digest = Digest32::of_content(&receipt).to_string();
        assert_eq!(word["receipts"][arch], digest, "{file}");
    }
}

#[test]
fn a_failed_leaf_closure_fires_the_kill_rule_and_keeps_its_receipt() {
    let lock = lock(FAILED, "committed");
    let selected = decide_after(&lock, DISPOSITIONS, |_| {}, |_| {}).expect("a decision");
    // Every other clause holds, and still the gate fails.
    assert_eq!(selected.verdict(), GateVerdict::Fail);
    let receipt = "4c6421ac125fcd0bdf340c077e6b80c9aa638e6710e99420516ea2af99f9d59b";
    let kill = Kill::Fired {
        receipt: receipt.parse().expect("a digest"),
        // BD-040 built no slice for this revision, so an exit may not accept the fallback.
        fallback_passed: false,
    };
    assert_eq!(selected.kill, kill);
    let nothing = Route::Worker {
        admitted: vec![],
        unsupported: vec![],
    };
    assert_eq!(selected.route, nothing);
    let records = selected.records(&gates()).expect("the records");
    let kill: Value = serde_json::from_str(&records[0].1).expect("JSON");
    assert_eq!(kill["decision"], "Fired");
    assert_eq!(kill["failed_receipt"], receipt);
    assert_eq!(kill["gate_verdict"], "Fail");
    assert_eq!(kill["leaf_receipts"].as_array().map(Vec::len), Some(2));
    let closure: Value = serde_json::from_str(&records[1].1).expect("JSON");
    assert_eq!(closure["failed_receipt"], receipt);
}

/// The planted claim, and its honest twin.
fn claims() -> [Value; 2] {
    let lines = WORKER
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"));
    let lines: Vec<Value> = lines.collect();
    lines
        .try_into()
        .expect("a planted claim and its honest twin")
}

#[test]
fn a_slice_needs_a_failed_closure_and_the_same_results_on_both_hosts() {
    let [bad, honest] = claims();
    let found = |lock: &str, word: &Value| {
        let on = Evidence {
            lock,
            dispositions: &word.to_string(),
            runs: &BTreeMap::new(),
        };
        let faults = select(on).expect("a decision").faults;
        faults.into_iter().map(|f| f.row).collect::<Vec<_>>()
    };
    let lock = lock(FAILED, "committed");
    assert_eq!(found(&lock, &bad), ["flash_requests"]);
    assert!(found(&lock, &honest).is_empty());
    // The fallback has passed once both hosts have shown everything but the leaf crates.
    let fallback = |change: &dyn Fn(&mut [Vec<Value>; 2]), after: &dyn Fn(&mut Vec<String>)| {
        let selected = decide_after(&lock, &honest.to_string(), change, after);
        match selected.expect("a decision").kill {
            Kill::Fired {
                fallback_passed, ..
            } => fallback_passed,
            kill => panic!("{kill:?}"),
        }
    };
    assert!(fallback(&|_| {}, &|_| {}));
    assert!(!fallback(&|r| r.iter_mut().for_each(Vec::clear), &|_| {}));
    assert!(!fallback(&|r| r[1][1]["holds"] = false.into(), &|_| {}));
    assert!(!fallback(&|r| r[0].push(json!({"holds": false})), &|_| {}));
    // Where the leaf crates are linked in, no slice goes through a worker.
    let mut direct = honest;
    direct["leaf_closure"] = "pass".into();
    assert_eq!(found(&lock, &direct).len(), 3);
}

/// The command over real files. It is built with the feature `vv`.
#[cfg(feature = "vv")]
mod command {
    use super::*;
    use forl_registry::schemas::GateRuns;
    use forl_vv::readiness::OnRecord;
    use std::collections::BTreeSet;
    use std::process::Command;

    /// A folder with what `select-closure` reads.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, lock: &str, dispositions: &str) -> Self {
            let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("bd_281-{}-{name}", std::process::id()));
            let folder = Self(root);
            folder.write("franken-stack.lock", lock);
            folder.write("evidence/BD-040/disposition.jsonl", dispositions);
            for file in ["gates.toml", "milestones.toml"] {
                let from = std::fs::read_to_string(repo().join("registries").join(file));
                folder.write(&format!("registries/{file}"), &from.expect(file));
            }
            folder
        }

        fn write(&self, file: &str, text: &str) {
            let to = self.0.join(file);
            std::fs::create_dir_all(to.parent().expect("a folder")).expect("make the folder");
            std::fs::write(to, text).expect("write");
        }

        fn host(&self, host: &str, lock: &str) {
            let texts = sealed(&runs(lock, host));
            for (file, text) in ["gate.jsonl", "clauses.jsonl"].iter().zip(&texts) {
                self.write(&format!("evidence/BD-281/{host}/{file}"), text);
            }
        }

        /// The two runs of the host, as `check-forl-claims --import` is given them.
        fn imports(&self, host: &str) -> Vec<String> {
            let named = |file| {
                let file = format!("evidence/BD-281/{host}/{file}");
                let bytes = std::fs::read(self.0.join(&file)).expect(&file);
                let digest = Digest32::of_content(&bytes);
                ["--import".to_string(), format!("{file}={digest}")]
            };
            [G_SUB, INT_AS].into_iter().flat_map(named).collect()
        }

        /// What the two gates read from the file of runs, once these have been taken in.
        fn read_after(&self, imports: &[String]) -> [Option<GateVerdict>; 2] {
            let imports = imports.iter().map(String::as_str);
            let args: Vec<&str> = ["check-forl-claims"].into_iter().chain(imports).collect();
            let (code, lines) = self.xtask(&args);
            assert_eq!(code, 0, "{lines:?}");
            let on_file = std::fs::read(self.0.join("registries/gate_runs.toml"));
            let on_file = GateRuns::parse(&on_file.expect("the runs")).expect("the runs");
            let on = OnRecord {
                gates: &gates(),
                runs: &on_file,
                fired: &BTreeSet::new(),
            };
            ["G-SUB-RESOLVE", "INT-AS-001"].map(|gate| on.verdict(gate, None))
        }

        fn xtask(&self, args: &[&str]) -> (i32, Vec<Value>) {
            let done = Command::new(env!("CARGO_BIN_EXE_xtask"))
                .args(args)
                .arg("--root")
                .arg(&self.0)
                .output()
                .expect("run xtask");
            let said = String::from_utf8(done.stdout).expect("text");
            let lines = said.lines().map(|l| serde_json::from_str(l).expect(l));
            (done.status.code().expect("an exit code"), lines.collect())
        }
    }

    #[test]
    fn the_command_waits_for_both_hosts_and_its_records_go_on_file() {
        let lock = lock(PINNED, "committed");
        let folder = Folder::new("both", &lock, DISPOSITIONS);
        let runs = repo().join("registries/gate_runs.toml");
        folder.write(
            "registries/gate_runs.toml",
            &std::fs::read_to_string(runs).expect("the runs on file"),
        );
        let decided = || {
            let (code, lines) = folder.xtask(&["select-closure"]);
            (code, lines.last().expect("a summary")["verdict"].clone())
        };
        // One host's records may go on file before the other host has run. No gate reads as passed from them.
        folder.host(HOSTS[0], &lock);
        assert_eq!(decided(), (6, json!("Pending")));
        let pending = Some(GateVerdict::Pending);
        assert_eq!(folder.read_after(&folder.imports(HOSTS[0])), [pending; 2]);
        // Once it has, the runs of both go to the end of the file, and both gates read as passed from there.
        folder.host(HOSTS[1], &lock);
        assert_eq!(decided(), (0, json!("Pass")));
        let both = HOSTS.map(|h| folder.imports(h)).concat();
        assert_eq!(folder.read_after(&both), [Some(GateVerdict::Pass); 2]);
    }

    #[test]
    fn a_slice_that_failed_its_parity_is_refused() {
        let lock = lock(FAILED, "committed");
        let [bad, honest] = claims();
        // The claim holds a slice whose results differed on one host. Nothing is selected and nothing is written.
        let folder = Folder::new("parity", &lock, &bad.to_string());
        folder.host(HOSTS[0], &lock);
        let (code, lines) = folder.xtask(&["select-closure"]);
        assert_eq!(code, 8, "{lines:?}");
        let found: Vec<&Value> = lines.iter().filter(|l| l["kind"] == "finding").collect();
        assert_eq!(found.len(), 1, "{lines:?}");
        assert_eq!(found[0]["lint_id"], "selection/slice");
        assert_eq!(found[0]["row"], "flash_requests");
        assert!(
            !folder
                .0
                .join("evidence/BD-281/selected_closure.json")
                .exists()
        );

        // Without it the other three are admitted, and the gate still reads Fail beside the fallback.
        let folder = Folder::new("fallback", &lock, &honest.to_string());
        let mut passed = Vec::new();
        for host in HOSTS {
            folder.host(host, &lock);
            let (code, _) = folder.xtask(&["select-closure"]);
            assert_eq!(code, 8);
            let kill = std::fs::read_to_string(folder.0.join("evidence/BD-281/kill_flg_01.jsonl"));
            let kill: Value = serde_json::from_str(&kill.expect("a decision")).expect("JSON");
            passed.push(kill["fallback_passed"].clone());
        }
        assert_eq!(passed, [false, true], "it takes both hosts");
        let closure =
            std::fs::read_to_string(folder.0.join("evidence/BD-281/selected_closure.json"));
        let closure: Value = serde_json::from_str(&closure.expect("a receipt")).expect("JSON");
        assert_eq!(closure["path"], "f-tool");
        assert_eq!(closure["verdict"], "Fail");
        let admitted = json!([
            "dimension_algebra",
            "verified_bytes",
            "reaction_certificates"
        ]);
        assert_eq!(closure["slices_admitted"], admitted);
        assert_eq!(closure["slices_unsupported"], json!(["flash_requests"]));
    }
}
