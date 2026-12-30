//! The WK0 `forl.receipt.v1` record (plan §62.6; §72.3 `receipt` profile; BD-021).
//!
//! Before `forl-wire` exists (BD-045) a receipt is a JSONL record that carries the `ReproducibilityReceipt` field set
//! under the `forl.receipt.v1` tag. BD-045 later decodes these records as regression fixtures. Keys are sorted: a
//! `serde_json` object is a `BTreeMap`. Fields that have no meaning for a compile receipt (`lane`, `catalogue`, ...)
//! are present with the value `null`, so the field set is complete.
//!
//! The derived digests are each defined by a single rule, so any reader can recompute them:
//! - `stack_lock`: BLAKE3 of `forl.stack_lock.v1\n`, then `<lock name> <blake3>\n` for each lock present, sorted by
//!   name. `Cargo.lock` always is. `franken-stack.lock` and an island's `<island>/Cargo.lock` are if they are inputs.
//! - `run.dependency_closure`: BLAKE3 of `forl.dependency_closure.v1\n`, then one sorted line
//!   `name version source checksum` per `[[package]]` of `Cargo.lock`. It is host-neutral.
//! - `run.toolchain`: BLAKE3 of `forl.toolchain.v1\n`, then the `release`, `commit-hash` and `LLVM version` lines of
//!   `rustc -Vv`. It is host-neutral, so both ISAs agree when they run the same nightly.
//! - `output`: BLAKE3 of `forl.receipt.output.v1\n`, then `<artifact name> <blake3>\n` for each artifact, sorted by
//!   name.

use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::Path;

pub const SCHEMA: &str = "forl.receipt.v1";
pub const PINNED_CHANNEL: &str = "nightly-2026-08-31";

/// Every top-level key a receipt carries.
pub const KEYS: &[&str] = &[
    "battery_or_case",
    "bead",
    "calendars",
    "catalogue",
    "determinism",
    "fa_bundle",
    "gate_eligible",
    "gate_runs",
    "inputs",
    "job_budget",
    "lane",
    "lockfile_blake3",
    "log_profile",
    "output",
    "outputs",
    "profile",
    "run",
    "rustc_version",
    "schema",
    "scope",
    "stack_lock",
    "stack_lock_parts",
    "target_triple",
    "tool_versions",
    "toolchain",
    "transcript_or_input_root",
    "ts_utc",
    "verified_by",
];
/// The `RunnerNeutralRun` keys.
pub const RUN_KEYS: &[&str] = &[
    "artifacts",
    "dependency_closure",
    "host",
    "job_budget",
    "job_manifest",
    "result",
    "source_commit",
    "toolchain",
];
/// The inputs every BD-021 receipt digests.
pub const REQUIRED_INPUTS: &[&str] = &["Cargo.lock", "Cargo.toml", "rust-toolchain.toml"];

pub fn blake3_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

pub fn file_blake3(path: &Path) -> std::io::Result<String> {
    Ok(blake3_hex(&std::fs::read(path)?))
}

pub fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A `rustc -Vv` field such as `host` or `commit-hash`.
pub fn rustc_field<'a>(rustc_vv: &'a str, key: &str) -> Option<&'a str> {
    rustc_vv.lines().find_map(|l| {
        l.strip_prefix(key)
            .and_then(|r| r.strip_prefix(": "))
            .map(str::trim)
    })
}

pub fn toolchain_digest(rustc_vv: &str) -> Option<String> {
    let mut s = String::from("forl.toolchain.v1\n");
    for key in ["release", "commit-hash", "LLVM version"] {
        s.push_str(key);
        s.push_str(": ");
        s.push_str(rustc_field(rustc_vv, key)?);
        s.push('\n');
    }
    Some(blake3_hex(s.as_bytes()))
}

/// The `[[package]]` entries of a `Cargo.lock`, as `name version source checksum` lines, sorted.
pub fn lock_packages(lock: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<BTreeMap<&str, String>> = None;
    let flush = |cur: &mut Option<BTreeMap<&str, String>>, out: &mut Vec<String>| {
        if let Some(m) = cur.take() {
            let g = |k: &str| m.get(k).cloned().unwrap_or_else(|| "-".to_string());
            out.push(format!(
                "{} {} {} {}",
                g("name"),
                g("version"),
                g("source"),
                g("checksum")
            ));
        }
    };
    for line in lock.lines() {
        let t = line.trim();
        if t == "[[package]]" {
            flush(&mut cur, &mut out);
            cur = Some(BTreeMap::new());
        } else if t.starts_with('[') {
            flush(&mut cur, &mut out);
        } else if let Some(m) = cur.as_mut() {
            for key in ["name", "version", "source", "checksum"] {
                if let Some(rest) = t
                    .strip_prefix(key)
                    .and_then(|r| r.trim_start().strip_prefix('='))
                {
                    m.insert(key, rest.trim().trim_matches('"').to_string());
                }
            }
        }
    }
    flush(&mut cur, &mut out);
    out.sort();
    out
}

pub fn dependency_closure(lock: &str) -> String {
    let mut s = String::from("forl.dependency_closure.v1\n");
    for l in lock_packages(lock) {
        s.push_str(&l);
        s.push('\n');
    }
    blake3_hex(s.as_bytes())
}

pub fn stack_lock(parts: &BTreeMap<String, String>) -> String {
    let mut s = String::from("forl.stack_lock.v1\n");
    for (k, v) in parts {
        s.push_str(&format!("{k} {v}\n"));
    }
    blake3_hex(s.as_bytes())
}

pub fn output_digest(artifacts: &BTreeMap<String, String>) -> String {
    let mut s = String::from("forl.receipt.output.v1\n");
    for (k, v) in artifacts {
        s.push_str(&format!("{k} {v}\n"));
    }
    blake3_hex(s.as_bytes())
}

/// What the e2e script hands to `xtask receipt write`.
#[derive(Debug, Clone, Default)]
pub struct ReceiptSpec {
    pub bead: String,
    pub ts_utc: String,
    pub rustc_vv: String,
    pub cargo_v: String,
    pub channel: String,
    pub profile: String,
    pub source_commit: String,
    pub job_manifest: String,
    pub cargo_lock: String,
    pub host_scope: String,
    pub host_label: String,
    pub result: String,
    pub failed_step: Option<String>,
    pub verified_by: String,
    pub cores: u64,
    pub mem_gb: f64,
    pub wall_min: f64,
    pub inputs: BTreeMap<String, String>,
    pub artifacts: BTreeMap<String, String>,
    pub input_root: String,
    pub notes: Vec<String>,
}

pub fn build(spec: &ReceiptSpec) -> Result<Value, String> {
    let triple = rustc_field(&spec.rustc_vv, "host")
        .ok_or("rustc -Vv has no `host:` line")?
        .to_string();
    let toolchain = toolchain_digest(&spec.rustc_vv)
        .ok_or("rustc -Vv lacks release, commit-hash or LLVM version")?;
    let lock_digest = blake3_hex(spec.cargo_lock.as_bytes());
    let mut parts = spec.inputs.clone();
    parts.retain(|name, _| name == crate::stack_lock::FILE || name.ends_with("/Cargo.lock"));
    parts.insert("Cargo.lock".to_string(), lock_digest.clone());
    let budget = json!({"cores": spec.cores, "mem_gb": spec.mem_gb, "wall_min": spec.wall_min});
    let artifacts: Vec<Value> = spec.artifacts.iter().map(|(k, v)| json!([k, v])).collect();
    let host = json!({"triple": triple, "scope": spec.host_scope, "label": spec.host_label});
    let mut result = json!({"status": spec.result});
    if let Some(step) = &spec.failed_step {
        result["failed_step"] = json!(step);
    }
    Ok(json!({
        "schema": SCHEMA,
        "log_profile": "receipt",
        "bead": spec.bead,
        "ts_utc": spec.ts_utc,
        "lane": null,
        "gate_eligible": null,
        "target_triple": triple,
        "rustc_version": spec.rustc_vv,
        "profile": spec.profile,
        "stack_lock": stack_lock(&parts),
        "stack_lock_parts": parts,
        "catalogue": null,
        "calendars": null,
        "battery_or_case": null,
        "transcript_or_input_root": spec.input_root,
        "determinism": {"class": null, "host_scope": host.clone(), "worker_invariance": null},
        "scope": null,
        "verified_by": spec.verified_by,
        "output": output_digest(&spec.artifacts),
        "fa_bundle": null,
        "gate_runs": [],
        "run": {
            "source_commit": spec.source_commit,
            "job_manifest": spec.job_manifest,
            "dependency_closure": dependency_closure(&spec.cargo_lock),
            "toolchain": toolchain,
            "host": host,
            "result": result,
            "artifacts": artifacts,
            "job_budget": budget,
        },
        "tool_versions": {"rustc_vv": spec.rustc_vv, "cargo_v": spec.cargo_v},
        "toolchain": {"channel": spec.channel, "digest": toolchain_digest(&spec.rustc_vv)},
        "lockfile_blake3": lock_digest,
        "job_budget": budget,
        "inputs": spec.inputs,
        "outputs": spec.artifacts,
        "notes": spec.notes,
    }))
}

fn obj<'a>(v: &'a Value, key: &str, problems: &mut Vec<String>) -> Option<&'a Map<String, Value>> {
    let o = v.get(key).and_then(Value::as_object);
    if o.is_none() {
        problems.push(format!("`{key}` must be an object"));
    }
    o
}

fn hex_field(v: &Value, key: &str, len: usize, problems: &mut Vec<String>) -> Option<String> {
    match v.get(key).and_then(Value::as_str) {
        Some(s) if is_hex(s, len) => Some(s.to_string()),
        Some(s) => {
            problems.push(format!("`{key}` must be {len} lowercase hex, got {s:?}"));
            None
        }
        None => {
            problems.push(format!("`{key}` is missing or not a string"));
            None
        }
    }
}

fn budget_ok(b: &Value, at: &str, problems: &mut Vec<String>) {
    let cores = b.get("cores").and_then(Value::as_u64).unwrap_or(0);
    let mem = b.get("mem_gb").and_then(Value::as_f64).unwrap_or(0.0);
    let wall = b.get("wall_min").and_then(Value::as_f64).unwrap_or(0.0);
    if cores == 0 || mem <= 0.0 || wall <= 0.0 {
        problems.push(format!(
            "`{at}` must declare cores, mem_gb and wall_min > 0 (919 job_budget_undeclared)"
        ));
    }
}

fn is_utc(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        })
}

/// Validate one receipt record. Returns the problems found (empty when valid).
pub fn validate(r: &Value) -> Vec<String> {
    let mut p = Vec::new();
    let Some(top) = r.as_object() else {
        return vec!["a receipt must be a JSON object".into()];
    };
    for k in KEYS {
        if !top.contains_key(*k) {
            p.push(format!("missing field `{k}`"));
        }
    }
    if r["schema"] != SCHEMA {
        p.push(format!("`schema` must be {SCHEMA:?}"));
    }
    if r["log_profile"] != "receipt" {
        p.push("`log_profile` must be \"receipt\"".into());
    }
    if r["bead"].as_str().is_none_or(str::is_empty) {
        p.push("`bead` must be a non-empty string".into());
    }
    if !r["ts_utc"].as_str().is_some_and(is_utc) {
        p.push("`ts_utc` must be YYYY-MM-DDTHH:MM:SSZ".into());
    }
    let rustc = r["rustc_version"].as_str().unwrap_or_default();
    let host_line = rustc_field(rustc, "host");
    if !rustc.starts_with("rustc ")
        || host_line.is_none()
        || rustc_field(rustc, "release").is_none()
    {
        p.push(
            "`rustc_version` must be `rustc -Vv` verbatim (with `host:` and `release:` lines)"
                .into(),
        );
    }
    let triple = r["target_triple"].as_str().unwrap_or_default();
    if triple.is_empty() || host_line.is_some_and(|h| h != triple) {
        p.push(format!(
            "`target_triple` {triple:?} must equal the `host:` line of `rustc -Vv` ({host_line:?})"
        ));
    }
    if !matches!(
        r["profile"].as_str(),
        Some("dev" | "release" | "test" | "bench")
    ) {
        p.push("`profile` must be dev, release, test or bench".into());
    }
    let lock = hex_field(r, "lockfile_blake3", 64, &mut p);
    let stack = hex_field(r, "stack_lock", 64, &mut p);
    if let Some(parts) = obj(r, "stack_lock_parts", &mut p) {
        let m: BTreeMap<String, String> = parts
            .iter()
            .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
            .collect();
        if lock.is_some() && m.get("Cargo.lock") != lock.as_ref() {
            p.push("`stack_lock_parts[\"Cargo.lock\"]` must equal `lockfile_blake3`".into());
        }
        if stack.is_some() && Some(stack_lock(&m)) != stack {
            p.push("`stack_lock` does not recompute from `stack_lock_parts`".into());
        }
    }
    hex_field(r, "transcript_or_input_root", 64, &mut p);
    if r["verified_by"].as_str().is_none_or(str::is_empty) {
        p.push("`verified_by` must name the verification origin".into());
    }
    if !r["gate_runs"].is_array() {
        p.push("`gate_runs` must be an array".into());
    }
    if let Some(tv) = obj(r, "tool_versions", &mut p) {
        if tv.get("rustc_vv").and_then(Value::as_str) != Some(rustc) {
            p.push("`tool_versions.rustc_vv` must equal `rustc_version`".into());
        }
        if !tv
            .get("cargo_v")
            .and_then(Value::as_str)
            .is_some_and(|s| s.starts_with("cargo "))
        {
            p.push("`tool_versions.cargo_v` must be `cargo -V` verbatim".into());
        }
    }
    if let Some(tc) = obj(r, "toolchain", &mut p)
        && tc
            .get("channel")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        p.push("`toolchain.channel` must name the channel".into());
    }
    budget_ok(&r["job_budget"], "job_budget", &mut p);
    let mut declared_inputs = Vec::new();
    if let Some(inputs) = obj(r, "inputs", &mut p) {
        for need in REQUIRED_INPUTS {
            if !inputs.contains_key(*need) {
                p.push(format!("`inputs` must digest `{need}`"));
            }
        }
        for (k, v) in inputs {
            declared_inputs.push(k.clone());
            if !v.as_str().is_some_and(|s| is_hex(s, 64)) {
                p.push(format!("`inputs[{k:?}]` must be 64 lowercase hex"));
            }
        }
        if lock.is_some() && inputs.get("Cargo.lock").and_then(Value::as_str) != lock.as_deref() {
            p.push("`inputs[\"Cargo.lock\"]` must equal `lockfile_blake3`".into());
        }
    }
    let mut outs = BTreeMap::new();
    if let Some(outputs) = obj(r, "outputs", &mut p) {
        for (k, v) in outputs {
            match v.as_str() {
                Some(s) if is_hex(s, 64) => {
                    outs.insert(k.clone(), s.to_string());
                }
                _ => p.push(format!("`outputs[{k:?}]` must be 64 lowercase hex")),
            }
        }
    }
    if let Some(out) = hex_field(r, "output", 64, &mut p)
        && out != output_digest(&outs)
    {
        p.push("`output` does not recompute from `outputs`".into());
    }
    let run = &r["run"];
    if !run.is_object() {
        p.push("`run` must be an object".into());
        return p;
    }
    for k in RUN_KEYS {
        if run.get(*k).is_none() {
            p.push(format!("missing field `run.{k}`"));
        }
    }
    if !run["source_commit"].as_str().is_some_and(|s| is_hex(s, 40)) {
        p.push("`run.source_commit` must be a 40-hex git commit".into());
    }
    for k in ["job_manifest", "dependency_closure", "toolchain"] {
        if !run[k].as_str().is_some_and(|s| is_hex(s, 64)) {
            p.push(format!("`run.{k}` must be 64 lowercase hex"));
        }
    }
    if run["host"]["triple"].as_str() != Some(triple)
        || run["host"]["scope"].as_str().is_none_or(str::is_empty)
    {
        p.push("`run.host` must carry the target triple and a host scope".into());
    }
    if !matches!(run["result"]["status"].as_str(), Some("pass" | "fail")) {
        p.push("`run.result.status` must be pass or fail".into());
    }
    match run["artifacts"].as_array() {
        Some(a) => {
            let mut from_run = BTreeMap::new();
            for item in a {
                match (
                    item.get(0).and_then(Value::as_str),
                    item.get(1).and_then(Value::as_str),
                ) {
                    (Some(n), Some(d)) if is_hex(d, 64) => {
                        from_run.insert(n.to_string(), d.to_string());
                    }
                    _ => p.push("`run.artifacts` entries must be [name, 64-hex digest]".into()),
                }
            }
            if from_run != outs {
                p.push("`run.artifacts` must list exactly the `outputs`".into());
            }
        }
        None => p.push("`run.artifacts` must be an array".into()),
    }
    if run["job_budget"] != r["job_budget"] {
        p.push("`run.job_budget` must equal `job_budget`".into());
    }
    p
}

/// Validate a JSONL file of receipts: `(records, problems by 1-based line)`.
pub fn validate_jsonl(text: &str) -> (usize, Vec<(usize, String)>) {
    let mut n = 0;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        n += 1;
        match serde_json::from_str::<Value>(line) {
            Ok(v) => out.extend(validate(&v).into_iter().map(|m| (i + 1, m))),
            Err(e) => out.push((i + 1, format!("not JSON: {e}"))),
        }
    }
    if n == 0 {
        out.push((0, "no receipt records".into()));
    }
    (n, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const RUSTC: &str = "rustc 1.93.0-nightly (0123456789 2026-08-30)\nbinary: rustc\ncommit-hash: 0123456789abcdef\n\
commit-date: 2026-08-30\nhost: aarch64-apple-darwin\nrelease: 1.93.0-nightly\nLLVM version: 21.1.0\n";

    fn spec() -> ReceiptSpec {
        let mut inputs = BTreeMap::new();
        let lock = "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\n";
        for k in REQUIRED_INPUTS {
            inputs.insert(k.to_string(), blake3_hex(k.as_bytes()));
        }
        inputs.insert("Cargo.lock".into(), blake3_hex(lock.as_bytes()));
        let mut artifacts = BTreeMap::new();
        artifacts.insert("step_log".into(), blake3_hex(b"log"));
        ReceiptSpec {
            bead: "BD-021".into(),
            ts_utc: "2026-11-30T10:00:00Z".into(),
            rustc_vv: RUSTC.into(),
            cargo_v: "cargo 1.93.0-nightly (abc 2026-08-29)".into(),
            channel: PINNED_CHANNEL.into(),
            profile: "dev".into(),
            source_commit: "0".repeat(40),
            job_manifest: blake3_hex(b"job"),
            cargo_lock: lock.into(),
            host_scope: "native".into(),
            host_label: "test".into(),
            result: "pass".into(),
            failed_step: None,
            verified_by: "LocalSelfVerified".into(),
            cores: 1,
            mem_gb: 4.0,
            wall_min: 30.0,
            inputs,
            artifacts,
            input_root: blake3_hex(b"tree"),
            notes: vec![],
        }
    }

    #[test]
    fn built_receipt_validates() {
        let r = build(&spec()).unwrap();
        assert!(validate(&r).is_empty(), "{:?}", validate(&r));
    }

    #[test]
    fn lock_packages_sorted_and_complete() {
        let lock = "version = 4\n\n[[package]]\nname = \"b\"\nversion = \"2.0.0\"\nsource = \"registry+x\"\nchecksum = \"ff\"\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\n";
        assert_eq!(
            lock_packages(lock),
            vec!["a 1.0.0 - -", "b 2.0.0 registry+x ff"]
        );
    }

    #[test]
    fn tampering_is_caught() {
        let mut r = build(&spec()).unwrap();
        r["outputs"]["step_log"] = json!(blake3_hex(b"other"));
        assert!(validate(&r).iter().any(|m| m.contains("recompute")));
        let mut r = build(&spec()).unwrap();
        r["job_budget"]["cores"] = json!(0);
        assert!(validate(&r).iter().any(|m| m.contains("919")));
    }
}
