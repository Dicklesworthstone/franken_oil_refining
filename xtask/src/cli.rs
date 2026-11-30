//! `xtask` subcommands. Exits follow plan §69.7: 0 clean; 2 refused, bad usage or unparseable input; 5 unreadable
//! input; 8 a finding.

use crate::{one_id, receipt, target_dir, tree, unsafe_lint};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const USAGE: &str = "\
xtask: FORL workspace lints and tools (plan §60.5; WK0 subcommands from BD-021)

  xtask lint unsafe [--root DIR]                      L-11: #![forbid(unsafe_code)] at every forl-*/xtask crate root,
                                                      no allow(unsafe_code), no `unsafe` (main workspace + islands)
  xtask check one-asupersync [--manifest-path FILE | --metadata FILE]
                                                      INV-RT-01 one asupersync id; L-4 only forl-runtime; L-5 no sqlite
  xtask target-dir                                    CARGO_TARGET_DIR derived from $BUILD_SSD (refuses when unset)
  xtask digest FILE...                                BLAKE3, 64 lowercase hex
  xtask source-digest [--root DIR]                    the BD-021 source-tree digest
  xtask scan volume-paths [--root DIR]                hardcoded volume roots in tracked files
  xtask receipt write --out FILE ...                  append one forl.receipt.v1 record (see `receipt write --help`)
  xtask receipt validate FILE                         check every record of a receipt JSONL file

Exits: 0 clean; 2 refused/usage/unparseable; 5 unreadable; 8 finding.
";

const RECEIPT_USAGE: &str = "\
xtask receipt write --out FILE --root DIR --bead ID --ts-utc UTC --rustc-vv FILE --cargo-v FILE --channel NAME
                    --profile dev|release|test|bench --source-commit SHA40 --job-manifest FILE --host-scope SCOPE
                    --host-label LABEL --result pass|fail [--failed-step STEP] --verified-by ORIGIN
                    --input NAME=FILE... --artifact NAME=FILE... [--note TEXT]...
The job budget is read from FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN; a missing value refuses
(919 job_budget_undeclared, exit 2). Cargo.lock is read from --input Cargo.lock=FILE.
";

fn err(msg: &str) -> i32 {
    eprintln!("xtask: {msg}");
    2
}

fn opt(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn multi(args: &[String], name: &str) -> Vec<String> {
    args.iter()
        .enumerate()
        .filter(|(_, a)| *a == name)
        .filter_map(|(i, _)| args.get(i + 1).cloned())
        .collect()
}

fn root_of(args: &[String]) -> PathBuf {
    opt(args, "--root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn print_json(v: &Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}");
}

pub fn run(args: &[String]) -> i32 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        [] | ["help"] | ["--help"] | ["-h"] => {
            print!("{USAGE}");
            0
        }
        ["lint", "unsafe", ..] => lint_unsafe(&args[2..]),
        ["check", "one-asupersync", ..] => check_one(&args[2..]),
        ["target-dir"] => match target_dir::from_env() {
            Ok(p) => {
                println!("{}", p.display());
                0
            }
            Err(e) => err(&e.to_string()),
        },
        ["digest", files @ ..] if !files.is_empty() => digest(files),
        ["source-digest", ..] => match tree::source_digest(&root_of(&args[1..])) {
            Ok((d, n)) => {
                print_json(&json!({"source_digest": d, "files": n, "roots": tree::SOURCE_ROOTS}));
                0
            }
            Err(e) => {
                eprintln!("xtask: source-digest: {e}");
                5
            }
        },
        ["scan", "volume-paths", ..] => scan_paths(&args[2..]),
        ["receipt", "write", "--help"] => {
            print!("{RECEIPT_USAGE}");
            0
        }
        ["receipt", "write", ..] => receipt_write(&args[2..]),
        ["receipt", "validate", file] => receipt_validate(Path::new(file)),
        _ => {
            eprint!("{USAGE}");
            err(&format!("unknown command: {}", args.join(" ")))
        }
    }
}

fn lint_unsafe(args: &[String]) -> i32 {
    let root = root_of(args);
    let report = unsafe_lint::lint(&root);
    for f in report
        .unreadable
        .iter()
        .chain(&report.unparseable)
        .chain(&report.findings)
    {
        eprintln!("{} {}:{} {}: {}", f.krate, f.file, f.line, f.rule, f.detail);
    }
    print_json(&report.to_json());
    report.exit_code()
}

fn check_one(args: &[String]) -> i32 {
    let raw = if let Some(file) = opt(args, "--metadata") {
        match std::fs::read(&file) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("xtask: cannot read {file}: {e}");
                return 5;
            }
        }
    } else {
        let manifest = opt(args, "--manifest-path").unwrap_or_else(|| "Cargo.toml".to_string());
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        match Command::new(cargo)
            .args([
                "metadata",
                "--format-version",
                "1",
                "--manifest-path",
                &manifest,
            ])
            .output()
        {
            Ok(o) if o.status.success() => o.stdout,
            Ok(o) => {
                return err(&format!(
                    "cargo metadata failed: {}",
                    String::from_utf8_lossy(&o.stderr).trim()
                ));
            }
            Err(e) => return err(&format!("cannot run cargo metadata: {e}")),
        }
    };
    let meta: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(e) => return err(&format!("metadata is not JSON: {e}")),
    };
    match one_id::check_metadata(&meta) {
        Ok(r) => {
            for p in &r.problems {
                eprintln!("one-asupersync: {p}");
            }
            print_json(&r.to_json());
            r.exit_code()
        }
        Err(e) => err(&e),
    }
}

fn digest(files: &[&str]) -> i32 {
    let mut code = 0;
    for f in files {
        match receipt::file_blake3(Path::new(f)) {
            Ok(d) => println!("{d}  {f}"),
            Err(e) => {
                eprintln!("xtask: cannot read {f}: {e}");
                code = 5;
            }
        }
    }
    code
}

fn scan_paths(args: &[String]) -> i32 {
    let root = root_of(args);
    let (hits, n, how) = tree::scan_volume_paths(&root);
    for h in &hits {
        eprintln!("{}:{} names a volume root ({})", h.file, h.line, h.pattern);
    }
    let rows: Vec<Value> = hits
        .iter()
        .map(|h| json!({"file": h.file, "line": h.line, "pattern": h.pattern}))
        .collect();
    print_json(&json!({"scan": "volume paths", "files_scanned": n, "listing": how, "hits": rows}));
    if hits.is_empty() { 0 } else { 8 }
}

fn budget_from_env() -> Result<(u64, f64, f64), String> {
    let get = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let (Some(c), Some(m), Some(w)) = (
        get("FORL_JOB_CORES"),
        get("FORL_JOB_MEM_GB"),
        get("FORL_JOB_WALL_MIN"),
    ) else {
        return Err(
            "919 job_budget_undeclared: set FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN"
                .into(),
        );
    };
    let c: u64 = c
        .parse()
        .map_err(|_| format!("FORL_JOB_CORES={c:?} is not a whole number"))?;
    let m: f64 = m
        .parse()
        .map_err(|_| format!("FORL_JOB_MEM_GB={m:?} is not a number"))?;
    let w: f64 = w
        .parse()
        .map_err(|_| format!("FORL_JOB_WALL_MIN={w:?} is not a number"))?;
    if c == 0 || m <= 0.0 || w <= 0.0 {
        return Err("919 job_budget_undeclared: the budget values must be positive".into());
    }
    Ok((c, m, w))
}

fn named_files(
    args: &[String],
    flag: &str,
) -> Result<BTreeMap<String, (PathBuf, String)>, (i32, String)> {
    let mut out = BTreeMap::new();
    for item in multi(args, flag) {
        let Some((name, file)) = item.split_once('=') else {
            return Err((2, format!("{flag} wants NAME=FILE, got {item:?}")));
        };
        let p = PathBuf::from(file);
        let d = receipt::file_blake3(&p).map_err(|e| (5, format!("cannot read {file}: {e}")))?;
        out.insert(name.to_string(), (p, d));
    }
    Ok(out)
}

fn receipt_write(args: &[String]) -> i32 {
    let need = |k: &str| {
        opt(args, k).ok_or_else(|| format!("receipt write needs {k} (see `receipt write --help`)"))
    };
    let read = |k: &str| -> Result<String, (i32, String)> {
        let f = need(k).map_err(|e| (2, e))?;
        std::fs::read_to_string(&f).map_err(|e| (5, format!("cannot read {f}: {e}")))
    };
    let (cores, mem_gb, wall_min) = match budget_from_env() {
        Ok(b) => b,
        Err(e) => return err(&e),
    };
    let built = (|| -> Result<(PathBuf, Value), (i32, String)> {
        let out = PathBuf::from(need("--out").map_err(|e| (2, e))?);
        let inputs = named_files(args, "--input")?;
        let artifacts = named_files(args, "--artifact")?;
        let lock_path = inputs
            .get("Cargo.lock")
            .map(|x| x.0.clone())
            .ok_or((2, "--input Cargo.lock=FILE is required".to_string()))?;
        let cargo_lock = std::fs::read_to_string(&lock_path)
            .map_err(|e| (5, format!("cannot read Cargo.lock: {e}")))?;
        let job_manifest_file = need("--job-manifest").map_err(|e| (2, e))?;
        let job_manifest =
            receipt::file_blake3(Path::new(&job_manifest_file)).map_err(|e| (5, e.to_string()))?;
        let (input_root, _) =
            tree::source_digest(&root_of(args)).map_err(|e| (5, e.to_string()))?;
        let spec = receipt::ReceiptSpec {
            bead: need("--bead").map_err(|e| (2, e))?,
            ts_utc: need("--ts-utc").map_err(|e| (2, e))?,
            rustc_vv: read("--rustc-vv")?,
            cargo_v: read("--cargo-v")?.trim_end().to_string(),
            channel: need("--channel").map_err(|e| (2, e))?,
            profile: need("--profile").map_err(|e| (2, e))?,
            source_commit: need("--source-commit").map_err(|e| (2, e))?,
            job_manifest,
            cargo_lock,
            host_scope: need("--host-scope").map_err(|e| (2, e))?,
            host_label: need("--host-label").map_err(|e| (2, e))?,
            result: need("--result").map_err(|e| (2, e))?,
            failed_step: opt(args, "--failed-step"),
            verified_by: need("--verified-by").map_err(|e| (2, e))?,
            cores,
            mem_gb,
            wall_min,
            inputs: inputs.into_iter().map(|(k, v)| (k, v.1)).collect(),
            artifacts: artifacts.into_iter().map(|(k, v)| (k, v.1)).collect(),
            input_root,
            notes: multi(args, "--note"),
        };
        let v = receipt::build(&spec).map_err(|e| (2, e))?;
        Ok((out, v))
    })();
    let (out, v) = match built {
        Ok(x) => x,
        Err((code, msg)) => {
            eprintln!("xtask: {msg}");
            return code;
        }
    };
    let problems = receipt::validate(&v);
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("receipt: {p}");
        }
        return err("the receipt does not validate; nothing written");
    }
    let line = format!("{v}\n");
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&out)
        .and_then(|mut f| f.write_all(line.as_bytes()));
    match written {
        Ok(()) => {
            print_json(
                &json!({"receipt": out.display().to_string(), "record_blake3": receipt::blake3_hex(line.as_bytes()),
                               "target_triple": v["target_triple"], "lockfile_blake3": v["lockfile_blake3"]}),
            );
            0
        }
        Err(e) => {
            eprintln!("xtask: cannot append to {}: {e}", out.display());
            5
        }
    }
}

fn receipt_validate(file: &Path) -> i32 {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("xtask: cannot read {}: {e}", file.display());
            return 5;
        }
    };
    let (n, problems) = receipt::validate_jsonl(&text);
    for (line, p) in &problems {
        eprintln!("{}:{line}: {p}", file.display());
    }
    print_json(
        &json!({"file": file.display().to_string(), "records": n, "problems": problems.len()}),
    );
    if problems.is_empty() { 0 } else { 8 }
}
