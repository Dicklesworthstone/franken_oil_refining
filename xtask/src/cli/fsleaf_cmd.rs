//! BD-028 subcommands: the FrankenSim leaf-closure receipt (see [`crate::fsleaf`]).

use super::{budget_from_env, opt, print_json};
use crate::{fsleaf, receipt};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const USAGE: &str = "\
BD-028, the FrankenSim leaf-closure receipt (scripts/e2e/bd_028_fsleaf.sh drives these):
xtask receipt fsleaf-checkout --fs-root DIR [--pin-prefix HEX]
    prints {fs, constellation}: the checkout's commit (git rev-parse HEAD), tree_clean (git status --porcelain
    --untracked-files=all is empty) and sources_readonly (no write bit on any file or directory outside .git), and
    the same for each sibling DIR/../<lib> named by DIR/constellation.lock. Exit 8 when any is dirty, writable, off
    its pin or not on --pin-prefix; 5 when a checkout or the lock is unreadable.
xtask receipt fsleaf-row --crate NAME --fs-commit SHA40 --triple TRIPLE --command CMD --exit N --duration-s S
                         --log FILE --rustc-vv FILE --fs-lock FILE
    prints one forl.fsleaf.run.v1 row; test counts are parsed from the libtest summary lines of the log.
xtask receipt fsleaf-write --out-dir DIR --rows FILE --checkout FILE --label L --reason TEXT [--pin-prefix HEX]
                           --host-scope SCOPE --host-label LABEL --forl-commit SHA40 --scratch-used-bytes N
                           --rustc-vv FILE --cargo-v FILE --fs-root DIR --job-manifest FILE --ts-utc UTC
                           --verified-by ORIGIN
    writes DIR/manifest-<L>-<triple>.json and DIR/receipt-<L>-<triple>.jsonl, never over an existing file. The
    budget is FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN and FORL_JOB_SCRATCH_GB; a missing value refuses
    (919 job_budget_undeclared, exit 2).
xtask receipt fsleaf-combine --out FILE MANIFEST...
    writes the forl.fsleaf.closure.v1 record; exit 8 when a candidate lacks an ISA, the ISAs disagree on the
    revision, constellation or Cargo.lock, or a manifest does not verify.
xtask receipt verify-fsleaf FILE...
    every line of every FILE is a manifest, receipt or closure; receipts are checked against the manifests given.
Exits: 0 well formed (Pass or Fail); 2 malformed or budget undeclared; 5 missing or unreadable; 8 refused.
";

type Res<T> = Result<T, (i32, String)>;

fn report(r: Res<i32>) -> i32 {
    match r {
        Ok(code) => code,
        Err((code, msg)) => {
            eprintln!("xtask: {msg}");
            code
        }
    }
}

fn need(args: &[String], k: &str, cmd: &str) -> Res<String> {
    opt(args, k).ok_or_else(|| {
        (
            2,
            format!("receipt {cmd} needs {k} (see `receipt fsleaf --help`)"),
        )
    })
}

fn read(args: &[String], k: &str, cmd: &str) -> Res<String> {
    let f = need(args, k, cmd)?;
    std::fs::read_to_string(&f).map_err(|e| (5, format!("cannot read {f}: {e}")))
}

/// Runs git in `dir`; `None` when git fails or the directory is not a work tree.
fn git_out(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// True when no file or directory under `dir` (outside `.git`) carries a write bit. Symlinks are not followed.
fn readonly_tree(dir: &Path) -> std::io::Result<bool> {
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        if !std::fs::symlink_metadata(&d)?.permissions().readonly() {
            return Ok(false);
        }
        for e in std::fs::read_dir(&d)? {
            let e = e?;
            let md = std::fs::symlink_metadata(e.path())?;
            if md.file_type().is_symlink() {
                continue;
            }
            if md.is_dir() {
                if e.file_name() != ".git" {
                    todo.push(e.path());
                }
            } else if !md.permissions().readonly() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn checkout_facts(dir: &Path) -> Result<fsleaf::CheckoutFacts, String> {
    let commit = git_out(dir, &["rev-parse", "HEAD"])
        .ok_or_else(|| format!("{} is not a readable git checkout", dir.display()))?
        .trim()
        .to_string();
    let status = git_out(dir, &["status", "--porcelain", "--untracked-files=all"])
        .ok_or_else(|| format!("git status failed in {}", dir.display()))?;
    let sources_readonly =
        readonly_tree(dir).map_err(|e| format!("cannot walk {}: {e}", dir.display()))?;
    Ok(fsleaf::CheckoutFacts {
        commit,
        tree_clean: status.trim().is_empty(),
        sources_readonly,
    })
}

pub fn checkout(args: &[String]) -> i32 {
    report((|| {
        let root = PathBuf::from(need(args, "--fs-root", "fsleaf-checkout")?);
        let prefix = opt(args, "--pin-prefix");
        let fs = checkout_facts(&root).map_err(|e| (5, e))?;
        let lock = std::fs::read_to_string(root.join("constellation.lock"))
            .map_err(|e| (5, format!("cannot read constellation.lock: {e}")))?;
        let lock: Value = serde_json::from_str(&lock)
            .map_err(|e| (2, format!("constellation.lock is not JSON: {e}")))?;
        let parent = root
            .canonicalize()
            .map_err(|e| (5, format!("cannot resolve {}: {e}", root.display())))?
            .parent()
            .map(Path::to_path_buf)
            .ok_or((
                5,
                "the FrankenSim checkout has no parent directory".to_string(),
            ))?;
        let mut constellation = BTreeMap::new();
        let mut bad = Vec::new();
        for lib in lock["libraries"].as_array().into_iter().flatten() {
            let (Some(name), Some(pin)) = (lib["lib"].as_str(), lib["git_head"].as_str()) else {
                return Err((
                    2,
                    "constellation.lock: a library lacks `lib` or `git_head`".to_string(),
                ));
            };
            let facts = checkout_facts(&parent.join(name))
                .map_err(|e| (5, format!("constellation {name}: {e}")))?;
            if facts.commit != pin || !facts.tree_clean || !facts.sources_readonly {
                bad.push(format!("constellation {name}"));
            }
            constellation.insert(
                name.to_string(),
                json!({"pinned": pin, "checkout": fsleaf::facts_json(&facts)}),
            );
        }
        if !fsleaf::is_hex40(&fs.commit) || !fs.tree_clean || !fs.sources_readonly {
            bad.push("FrankenSim".to_string());
        }
        if let Some(px) = &prefix
            && !fs.commit.starts_with(px.as_str())
        {
            bad.push(format!("FrankenSim {} is not on the pin {px}", fs.commit));
        }
        print_json(
            &json!({"fs": fsleaf::facts_json(&fs), "constellation": constellation, "pin_prefix": prefix}),
        );
        if bad.is_empty() {
            Ok(0)
        } else {
            eprintln!(
                "xtask: refused checkout (dirty, writable or off its pin): {}",
                bad.join("; ")
            );
            Ok(8)
        }
    })())
}

pub fn row(args: &[String]) -> i32 {
    report((|| {
        let cmd = "fsleaf-row";
        let num = |k: &str| -> Res<i64> {
            let v = need(args, k, cmd)?;
            v.parse()
                .map_err(|_| (2, format!("{k} {v:?} is not an integer")))
        };
        let log_file = need(args, "--log", cmd)?;
        let log =
            std::fs::read(&log_file).map_err(|e| (5, format!("cannot read {log_file}: {e}")))?;
        let row = fsleaf::build_row(&fsleaf::RowInput {
            krate: need(args, "--crate", cmd)?,
            fs_commit: need(args, "--fs-commit", cmd)?,
            triple: need(args, "--triple", cmd)?,
            command: need(args, "--command", cmd)?,
            exit: num("--exit")?,
            duration_s: u64::try_from(num("--duration-s")?)
                .map_err(|_| (2, "--duration-s is negative".to_string()))?,
            log: String::from_utf8_lossy(&log).into_owned(),
            rustc_vv: read(args, "--rustc-vv", cmd)?,
            fs_lock: read(args, "--fs-lock", cmd)?,
        });
        print_json(&row);
        Ok(0)
    })())
}

fn read_records(file: &str) -> Res<Vec<Value>> {
    let text =
        std::fs::read_to_string(file).map_err(|e| (5, format!("cannot read {file}: {e}")))?;
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            serde_json::from_str(l).map_err(|e| (2, format!("{file}:{}: not JSON: {e}", i + 1)))
        })
        .collect()
}

fn write_new(path: &Path, text: &str) -> Res<()> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::AlreadyExists {
                2
            } else {
                5
            };
            (
                code,
                format!(
                    "cannot write {} (a receipt is never rewritten): {e}",
                    path.display()
                ),
            )
        })
}

pub fn write(args: &[String]) -> i32 {
    report((|| {
        let cmd = "fsleaf-write";
        let (cores, mem_gb, wall_min) = budget_from_env().map_err(|e| (2, e))?;
        let scratch_gb: f64 = std::env::var("FORL_JOB_SCRATCH_GB")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .filter(|g: &f64| *g > 0.0)
            .ok_or((
                2,
                "919 job_budget_undeclared: set FORL_JOB_SCRATCH_GB (the $BUILD_SSD scratch quota)"
                    .to_string(),
            ))?;
        let out_dir = PathBuf::from(need(args, "--out-dir", cmd)?);
        let rows_file = need(args, "--rows", cmd)?;
        let rows = read_records(&rows_file)?;
        let rows_blake3 =
            receipt::file_blake3(Path::new(&rows_file)).map_err(|e| (5, e.to_string()))?;
        let checkout: Value = serde_json::from_str(&read(args, "--checkout", cmd)?)
            .map_err(|e| (2, format!("--checkout is not JSON: {e}")))?;
        let fs = fsleaf::facts_from_json(&checkout["fs"])
            .ok_or((2, "--checkout lacks the `fs` facts".to_string()))?;
        let mut constellation = BTreeMap::new();
        for (lib, e) in checkout["constellation"].as_object().into_iter().flatten() {
            let facts = fsleaf::facts_from_json(&e["checkout"]).ok_or((
                2,
                format!("--checkout: constellation {lib} lacks its facts"),
            ))?;
            let pin = e["pinned"].as_str().unwrap_or("").to_string();
            constellation.insert(lib.clone(), (pin, facts));
        }
        let rustc_vv = read(args, "--rustc-vv", cmd)?;
        let triple = receipt::rustc_field(&rustc_vv, "host")
            .ok_or((2, "--rustc-vv has no `host:` line".to_string()))?
            .to_string();
        let label = need(args, "--label", cmd)?;
        let scratch_used_bytes: u64 = need(args, "--scratch-used-bytes", cmd)?
            .parse()
            .map_err(|_| (2, "--scratch-used-bytes is not a count".to_string()))?;
        let manifest = fsleaf::build_manifest(&fsleaf::ManifestInput {
            label: label.clone(),
            pin_prefix: opt(args, "--pin-prefix"),
            reason: need(args, "--reason", cmd)?,
            fs,
            constellation,
            triple: triple.clone(),
            host_scope: need(args, "--host-scope", cmd)?,
            host_label: need(args, "--host-label", cmd)?,
            forl_commit: need(args, "--forl-commit", cmd)?,
            job_budget: fsleaf::job_budget_decl(cores, mem_gb, wall_min, scratch_gb),
            scratch_used_bytes,
            rows,
        });
        let fs_root = PathBuf::from(need(args, "--fs-root", cmd)?);
        let mut fs_files = BTreeMap::new();
        for k in fsleaf::FS_INPUTS {
            let t = std::fs::read_to_string(fs_root.join(k))
                .map_err(|e| (5, format!("cannot read FrankenSim {k}: {e}")))?;
            fs_files.insert(k.to_string(), t);
        }
        let jm = need(args, "--job-manifest", cmd)?;
        let job_manifest_blake3 = receipt::file_blake3(Path::new(&jm))
            .map_err(|e| (5, format!("cannot read {jm}: {e}")))?;
        let receipt_v = fsleaf::build_receipt(
            &manifest,
            &fsleaf::ReceiptInput {
                ts_utc: need(args, "--ts-utc", cmd)?,
                rustc_vv,
                cargo_v: read(args, "--cargo-v", cmd)?,
                verified_by: need(args, "--verified-by", cmd)?,
                job_manifest_blake3,
                fs_files,
                rows_blake3,
            },
        )
        .map_err(|e| (2, e))?;
        let mpath = out_dir.join(format!("manifest-{label}-{triple}.json"));
        let rpath = out_dir.join(format!("receipt-{label}-{triple}.jsonl"));
        write_new(&mpath, &fsleaf::line(&manifest))?;
        write_new(&rpath, &fsleaf::line(&receipt_v))?;
        print_json(&json!({
            "manifest": mpath.display().to_string(), "manifest_blake3": fsleaf::digest(&manifest),
            "receipt": rpath.display().to_string(), "receipt_blake3": fsleaf::digest(&receipt_v),
            "verdict": manifest["verdict"], "arm_verdicts": manifest["arm_verdicts"],
            "failing": manifest["failing"],
        }));
        Ok(0)
    })())
}

pub fn combine(args: &[String]) -> i32 {
    report((|| {
        let out = PathBuf::from(need(args, "--out", "fsleaf-combine")?);
        let mut manifests = Vec::new();
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a == "--out" {
                it.next();
            } else {
                manifests.extend(read_records(a)?);
            }
        }
        match fsleaf::combine(&manifests) {
            Ok(closure) => {
                write_new(&out, &fsleaf::line(&closure))?;
                print_json(
                    &json!({"closure": out.display().to_string(), "summary": fsleaf::summary(&closure)}),
                );
                Ok(0)
            }
            Err(problems) => {
                for q in &problems {
                    eprintln!("fsleaf-combine: {}: {}", q.key, q.detail);
                }
                Ok(fsleaf::exit_of(&problems))
            }
        }
    })())
}

pub fn verify(files: &[&str]) -> i32 {
    let mut records = Vec::new();
    let mut origin = Vec::new();
    for f in files {
        match read_records(f) {
            Ok(rs) => {
                for (i, r) in rs.into_iter().enumerate() {
                    origin.push(format!("{f}:{}", i + 1));
                    records.push(r);
                }
            }
            Err((code, msg)) => {
                eprintln!("xtask: {msg}");
                return code;
            }
        }
    }
    let found = fsleaf::check_all(&records);
    for (i, q) in &found {
        eprintln!("{}: {}: {}", origin[*i], q.key, q.detail);
    }
    let problems: Vec<fsleaf::Problem> = found.into_iter().map(|(_, q)| q).collect();
    let summaries: Vec<Value> = records
        .iter()
        .zip(&origin)
        .map(|(r, o)| json!({"at": o, "summary": fsleaf::summary(r)}))
        .collect();
    let keys: Vec<Value> = problems
        .iter()
        .map(|q| json!({"key": q.key, "exit": q.exit}))
        .collect();
    let code = fsleaf::exit_of(&problems);
    print_json(&json!({"records": summaries, "problems": keys, "exit": code}));
    code
}
