//! BD-032 acceptance tests: the bytes-in registry parsers, the compiled Day-1 owner-ruling lint, phase hydration, the
//! 902 payload and the fuzz count.
//!
//! They live in xtask, not in forl-registry, because they read files, write evidence and run `cargo tree`: L-2 refuses
//! file, network and process access in an S0 crate's tests as well as its library (`xtask lint deps`), and
//! forl-registry is S0. The crate keeps its IO-free unit tests.
//!
//! Inputs. Registries come from `registries/`, fixtures from `tests/fixtures/bd_032/` (made by its
//! `make_fixtures.py`, which also records the standalone checkers' verdicts) and `tests/fixtures/bd_001/`. The Day-1
//! replay reads the plan, the bead map and the plan files OPEN-SEC-02's evidence links name, all under `planning/`.
//! rch workers do not get `planning/` (`.rchignore`, which also drops any nested directory of that name), so
//! `FORL_BD032_INPUTS` may name a directory that stands in for it: `planning/plan_parts/13_partX.md` is read from
//! `$FORL_BD032_INPUTS/plan_parts/13_partX.md`. A relative value is taken from the repository root. A missing input
//! fails the test; nothing is skipped.
//!
//! Outputs. With `FORL_BD032_OUT` set, the tests write JSONL records there (registry digests and row counts, fuzz
//! counts by error kind, Day-1 verdicts, the 902 payloads, the hydration result, the dependency tree).

use forl_registry::owner_lint::{self, Inputs, Kind};
use forl_registry::schemas::{
    Aliases, ArchiveSnapshots, AtomicWeightTable, Calendars, ClosePolicy, Crates, DecisionClasses,
    DepsAllowlist, GateRuns, Gates, Goals, HumanActs, HumanBudget, Lifts, LocBudget, Milestones,
    OpenData02Rows, Oracles, OwnerRulings, PremiseAttribution, Priority, Refusals, SnapshotStatus,
    Sources, Tenants, TestMethodTable, UnitCardTable, Units,
};
use forl_registry::toml::{self as ftoml, Table, Value};
use forl_registry::{
    ErrorKind, Milestone, REGISTRY_LOAD_REJECTED, RegistryError, RegistrySchema, SCHEMAS,
    canonical, hydrate, ids, load,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------------------------------------------------
// Inputs and outputs.
// ---------------------------------------------------------------------------------------------------------------------

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

fn fixture(name: &str) -> Vec<u8> {
    read(&format!("tests/fixtures/bd_032/{name}"))
}

/// A repository file, with `planning/…` read from `FORL_BD032_INPUTS` when that is set.
fn input_path(rel: &str) -> PathBuf {
    match (
        std::env::var_os("FORL_BD032_INPUTS"),
        rel.strip_prefix("planning/"),
    ) {
        (Some(root), Some(sub)) => repo().join(PathBuf::from(root)).join(sub),
        _ => repo().join(rel),
    }
}

fn b3(bytes: &[u8]) -> String {
    format!("blake3:{}", forl_types::Digest32::of_content(bytes))
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Append JSONL lines to `$FORL_BD032_OUT/<file>` when the variable is set.
fn emit(file: &str, lines: &[String]) {
    let Some(dir) = std::env::var_os("FORL_BD032_OUT") else {
        return;
    };
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("create FORL_BD032_OUT");
    let mut text = String::new();
    for l in lines {
        text.push_str(l);
        text.push('\n');
    }
    std::fs::write(dir.join(file), text).expect("write evidence");
}

/// The registry files on disk, by schema name.
fn registry_files() -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(repo().join("registries")).expect("registries/") {
        let p = e.expect("dir entry").path();
        if p.extension().and_then(|x| x.to_str()) == Some("toml") {
            let name = p
                .file_stem()
                .and_then(|x| x.to_str())
                .expect("utf-8 name")
                .to_string();
            out.insert(name, std::fs::read(&p).expect("read registry"));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Honest parses, round trips and key order.
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn every_registry_file_has_a_schema_and_parses() {
    let files = registry_files();
    assert!(files.len() >= 11, "only {} registry files", files.len());
    let mut lines = Vec::new();
    for (name, bytes) in &files {
        let info = forl_registry::schema(name)
            .unwrap_or_else(|| panic!("registries/{name}.toml has no schema in forl-registry"));
        // Each file loads at its schema's phase (BD-079's two registries are M0's).
        let rows = load(name, info.phase, bytes).unwrap_or_else(|e| panic!("{e}"));
        assert!(rows > 0, "{name} parsed to no rows");
        let canon = canonical(name, bytes).expect("canonical rendering");
        lines.push(format!(
            "{{\"step\":\"honest_parse\",\"registry\":{},\"phase\":{},\"owner\":{},\"input_blake3\":{},\"rows\":{rows},\"canonical_blake3\":{}}}",
            json_str(name),
            json_str(info.phase.as_str()),
            json_str(info.owner),
            json_str(&b3(bytes)),
            json_str(&b3(canon.as_bytes()))
        ));
    }
    // Schemas without a file yet: tenants (rows from BD-331, M2-PILOT).
    for s in SCHEMAS {
        if !files.contains_key(s.name) {
            assert_eq!(
                s.name, "tenants",
                "{} has a schema but no registry file",
                s.name
            );
        }
    }
    assert_eq!(
        load("owner_rulings", Milestone::Wk0, &files["owner_rulings"]),
        Ok(27)
    );
    emit("honest_parse.jsonl", &lines);
}

/// The typed rows of `S` for both byte strings are equal.
fn same_rows<S: RegistrySchema>(a: &[u8], b: &[u8]) {
    let x = S::parse(a).unwrap_or_else(|e| panic!("{e}"));
    let y = S::parse(b).unwrap_or_else(|e| panic!("{e}"));
    assert!(x == y, "{}: typed rows differ", S::NAME);
}

/// The table rendered with every table's keys in reverse order (inline tables throughout).
fn render_reversed(t: &Table) -> String {
    fn scalar(v: &Value) -> String {
        let mut t = Table::new();
        t.insert("k".into(), v.clone());
        let s = ftoml::render(&t);
        s["k = ".len()..s.len() - 1].to_string()
    }
    fn key(k: &str) -> String {
        let mut t = Table::new();
        t.insert(k.into(), Value::Boolean(true));
        let s = ftoml::render(&t);
        s[..s.len() - " = true\n".len()].to_string()
    }
    fn value(v: &Value) -> String {
        match v {
            Value::Table(t) => {
                let body: Vec<String> = t
                    .iter()
                    .rev()
                    .map(|(k, x)| format!("{} = {}", key(k), value(x)))
                    .collect();
                format!("{{{}}}", body.join(", "))
            }
            Value::Array(a) => format!("[{}]", a.iter().map(value).collect::<Vec<_>>().join(", ")),
            other => scalar(other),
        }
    }
    let mut out = String::new();
    for (k, v) in t.iter().rev() {
        let _ = writeln!(out, "{} = {}", key(k), value(v));
    }
    out
}

#[test]
fn canonical_rendering_round_trips_and_key_order_does_not_matter() {
    let files = registry_files();
    for (name, bytes) in &files {
        let tree = ftoml::parse(bytes).expect("parse");
        let canon = canonical(name, bytes).expect("canonical");
        assert_eq!(
            ftoml::parse(canon.as_bytes()).expect("reparse"),
            tree,
            "{name}: round trip"
        );
        assert_eq!(
            canonical(name, canon.as_bytes()).expect("canonical twice"),
            canon,
            "{name}: idempotent"
        );
        let rev = render_reversed(&tree);
        assert_eq!(
            ftoml::parse(rev.as_bytes()).expect("reversed parse"),
            tree,
            "{name}: reversed tree"
        );
        assert_eq!(
            canonical(name, rev.as_bytes()).expect("reversed canonical"),
            canon,
            "{name}: reversed canonical"
        );
        // Same bytes, same value; reordered keys, same value.
        match name.as_str() {
            "aliases" => same_rows::<Aliases>(bytes, rev.as_bytes()),
            "archive_snapshots" => same_rows::<ArchiveSnapshots>(bytes, rev.as_bytes()),
            "atomic_weights" => same_rows::<AtomicWeightTable>(bytes, rev.as_bytes()),
            "calendars" => same_rows::<Calendars>(bytes, rev.as_bytes()),
            "close_policy" => same_rows::<ClosePolicy>(bytes, rev.as_bytes()),
            "crates" => same_rows::<Crates>(bytes, rev.as_bytes()),
            "decision_classes" => same_rows::<DecisionClasses>(bytes, rev.as_bytes()),
            "deps_allowlist" => same_rows::<DepsAllowlist>(bytes, rev.as_bytes()),
            "gate_runs" => same_rows::<GateRuns>(bytes, rev.as_bytes()),
            "gates" => same_rows::<Gates>(bytes, rev.as_bytes()),
            "goals" => same_rows::<Goals>(bytes, rev.as_bytes()),
            "human_acts" => same_rows::<HumanActs>(bytes, rev.as_bytes()),
            "human_budget" => same_rows::<HumanBudget>(bytes, rev.as_bytes()),
            "loc_budget" => same_rows::<LocBudget>(bytes, rev.as_bytes()),
            "milestones" => same_rows::<Milestones>(bytes, rev.as_bytes()),
            "open_data_02_rows" => same_rows::<OpenData02Rows>(bytes, rev.as_bytes()),
            "oracles" => same_rows::<Oracles>(bytes, rev.as_bytes()),
            "owner_rulings" => same_rows::<OwnerRulings>(bytes, rev.as_bytes()),
            "premise_attribution" => same_rows::<PremiseAttribution>(bytes, rev.as_bytes()),
            "priority" => same_rows::<Priority>(bytes, rev.as_bytes()),
            "refusals" => same_rows::<Refusals>(bytes, rev.as_bytes()),
            "sources" => same_rows::<Sources>(bytes, rev.as_bytes()),
            "lifts" => same_rows::<Lifts>(bytes, rev.as_bytes()),
            "test_methods" => same_rows::<TestMethodTable>(bytes, rev.as_bytes()),
            "unit_cards" => same_rows::<UnitCardTable>(bytes, rev.as_bytes()),
            "units" => same_rows::<Units>(bytes, rev.as_bytes()),
            other => panic!("no typed comparison for {other}"),
        }
        same_rows_any(name, bytes);
    }
    same_rows::<Tenants>(
        &fixture("tenants_honest.toml"),
        render_reversed(&ftoml::parse(&fixture("tenants_honest.toml")).unwrap()).as_bytes(),
    );
}

fn same_rows_any(name: &str, bytes: &[u8]) {
    // Determinism: two parses of the same bytes give the same value, at the schema's phase.
    let at = forl_registry::schema(name).expect("a schema").phase;
    let a = load(name, at, bytes);
    let b = load(name, at, bytes);
    assert!(a.is_ok(), "{name}: {a:?}");
    assert_eq!(a, b, "{name}: nondeterministic parse");
}

// ---------------------------------------------------------------------------------------------------------------------
// The TOML reader against the `toml` crate (test-only oracle).
// ---------------------------------------------------------------------------------------------------------------------

fn from_oracle(v: &toml::Value) -> Value {
    match v {
        toml::Value::String(s) => Value::String(s.clone()),
        toml::Value::Integer(i) => Value::Integer(*i),
        toml::Value::Float(f) => Value::Float(*f),
        toml::Value::Boolean(b) => Value::Boolean(*b),
        toml::Value::Datetime(d) => Value::String(datetime_key(&d.to_string())),
        toml::Value::Array(a) => Value::Array(a.iter().map(from_oracle).collect()),
        toml::Value::Table(t) => {
            Value::Table(t.iter().map(|(k, x)| (k.clone(), from_oracle(x))).collect())
        }
    }
}

/// A date-time's comparison key: `T` for the date/time separator and `Z` for UTC, both of which TOML lets a file
/// spell in lower case or (the separator) as a space, and fractional seconds without trailing zeros.
fn datetime_key(text: &str) -> String {
    let mut t: Vec<char> = text.chars().collect();
    if t.len() > 10 && matches!(t[10], ' ' | 't') {
        t[10] = 'T';
    }
    if t.last() == Some(&'z') {
        let n = t.len() - 1;
        t[n] = 'Z';
    }
    let mut s: String = t.into_iter().collect();
    if let Some(dot) = s.find('.') {
        let end = s[dot + 1..]
            .find(|c: char| !c.is_ascii_digit())
            .map_or(s.len(), |i| dot + 1 + i);
        let frac = s[dot + 1..end].trim_end_matches('0').to_string();
        let tail = s[end..].to_string();
        s.truncate(dot);
        if !frac.is_empty() {
            s.push('.');
            s.push_str(&frac);
        }
        s.push_str(&tail);
    }
    format!("datetime:{s}")
}

/// Our tree with date-times written as the oracle's conversion writes them.
fn comparable(v: &Value) -> Value {
    match v {
        Value::Datetime(d) => Value::String(datetime_key(&d.text)),
        Value::Array(a) => Value::Array(a.iter().map(comparable).collect()),
        Value::Table(t) => {
            Value::Table(t.iter().map(|(k, x)| (k.clone(), comparable(x))).collect())
        }
        Value::Float(f) if f.is_nan() => Value::String("nan".into()),
        Value::Float(f) => Value::Float(*f),
        other => other.clone(),
    }
}

/// `None` when both readers agree; otherwise what differs. A refusal at this crate's documented nesting limit
/// (64 levels; 64 key parts) where the oracle accepts is agreement.
fn oracle_disagreement(bytes: &[u8]) -> Option<String> {
    let ours = ftoml::parse(bytes);
    let theirs = std::str::from_utf8(bytes)
        .map_err(|e| e.to_string())
        .and_then(|s| toml::from_str::<toml::Table>(s).map_err(|e| e.to_string()));
    match (ours, theirs) {
        (Ok(a), Ok(b)) => {
            let a = comparable(&Value::Table(a));
            let b = comparable(&from_oracle(&toml::Value::Table(b)));
            (a != b).then(|| "both accept, trees differ".to_string())
        }
        (Err(_), Err(_)) => None,
        (Err(e), Ok(_))
            if e.msg.contains("nesting deeper than") || e.msg.contains("more than 64 parts") =>
        {
            None
        }
        (Err(e), Ok(_)) => Some(format!(
            "we refuse ({}:{} {}), the oracle accepts",
            e.line, e.col, e.msg
        )),
        (Ok(_), Err(e)) => Some(format!(
            "we accept, the oracle refuses: {}",
            e.lines().next().unwrap_or("")
        )),
    }
}

#[test]
fn toml_reader_agrees_with_the_oracle_on_every_registry_and_fixture() {
    let mut inputs: Vec<(String, Vec<u8>)> = registry_files().into_iter().collect();
    for e in std::fs::read_dir(repo().join("tests/fixtures/bd_032")).expect("fixtures") {
        let p = e.expect("entry").path();
        if p.extension().and_then(|x| x.to_str()) == Some("toml") {
            inputs.push((p.display().to_string(), std::fs::read(&p).expect("fixture")));
        }
    }
    let cases: &[&str] = &[
        "a = 1\nb = 0x1F\nc = 0o17\nd = 0b101\ne = 1_000\nf = -0.0\ng = 6.02e23\nh = inf\ni = -nan\n",
        "s = \"\\u00e9\\U0001F600\\t\"\nl = 'C:\\x'\nm = \"\"\"\nline\\\n  joined\"\"\"\nn = '''\nraw\\n'''\n",
        "d1 = 1979-05-27T07:32:00Z\nd2 = 1979-05-27T00:32:00.999999-07:00\nd3 = 1979-05-27\nd4 = 07:32:00\nd5 = 1979-05-27 07:32:00\n",
        "[a.b]\nc = 1\n[a]\nd = 2\n[[x.y]]\nz = 1\n[[x.y]]\nz = 2\n",
        "a.b.c = 1\na.d = 2\n\"quoted key\".e = [1, [2, 3], {f = \"g\"}]\n",
        "a = [\n  1,\n  2, # comment\n]\nb = { c = 1, d.e = 2 }\n",
        "a = 1\na = 2\n",
        "[t]\nx = 1\n[t]\ny = 2\n",
        "a = {b = 1}\na.c = 2\n",
        "a = 01\n",
        "a = 9223372036854775808\n",
        "a = \"\\x41\"\n",
        "a = 1979-02-30\n",
        "a = [1, \"two\"]\n",
        "bare-key_1 = true\n'literal key' = false\n",
        // C1 controls are ordinary characters; C0 controls other than tab are not (the fuzz found the C1 case).
        "a = \"\u{87}\" # \u{85}\nb = '\u{9f}'\n",
        "a = \"\u{1}\"\n",
        "a = 1 # \u{7f}\n",
    ];
    for (i, c) in cases.iter().enumerate() {
        inputs.push((format!("case {i}"), c.as_bytes().to_vec()));
    }
    let bad: Vec<String> = inputs
        .iter()
        .filter_map(|(n, b)| oracle_disagreement(b).map(|d| format!("{n}: {d}")))
        .collect();
    assert!(
        bad.is_empty(),
        "the TOML reader and the oracle disagree:\n{}",
        bad.join("\n")
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Fuzzing: 10⁴ inputs per registry, zero panics.
// ---------------------------------------------------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
}

fn line_spans(b: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, &c) in b.iter().enumerate() {
        if c == b'\n' {
            out.push((start, i + 1));
            start = i + 1;
        }
    }
    if start < b.len() {
        out.push((start, b.len()));
    }
    out
}

fn byte_mutation(rng: &mut Rng, seed: &[u8]) -> (&'static str, Vec<u8>) {
    let mut b = seed.to_vec();
    let op = rng.below(8);
    let name = match op {
        0 => {
            let i = rng.below(b.len());
            b[i] ^= 1 << rng.below(8);
            "byte_flip"
        }
        1 => {
            b.truncate(rng.below(b.len()));
            "truncation"
        }
        2 => {
            let lines = line_spans(&b);
            let (s, e) = lines[rng.below(lines.len())];
            let copy = b[s..e].to_vec();
            b.splice(e..e, copy);
            "duplicated_line"
        }
        3 => {
            let lines = line_spans(&b);
            let (s, e) = lines[rng.below(lines.len())];
            b.drain(s..e);
            "deleted_line"
        }
        4 => {
            let d = 1 + rng.below(300);
            let (open, close) = if rng.below(2) == 0 {
                ("[", "]")
            } else {
                ("{a = ", "}")
            };
            let mut ins = String::from("zz_nest = ");
            ins.push_str(&open.repeat(d));
            ins.push('1');
            ins.push_str(&close.repeat(d));
            ins.push('\n');
            let lines = line_spans(&b);
            let at = lines.first().map_or(0, |_| lines[rng.below(lines.len())].0);
            b.splice(at..at, ins.into_bytes());
            "deep_nesting"
        }
        5 => {
            let bad: [&[u8]; 4] = [
                &[0xff],
                &[0xc3],
                &[0xed, 0xa0, 0x80],
                &[0xf4, 0x90, 0x80, 0x80],
            ];
            let at = rng.below(b.len() + 1);
            b.splice(at..at, bad[rng.below(4)].iter().copied());
            "invalid_utf8"
        }
        6 => {
            let digits: Vec<usize> = (0..b.len()).filter(|&i| b[i].is_ascii_digit()).collect();
            if let Some(&i) = digits.get(rng.below(digits.len().max(1))) {
                let n = 20 + rng.below(30);
                let big: Vec<u8> = (0..n)
                    .map(|k| {
                        if k == 0 {
                            b'9'
                        } else {
                            b'0' + (rng.below(10) as u8)
                        }
                    })
                    .collect();
                let mut e = i;
                while e < b.len() && b[e].is_ascii_digit() {
                    e += 1;
                }
                b.splice(i..e, big);
            }
            "enormous_integer"
        }
        _ => {
            let s = rng.below(b.len());
            let e = (s + 1 + rng.below(64)).min(b.len());
            let chunk = b[s..e].to_vec();
            let at = rng.below(b.len() + 1);
            b.splice(at..at, chunk);
            "splice"
        }
    };
    (name, b)
}

/// A random path into the tree, as keys and indices.
fn pick_path(rng: &mut Rng, mut v: &Value) -> Vec<Result<String, usize>> {
    let mut path = Vec::new();
    loop {
        match v {
            Value::Table(t) if !t.is_empty() && (path.is_empty() || rng.below(3) != 0) => {
                let (k, x) = t.iter().nth(rng.below(t.len())).expect("in range");
                path.push(Ok(k.clone()));
                v = x;
            }
            Value::Array(a) if !a.is_empty() && rng.below(3) != 0 => {
                let i = rng.below(a.len());
                path.push(Err(i));
                v = &a[i];
            }
            _ => return path,
        }
    }
}

fn at_mut<'a>(v: &'a mut Value, path: &[Result<String, usize>]) -> &'a mut Value {
    let mut cur = v;
    for p in path {
        cur = match (cur, p) {
            (Value::Table(t), Ok(k)) => t.get_mut(k).expect("path"),
            (Value::Array(a), Err(i)) => &mut a[*i],
            _ => unreachable!("path follows the tree"),
        };
    }
    cur
}

fn tree_mutation(rng: &mut Rng, seed: &Table) -> (&'static str, Vec<u8>) {
    let mut root = Value::Table(seed.clone());
    let path = pick_path(rng, &root);
    let name;
    {
        let target = at_mut(&mut root, &path);
        match rng.below(6) {
            0 => {
                // The key or element at the end of the path is removed below (a missing field).
                name = "tree_remove";
                let _ = target;
            }
            1 => {
                name = "tree_retype";
                *target = match target {
                    Value::String(_) => Value::Integer(rng.next() as i64),
                    Value::Integer(_) => Value::Float(-0.5),
                    Value::Float(_) => Value::Boolean(true),
                    Value::Boolean(_) => Value::Array(vec![Value::Integer(1)]),
                    Value::Array(_) => Value::String("x".into()),
                    Value::Table(_) => Value::String("INT-cc3-7".into()),
                    Value::Datetime(_) => Value::String("1979-05-27".into()),
                };
            }
            2 => {
                name = "tree_unknown_key";
                if let Value::Table(t) = target {
                    t.insert("zz_unknown".into(), Value::Integer(1));
                } else {
                    *target = Value::Float(f64::MAX);
                }
            }
            3 => {
                name = "tree_duplicate_element";
                if let Value::Array(a) = target
                    && !a.is_empty()
                {
                    let x = a[rng.below(a.len())].clone();
                    a.push(x);
                } else {
                    *target = Value::String(String::new());
                }
            }
            4 => {
                name = "tree_id_cell";
                let cells = [
                    Value::Integer(42),
                    Value::Float(7.0),
                    Value::String("INT-cc3-7".into()),
                    Value::String("OPEN-OWN-1".into()),
                    Value::String("BD-1".into()),
                    Value::String("WK0-9".into()),
                ];
                *target = cells[rng.below(cells.len())].clone();
            }
            _ => {
                name = "tree_string_edit";
                *target = match &*target {
                    Value::String(s) => {
                        let mut s = s.clone();
                        // The byte midpoint can fall inside a multibyte character (`§`, `⁴`); insert at the char
                        // boundary at or before it, so the mutator itself never panics.
                        let mut at = s.len() / 2;
                        while !s.is_char_boundary(at) {
                            at -= 1;
                        }
                        s.insert(
                            at,
                            ['\u{0301}', ' ', '\u{0}', '@', '\u{FEFF}'][rng.below(5)],
                        );
                        Value::String(s)
                    }
                    other => Value::Array(vec![other.clone(), other.clone()]),
                };
            }
        }
    }
    if name == "tree_remove"
        && let Some(last) = path.last()
    {
        match (at_mut(&mut root, &path[..path.len() - 1]), last) {
            (Value::Table(t), Ok(k)) => {
                t.remove(k);
            }
            (Value::Array(a), Err(i)) => {
                a.remove(*i);
            }
            _ => {}
        }
    }
    let Value::Table(t) = root else {
        unreachable!()
    };
    (name, ftoml::render(&t).into_bytes())
}

/// The first `n` rows of the source catalogue, with `meta.rows` to match: a seed small enough that each fuzz input
/// mutates a row rather than one cell in 242.
fn trimmed_sources(bytes: &[u8], n: usize) -> Vec<u8> {
    let mut t = ftoml::parse(bytes).expect("sources.toml parses");
    match t.get_mut("source") {
        Some(Value::Array(rows)) => rows.truncate(n),
        _ => panic!("sources.toml has no [[source]] rows"),
    }
    match t.get_mut("meta") {
        Some(Value::Table(meta)) => {
            meta.insert("rows".into(), Value::Integer(n as i64));
        }
        _ => panic!("sources.toml has no [meta]"),
    }
    let seed = ftoml::render(&t).into_bytes();
    assert_eq!(
        load("sources", Milestone::Wk0, &seed),
        Ok(n),
        "the trimmed seed parses"
    );
    seed
}

/// The first `n` gate rows that point at no other row, with `gate_count` to match and the split, retired and id-less
/// tables dropped: a seed small enough that each fuzz input mutates a row rather than one cell in 252.
fn trimmed_gates(bytes: &[u8], n: usize) -> Vec<u8> {
    let mut t = ftoml::parse(bytes).expect("gates.toml parses");
    match t.get_mut("gate") {
        Some(Value::Array(rows)) => {
            rows.retain(|r| matches!(r, Value::Table(r) if !r.contains_key("pointer_to")));
            rows.truncate(n);
        }
        _ => panic!("gates.toml has no [[gate]] rows"),
    }
    for k in ["split", "retired", "id_less_row"] {
        t.remove(k);
    }
    t.insert("gate_count".into(), Value::Integer(n as i64));
    let seed = ftoml::render(&t).into_bytes();
    assert_eq!(
        load("gates", Milestone::Wk0, &seed),
        Ok(n),
        "the trimmed seed parses"
    );
    seed
}

/// The fuzz seed for each schema: its registry file, a trimmed archive (two of its rows) or catalogue (three), or a
/// fixture.
fn fuzz_seeds() -> BTreeMap<&'static str, Vec<u8>> {
    let files = registry_files();
    let mut out = BTreeMap::new();
    for s in SCHEMAS {
        let seed = match s.name {
            "tenants" => fixture("tenants_honest.toml"),
            "archive_snapshots" => fixture("archive_honest_two_part.toml"),
            "sources" => trimmed_sources(&files["sources"], 3),
            "gates" => trimmed_gates(&files["gates"], 3),
            name => files
                .get(name)
                .cloned()
                .unwrap_or_else(|| panic!("no fuzz seed for {name}")),
        };
        out.insert(s.name, seed);
    }
    out
}

#[test]
fn fuzz_ten_thousand_inputs_per_registry_without_a_panic() {
    const N: usize = 10_000;
    let seeds = fuzz_seeds();
    // A schema added without a seed fails here, not silently.
    assert_eq!(seeds.len(), SCHEMAS.len());
    // Each registry has its own random numbers: side by side they get the same inputs as one after the other.
    let fuzz = |s: &forl_registry::SchemaInfo| {
        let mut disagreements = Vec::new();
        let seed = &seeds[s.name];
        assert!((s.check)(seed).is_ok(), "{}: the seed must parse", s.name);
        let seed_tree = ftoml::parse(seed).expect("seed tree");
        let mut rng = Rng(u64::from_le_bytes(*b"bd032fz!")
            ^ s.name
                .bytes()
                .fold(0u64, |h, c| h.wrapping_mul(31).wrapping_add(c.into())));
        let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
        let mut by_op: BTreeMap<&str, usize> = BTreeMap::new();
        let mut corpus = forl_types::Digest32::of_content(b"");
        let mut hasher_input = Vec::new();
        let (mut panics, mut ok, mut oracle_checked) = (0usize, 0usize, 0usize);
        for i in 0..N {
            let (op, input) = if i % 2 == 0 {
                byte_mutation(&mut rng, seed)
            } else {
                tree_mutation(&mut rng, &seed_tree)
            };
            *by_op.entry(op).or_default() += 1;
            hasher_input.extend_from_slice(&(input.len() as u64).to_le_bytes());
            hasher_input.extend_from_slice(&input);
            if hasher_input.len() > (1 << 24) {
                let mut acc = corpus.to_string().into_bytes();
                acc.extend_from_slice(&hasher_input);
                corpus = forl_types::Digest32::of_content(&acc);
                hasher_input.clear();
            }
            let check = s.check;
            let r = std::panic::catch_unwind(|| check(&input));
            match r {
                Err(_) => {
                    panics += 1;
                    eprintln!("PANIC: registry {} input {} step fuzz", s.name, b3(&input));
                }
                Ok(Ok(_)) => ok += 1,
                Ok(Err(e)) => {
                    *by_kind.entry(e.lint_id().to_string()).or_default() += 1;
                    let refusal = e
                        .refusal()
                        .expect("a load error is a 902")
                        .expect("the catalogue resolves 902");
                    assert_eq!(refusal.code().value(), 902);
                    assert_eq!(refusal.subcase(), Some(REGISTRY_LOAD_REJECTED));
                }
            }
            if i % 2 == 0 && i % 16 == 0 {
                oracle_checked += 1;
                if let Some(d) = oracle_disagreement(&input) {
                    disagreements.push(format!("{} {op} {}: {d}", s.name, b3(&input)));
                }
            }
        }
        let mut acc = corpus.to_string().into_bytes();
        acc.extend_from_slice(&hasher_input);
        corpus = forl_types::Digest32::of_content(&acc);
        assert_eq!(panics, 0, "{}: {panics} panics", s.name);
        assert!(ok + by_kind.values().sum::<usize>() == N);
        assert!(
            by_kind.len() >= 4,
            "{}: the fuzz reached only {:?}",
            s.name,
            by_kind
        );
        let kinds: Vec<String> = by_kind
            .iter()
            .map(|(k, n)| format!("{}:{n}", json_str(k)))
            .collect();
        let ops: Vec<String> = by_op
            .iter()
            .map(|(k, n)| format!("{}:{n}", json_str(k)))
            .collect();
        let line = format!(
            "{{\"step\":\"fuzz\",\"registry\":{},\"seed_blake3\":{},\"inputs\":{N},\"panics\":{panics},\"ok\":{ok},\"errors_by_lint_id\":{{{}}},\"inputs_by_mutation\":{{{}}},\"corpus_blake3\":{},\"oracle_compared\":{oracle_checked}}}",
            json_str(s.name),
            json_str(&b3(seed)),
            kinds.join(","),
            ops.join(","),
            json_str(&format!("blake3:{corpus}"))
        );
        (line, disagreements)
    };
    let (lines, disagreements): (Vec<_>, Vec<_>) = std::thread::scope(|scope| {
        let runs: Vec<_> = SCHEMAS.iter().map(|s| scope.spawn(|| fuzz(s))).collect();
        runs.into_iter().map(|run| run.join().unwrap()).unzip()
    });
    let total_disagreements = disagreements.concat();
    emit("fuzz.jsonl", &lines);
    assert!(
        total_disagreements.is_empty(),
        "oracle disagreements:\n{}",
        total_disagreements.join("\n")
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Typed errors: unknown, missing, version, ids.
// ---------------------------------------------------------------------------------------------------------------------

fn err_of(name: &str, bytes: &[u8]) -> RegistryError {
    match load(name, Milestone::M3, bytes) {
        Err(e) => e,
        Ok(n) => panic!("{name}: expected a rejection, got {n} rows"),
    }
}

#[test]
fn unknown_missing_and_version_errors_are_typed() {
    let e = err_of("refusals", &fixture("planted_refusals_unknown_field.toml"));
    assert_eq!(e.kind, ErrorKind::UnknownField);
    assert!(e.path.ends_with("severity"), "{e}");
    assert_eq!(e.lint_id(), "registry/unknown-field");

    let e = err_of(
        "human_budget",
        &fixture("planted_human_budget_missing_field.toml"),
    );
    assert_eq!(e.kind, ErrorKind::MissingField);
    assert!(e.path.ends_with("quota"), "{e}");

    let e = err_of(
        "milestones",
        &fixture("planted_milestones_schema_version.toml"),
    );
    assert!(
        matches!(&e.kind, ErrorKind::SchemaVersion { found, expected }
        if found.contains("forl.milestones.v2") && expected == "forl.milestones.v1"),
        "{e}"
    );

    let e = err_of("tenants", &fixture("planted_tenants_unknown_field.toml"));
    assert_eq!(e.kind, ErrorKind::UnknownField);
    assert!(e.path.ends_with("market"), "{e}");
}

/// `[[target_override]]` (close-reason rule 4 exceptions, which `xtask lint close-reasons` also reads) is part of the
/// typed close policy: the live row parses, and a malformed or duplicated row is a typed rejection naming its bead.
#[test]
fn close_policy_target_overrides_are_typed() {
    let live = read("registries/close_policy.toml");
    let rows = ClosePolicy::parse(&live).expect("the live close policy parses");
    assert_eq!(
        rows.target_overrides.get("BD-040"),
        Some(&vec!["xtask/bd_028".to_string()]),
        "BD-040's NotTriggered close cites BD-028's test"
    );
    let text = String::from_utf8(live).unwrap();
    let row = "[[target_override]]\nbead = \"BD-040\"\ntests = [\"xtask/bd_028\"]\n";
    assert_eq!(
        text.matches(row).count(),
        1,
        "the live row is where the test expects it"
    );
    let bad = text.replace(
        row,
        "[[target_override]]\nbead = \"BD-040\"\ntests = [\"bd_028\"]\n",
    );
    let e = err_of("close_policy", bad.as_bytes());
    assert_eq!(e.kind, ErrorKind::BadValue, "{e}");
    assert_eq!(e.row, "BD-040", "{e}");
    // Only an override may name a reality-check bead: the pre-lint rows keep the plan's own bead ids.
    let rc = text.replace(
        row,
        "[[target_override]]\nbead = \"RC-99.1\"\ntests = [\"xtask/bd_028\"]\n",
    );
    assert!(
        ClosePolicy::parse(rc.as_bytes())
            .unwrap()
            .target_overrides
            .contains_key("RC-99.1")
    );
    let first = text.find("\n[[pre_lint]]").expect("a pre-lint row");
    let (head, rows) = text.split_at(first);
    let id = rows.find("bead = \"BD-").expect("its bead") + "bead = \"".len();
    let pre = format!("{head}{}RC-01{}", &rows[..id], &rows[id + "BD-001".len()..]);
    let e = err_of("close_policy", pre.as_bytes());
    assert_eq!(e.kind, ErrorKind::BadId, "{e}");
    let dup = text.replace(row, &format!("{row}\n{row}"));
    let e = err_of("close_policy", dup.as_bytes());
    assert_eq!(e.lint_id(), "close_policy/duplicate-target-override", "{e}");
    assert_eq!(e.row, "BD-040", "{e}");
}

/// The workspace lints read these three registries through this crate, so a rule that is broken in one of them is refused
/// here, by name. Each case is one edit of the live file; a file that needed no edit would test nothing.
#[test]
fn workspace_registry_rules_are_typed() {
    let live = |name: &str| {
        let text = String::from_utf8(read(&format!("registries/{name}.toml"))).expect("utf-8");
        load(name, Milestone::M3, text.as_bytes()).expect("the live file loads");
        text
    };
    let crates = live("crates");
    let wire = "[[crate]]\nname = \"forl-wire\"\nlayer = \"S0\"\ncodename = \"Flange\"\nfirst = \"M0\"\nkloc_m6 = \"2-4\"\ndeps = [\"forl-types\"]\n";
    let twice = format!("{wire}{wire}");
    let other = format!("{wire}{}", wire.replace("2-4", "3-5"));
    let edits = [
        // (registry, the live text, what stands there instead, the lint id, the row)
        (
            "crates",
            "S0 = [\"S0\"]\n",
            "S0 = []\n",
            "crates/layers",
            "S0",
        ),
        (
            "crates",
            "S0 = [\"S0\"]\n",
            "S0 = [\"S0\", \"S9\"]\n",
            "crates/layers",
            "S9",
        ),
        (
            "crates",
            "branches = { ",
            "branches = { M7 = \"M9\", ",
            "crates/branch-unknown",
            "M7",
        ),
        (
            "crates",
            "{ name = \"data-fitness\", phase = \"M2\" }",
            "{ name = \"data-fitness\", phase = \"WK0\" }",
            "crates/feature-early",
            "forl-claim",
        ),
        (
            "crates",
            "late_deps = [{ to = \"forl-calib\", feature = \"assurance\", phase = \"M2\" }]",
            "late_deps = [{ to = \"forl-calib\", feature = \"assurance\", phase = \"M3\" }]",
            "crates/late-feature",
            "",
        ),
        (
            "crates",
            "layer = \"K\"\ntier = \"K0\"\n",
            "layer = \"K\"\n",
            "crates/tier",
            "",
        ),
        (
            "crates",
            "same_layer = [{ to = \"forl-opt\", declared = \"E->E\" }]\n",
            "",
            "crates/same-layer",
            "",
        ),
        (
            "crates",
            "same_layer = [{ to = \"forl-opt\", declared = \"E->E\" }]\n",
            "same_layer = [{ to = \"forl-opt\", declared = \"E->K\" }]\n",
            "crates/same-layer",
            "",
        ),
        (
            "crates",
            wire,
            twice.as_str(),
            "crates/duplicate-crate",
            "forl-wire",
        ),
        (
            "crates",
            wire,
            other.as_str(),
            "crates/ambiguous-crate",
            "forl-wire",
        ),
        (
            "crates",
            "upstream = [\"fs-blake3\"]\n",
            "upstream = [\"fs-blake4\"]\n",
            "crates/upstream-unknown",
            "forl-types",
        ),
        (
            "crates",
            "sole_importer = \"forl-qty\"\n",
            "sole_importer = \"forl-nowhere\"\n",
            "crates/importer-unknown",
            "fs-qty",
        ),
        (
            "crates",
            "planner_root = \"forl-plannermodel\"\n",
            "planner_root = \"forl-nowhere\"\n",
            "crates/rule-unknown",
            "-",
        ),
        (
            "crates",
            "forbidden_from = \"planner_side\"\n",
            "forbidden_from = \"truth_side\"\n",
            "registry/bad-value",
            "",
        ),
        (
            "milestones",
            "branch_of = \"M2\"\n",
            "",
            "milestones/branch",
            "M2-PILOT",
        ),
        (
            "milestones",
            "\"forl-vv/vv-m0\"",
            "\"forl-vv/vv-m0/again\"",
            "registry/bad-value",
            "M0",
        ),
        (
            "milestones",
            "\"forl-vv/vv-m0\"",
            "\"forl-vv/vv-m0 \"",
            "registry/bad-value",
            "M0",
        ),
        (
            "crates",
            "order = [\"K0\", \"K1\", \"K2\", \"K3\", \"K4\"]\n",
            "order = []\n",
            "registry/bad-value",
            "-",
        ),
        (
            "milestones",
            "requires = [\"forl-market/regional-market\"]\n",
            "requires = []\n",
            "registry/bad-value",
            "",
        ),
        (
            "close_policy",
            "reference_prefixes = [\"test\", ",
            "reference_prefixes = [",
            "close_policy/regex-prefixes",
            "-",
        ),
        (
            "close_policy",
            "route = \"receipt\"\n",
            "route = \"hearsay\"\n",
            "registry/bad-value",
            "",
        ),
        (
            "crates",
            "S0 = [\"S0\"]\n",
            "S0 = [\"S0\"]\nS9 = [\"S0\"]\n",
            "crates/layers",
            "S9",
        ),
        (
            "crates",
            "layer = \"K\"\ntier = \"K0\"\n",
            "layer = \"K\"\ntier = \"K9\"\n",
            "registry/bad-value",
            "",
        ),
        (
            "crates",
            "layer = \"S0\"\n",
            "layer = \"S0\"\ntier = \"K0\"\n",
            "crates/tier",
            "",
        ),
        (
            "crates",
            "{ name = \"data-fitness\", phase = \"M2\" }",
            "{ name = \"data-fitness\", phase = \"M9\" }",
            "registry/bad-value",
            "",
        ),
        (
            "crates",
            "{ name = \"data-fitness\", phase = \"M2\" }",
            "{ name = \"data-fitness\", phase = \"M2\" }, { name = \"data-fitness\", phase = \"M3\" }",
            "crates/duplicate-feature",
            "",
        ),
        (
            "crates",
            "deps = [\"forl-types\"]\n",
            "deps = [\"forl-nowhere\"]\n",
            "crates/edge-unknown",
            "",
        ),
        (
            "crates",
            "name = \"fsqlite\"\ncrates",
            "name = \"asupersync\"\ncrates",
            "crates/duplicate-upstream",
            "asupersync",
        ),
        (
            "crates",
            "crates = [\"fsqlite\"]\n",
            "crates = [\"fsqlite\", \"asupersync\"]\n",
            "crates/package-twice",
            "fsqlite",
        ),
        (
            "milestones",
            "id = \"M0\"\nordinal = 1\n",
            "id = \"WK0\"\nordinal = 0\n",
            "milestones/duplicate",
            "WK0",
        ),
        (
            "close_policy",
            "name = \"mirror-eligibility\"\n",
            "name = \"archive-manifest\"\n",
            "close_policy/duplicate-check",
            "archive-manifest",
        ),
        (
            "close_policy",
            "expect_exit = [",
            "expect_exit = [7, ",
            "close_policy/expect-exit-count",
            "",
        ),
        (
            "close_policy",
            "lint_epoch_utc = \"2026-11-30T18:15:00Z\"",
            "lint_epoch_utc = \"2026-11-30 18:15:00Z\"",
            "registry/bad-value",
            "-",
        ),
        (
            "close_policy",
            "lint_epoch_utc = \"2026-11-30T18:15:00Z\"",
            "lint_epoch_utc = \"2026-11-3é18:15:00Z\"",
            "registry/bad-value",
            "-",
        ),
    ];
    for (name, old, new, lint, row) in edits {
        let text = live(name);
        let planted = text.replacen(old, new, 1);
        assert_ne!(planted, text, "{lint}: the live file has no {old:?}");
        let e = err_of(name, planted.as_bytes());
        assert_eq!(e.lint_id(), lint, "{new:?}: {e}");
        assert!(row.is_empty() || e.row == row, "{new:?}: {e}");
    }
    // Every milestone has its row.
    let text = live("milestones");
    let last = text.find("[[milestone]]\nid = \"M6\"").expect("M6's row");
    let after = text[last + 2..].find("[[").expect("the couplings");
    let planted = format!("{}{}", &text[..last], &text[last + 2 + after..]);
    let e = err_of("milestones", planted.as_bytes());
    assert_eq!((e.lint_id(), e.row.as_str()), ("milestones/missing", "M6"));
    // A dev rule names crates of the table, too.
    let at = crates.find("[[dev_rules.rule]]").expect("a dev rule");
    let (head, rules) = crates.split_at(at);
    let planted = format!(
        "{head}{}",
        rules.replacen("\"forl-truth\"", "\"forl-nowhere\"", 1)
    );
    assert_ne!(planted, crates);
    let e = err_of("crates", planted.as_bytes());
    assert_eq!(
        (e.lint_id(), e.row.as_str()),
        ("crates/rule-unknown", "INV-OWN-03"),
        "{e}"
    );
}

#[test]
fn fix_arguments_follow_their_kind() {
    // The pairs forl-types' generator reads: SupplyInput `field`, HumanAct `act`, NarrowClaim `class`, None `why`, and
    // no argument for any other variant. 304's WK0 subcase freeze_without_ruling is the live HumanAct row.
    let live = String::from_utf8(read("registries/refusals.toml")).expect("utf-8");
    let human = r#"fix = { kind = "HumanAct", act = "owner ruling" }"#;
    assert_eq!(live.matches(human).count(), 1);
    for (planted, kind, key) in [
        (
            r#"fix = { kind = "HumanAct", field = "owner ruling" }"#,
            ErrorKind::UnknownField,
            "field",
        ),
        (
            r#"fix = { kind = "HumanAct" }"#,
            ErrorKind::MissingField,
            "act",
        ),
        (
            r#"fix = { kind = "ObtainGrant", act = "owner ruling" }"#,
            ErrorKind::UnknownField,
            "act",
        ),
    ] {
        let e = err_of("refusals", live.replacen(human, planted, 1).as_bytes());
        assert_eq!(e.kind, kind, "{planted}: {e}");
        assert!(e.path.ends_with(&format!("fix.{key}")), "{planted}: {e}");
        assert_eq!(e.row, "304/freeze_without_ruling", "{planted}: {e}");
    }
}

#[test]
fn id_fields_go_through_the_grammar() {
    // An adjudication citation is never a registry id.
    assert!(ids::is_adjudication_citation("INT-cc3-7"));
    let e = err_of("owner_rulings", &fixture("planted_adjudication_alias.toml"));
    assert_eq!(e.kind, ErrorKind::BadId, "{e}");
    assert_eq!(e.row, "OPEN-OWN-03");
    // Zero-padding is never normalised: both spellings are valid ids and stay distinct.
    assert!(ids::check(ids::IdKind::Invariant, "INV-WAR-1").is_ok());
    assert!(ids::check(ids::IdKind::Invariant, "INV-WAR-01").is_ok());
    let rows = Aliases::parse(&fixture("aliases_zero_padding.toml")).expect("both spellings load");
    assert_eq!(rows.aliases["INV-WAR-1"].target, 902);
    assert_eq!(rows.aliases["INV-WAR-01"].target, 506);
    // OPEN-OWN-1 is not OPEN-OWN-01's spelling: refused, not padded.
    let e = err_of(
        "premise_attribution",
        &fixture("planted_premise_unpadded_id.toml"),
    );
    assert_eq!(e.kind, ErrorKind::BadId, "{e}");
    assert!(e.path.ends_with("owner_ruling"));
    // Numeric cells are refused through the strict-string parser, never coerced.
    let e = err_of("tenants", &fixture("planted_tenants_numeric_id.toml"));
    assert_eq!(e.kind, ErrorKind::BadId);
    assert!(e.detail.contains("integer(42)"), "{e}");
    let e = err_of("tenants", &fixture("planted_tenants_float_id.toml"));
    assert_eq!(e.kind, ErrorKind::BadId);
    assert!(e.detail.contains("float(7)"), "{e}");
}

// ---------------------------------------------------------------------------------------------------------------------
// The compiled Day-1 lint against the standalone checker.
// ---------------------------------------------------------------------------------------------------------------------

/// A minimal JSON reader for the verdict files (objects, arrays, strings, numbers, booleans, null).
#[derive(Clone, Debug, PartialEq)]
enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(BTreeMap<String, J>),
}

impl J {
    fn get(&self, k: &str) -> &J {
        match self {
            J::Obj(m) => m.get(k).unwrap_or(&J::Null),
            _ => &J::Null,
        }
    }
    fn s(&self) -> &str {
        match self {
            J::Str(s) => s,
            other => panic!("not a string: {other:?}"),
        }
    }
    fn arr(&self) -> &[J] {
        match self {
            J::Arr(a) => a,
            other => panic!("not an array: {other:?}"),
        }
    }
    fn n(&self) -> f64 {
        match self {
            J::Num(n) => *n,
            other => panic!("not a number: {other:?}"),
        }
    }
}

fn parse_json(s: &str) -> J {
    fn ws(b: &[char], i: &mut usize) {
        while *i < b.len() && b[*i].is_whitespace() {
            *i += 1;
        }
    }
    fn val(b: &[char], i: &mut usize) -> J {
        ws(b, i);
        match b[*i] {
            '{' => {
                *i += 1;
                let mut m = BTreeMap::new();
                loop {
                    ws(b, i);
                    if b[*i] == '}' {
                        *i += 1;
                        return J::Obj(m);
                    }
                    let J::Str(k) = val(b, i) else { panic!("key") };
                    ws(b, i);
                    assert_eq!(b[*i], ':');
                    *i += 1;
                    let v = val(b, i);
                    m.insert(k, v);
                    ws(b, i);
                    if b[*i] == ',' {
                        *i += 1;
                    }
                }
            }
            '[' => {
                *i += 1;
                let mut a = Vec::new();
                loop {
                    ws(b, i);
                    if b[*i] == ']' {
                        *i += 1;
                        return J::Arr(a);
                    }
                    a.push(val(b, i));
                    ws(b, i);
                    if b[*i] == ',' {
                        *i += 1;
                    }
                }
            }
            '"' => {
                *i += 1;
                let mut s = String::new();
                loop {
                    let c = b[*i];
                    *i += 1;
                    match c {
                        '"' => return J::Str(s),
                        '\\' => {
                            let e = b[*i];
                            *i += 1;
                            match e {
                                'n' => s.push('\n'),
                                't' => s.push('\t'),
                                'r' => s.push('\r'),
                                'b' => s.push('\u{8}'),
                                'f' => s.push('\u{c}'),
                                'u' => {
                                    let hex: String = b[*i..*i + 4].iter().collect();
                                    *i += 4;
                                    let mut cp = u32::from_str_radix(&hex, 16).expect("hex");
                                    if (0xD800..0xDC00).contains(&cp)
                                        && b[*i] == '\\'
                                        && b[*i + 1] == 'u'
                                    {
                                        let lo: String = b[*i + 2..*i + 6].iter().collect();
                                        *i += 6;
                                        let lo = u32::from_str_radix(&lo, 16).expect("hex");
                                        cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    }
                                    s.push(char::from_u32(cp).expect("scalar"));
                                }
                                other => s.push(other),
                            }
                        }
                        c => s.push(c),
                    }
                }
            }
            't' => {
                *i += 4;
                J::Bool(true)
            }
            'f' => {
                *i += 5;
                J::Bool(false)
            }
            'n' => {
                *i += 4;
                J::Null
            }
            _ => {
                let st = *i;
                while *i < b.len() && "+-0123456789.eE".contains(b[*i]) {
                    *i += 1;
                }
                J::Num(
                    b[st..*i]
                        .iter()
                        .collect::<String>()
                        .parse()
                        .expect("number"),
                )
            }
        }
    }
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    val(&chars, &mut i)
}

fn jsonl(text: &str) -> Vec<J> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_json)
        .collect()
}

struct Day1 {
    plan: String,
    beads: BTreeSet<String>,
}

fn day1_inputs(header: &J) -> Day1 {
    let plan_path = input_path(header.get("plan").s());
    let plan = std::fs::read(&plan_path).unwrap_or_else(|e| {
        panic!(
            "the Day-1 replay needs the plan ({}): {e}; set FORL_BD032_INPUTS",
            plan_path.display()
        )
    });
    assert_eq!(
        b3(&plan),
        header.get("plan_blake3").s(),
        "the plan is not the one the checker read"
    );
    let map_path = input_path(header.get("bead_map").s());
    let map =
        std::fs::read(&map_path).unwrap_or_else(|e| panic!("bead map {}: {e}", map_path.display()));
    assert_eq!(
        b3(&map),
        header.get("bead_map_blake3").s(),
        "the bead map is not the one the checker read"
    );
    let beads = match parse_json(std::str::from_utf8(&map).expect("utf-8")) {
        J::Obj(m) => m.keys().cloned().collect(),
        J::Arr(a) => a.iter().map(|x| x.s().to_string()).collect(),
        other => panic!("bead map: {other:?}"),
    };
    Day1 {
        plan: String::from_utf8(plan).expect("plan is UTF-8"),
        beads,
    }
}

fn repo_file(rel: &str) -> Option<Vec<u8>> {
    let p = input_path(rel);
    if p.is_file() {
        return std::fs::read(p).ok();
    }
    let p = repo().join(rel);
    if p.is_file() {
        std::fs::read(p).ok()
    } else {
        None
    }
}

fn kind_str(k: Kind) -> &'static str {
    k.as_str()
}

#[test]
fn day1_replay_reproduces_the_standalone_checker() {
    let recs = jsonl(&String::from_utf8(fixture("day1_expected.jsonl")).expect("utf-8"));
    let header = &recs[0];
    assert_eq!(header.get("kind").s(), "header");
    assert_eq!(
        b3(&read(header.get("checker").s())),
        header.get("checker_blake3").s(),
        "the standalone checker changed since its verdicts were recorded; rerun make_fixtures.py"
    );
    let inputs = day1_inputs(header);
    let rf = |p: &str| repo_file(p);
    let mut lines = Vec::new();
    for rec in &recs[1..] {
        let path = rec.get("fixture").s();
        let bytes = read(path);
        assert_eq!(
            b3(&bytes),
            rec.get("fixture_blake3").s(),
            "{path} changed since its verdict was recorded"
        );
        let v = owner_lint::check(
            Ok(&bytes),
            &Inputs {
                plan: Ok(&inputs.plan),
                plan_path: header.get("plan").s(),
                repo_file: &rf,
                bead_map: Some(Ok(inputs.beads.clone())),
            },
        );
        let want: Vec<(String, String, String, String, String)> = rec
            .get("rejections")
            .arr()
            .iter()
            .map(|r| {
                (
                    r.get("row").s().to_string(),
                    r.get("field").s().to_string(),
                    r.get("rule").s().to_string(),
                    r.get("detail").s().to_string(),
                    r.get("kind").s().to_string(),
                )
            })
            .collect();
        let got: Vec<(String, String, String, String, String)> = v
            .rejections
            .iter()
            .map(|r| {
                (
                    r.row.clone(),
                    r.field.clone(),
                    r.rule.clone(),
                    r.detail.clone(),
                    kind_str(r.kind).to_string(),
                )
            })
            .collect();
        assert_eq!(
            got, want,
            "{path}: the compiled lint and the standalone checker differ"
        );
        assert_eq!(
            f64::from(v.exit_code()),
            rec.get("exit").n(),
            "{path}: exit"
        );
        let rules: Vec<String> = got.iter().map(|g| json_str(&g.2)).collect();
        lines.push(format!(
            "{{\"step\":\"day1_replay\",\"fixture\":{},\"fixture_blake3\":{},\"exit\":{},\"rules\":[{}],\"matches_standalone\":true}}",
            json_str(path),
            json_str(&b3(&bytes)),
            v.exit_code(),
            rules.join(",")
        ));
    }
    // BD-001's recorded gate runs agree too (the honest registry and the planted Ruled row).
    for rec in jsonl(&String::from_utf8(read("evidence/BD-001/checker.jsonl")).expect("utf-8")) {
        let J::Str(reg) = rec.get("registry") else {
            continue;
        };
        let hit = recs[1..]
            .iter()
            .find(|r| r.get("fixture").s() == reg)
            .expect("recorded run is replayed");
        assert_eq!(
            hit.get("exit").n(),
            rec.get("exit").n(),
            "{reg}: exit differs from evidence/BD-001"
        );
        assert_eq!(
            hit.get("rejections"),
            rec.get("rejections"),
            "{reg}: rejections differ from evidence/BD-001"
        );
    }
    emit("day1_replay.jsonl", &lines);
}

#[test]
fn owner_rulings_typed_parse_carries_the_day1_rules() {
    let honest = read("registries/owner_rulings.toml");
    let rows = OwnerRulings::parse(&honest).expect("honest registry");
    let blockers: Vec<&str> = rows
        .durable_output_blockers()
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(
        blockers,
        [
            "OPEN-OWN-02",
            "OPEN-OWN-04",
            "OPEN-OWN-15",
            "OPEN-OWN-17",
            "OPEN-OWN-18",
            "OPEN-OWN-19"
        ]
    );
    for r in rows.rulings.values() {
        assert_eq!(
            forl_types::Digest32::of_content(r.default.as_bytes()),
            r.default_digest,
            "{}",
            r.id
        );
    }
    let cases: &[(&str, &str, &str)] = &[
        (
            "planted_default_missing.toml",
            "OPEN-OWN-05",
            "registry/missing-field",
        ),
        (
            "planted_default_digest_missing.toml",
            "OPEN-OWN-07",
            "registry/missing-field",
        ),
        (
            "planted_blocker_unflagged.toml",
            "OPEN-OWN-04",
            "owner_rulings/blocker_flag_missing",
        ),
        (
            "planted_personal_email.toml",
            "OPEN-OWN-09",
            "owner_rulings/personal_data",
        ),
        (
            "planted_adjudication_alias.toml",
            "OPEN-OWN-03",
            "registry/bad-id",
        ),
    ];
    for (f, row, lint) in cases {
        let e = OwnerRulings::parse(&fixture(f)).expect_err(f);
        assert_eq!((e.row.as_str(), e.lint_id()), (*row, *lint), "{f}: {e}");
    }
    let e = OwnerRulings::parse(&read("tests/fixtures/bd_001/planted_r1_04_owner_role.toml"))
        .expect_err("r1-04");
    assert_eq!(
        (e.row.as_str(), e.lint_id()),
        ("OPEN-R1-04", "owner_rulings/open_r1_04_role")
    );
    // The Ruled row names an ADR in the right form; whether the file exists is a repository fact the bytes-only parse
    // cannot see. The Day-1 lint (`owner_lint::check`, and `xtask lint registries`) refuses it.
    assert!(
        OwnerRulings::parse(&read(
            "tests/fixtures/bd_001/planted_ruled_without_adr.toml"
        ))
        .is_ok()
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Hydration, the 902 payload, tenants, the archive row rules.
// ---------------------------------------------------------------------------------------------------------------------

struct LaterRegistry;

impl RegistrySchema for LaterRegistry {
    const NAME: &'static str = "later";
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M1;
    const OWNER: &'static str = "BD-000";
    type Rows = ();
    fn parse(_: &[u8]) -> Result<(), RegistryError> {
        panic!("a registry whose phase is not installed is never parsed")
    }
    fn count(_: &()) -> usize {
        0
    }
}

#[test]
fn only_installed_registries_hydrate() {
    let e = hydrate::<LaterRegistry>(Milestone::Wk0, b"anything").expect_err("not installed");
    assert_eq!(
        e.kind,
        ErrorKind::NotInstalled {
            phase: Milestone::M1,
            installed: Milestone::Wk0
        }
    );
    assert!(
        e.refusal().is_none(),
        "NotInstalled is not a load rejection"
    );
    let tenants = fixture("tenants_honest.toml");
    let mut lines = Vec::new();
    for (installed, want) in [
        (Milestone::Wk0, None),
        (Milestone::M1, None),
        (Milestone::M2Public, None),
        (Milestone::M2Pilot, Some(3)),
        (Milestone::M3, Some(3)),
    ] {
        let got = hydrate::<Tenants>(installed, &tenants);
        match want {
            None => assert!(
                matches!(&got, Err(e) if matches!(e.kind, ErrorKind::NotInstalled { .. })),
                "{installed:?}"
            ),
            Some(n) => assert_eq!(got.map(|r| r.rows.len()), Ok(n), "{installed:?}"),
        }
        lines.push(format!(
            "{{\"step\":\"hydration\",\"registry\":\"tenants\",\"phase\":\"M2-PILOT\",\"installed\":{},\"result\":{}}}",
            json_str(installed.as_str()),
            json_str(if want.is_some() { "rows" } else { "NotInstalled" })
        ));
    }
    assert!(matches!(
        load("tenants", Milestone::Wk0, &tenants),
        Err(e) if matches!(e.kind, ErrorKind::NotInstalled { .. })
    ));
    emit("hydration.jsonl", &lines);
}

#[test]
fn registry_load_rejected_902_names_file_row_and_lint_id() {
    let mut lines = Vec::new();
    for (name, f, lint, row) in [
        (
            "premise_attribution",
            "planted_premise_unpadded_id.toml",
            "registry/bad-id",
            "-",
        ),
        (
            "archive_snapshots",
            "planted_archive_part_unlisted.toml",
            "archive/part-unlisted",
            "WK0-03",
        ),
        (
            "tenants",
            "planted_tenants_numeric_id.toml",
            "registry/bad-id",
            "tenant[2]",
        ),
    ] {
        let e = err_of(name, &fixture(f));
        assert_eq!((e.lint_id(), e.row.as_str()), (lint, row), "{f}: {e}");
        let r = e.refusal().expect("a 902").expect("catalogue");
        assert_eq!(r.code().value(), 902);
        assert_eq!(r.key(), "input_schema_unsupported");
        assert_eq!(r.subcase(), Some(REGISTRY_LOAD_REJECTED));
        assert_eq!(r.exit().value(), 5);
        assert_eq!(r.raised_by(), "forl-registry");
        let what = r.what();
        assert!(
            what.contains(&format!("registries/{name}.toml"))
                && what.contains(row)
                && what.contains(lint),
            "{what}"
        );
        lines.push(format!(
            "{{\"step\":\"registry_load_rejected_902\",\"fixture\":{},\"fixture_blake3\":{},\"registry\":{},\"code\":902,\"subcase\":{},\"exit\":5,\"lint_id\":{},\"row\":{},\"what\":{}}}",
            json_str(&format!("tests/fixtures/bd_032/{f}")),
            json_str(&b3(&fixture(f))),
            json_str(name),
            json_str(REGISTRY_LOAD_REJECTED),
            json_str(lint),
            json_str(row),
            json_str(what)
        ));
    }
    emit("load_902.jsonl", &lines);
}

#[test]
fn tenant_rows_are_forl_types_ids() {
    let rows = Tenants::parse(&fixture("tenants_honest.toml")).expect("honest tenants");
    let pairs: Vec<(&str, &str)> = rows
        .rows
        .iter()
        .map(|r| (r.tenant.as_str(), r.region.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("acme-refining", "nw-europe"),
            ("acme-refining", "us-gulf"),
            ("borealis-trading", "us-gulf")
        ]
    );
    let _: &forl_types::TenantId = &rows.rows.iter().next().expect("a row").tenant;
    let e = err_of("tenants", &fixture("planted_tenants_duplicate.toml"));
    assert_eq!(e.lint_id(), "tenants/duplicate-row");
}

#[test]
fn dependency_tree_has_no_market_edge_and_nothing_above_s0() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = std::process::Command::new(cargo)
        .current_dir(repo())
        .args([
            "tree",
            "-p",
            "forl-registry",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--offline",
        ])
        .output()
        .expect("run cargo tree");
    assert!(
        out.status.success(),
        "cargo tree: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).expect("utf-8");
    let names: BTreeSet<String> = text
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect();
    let crates = Crates::parse(&read("registries/crates.toml")).expect("crates.toml");
    for n in &names {
        assert_ne!(n, "forl-market", "forl-registry reaches forl-market");
        if let Some(row) = crates.crates.get(n) {
            assert_eq!(
                row.layer,
                forl_registry::schemas::Layer::S0,
                "{n} is above S0"
            );
        }
    }
    assert!(names.contains("forl-types"));
    let list: Vec<String> = names.iter().map(|n| json_str(n)).collect();
    emit(
        "dependency_tree.jsonl",
        &[format!(
            "{{\"step\":\"dependency_tree\",\"command\":\"cargo tree -p forl-registry -e normal --prefix none --offline\",\"output_blake3\":{},\"packages\":[{}],\"forl_market\":false}}",
            json_str(&b3(text.as_bytes())),
            list.join(",")
        )],
    );
}

#[test]
fn archive_row_rules() {
    let honest = ArchiveSnapshots::parse(&fixture("archive_honest_two_part.toml"))
        .expect("honest two-part row");
    assert_eq!(honest.snapshots["WK0-03"].status, SnapshotStatus::Captured);
    let w05 =
        ArchiveSnapshots::parse(&fixture("archive_wk0_05_partial.toml")).expect("WK0-05 Partial");
    assert_eq!(
        w05.snapshots["WK0-05"].status,
        SnapshotStatus::Partial {
            missing: vec!["EPA-15:BasicPlus".into()]
        }
    );
    for (f, lint, row) in [
        (
            "planted_archive_duplicate_row.toml",
            "archive/duplicate-row",
            "WK0-09",
        ),
        (
            "planted_archive_part_unlisted.toml",
            "archive/part-unlisted",
            "WK0-03",
        ),
        (
            "planted_archive_captured_sourcegone.toml",
            "archive/status-disagrees",
            "WK0-05",
        ),
    ] {
        let e = err_of("archive_snapshots", &fixture(f));
        assert_eq!((e.lint_id(), e.row.as_str()), (lint, row), "{f}: {e}");
    }
    // BD-002's own row check (scripts/archive/forl_archive.py inspect_snapshot) on the same bytes: it reports a 902 for
    // exactly the fixtures this parser refuses.
    let recs = jsonl(&String::from_utf8(fixture("bd002_crosscheck.jsonl")).expect("utf-8"));
    assert_eq!(
        b3(&read(
            recs[0].get("checker").s().split(' ').next().expect("path")
        )),
        recs[0].get("checker_blake3").s()
    );
    for rec in &recs[1..] {
        let path = rec.get("fixture").s();
        let bytes = read(path);
        assert_eq!(b3(&bytes), rec.get("fixture_blake3").s(), "{path}");
        let theirs = rec
            .get("rows")
            .arr()
            .iter()
            .any(|r| !r.get("problems_902").arr().is_empty());
        let ours = load("archive_snapshots", Milestone::Wk0, &bytes).is_err();
        assert_eq!(
            ours, theirs,
            "{path}: this parser and BD-002's check disagree"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The refusal registries against forl-types' generated catalogue.
// ---------------------------------------------------------------------------------------------------------------------

fn variant(debug: &str) -> &str {
    debug.split([' ', '{', '(']).next().unwrap_or(debug)
}

/// The registry's fix as forl-types' `FixKind` debug-prints it: the variant, with its argument when it takes one.
fn fix_debug(f: &forl_registry::schemas::Fix) -> String {
    let arguments: Vec<(&str, &str)> = [
        ("field", &f.field),
        ("act", &f.act),
        ("class", &f.class),
        ("why", &f.why),
    ]
    .into_iter()
    .filter_map(|(key, value)| value.as_deref().map(|v| (key, v)))
    .collect();
    match arguments.as_slice() {
        [] => f.kind.clone(),
        [(key, value)] => format!("{} {{ {key}: {value:?} }}", f.kind),
        _ => panic!("{f:?} carries more than one argument"),
    }
}

#[test]
fn refusal_registries_match_the_generated_catalogue() {
    let cat = forl_types::refusal_catalogue().expect("catalogue");
    let reg = Refusals::parse(&read("registries/refusals.toml")).expect("refusals");
    let codes: Vec<u16> = cat.rows().map(|r| r.code).collect();
    assert_eq!(codes, reg.rows.keys().copied().collect::<Vec<_>>(), "codes");
    for r in cat.rows() {
        let x = &reg.rows[&r.code];
        assert_eq!(x.key, r.key, "{}", r.code);
        assert_eq!(x.class, r.class, "{}", r.code);
        assert_eq!(x.exit, r.exit, "{}", r.code);
        assert_eq!(x.owner, r.owner, "{}", r.code);
        assert_eq!(x.plan_text, r.plan_text, "{}", r.code);
        assert_eq!(
            x.raised_by
                .iter()
                .map(|q| q.krate.as_str())
                .collect::<Vec<_>>(),
            r.raised_by.to_vec(),
            "{}",
            r.code
        );
        assert_eq!(x.fix.kind, variant(&format!("{:?}", r.fix)), "{}", r.code);
        assert_eq!(fix_debug(&x.fix), format!("{:?}", r.fix), "{}", r.code);
        let subs: BTreeSet<&str> = reg
            .subcases
            .keys()
            .filter(|(c, _)| *c == r.code)
            .map(|(_, k)| k.as_str())
            .collect();
        let cat_subs: BTreeSet<&str> = r.subcases.iter().map(|s| s.key).collect();
        assert_eq!(subs, cat_subs, "{} subcases", r.code);
        for s in &r.subcases {
            let y = &reg.subcases[&(r.code, s.key.to_string())];
            assert_eq!(y.exit, s.exit, "{}/{}", r.code, s.key);
            if let Some(f) = &s.fix {
                assert_eq!(
                    y.fix.as_ref().map(|f| f.kind.as_str()),
                    Some(variant(&format!("{f:?}"))),
                    "{}/{}",
                    r.code,
                    s.key
                );
                assert_eq!(
                    y.fix.as_ref().map(fix_debug),
                    Some(format!("{f:?}")),
                    "{}/{}",
                    r.code,
                    s.key
                );
            } else {
                assert_eq!(y.fix, None, "{}/{}", r.code, s.key);
            }
        }
    }
    let al = Aliases::parse(&read("registries/aliases.toml")).expect("aliases");
    let cat_al: Vec<(&str, u16, Option<&str>)> = cat
        .aliases()
        .map(|a| (a.source, a.target, a.subcase))
        .collect();
    let reg_al: Vec<(&str, u16, Option<&str>)> = al
        .aliases
        .values()
        .map(|a| (a.source.as_str(), a.target, a.subcase.as_deref()))
        .collect();
    let mut cat_sorted = cat_al.clone();
    cat_sorted.sort();
    assert_eq!(reg_al, cat_sorted, "aliases");
    let cat_tomb: Vec<(u16, &str)> = cat.tombstones().map(|t| (t.code, t.reason)).collect();
    let reg_tomb: Vec<(u16, &str)> = al
        .tombstones
        .values()
        .map(|t| (t.code, t.reason.as_str()))
        .collect();
    assert_eq!(reg_tomb, cat_tomb, "tombstones");
}

#[test]
fn nfc_and_python_tables_are_well_formed() {
    assert_eq!(forl_registry::nfc::unicode_version(), "17.0.0");
    assert_eq!(
        forl_registry::nfc::quick_check("plain ASCII"),
        forl_registry::nfc::QuickCheck::Yes
    );
    assert_eq!(
        forl_registry::nfc::quick_check("e\u{301}"),
        forl_registry::nfc::QuickCheck::Maybe
    );
    assert_eq!(
        forl_registry::nfc::quick_check("\u{212B}"),
        forl_registry::nfc::QuickCheck::No
    );
}

/// `xtask lint registries` over explicit files, run as the real binary. A file that loads exits 0; a planted file is
/// forl-registry's 902 `registry_load_rejected` (exit 8); a missing file is the store loader's 506 (exit 5), recorded
/// from `forl_store`'s registered refusal rather than written out by xtask; and 5 outranks 8 when both occur.
#[test]
fn lint_registries_reports_each_file_with_its_registered_refusal() {
    let run = |files: &[(&str, PathBuf)]| -> (Option<i32>, Vec<serde_json::Value>, String) {
        let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"));
        c.args(["lint", "registries", "--installed", "WK0", "--root"])
            .arg(repo());
        for (name, path) in files {
            c.arg("--file").arg(format!("{name}={}", path.display()));
        }
        let o = c.output().expect("the xtask binary runs");
        let stdout = String::from_utf8(o.stdout).expect("utf-8 stdout");
        let records = stdout
            .lines()
            .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{e}: {l}")))
            .collect();
        (
            o.status.code(),
            records,
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let honest = ("milestones", repo().join("registries/milestones.toml"));
    let planted = (
        "refusals",
        repo().join("tests/fixtures/bd_032/planted_refusals_unknown_field.toml"),
    );
    let missing = (
        "sources",
        repo().join("tests/fixtures/bd_032/no_such_directory/sources.toml"),
    );
    assert!(!missing.1.exists());

    let (exit, recs, stderr) = run(std::slice::from_ref(&honest));
    assert_eq!(exit, Some(0), "{stderr}");
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0]["verdict"], "loaded");
    assert!(
        recs[0]["rows"].as_u64().is_some_and(|n| n > 0),
        "{}",
        recs[0]
    );
    assert!(
        recs[0]["blake3"]
            .as_str()
            .is_some_and(|b| b.starts_with("blake3:"))
    );

    let (exit, recs, stderr) = run(std::slice::from_ref(&planted));
    assert_eq!(exit, Some(8), "{stderr}");
    let r = &recs[0];
    assert_eq!(r["verdict"], "rejected", "{r}");
    assert_eq!(r["lint_id"], "registry/unknown-field", "{r}");
    assert_eq!(r["refusal"]["code"], 902, "{r}");
    assert_eq!(r["refusal"]["subcase"], "registry_load_rejected", "{r}");
    assert_eq!(r["refusal"]["raised_by"], "forl-registry", "{r}");
    assert_eq!(r["refusal"]["exit"], 5, "{r}");

    let (exit, recs, stderr) = run(std::slice::from_ref(&missing));
    assert_eq!(exit, Some(5), "{stderr}");
    let r = &recs[0];
    assert_eq!(r["verdict"], "unreadable", "{r}");
    assert_eq!(r["refusal"]["code"], 506, "{r}");
    assert_eq!(r["refusal"]["key"], "input_missing_or_unreadable", "{r}");
    assert_eq!(r["refusal"]["subcase"], serde_json::Value::Null, "{r}");
    assert_eq!(r["refusal"]["exit"], 5, "{r}");
    assert_eq!(r["refusal"]["raised_by"], "forl-store", "{r}");
    let what = r["refusal"]["what"].as_str().expect("what");
    assert!(what.contains(&missing.1.display().to_string()), "{what}");
    assert!(
        r["detail"].as_str().is_some_and(|d| d.contains("sources")),
        "{r}"
    );
    // The record is the store's own refusal for that file, not a copy.
    let store = forl_store::read_registry_file("sources", &missing.1)
        .expect_err("missing")
        .to_refusal()
        .expect("a registered refusal");
    assert_eq!(what, store.what());

    let (exit, recs, stderr) = run(&[honest, planted, missing]);
    assert_eq!(
        exit,
        Some(5),
        "an unreadable file outranks a rejection: {stderr}"
    );
    let verdicts: Vec<&str> = recs
        .iter()
        .map(|r| r["verdict"].as_str().unwrap())
        .collect();
    assert_eq!(verdicts, ["loaded", "rejected", "unreadable"]);
}

/// `lint registries` is a roster row (BD-032): implemented, online at WK0, and fed to no gate, because §60.5 does not
/// list it. So a bare `xtask lint all` runs it and `lint all --gate G-WS-01` does not.
#[test]
fn lint_registries_is_an_online_roster_row_outside_g_ws_01() {
    let issues = match std::env::var("FORL_BD024_ISSUES") {
        Ok(rel) => repo().join(rel),
        Err(_) => repo().join(".beads/issues.jsonl"),
    };
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["lint", "--list", "--root"])
        .arg(repo())
        .arg("--issues")
        .arg(&issues)
        .output()
        .expect("the xtask binary runs");
    let v: serde_json::Value = serde_json::from_slice(&o.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&o.stderr)));
    let row = v["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["id"] == "registries")
        .expect("a roster row for lint registries");
    assert_eq!(row["owner"], "BD-032", "{row}");
    assert_eq!(
        row["argv"],
        serde_json::json!(["lint", "registries"]),
        "{row}"
    );
    assert_eq!(row["online"], "WK0", "{row}");
    assert_eq!(row["feeds"], "", "{row}");
    assert_eq!(row["implemented"], true, "{row}");
    assert!(
        v["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["id"] != "registries"),
        "{}",
        v["findings"]
    );
}
