//! Which core closure FORL builds on: the verdict of G-SUB-RESOLVE and the decision on KILL-FLG-01 (BD-281; plan §59.2, §66.2,
//! §67.2).
//!
//! FORL links FrankenSim's leaf crates into its own process if they build and pass their tests on FORL's toolchain on both
//! native hosts. If they do not, they run behind a worker on FrankenSim's own toolchain, and only for the kinds of request
//! (slices) that gave the reference's results there on both hosts.
//!
//! Each clause of the gate's predicate has a verdict of its own on each host. It comes from a run that was bound to the
//! committed stack lock, which the run's first line has to say. A clause that no such run judged is pending; a closed bead
//! does not stand in for a run. A host whose runs did not come to their end has not passed: the last line that they write
//! says so, and names every other record of the host by its digest.

use crate::Fault;
use forl_registry::schemas::{GateVerdict, GatesRows};
use forl_types::{Digest32, JsonValue};
use std::collections::{BTreeMap, BTreeSet};

/// The native hosts. Every clause has to hold on both.
pub const HOSTS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"];

/// The runtime clauses, in the order in which BD-281.1 numbers them from 1.
const RUNTIME: [&str; 4] = [
    "lost_response",
    "drain",
    "cancellation",
    "no_stale_publication",
];

/// The clauses of the gate's predicate.
pub const CLAUSES: [&str; 9] = [
    "locked_smoke",
    ONE_ID,
    "no_legacy_or_mutable_path",
    LEAF,
    "fs_qty_monitored",
    RUNTIME[0],
    RUNTIME[1],
    RUNTIME[2],
    RUNTIME[3],
];

/// The clause that is INT-AS-001's whole predicate.
const ONE_ID: &str = "one_asupersync";
/// The clause that BD-028's receipt answers: the leaf crates on FORL's toolchain.
const LEAF: &str = "leaf_compile_receipt";

/// What the decision reads, as text.
#[derive(Clone, Copy, Debug)]
pub struct Evidence<'a> {
    /// The committed stack lock.
    pub lock: &'a str,
    /// BD-040's word on each FrankenSim revision, one JSON object a line.
    pub dispositions: &'a str,
    /// The records of each host's runs, as JSON lines.
    pub runs: &'a BTreeMap<String, Vec<String>>,
}

/// What the lines about one clause add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Lines {
    honest: bool,
    broken: bool,
}

/// What is on record about one host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Host {
    /// Whether the leaf crates built and passed their tests, and the host's receipt.
    leaf: Option<(bool, Digest32)>,
    clauses: BTreeMap<&'static str, Lines>,
    inputs: BTreeSet<Digest32>,
    /// The commit that was judged.
    revision: Option<String>,
    /// The first and the last time in the records.
    window: Option<(String, String)>,
    /// Whether every step was made and held.
    finished: bool,
}

impl Host {
    /// Takes in what the runs of the host `name` wrote.
    fn read(&mut self, name: &str, stack: Digest32, records: &[String]) -> Result<(), String> {
        let (mut held, mut end) = (true, None);
        for record in records {
            let own = Digest32::of_content(record.as_bytes());
            let (holds, others) = self.record(name, stack, record)?;
            held &= holds;
            end = others.map(|o| (own, o)).or(end);
            self.inputs.insert(own);
        }
        if let Some((own, others)) = end {
            let there = records.iter().map(|r| Digest32::of_content(r.as_bytes()));
            let there: BTreeSet<Digest32> = there.filter(|d| *d != own).collect();
            if there != others {
                return Err("the records are not the ones that the finished run names".into());
            }
            self.finished = held;
        }
        Ok(())
    }

    /// Takes in one record. Its first line says which lock the run was bound to. Of the others, those with a `clause` say
    /// in `control` whether the honest case or a planted defect was tried, and in `holds` whether it came out as it has to.
    ///
    /// Gives back whether every step without a clause held, and what a last line of the kind `complete` names.
    fn record(
        &mut self,
        name: &str,
        stack: Digest32,
        record: &str,
    ) -> Result<(bool, Option<BTreeSet<Digest32>>), String> {
        let (mut held, mut of_this_host, mut end) = (true, false, None);
        for (i, line) in record.lines().enumerate() {
            let odd = |what: &str| format!("line {}: {what}", i + 1);
            let line = JsonValue::parse(line).map_err(|e| odd(&e.to_string()))?;
            let word = |name: &str| line.get(name).and_then(JsonValue::as_str);
            if i == 0 {
                let bound = [word("kind"), word("mode"), word("stack")];
                let want = stack.to_string();
                if bound != [Some("preflight"), Some("committed"), Some(want.as_str())] {
                    return Err(odd("the run was not bound to the committed stack lock"));
                }
                if word("host").is_some_and(|h| h != name) {
                    return Err(odd("is another host's run"));
                }
                of_this_host = word("host").is_some() && word("revision").is_some();
            }
            if end.is_some() {
                return Err(odd("follows the end of the run"));
            }
            if let Some(revision) = word("revision") {
                let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
                if revision.len() != 40 || !revision.bytes().all(hex) {
                    return Err(odd("does not name a commit in full"));
                }
                let known = self.revision.get_or_insert_with(|| revision.to_string());
                if known != revision {
                    return Err(odd("the host's runs judged different commits"));
                }
            }
            if let Some(at) = word("ts_utc").map(str::to_string) {
                let (first, last) = self.window.get_or_insert((at.clone(), at.clone()));
                *first = at.clone().min(first.clone());
                *last = at.max(last.clone());
            }
            if word("kind") == Some("complete") {
                if !of_this_host {
                    return Err(odd("ends a run that names no host or no commit"));
                }
                let Some(JsonValue::Object(records)) = line.get("records") else {
                    return Err(odd("does not name the other records"));
                };
                let named = records.iter().map(|(_, d)| d.as_str()?.parse().ok());
                let named: Option<BTreeSet<Digest32>> = named.collect();
                end = Some(named.ok_or_else(|| odd("names a record without its digest"))?);
                continue;
            }
            let name = match line.get("clause") {
                None => {
                    held &= line.get("holds") != Some(&JsonValue::Bool(false));
                    continue;
                }
                Some(JsonValue::String(name)) => CLAUSES.into_iter().find(|c| c == name),
                Some(JsonValue::Number(n)) => {
                    let n: Option<usize> = n.parse().ok();
                    n.and_then(|n| RUNTIME.get(n.checked_sub(1)?).copied())
                }
                Some(_) => None,
            };
            let name = name.ok_or_else(|| odd("is about no clause of G-SUB-RESOLVE"))?;
            let honest = match word("control") {
                Some("honest") => true,
                Some("planted") => false,
                _ => return Err(odd("has no control")),
            };
            let Some(JsonValue::Bool(holds)) = line.get("holds") else {
                return Err(odd("does not say whether it holds"));
            };
            let lines = self.clauses.entry(name).or_default();
            lines.honest |= honest;
            lines.broken |= !holds;
        }
        Ok((held, end))
    }

    /// Whether a clause holds. `None` when no run has judged its honest case.
    pub fn clause(&self, name: &str) -> Option<bool> {
        if name == LEAF {
            return self.leaf.map(|(passed, _)| passed);
        }
        let lines = self.clauses.get(name)?;
        (lines.honest || lines.broken).then_some(!lines.broken)
    }

    /// The gate's verdict on this host.
    pub fn verdict(&self) -> GateVerdict {
        let all = CLAUSES.map(|c| self.clause(c));
        if all.contains(&Some(false)) {
            GateVerdict::Fail
        } else if all.contains(&None) || !self.finished {
            GateVerdict::Pending
        } else {
            GateVerdict::Pass
        }
    }
}

/// How FORL reaches FrankenSim's leaf crates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// They are linked in.
    Direct,
    /// Through the worker, and only for the admitted slices.
    Worker {
        admitted: Vec<String>,
        unsupported: Vec<String>,
    },
    /// Nothing says yet whether they build.
    Open,
}

impl Route {
    /// The name in a run's scope (§66.1).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Worker { .. } => "f-tool",
            Self::Open => "open",
        }
    }
}

/// KILL-FLG-01: "the FS leaf closure fails on `nightly-2026-08-31` at G-SUB-RESOLVE".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kill {
    /// The receipt is the failed one. An exit accepts this only once the fallback itself has passed. That takes at least one
    /// admitted slice, and on both hosts a finished run in which every clause but the leaf crates' holds.
    Fired {
        receipt: Digest32,
        fallback_passed: bool,
    },
    NotFired,
    Pending,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub route: Route,
    pub kill: Kill,
    /// In the order of [`HOSTS`].
    pub hosts: [Host; 2],
    /// The slices that BD-040's word admits and that may not be admitted. While there is one, nothing is selected.
    pub faults: Vec<Fault>,
    /// The digest of the committed stack lock.
    pub stack: Digest32,
    /// FrankenSim's commit in that lock.
    pub frankensim: String,
    /// The main workspace's toolchain in that lock. The leaf crates were tried on the same one.
    pub toolchain: String,
}

/// What a line of the form `KEY = "VALUE"` says in a stack lock.
fn field<'a>(lock: &'a str, key: &str) -> Result<&'a str, String> {
    let value = |line: &'a str| {
        let rest = line.strip_prefix(key)?.strip_prefix(" = \"")?;
        rest.strip_suffix('"')
    };
    let found = lock.lines().find_map(value);
    found.ok_or_else(|| format!("the stack lock names no {key}"))
}

/// The toolchain of the main workspace in a stack lock.
fn toolchain(lock: &str) -> Result<&str, String> {
    let found = lock.lines().find_map(|line| {
        let row = line.trim_start();
        let rest = row.strip_prefix("{ closure = \"main\", toolchain = \"")?;
        rest.split('"').next()
    });
    found.ok_or_else(|| "the stack lock names no toolchain of the main workspace".into())
}

/// The host's name in a disposition: its architecture.
fn arch(host: &str) -> &str {
    host.split('-').next().unwrap_or(host)
}

/// The member of a disposition that lists names.
fn names(word: &JsonValue, member: &str) -> Vec<String> {
    let Some(JsonValue::Array(items)) = word.get(member) else {
        return Vec::new();
    };
    let text = |v: &JsonValue| v.as_str().map(str::to_string);
    items.iter().filter_map(text).collect()
}

/// The decision. A host that `on` holds no record of has shown nothing.
pub fn select(on: Evidence<'_>) -> Result<Selection, String> {
    if field(on.lock, "state")? != "committed" {
        return Err("the stack lock is a candidate, and only a committed one is selected".into());
    }
    let (frankensim, toolchain) = (field(on.lock, "frankensim")?, toolchain(on.lock)?);
    let stack = Digest32::of_content(on.lock.as_bytes());
    let mut word = JsonValue::Null;
    for (i, line) in on.dispositions.lines().enumerate() {
        let line = JsonValue::parse(line).map_err(|e| format!("disposition {}: {e}", i + 1))?;
        if line.get("fs_revision").and_then(JsonValue::as_str) == Some(frankensim) {
            // The last word on a revision counts.
            word = line;
        }
    }
    let said = |name: &str| word.get(name).and_then(JsonValue::as_str);
    let passed = match said("leaf_closure") {
        Some("pass") => Some(true),
        Some("fail") => Some(false),
        _ => None,
    };
    if passed.is_some() && said("toolchain") != Some(toolchain) {
        return Err(format!("the leaf crates were not tried on {toolchain}"));
    }
    let mut hosts = [Host::default(), Host::default()];
    for (name, host) in HOSTS.iter().zip(&mut hosts) {
        let receipt = word.get("receipts").and_then(|r| r.get(arch(name)));
        let receipt = receipt.and_then(|r| r.as_str()?.parse().ok());
        host.leaf = passed.zip(receipt);
        host.inputs.extend(receipt);
        let records = on.runs.get(*name).map_or(&[][..], Vec::as_slice);
        host.read(name, stack, records)
            .map_err(|e| format!("{name}: {e}"))?;
    }
    if let [Some(one), Some(other)] = hosts.each_ref().map(|h| h.revision.as_ref())
        && one != other
    {
        return Err("the two hosts judged different commits".into());
    }
    let same_everywhere = |slice: &String| {
        let same = word.get("slice_parity").and_then(|p| p.get(slice));
        let on = |h: &&str| same.and_then(|s| s.get(arch(h))) == Some(&JsonValue::Bool(true));
        HOSTS.iter().all(on)
    };
    let claimed = names(&word, "slices_admitted");
    let fell_back = passed == Some(false);
    let (admitted, wrong): (Vec<_>, Vec<_>) = claimed
        .into_iter()
        .partition(|s| fell_back && same_everywhere(s));
    let what = if fell_back {
        "its results were not shown to be the reference's on both hosts"
    } else {
        "the leaf crates did not fail, so nothing goes through the worker"
    };
    let faults = wrong.iter().map(|s| Fault::new("selection/slice", s, what));
    let faults = faults.collect();
    let (route, kill) = match passed {
        Some(false) => {
            let receipt = said("trigger_receipt_digest").and_then(|d| d.parse().ok());
            let receipt = receipt.ok_or("the failed closure has no receipt")?;
            let mut rest = CLAUSES.iter().filter(|c| **c != LEAF);
            let rest = rest.all(|c| hosts.iter().all(|h| h.clause(c) == Some(true)));
            let kill = Kill::Fired {
                receipt,
                fallback_passed: !admitted.is_empty() && rest && hosts.iter().all(|h| h.finished),
            };
            let unsupported = names(&word, "slices_unsupported");
            (
                Route::Worker {
                    admitted,
                    unsupported,
                },
                kill,
            )
        }
        Some(true) if hosts.iter().all(|h| h.leaf.is_some()) => (Route::Direct, Kill::NotFired),
        _ => (Route::Open, Kill::Pending),
    };
    Ok(Selection {
        route,
        kill,
        hosts,
        faults,
        stack,
        frankensim: frankensim.to_string(),
        toolchain: toolchain.to_string(),
    })
}

fn text(s: &str) -> JsonValue {
    JsonValue::String(s.to_string())
}

fn object<const N: usize>(members: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(members.map(|(k, v)| (k.to_string(), v)).into())
}

fn list<T: ToString>(items: impl IntoIterator<Item = T>) -> JsonValue {
    let items = items.into_iter().map(|i| text(&i.to_string()));
    JsonValue::Array(items.collect())
}

fn verdict_text(verdict: GateVerdict) -> JsonValue {
    text(&format!("{verdict:?}"))
}

impl Selection {
    /// The gate over both hosts: a failure on one is a failure, and what one has not shown is pending.
    pub fn verdict(&self) -> GateVerdict {
        let all = self.hosts.each_ref().map(Host::verdict);
        if all.contains(&GateVerdict::Fail) {
            GateVerdict::Fail
        } else if all.contains(&GateVerdict::Pending) {
            GateVerdict::Pending
        } else {
            GateVerdict::Pass
        }
    }

    /// The decision on KILL-FLG-01, as one JSON object.
    fn kill_record(&self) -> JsonValue {
        let (state, receipt, fallback) = match self.kill {
            Kill::Fired {
                receipt,
                fallback_passed,
            } => (
                "Fired",
                text(&receipt.to_string()),
                JsonValue::Bool(fallback_passed),
            ),
            Kill::NotFired => ("NotFired", JsonValue::Null, JsonValue::Null),
            Kill::Pending => ("Pending", JsonValue::Null, JsonValue::Null),
        };
        let leaves = self
            .hosts
            .iter()
            .flat_map(|h| h.leaf.map(|(_, receipt)| receipt));
        object([
            ("decision", text(state)),
            ("failed_receipt", receipt),
            ("fallback_passed", fallback),
            ("frankensim", text(&self.frankensim)),
            ("gate_verdict", verdict_text(self.verdict())),
            ("kill", text("KILL-FLG-01")),
            ("leaf_receipts", list(leaves)),
            ("toolchain", text(&self.toolchain)),
        ])
    }

    /// The receipt that everything built on the core closure cites.
    fn closure_record(&self) -> JsonValue {
        let (admitted, unsupported): (&[String], &[String]) = match &self.route {
            Route::Worker {
                admitted,
                unsupported,
            } => (admitted, unsupported),
            Route::Direct | Route::Open => (&[], &[]),
        };
        let one = |(name, host): (&&str, &Host)| {
            let revision = host.revision.as_deref().map_or(JsonValue::Null, text);
            object([
                ("clauses", host.clauses_record(&CLAUSES)),
                ("host", text(name)),
                ("host_scope", text("native")),
                ("revision", revision),
                ("verdict", verdict_text(host.verdict())),
            ])
        };
        let hosts = HOSTS.iter().zip(&self.hosts).map(one);
        let failed = match self.kill {
            Kill::Fired { receipt, .. } => text(&receipt.to_string()),
            Kill::NotFired | Kill::Pending => JsonValue::Null,
        };
        object([
            ("failed_receipt", failed),
            ("frankensim", text(&self.frankensim)),
            ("gate", text("G-SUB-RESOLVE")),
            ("hosts", JsonValue::Array(hosts.collect())),
            ("path", text(self.route.as_str())),
            ("schema", text("forl.selected-closure.v1")),
            ("slices_admitted", list(admitted)),
            ("slices_unsupported", list(unsupported)),
            ("stack_lock", text(&self.stack.to_string())),
            ("toolchain", text(&self.toolchain)),
            ("verdict", verdict_text(self.verdict())),
        ])
    }

    /// The record of one gate on one host, as `registries/gate_runs.toml` takes it in. The path stands in its scope, and the
    /// host in its configuration, because the gates have no arm for either.
    ///
    /// Both gates are about both hosts. So a run says `Pass` only when the other host has shown its part too, and nobody can
    /// take in one host's record alone and read a pass from it.
    fn run_record(&self, at: usize, gate: &str, gates: &GatesRows) -> Result<JsonValue, String> {
        let (name, host) = (HOSTS[at], &self.hosts[at]);
        let predicate = gates.predicate_digest(gate);
        let predicate = predicate.ok_or_else(|| format!("{gate} is not registered"))?;
        let need = |what: &str| format!("{name}: no record names its {what}");
        let (started, finished) = host.window.as_ref().ok_or_else(|| need("time"))?;
        let revision = host.revision.as_ref().ok_or_else(|| need("commit"))?;
        let (clauses, verdict): (&[&str], _) = if gate == "INT-AS-001" {
            // Its row in §66.2 says that it reads pending when it does not pass.
            let shown = |h: &Host| h.finished && h.clause(ONE_ID) == Some(true);
            let verdict = if self.hosts.iter().all(shown) {
                GateVerdict::Pass
            } else {
                GateVerdict::Pending
            };
            (&[ONE_ID], verdict)
        } else {
            let verdict = match host.verdict() {
                GateVerdict::Pass if self.verdict() != GateVerdict::Pass => GateVerdict::Pending,
                verdict => verdict,
            };
            (&CLAUSES, verdict)
        };
        Ok(object([
            ("arm", JsonValue::Null),
            ("clauses", host.clauses_record(clauses)),
            (
                "configuration",
                object([
                    ("features", text("workspace")),
                    ("host", text(name)),
                    ("toolchain", text(&self.toolchain)),
                ]),
            ),
            ("gate", text(gate)),
            ("inputs", list(&host.inputs)),
            ("kind", text("gate_run_ref")),
            ("predicate_digest", text(&predicate.to_string())),
            ("revision", text(revision)),
            ("schema", text("forl.gate_run_ref.v1")),
            (
                "scope",
                object([
                    ("path", text(self.route.as_str())),
                    ("stack_lock", text(&self.stack.to_string())),
                ]),
            ),
            ("verdict", verdict_text(verdict)),
            (
                "window",
                object([
                    ("finished_utc", text(finished)),
                    ("started_utc", text(started)),
                ]),
            ),
        ]))
    }

    /// Every record, with its path below the folder of the evidence. A host without runs has none of its own.
    pub fn records(&self, gates: &GatesRows) -> Result<Vec<(String, String)>, String> {
        let mut out = vec![
            ("kill_flg_01.jsonl".to_string(), self.kill_record()),
            ("selected_closure.json".to_string(), self.closure_record()),
        ];
        for (at, name) in HOSTS.iter().enumerate() {
            if self.hosts[at].window.is_none() {
                continue;
            }
            for (gate, file) in [
                ("G-SUB-RESOLVE", "g_sub_resolve"),
                ("INT-AS-001", "int_as_001"),
            ] {
                let record = self.run_record(at, gate, gates)?;
                out.push((format!("{name}/run_{file}.json"), record));
            }
        }
        let line = |(path, record): (String, JsonValue)| (path, record.render() + "\n");
        Ok(out.into_iter().map(line).collect())
    }
}

impl Host {
    fn clauses_record(&self, clauses: &[&str]) -> JsonValue {
        let one = |c: &&str| {
            let holds = self.clause(c).map_or(JsonValue::Null, JsonValue::Bool);
            (c.to_string(), holds)
        };
        JsonValue::Object(clauses.iter().map(one).collect())
    }
}
