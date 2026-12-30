//! `xtask` subcommands. Exits follow plan §69.7: 0 clean; 2 refused, bad usage or unparseable input; 5 unreadable
//! input; 8 a finding.

mod commits_cmd;
mod fsleaf_cmd;
mod prepush_cmd;

use crate::{
    budget_parity, check_caps, check_claims, check_deps, check_libm, check_scope, close_lint,
    deps_lint, fix_routes, loc, milestone, one_id, readme_examples, receipt, refusal_lint, roster,
    stack_lock, target_dir, tree, unsafe_lint, wip,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

const USAGE: &str = "\
xtask: FORL workspace lints and tools (plan §60.5; WK0 subcommands from BD-021)

  xtask lint unsafe [--root DIR]                      L-11: #![forbid(unsafe_code)] at every forl-*/xtask crate root,
                                                      no allow(unsafe_code), no `unsafe` (main workspace + islands)
  xtask lint deps [--root DIR] [--registry FILE] [--only L-1|L-2|L-4]... [--crate NAME] [--output FILE]
                                                      L-1 layer direction, declared same-layer edges, feature-gated
                                                      late edges, the §60.3 crate table and dev edges; L-2 formats and
                                                      no IO in S0; L-4 confinement (registries/crates.toml; BD-023)
  xtask lint deps-transcription [--registry FILE] [--transcription FILE]
                                                      registries/crates.toml against the mechanical §60.3 transcription
                                                      (tests/fixtures/bd_023/sec_60_3_deps.toml): deps, phase, layer
  xtask lint close-reasons [--root DIR] [--issues FILE] [--policy FILE] [--reverify FILE] [--bead BD-nnn]
                                                      the close-reason policy over the br export: typed reasons, the
                                                      evidence triple resolved at the close commit, close-time
                                                      receipts, routes, refusals; pre-lint re-verification (BD-022)
  xtask check-deps [--root DIR] [--registry FILE] [--policy FILE] [--allowlist FILE] [--output FILE]
                                                      L-5 crate and feature bans, chrono/time (direct, transitive,
                                                      public API), L-10 one package id per closure, FE-17 allow-list
                                                      (deny.toml, registries/deps_allowlist.toml; BD-025)
             [--write-lock FILE] [--lock FILE] [--inventory]
             [--int-as-001 [--deny-output FILE] [--int-record FILE]]
                                                      L-11 admission (BD-039): writes the candidate franken-stack.lock;
                                                      compares one with the tree (901 when they differ; the one at the
                                                      root is always compared); counts the unsafe and foreign code of
                                                      each foundation; INT-AS-001's record, and a stored one held to it
  xtask check-caps [--root DIR] [--registry FILE] [--tags FILE] [--metadata FILE] [--target TRIPLE]...
                   [--only L-3|L-3-E|INV-TIME-06]... [--crate NAME] [--json]
                                                      L-3 (INV-RT-03: K closures have no asupersync or Cx),
                                                      L-3-E (E direct spawn/IO), and INV-TIME-06 (no wall time
                                                      in K, forl-clock, or C0/C1 modules; BD-042)
  xtask check-libm [--root DIR] [--registry FILE] [--tags FILE] [--crate NAME] [--json]
                                                      L-8: no platform transcendentals / powi and no HashMap or
                                                      HashSet in K or C0/C1-tagged modules (BD-090)
  xtask check-scope [--root DIR] [--crate NAME] [--json]
                                                      L-9: map every module to its CONTRACT.md charter family and
                                                      enforce forbid_imports including pub use re-exports (BD-027)
  xtask loc [--root DIR] [--budget FILE] [--crates FILE] [--issues FILE] [--milestone PHASE] [--slot SLOT]
            [--commit SHA] [--cap-hits FILE] [--ceiling-hits FILE] [--delta CRATE=N]... [--base DIR]
            [--program-ceiling-kloc F] [--skip-bead-size] [--json]
                                                      LOC budgets (80%/100%/115% ceiling + BUDGET-AMEND-nnn),
                                                      vv+xtask <= 15% ceremony cap, CapHit receipts, fixture-bytes
                                                      budget, and bead-size lint (<= 3 kLOC/bead; BD-027)
  xtask check-claims [--root DIR] [--registry FILE] [--only L-6|INV-RET-01]... [--crate NAME]
                                                      L-6 (INV-QTY-05: no bare f64 for money/inventory in public K/E
                                                      signatures; BD-043.3) and INV-RET-01 (no bare Quantity return
                                                      outside Claim/ClaimRef/Refusal; BD-046)
  xtask check-budget-parity [--root DIR]              JobBudgetDecl S0/S1 AST field parity between forl-wire and
                                                      forl-runtime (P1 S1 G02-44; BD-045)
  xtask lint milestone [--root DIR] [--registry FILE] [--milestones FILE] [--build]
                                                      per-milestone closure (registries/milestones.toml against
                                                      crates.toml and the workspace manifests); --build adds the WK0
                                                      isolated build on actual code (BD-024)
  xtask lint registries [--root DIR] [--installed PHASE] [--file NAME=PATH]... [--inputs DIR] [--plan FILE]
                        [--bead-map FILE]
                                                      forl-registry's load check over registries/*.toml (or the named
                                                      files): typed parse, phase hydration, 902 registry_load_rejected
                                                      with file, row and lint id; owner_rulings also gets BD-001's
                                                      Day-1 lint with the plan, ADRs and evidence links (BD-032);
                                                      --inputs DIR stands in for planning/ (rch workers lack it)
  xtask lint fix-routes [--root DIR] [--refusals FILE] [--verbs FILE]
                                                      §60.9 fix routes, phase-aware: every row's and subcase's remedy
                                                      resolves to a verb installed by the earliest phase it can be
                                                      raised in, a registered human act, a typed parameter retry or a
                                                      host remedy; 705 and 713 keep their preserved routes. --verbs
                                                      defaults to registries/verbs.toml (BD-196); until it exists,
                                                      pass a phase-tagged table (BD-031)
  xtask lint refusals [--root DIR] [--refusals FILE] [--aliases FILE] [--catalogue FILE]
                                                      INV-OWN-07: every refusal code, subcase and stated raiser in
                                                      crates/*/src and xtask/src is registered in
                                                      registries/refusals.toml; alias and retired codes are never
                                                      reissued; the generated catalogue's recorded sha256s match the
                                                      registry files (BD-031)
  xtask lint wip --alloc FILE --source KIND=NAME... [--conversion R] [--research FILE] [--issues FILE]
                 [--registry FILE] [--at YYYY-MM-DDTHH:MM:SSZ] [--record FILE]
                                                      the share of active allocation (KIND AgentHours | Compute) two
                                                      or more phases ahead of the current phase over the rolling 7
                                                      days; above 15% warns, above 25% writes the BET-18 signal; the
                                                      M0/M1 deadlock kill record past 14 days without a close; exit 0
                                                      either way, 2 undeclared source or bad input (BD-037)
  xtask lint wip --stall [--issues FILE] [--at YYYY-MM-DDTHH:MM:SSZ] [--record FILE]
                                                      the M0/M1 deadlock alone, from the tracker's export and without
                                                      an allocation log: the last close in the blocker closure, the
                                                      days since, the closes of the last 14 days; exit 0 either way
                                                      (RC-16)
  xtask lint commits RANGE [--root DIR] [--issues FILE] [--registry FILE]
                                                      every commit of RANGE (as `git log` takes it) names its bead,
                                                      BD-nnn or RC-nn, or says `no-bead: REASON`; warns of closed
                                                      beads and of crates that the bead does not list; counts the
                                                      lines changed by phase, as a diagnostic only (RC-13.1)
  xtask lint --list [--root DIR] [--issues FILE]      the workspace-lint roster as JSON, with each owner's status and
                                                      the one-owner check (BD-024)
  xtask lint all [--root DIR] [--gate G-WS-01] [--issues FILE] [--milestones FILE] [--gates FILE]
                 [--revision SHA] [--ref-out FILE] [--inputs DIR]
                                                      every online roster row, each command once; aggregate exit
                                                      5 > 2 > 6 > 8 > 0; --gate writes the GateRunRef (BD-024)
  xtask lint gate-ref FILE [--gates FILE]             a GateRunRef's predicate digest and arm (registries/gates.toml)
  xtask lint gates [--root DIR] [--gates FILE] [--issues FILE] [--installed PHASE] [--all-phases]
                                                      L-GATE, registry form: every gate and arm of
                                                      registries/gates.toml has one phase-eligible producer bead
                                                      carrying its gate: label, or is a pointer row; every gate:
                                                      label resolves; cited-only rows are held (BD-086)
  xtask lint docs [--root DIR] [--docs DIR] [--goals FILE] [--gates FILE] [--issues FILE] [--plan FILE] [--runs DIR] [--write]
                                                      README's status block says what the tracker and the gate runs say,
                                                      and each path in a link or between backticks in the three documents exists;
                                                      --write makes the block again (RC-15)
  xtask lint goals [--root DIR] [--goals FILE] [--gates FILE] [--issues FILE] [--plan FILE] [--runs DIR] [--table]
                                                      every goal, scenario, bet and anti-goal of the plan's Part I has
                                                      a row in registries/goals.toml whose beads and gates exist, and
                                                      claims no more than its beads and gate runs show; --table prints
                                                      the status table alone (RC-14)
  xtask archive verify --machine-id-source SRC --copy-machine DIGEST [--root DIR] [--registries DIR]
                       [--mount STORE_ID=DIR ...] [--revision SHA] [--out FILE] [--append-to FILE] [--gates FILE]
                                                      the second-machine re-hash of the WK0 archive's durable copies
                                                      (G-DATA-SNAP-00 arm 00b; SRC: macos-platform-uuid |
                                                      linux-machine-id | file:PATH); exit 0 only when all ten pass;
                                                      2 undeclared job input, 5 missing or refused, 8 mismatch or same
                                                      machine (BD-038)
  xtask check one-asupersync [--manifest-path FILE | --metadata FILE]
                                                      INV-RT-01 one asupersync id; L-4 only forl-runtime; L-5 no sqlite
  xtask prepush COMMIT [--base origin/main] [--root CLONE] [--only STEP,...] [--jobs 8]
                [--finish | --receipts]
                                                      may this commit be pushed? It checks the commit out in CLONE, which has
                                                      to be the gate's own; scripts/gate/prepush.sh does the rest (RC-03.1)
  xtask readme-examples check [--root DIR]            README's example commands and the numbers beside them against
                                                      tests/fixtures/readme/{outputs.txt,numbers.tsv} (RC-04)
  xtask readme-examples run --folder DIR [--jobs 8] [--out FILE] [--accept REASON] [--root DIR]
                                                      the same after running every command with the examples built in
                                                      DIR; --accept records what they print, with the reason (RC-04)
  xtask target-dir                                    CARGO_TARGET_DIR derived from $BUILD_SSD (refuses when unset)
  xtask digest FILE...                                BLAKE3, 64 lowercase hex
  xtask source-digest [--root DIR]                    the BD-021 source-tree digest
  xtask scan volume-paths [--root DIR]                hardcoded volume roots in tracked files
  xtask receipt write --out FILE ...                  append one forl.receipt.v1 record (see `receipt write --help`)
  xtask receipt validate FILE                         check every record of a receipt JSONL file
  xtask receipt fsleaf-checkout|fsleaf-row|fsleaf-write|fsleaf-combine ...
                                                      BD-028: the FrankenSim leaf-closure manifest, receipt and
                                                      two-ISA closure (see `receipt fsleaf --help`)
  xtask receipt verify-fsleaf FILE...                 BD-028: verify manifests, receipts and closures; every verdict
                                                      is recomputed from the per-crate rows

Exits: 0 clean; 2 refused/usage/unparseable; 5 unreadable; 6 ambiguous match; 8 finding.
";

const RECEIPT_USAGE: &str = "\
xtask receipt write --out FILE --root DIR --bead ID --ts-utc UTC --rustc-vv FILE --cargo-v FILE --channel NAME
                    --profile dev|release|test|bench --source-commit SHA40 --job-manifest FILE --host-scope SCOPE
                    --host-label LABEL --result pass|fail [--failed-step STEP] --verified-by ORIGIN
                    --input NAME=FILE... --artifact NAME=FILE... [--note TEXT]...
The job budget is read from FORL_JOB_CORES, FORL_JOB_MEM_GB and FORL_JOB_WALL_MIN; a missing value refuses
(919 job_budget_undeclared, exit 2). Cargo.lock is read from --input Cargo.lock=FILE. Inputs named franken-stack.lock
or ISLAND/Cargo.lock are bound into `stack_lock` with it.
";

/// The roster rules this binary implements, as (argv, roster id). `xtask lint all` runs a roster row only when its rule
/// is listed here (BD-024 roster rule 2); `bd_024`'s dispatch test checks every entry against [`run`].
pub const IMPLEMENTED: &[(&[&str], &str)] = &[
    (&["lint", "deps"], "L-1"),
    (&["lint", "deps"], "L-2"),
    (&["lint", "deps"], "L-4"),
    (&["check-deps"], "L-5"),
    (&["check-deps"], "L-10"),
    (&["check-deps", "--inventory"], "L-11 admission"),
    (&["lint", "unsafe"], "L-11 unsafe"),
    (&["lint", "milestone"], "milestone"),
    (&["lint", "close-reasons"], "close reasons"),
    (&["lint", "refusals"], "INV-OWN-07"),
    (&["lint", "registries"], "registries"),
    (&["archive", "verify"], "archive verify"),
    (&["lint", "wip"], "WIP"),
    (&["check-caps"], "L-3"),
    (&["check-claims"], "L-6"),
    (&["check-claims"], "INV-RET-01"),
    (&["check-libm"], "L-8"),
    (&["check-scope"], "L-9"),
    (&["loc"], "LOC"),
    (&["check-budget-parity"], "JobBudgetDecl parity"),
];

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
        ["lint", "deps-transcription", ..] => lint_deps_transcription(&args[2..]),
        ["lint", "close-reasons", ..] => lint_close_reasons(&args[2..]),
        ["lint", "deps", ..] => lint_deps(&args[2..]),
        ["lint", "milestone", ..] => lint_milestone(&args[2..]),
        ["lint", "registries", ..] => lint_registries(&args[2..]),
        ["lint", "refusals", ..] => lint_refusals(&args[2..]),
        ["lint", "fix-routes", ..] => lint_fix_routes(&args[2..]),
        ["lint", "wip", ..] => lint_wip(&args[2..]),
        ["lint", "commits", ..] => commits_cmd::lint_commits(&args[2..]),
        ["lint", "--list", ..] => lint_list(&args[2..]),
        ["lint", "all", ..] => lint_all(&args[2..]),
        ["lint", "gate-ref", file, ..] => lint_gate_ref(Path::new(file), &args[3..]),
        ["lint", "gates", ..] => lint_gates(&args[2..]),
        ["lint", "docs", ..] => lint_docs(&args[2..]),
        ["lint", "goals", ..] => lint_goals(&args[2..]),
        ["archive", "verify", ..] => archive_verify_cmd(&args[2..]),
        ["check", "one-asupersync", ..] => check_one(&args[2..]),
        ["check-deps", ..] => check_deps_cmd(&args[1..]),
        ["check-caps", ..] => check_caps_cmd(&args[1..]),
        ["check-libm", ..] => check_libm_cmd(&args[1..]),
        ["check-scope", ..] => check_scope_cmd(&args[1..]),
        ["loc", ..] => loc_cmd(&args[1..]),
        ["check-claims", ..] => check_claims_cmd(&args[1..]),
        ["check-budget-parity", ..] => check_budget_parity_cmd(&args[1..]),
        ["readme-examples", ..] => readme_examples_cmd(&args[1..]),
        ["prepush", ..] => prepush_cmd::prepush(&args[1..]),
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
        ["receipt", "fsleaf", "--help"] => {
            print!("{}", fsleaf_cmd::USAGE);
            0
        }
        ["receipt", "fsleaf-checkout", ..] => fsleaf_cmd::checkout(&args[2..]),
        ["receipt", "fsleaf-row", ..] => fsleaf_cmd::row(&args[2..]),
        ["receipt", "fsleaf-write", ..] => fsleaf_cmd::write(&args[2..]),
        ["receipt", "fsleaf-combine", ..] => fsleaf_cmd::combine(&args[2..]),
        ["receipt", "verify-fsleaf", files @ ..] if !files.is_empty() => fsleaf_cmd::verify(files),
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

fn lint_refusals(args: &[String]) -> i32 {
    let mut o = refusal_lint::Options::at(&root_of(args));
    for (flag, slot) in [
        ("--refusals", &mut o.refusals),
        ("--aliases", &mut o.aliases),
        ("--catalogue", &mut o.catalogue),
    ] {
        if let Some(f) = opt(args, flag) {
            *slot = PathBuf::from(f);
        }
    }
    let report = refusal_lint::lint(&o);
    for f in report
        .unreadable
        .iter()
        .chain(&report.unparseable)
        .chain(&report.findings)
    {
        eprintln!("{} {}:{} {}: {}", f.krate, f.file, f.line, f.rule, f.detail);
    }
    for n in &report.notes {
        eprintln!(
            "note: {} {}:{} {}: {}",
            n.krate, n.file, n.line, n.rule, n.detail
        );
    }
    print_json(&report.to_json());
    report.exit_code()
}

fn lint_fix_routes(args: &[String]) -> i32 {
    use forl_registry::RegistrySchema;
    let root = root_of(args);
    let refusals = opt(args, "--refusals")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/refusals.toml"));
    let verbs = opt(args, "--verbs")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/verbs.toml"));
    let acts = opt(args, "--acts")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/human_acts.toml"));
    let refuse = |exit: i32, why: String| {
        eprintln!("xtask lint fix-routes: {why}");
        print_json(
            &json!({"kind": "refusal", "lint": "xtask lint fix-routes", "exit": exit, "why": why}),
        );
        exit
    };
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let (rows, table, act_rows) = match (read(&refusals), read(&verbs), read(&acts)) {
        (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => return refuse(5, e),
        (Ok(r), Ok(v), Ok(a)) => (r, v, a),
    };
    let rows = match forl_registry::schemas::Refusals::parse(&rows) {
        Ok(rows) => rows,
        Err(e) => return refuse(2, format!("{}: {e}", refusals.display())),
    };
    let table = match std::str::from_utf8(&table)
        .map_err(|e| e.to_string())
        .and_then(fix_routes::VerbTable::parse)
    {
        Ok(t) => t,
        Err(e) => return refuse(2, format!("{}: {e}", verbs.display())),
    };
    let act_table = match forl_registry::schemas::HumanActs::parse(&act_rows)
        .map_err(|e| e.to_string())
        .and_then(|a| fix_routes::ActTable::new(&a))
    {
        Ok(a) => a,
        Err(e) => return refuse(2, format!("{}: {e}", acts.display())),
    };
    let (resolved, findings) = fix_routes::check(&rows, &table, &act_table);
    for r in &resolved {
        print_json(
            &json!({"kind": "route", "code": r.code, "subcase": r.subcase, "phase": r.phase, "route": r.route}),
        );
    }
    for f in &findings {
        let at = f
            .subcase
            .as_ref()
            .map_or(String::new(), |s| format!(".{s}"));
        eprintln!("{}{at} {}: {}", f.code, f.rule, f.detail);
        print_json(
            &json!({"kind": "finding", "code": f.code, "subcase": f.subcase, "rule": f.rule, "detail": f.detail}),
        );
    }
    let mut by_rule: BTreeMap<&str, usize> = BTreeMap::new();
    for f in &findings {
        *by_rule.entry(f.rule).or_default() += 1;
    }
    print_json(&json!({
        "kind": "summary", "lint": "xtask lint fix-routes", "refusals": refusals.display().to_string(),
        "verbs": verbs.display().to_string(), "acts": acts.display().to_string(), "resolved": resolved.len(),
        "findings": findings.len(),
        "by_rule": by_rule,
    }));
    if findings.is_empty() { 0 } else { 8 }
}

fn lint_deps(args: &[String]) -> i32 {
    let root = root_of(args);
    let registry = opt(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/crates.toml"));
    let mut only = Vec::new();
    for o in multi(args, "--only") {
        for part in o.split(',') {
            if !deps_lint::LINT_IDS.contains(&part) {
                return err(&format!(
                    "lint deps: unknown lint id `{part}` (known: {:?})",
                    deps_lint::LINT_IDS
                ));
            }
            only.push(part.to_string());
        }
    }
    let opts = deps_lint::Options {
        only,
        krate: opt(args, "--crate"),
    };
    match deps_lint::lint(&root, &registry, &opts) {
        Ok(report) => {
            let text = report.to_jsonl();
            for f in &report.findings {
                eprintln!(
                    "{} {} {}{}: {}",
                    f.lint,
                    f.subcase,
                    f.krate,
                    if f.file.is_empty() {
                        String::new()
                    } else {
                        format!(" {}:{}", f.file, f.line)
                    },
                    f.detail
                );
            }
            if let Some(out) = opt(args, "--output")
                && let Err(e) = std::fs::write(&out, &text)
            {
                eprintln!("xtask: lint deps: cannot write {out}: {e}");
                return 5;
            }
            print!("{text}");
            report.exit_code()
        }
        Err((code, msg)) => {
            eprintln!("xtask: lint deps: {msg}");
            println!(
                "{}",
                json!({"kind": "refusal", "lint": "xtask lint deps", "exit": code, "why": msg})
            );
            code
        }
    }
}

fn check_deps_cmd(args: &[String]) -> i32 {
    let root = root_of(args);
    let at = |flag: &str, default: &str| {
        opt(args, flag)
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(default))
    };
    let (registry, policy, allowlist) = (
        at("--registry", "registries/crates.toml"),
        at("--policy", "deny.toml"),
        at("--allowlist", "registries/deps_allowlist.toml"),
    );
    // Read first: `cargo metadata` writes a lockfile where there is none.
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).ok();
    let mut checked = check_deps::check(&root, &registry, &policy, &allowlist);
    if let Ok(report) = &mut checked
        && let Err(e) = admission(&root, [&registry, &policy], lock, args, report)
    {
        checked = Err(e);
    }
    match checked {
        Ok(report) => {
            let text = report.to_jsonl();
            for f in report.sorted_findings() {
                eprintln!(
                    "{} {} {} {} [{}]: {}",
                    f.rule,
                    f.closure,
                    f.target,
                    if f.file.is_empty() {
                        f.inverted_path.join(" <- ")
                    } else {
                        format!("{} {}:{}", f.krate, f.file, f.line)
                    },
                    f.source,
                    f.detail
                );
            }
            if let Some(out) = opt(args, "--output")
                && let Err(e) = std::fs::write(&out, &text)
            {
                eprintln!("xtask: check-deps: cannot write {out}: {e}");
                return 5;
            }
            print!("{text}");
            report.exit_code()
        }
        Err((code, msg)) => {
            eprintln!("xtask: check-deps: {msg}");
            println!(
                "{}",
                json!({"kind": "refusal", "tool": "xtask check-deps", "exit": code, "why": msg})
            );
            code
        }
    }
}

/// BD-039's part of `check-deps`: the inventory, the record of INT-AS-001 and the stack lock, each when it is asked for.
/// A stack lock at the root is always held against the tree, and forl-runtime says whether the two agree.
fn admission(
    root: &Path,
    [registry, policy]: [&Path; 2],
    lock: Option<String>,
    args: &[String],
    report: &mut check_deps::Report,
) -> Result<(), (i32, String)> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let given = |flag: &str| match opt(args, flag) {
        None if has(flag) => Err((2, format!("{flag} needs a file"))),
        file => Ok(file.map(PathBuf::from)),
    };
    let reg = deps_lint::parse_registry(&check_deps::read_text(registry, "registry")?)
        .map_err(|e| (e.exit_code(), e.message().to_string()))?;
    let policy = check_deps::read_text(policy, "policy")?;
    let policy = check_deps::parse_policy(&policy, &reg).map_err(|e| (2, e))?;
    let targets = policy.targets;
    if has("--inventory") {
        let (rows, findings) = stack_lock::inventory(root, &reg, &targets)?;
        report.more.extend(rows);
        report.findings.extend(findings);
    }
    if has("--int-as-001") {
        let deny = given("--deny-output")?.map(|p| check_deps::read_text(&p, "cargo deny output"));
        let deny = deny.transpose()?;
        let ids = stack_lock::one_ids(root, &targets)?;
        let now = stack_lock::int_as_001(lock.as_deref(), deny.as_deref(), &ids);
        if let Some(record) = given("--int-record")? {
            let record = check_deps::read_text(&record, "INT record")?;
            report
                .findings
                .extend(stack_lock::early_pass(&record, &now));
        }
        report.more.push(now);
    }
    // Read before anything is written: the new lock may take the admitted one's place.
    let at_root = Some(root.join(stack_lock::FILE)).filter(|f| f.is_file());
    let mut admitted = Vec::new();
    for file in given("--lock")?.into_iter().chain(at_root) {
        admitted.push(check_deps::read_text(&file, "stack lock")?);
    }
    admitted.dedup();
    let write = given("--write-lock")?;
    if admitted.is_empty() && write.is_none() {
        return Ok(());
    }
    let stack = stack_lock::probe(root, &reg, &targets)?;
    report.findings.extend(stack.pins());
    if let Some(file) = write {
        std::fs::write(&file, stack.render("candidate"))
            .map_err(|e| (5, format!("cannot write {}: {e}", file.display())))?;
    }
    for admitted in admitted {
        let mode = stack_lock::state_of(&admitted).map_err(|e| (2, e))?;
        let present = stack.render(mode.as_str());
        if let Some(r) = stack_lock::compare(mode, &admitted, &present) {
            eprintln!("check-deps: {}", r.what());
            let refusal = refusal_record(&r);
            report
                .more
                .push(json!({"kind": "refusal", "refusal": refusal}));
            report
                .findings
                .extend(stack_lock::differences(&admitted, &present));
        }
    }
    Ok(())
}

fn lint_close_reasons(args: &[String]) -> i32 {
    let root = root_of(args);
    let at = |flag: &str, default: &str| {
        opt(args, flag)
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(default))
    };
    let issues = at("--issues", ".beads/issues.jsonl");
    let policy = at("--policy", "registries/close_policy.toml");
    let reverify = at("--reverify", "evidence/BD-022/pre_lint_reverify.jsonl");
    match close_lint::lint(&root, &issues, &policy, &reverify, opt(args, "--bead")) {
        Ok((rep, inputs)) => {
            let mut lines = rep.lines();
            if let Some(h) = lines.first_mut().and_then(Value::as_object_mut) {
                h.insert("inputs".into(), inputs);
            }
            for l in &lines {
                print_json(l);
            }
            for f in &rep.findings {
                eprintln!(
                    "close-reasons: {} {} [{}] {}: {}",
                    f.bead, f.rule, f.subcase, f.field, f.detail
                );
            }
            rep.exit_code()
        }
        Err((code, msg)) => {
            eprintln!("xtask: lint close-reasons: {msg}");
            code
        }
    }
}

fn lint_milestone(args: &[String]) -> i32 {
    let root = root_of(args);
    let at = |flag: &str, default: &str| {
        opt(args, flag)
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(default))
    };
    let registry = at("--registry", "registries/crates.toml");
    let milestones = at("--milestones", "registries/milestones.toml");
    let build = args.iter().any(|a| a == "--build");
    match milestone::lint(&root, &registry, &milestones, build) {
        Ok((rep, ms)) => {
            print!("{}", rep.to_jsonl(&ms.current));
            for f in &rep.findings {
                eprintln!("milestone: {} [{}] {}", f.rule, f.milestone, f.detail);
            }
            rep.exit_code()
        }
        Err((code, msg)) => {
            eprintln!("xtask: lint milestone: {msg}");
            code
        }
    }
}

/// `lint wip` (BD-037): the share of active allocation two or more phases ahead, BET-18 signal and M0/M1 deadlock.
fn lint_wip(args: &[String]) -> i32 {
    if args.iter().any(|arg| arg == "--stall") {
        return lint_wip_stall(args);
    }
    let root = root_of(args);
    let Some(alloc) = opt(args, "--alloc").map(PathBuf::from) else {
        return err(
            "lint wip: no allocation log declared (--alloc FILE); no share is computed (P1 ruling S1 G02-Q7)",
        );
    };
    let mut sources = BTreeMap::new();
    for s in multi(args, "--source") {
        match s.split_once('=') {
            Some((k, n)) if wip::KINDS.contains(&k) && !n.is_empty() => {
                if sources.insert(k.to_string(), n.to_string()).is_some() {
                    return err(&format!("lint wip: --source {k} is declared twice"));
                }
            }
            _ => {
                return err(&format!(
                    "lint wip: --source {s:?} is not KIND=NAME with KIND AgentHours or Compute"
                ));
            }
        }
    }
    let conversion_milli = match opt(args, "--conversion") {
        None => None,
        Some(c) => match wip::milli(&c) {
            Some(m) if m > 0 => Some(m),
            _ => {
                return err(&format!(
                    "lint wip: --conversion {c:?} is not a positive decimal (agent-hours per compute unit)"
                ));
            }
        },
    };
    let at = match wip_instant(args) {
        Ok(at) => at,
        Err(code) => return code,
    };
    let path = |flag: &str, default: &str| {
        opt(args, flag)
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(default))
    };
    let mut files = vec![
        alloc.clone(),
        path("--issues", ".beads/issues.jsonl"),
        path("--registry", "registries/crates.toml"),
    ];
    files.extend(opt(args, "--research").map(PathBuf::from));
    let mut texts = Vec::new();
    for f in &files {
        match std::fs::read_to_string(f) {
            Ok(t) => texts.push(t),
            Err(e) => {
                eprintln!("xtask: lint wip: unreadable {}: {e}", f.display());
                return 5;
            }
        }
    }
    let reg = match deps_lint::parse_registry(&texts[2]) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("xtask: lint wip: {}: {}", files[2].display(), e.message());
            return e.exit_code();
        }
    };
    let crate_first: BTreeMap<String, String> = reg
        .crates
        .values()
        .map(|c| (c.name.clone(), c.first.clone()))
        .collect();
    let charges = match wip::parse_log(&texts[0]) {
        Ok(c) => c,
        Err(e) => return err(&format!("lint wip: {}: {e}", alloc.display())),
    };
    let tracker = match wip::parse_issues(&texts[1]) {
        Ok(b) => wip::Tracker::new(b),
        Err(e) => return err(&format!("lint wip: {}: {e}", files[1].display())),
    };
    let research = match texts.get(3).map(|t| wip::parse_research(t)) {
        None => Vec::new(),
        Some(Ok(r)) => r,
        Some(Err(e)) => return err(&format!("lint wip: {}: {e}", files[3].display())),
    };
    let record = match wip::measure(&wip::Run {
        at,
        charges: &charges,
        sources: &sources,
        conversion_milli,
        research: &research,
        tracker: &tracker,
        crate_first: &crate_first,
    }) {
        Ok(v) => v,
        Err((code, msg)) => {
            eprintln!("xtask: lint wip: {msg}");
            return code;
        }
    };
    if let Err(code) = wip_append(args, &record) {
        return code;
    }
    print_json(&record);
    for k in wip::KINDS {
        let s = &record["per_kind"][k];
        eprintln!(
            "lint wip: {k}: {} ({})",
            s["percent"]
                .as_str()
                .map_or("no allocation".to_string(), |p| format!("{p}%")),
            s["state"].as_str().unwrap_or("")
        );
    }
    if record["warning"] == true {
        eprintln!(
            "lint wip: warning: more than 15% of active allocation is two or more phases ahead of {}; the record names it{}",
            record["current_phase"].as_str().unwrap_or("?"),
            if record["bet18_signal"] == true {
                "; above 25%: BET-18 signal written"
            } else {
                ""
            }
        );
    }
    if !record["kill"].is_null() {
        eprintln!(
            "lint wip: BET-18 kill: no close in the open M0/M1 blocker closure for {} days; fallback: owner ADR that re-scopes the blocked gate",
            record["kill"]["days"]
        );
    }
    0
}

/// The instant that `lint wip` looks at: `--at`, else now.
fn wip_instant(args: &[String]) -> Result<i64, i32> {
    match opt(args, "--at") {
        Some(t) => wip::unix_secs(&t)
            .ok_or_else(|| err(&format!("lint wip: --at {t:?} is not YYYY-MM-DDTHH:MM:SSZ"))),
        None => Ok(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)),
    }
}

/// Append a `lint wip` record to `--record`, if one is given.
fn wip_append(args: &[String], record: &Value) -> Result<(), i32> {
    let Some(p) = opt(args, "--record") else {
        return Ok(());
    };
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .and_then(|mut f| writeln!(f, "{record}"))
        .map_err(|e| {
            eprintln!("xtask: lint wip: cannot append to {p}: {e}");
            5
        })
}

/// `lint wip --stall` (RC-16): the BET-18 kill line from the tracker alone. A stall is a warning, as in `lint wip`.
fn lint_wip_stall(args: &[String]) -> i32 {
    if let Some(flag) = ["--alloc", "--source", "--conversion", "--research"]
        .into_iter()
        .find(|flag| opt(args, flag).is_some())
    {
        return err(&format!(
            "lint wip: --stall reads the tracker alone and takes no {flag}"
        ));
    }
    let at = match wip_instant(args) {
        Ok(at) => at,
        Err(code) => return code,
    };
    let issues = opt(args, "--issues")
        .map(PathBuf::from)
        .unwrap_or_else(|| root_of(args).join(".beads/issues.jsonl"));
    let text = match std::fs::read_to_string(&issues) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("xtask: lint wip: unreadable {}: {e}", issues.display());
            return 5;
        }
    };
    let record = match wip::parse_issues(&text) {
        Ok(beads) => wip::stall(&wip::Tracker::new(beads), at),
        Err(e) => return err(&format!("lint wip: {}: {e}", issues.display())),
    };
    if let Err(code) = wip_append(args, &record) {
        return code;
    }
    print_json(&record);
    let last = record["last_close"].as_str().unwrap_or("never");
    let days = record["days"].as_i64().unwrap_or(0);
    match record["state"].as_str() {
        Some("stalled") => eprintln!(
            "lint wip: BET-18 kill: no close in the open M0/M1 blocker closure for {days} days (last close: {last}); fallback: owner ADR that re-scopes the blocked gate"
        ),
        Some("moving") => eprintln!(
            "lint wip: no stall: last close in the open M0/M1 blocker closure {last}, {days} days ago; the line falls at {}",
            record["line_falls_at"].as_str().unwrap_or("?")
        ),
        _ => eprintln!("lint wip: no bead of the M0/M1 blocker closure is open"),
    }
    0
}

/// `archive verify` (BD-038): the steps and exits are in [`crate::archive_verify`].
fn archive_verify_cmd(args: &[String]) -> i32 {
    use crate::archive_verify as av;
    let root = root_of(args);
    let registries = opt(args, "--registries")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries"));
    let Some(source_text) = opt(args, "--machine-id-source") else {
        return err(
            "archive verify: declare --machine-id-source (macos-platform-uuid | linux-machine-id | file:PATH) in the \
             job input; without it the run is not a 00b receipt",
        );
    };
    let Some(source) = av::MachineSource::parse(&source_text) else {
        return err(&format!(
            "archive verify: {source_text:?} is not a machine-identity source"
        ));
    };
    let Some(copier_text) = opt(args, "--copy-machine") else {
        return err(
            "archive verify: give --copy-machine, the copy machine's identity digest from BD-289's copy receipt; \
             without it a second machine cannot be shown",
        );
    };
    let Ok(copier) = copier_text
        .trim_start_matches("blake3:")
        .parse::<forl_types::Digest32>()
    else {
        return err(&format!(
            "archive verify: --copy-machine {copier_text:?} is not a BLAKE3 digest"
        ));
    };
    let mut mounts = BTreeMap::new();
    for m in multi(args, "--mount") {
        match m.split_once('=') {
            Some((id, dir)) if !id.is_empty() && !dir.is_empty() => {
                mounts.insert(id.to_string(), PathBuf::from(dir));
            }
            _ => {
                return err(&format!(
                    "archive verify: --mount {m:?} is not STORE_ID=DIR"
                ));
            }
        }
    }
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    };
    let started = now();
    let verifier = match source.read() {
        Ok(id) => av::machine_digest(&id),
        Err(e) => {
            eprintln!("xtask: archive verify: the machine identity: {e}");
            return 5;
        }
    };
    let loaded = forl_store::installed_phase(&registries)
        .map_err(|e| (e.to_string(), e.to_refusal().map(|r| refusal_record(&r))))
        .and_then(|installed| {
            forl_src::ArchiveRegister::load(&registries, installed)
                .map_err(|e| (e.to_string(), e.to_refusal().map(|r| refusal_record(&r))))
        });
    let reg = match loaded {
        Ok(r) => r,
        Err((detail, refusal)) => {
            let refusal = refusal.unwrap_or_else(|a| json!({"adapter_error": a.to_string()}));
            print_json(
                &json!({"kind": "registry", "verdict": "refused", "detail": detail, "refusal": refusal}),
            );
            eprintln!("archive verify: {detail}");
            return 5;
        }
    };
    let summary = |exit: i32, extra: Value| {
        let mut s = json!({"kind": "summary", "tool": "xtask archive verify", "exit": exit,
                           "verified_by": format!("blake3:{verifier}"), "copied_by": format!("blake3:{copier}"),
                           "registry": format!("blake3:{}", reg.content())});
        if let (Value::Object(m), Value::Object(e)) = (&mut s, extra) {
            m.extend(e);
        }
        print_json(&s);
        exit
    };
    if verifier == copier {
        let p = av::Problem::new(
            601,
            Some("same_machine_rehash"),
            format!(
                "the verifier's identity digest equals the copy machine's (blake3:{verifier}); a re-hash on the \
                 capture machine is never a 00b receipt"
            ),
        );
        print_json(&p.to_json());
        eprintln!("archive verify: {}", p.detail);
        return summary(8, json!({"rehashed": false}));
    }
    let (stores, problems) = av::check_designation(&reg, &mounts, &av::scratch_roots());
    for s in &stores {
        let mut s = s.clone();
        s["kind"] = json!("store");
        print_json(&s);
    }
    if !problems.is_empty() {
        for p in &problems {
            print_json(&p.to_json());
            eprintln!("archive verify: {}", p.detail);
        }
        let exit = if problems.iter().any(|p| p.exit() == 8) {
            8
        } else {
            5
        };
        return summary(exit, json!({"rehashed": false, "designation": "refused"}));
    }
    let mut snaps: Vec<_> = reg.iter().collect();
    snaps.sort_by(|a, b| a.snapshot_id.as_str().cmp(b.snapshot_id.as_str()));
    let results: Vec<av::SnapshotResult> = snaps
        .iter()
        .map(|s| av::verify_snapshot(s, &mounts))
        .collect();
    for r in &results {
        print_json(&r.to_json());
        for p in &r.problems {
            print_json(&p.to_json());
            eprintln!("archive verify: {}", p.detail);
        }
    }
    let t = av::totals(&results);
    let mut extra = json!({"rehashed": true, "accounted_for": format!("{}/{}", t.accounted_for, av::SNAPSHOTS),
                           "archived": t.archived, "archived_bytes": t.archived_bytes, "source_gone": t.source_gone,
                           "passing": t.passing});
    if t.exit == 0 {
        let finished = now();
        let revision = opt(args, "--revision");
        let gates = opt(args, "--gates")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("registries").join("gates.toml"));
        let predicate = match av::registered_predicate(&gates) {
            Ok(d) => d,
            Err((code, msg)) => {
                eprintln!("xtask: archive verify: no 00b receipt: {msg}");
                return code;
            }
        };
        let (receipt, digest) = av::receipt(
            &reg,
            &t,
            verifier,
            copier,
            &predicate,
            revision.as_deref(),
            (started, finished),
        );
        if let Err((code, msg)) = crate::roster::verify_gate_run_ref(&receipt, &gates) {
            eprintln!(
                "xtask: archive verify: no 00b receipt: it fails the GateRunRef check: {msg}"
            );
            return code;
        }
        let link = json!({"arm": av::ARM, "receipt_digest": digest, "gate_run_ref": receipt,
                          "appended_utc": crate::roster::utc(finished)});
        if let Some(out) = opt(args, "--out") {
            let text = serde_json::to_string_pretty(&receipt).unwrap_or_default() + "\n";
            if let Err(e) = std::fs::write(&out, text) {
                eprintln!("xtask: archive verify: cannot write {out}: {e}");
                return 5;
            }
        }
        if let Some(record) = opt(args, "--append-to") {
            use std::io::Write as _;
            let appended = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(&record)
                .and_then(|mut f| writeln!(f, "{link}"));
            if let Err(e) = appended {
                eprintln!("xtask: archive verify: cannot append to {record}: {e}");
                return 5;
            }
        }
        extra["receipt_digest"] = json!(digest);
        extra["link_row"] = link;
    }
    summary(t.exit, extra)
}

/// A registered refusal as `lint registries` records it.
fn refusal_record(r: &forl_types::Refusal) -> Value {
    json!({"code": r.code().value(), "key": r.key(), "subcase": r.subcase(), "exit": r.exit().value(),
           "raised_by": r.raised_by(), "what": r.what()})
}

/// `lint registries`: the CI entry of the registry loader. Each file is read through `forl_store::read_registry_file`
/// (so a missing file is the store's registered 506) and parsed by `forl_registry::load` (the function the S1 loader
/// calls, so a planted file gets the same lint id from both). For owner_rulings it also runs BD-001's Day-1 lint with
/// its file inputs. When decision_classes and human_acts both load, it loads them as a pair (BD-079's cross-file rules,
/// `forl_registry::schemas::load_authority`). Exit 5 when a file or an input cannot be read, 8 on any rejection, 2 on
/// bad usage, else 0.
fn lint_registries(args: &[String]) -> i32 {
    use forl_registry::{ErrorKind, Milestone, owner_lint};
    let root = root_of(args);
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let installed = match opt(args, "--installed") {
        Some(p) => match Milestone::parse(&p) {
            Some(m) => m,
            None => return err(&format!("lint registries: {p:?} is not a milestone")),
        },
        None => {
            let path = root.join("registries/milestones.toml");
            let parsed = read(&path).map_err(|e| (5, e)).and_then(|b| {
                <forl_registry::schemas::Milestones as forl_registry::RegistrySchema>::parse(&b)
                    .map_err(|e| (2, e.to_string()))
            });
            match parsed {
                Ok(m) => m.current,
                Err((code, msg)) => {
                    eprintln!("xtask: lint registries: the installed phase: {msg}");
                    return code;
                }
            }
        }
    };
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for f in multi(args, "--file") {
        match f.split_once('=') {
            Some((name, path)) => files.push((name.to_string(), PathBuf::from(path))),
            None => return err(&format!("lint registries: --file {f:?} is not NAME=PATH")),
        }
    }
    if files.is_empty() {
        for s in forl_registry::SCHEMAS {
            files.push((
                s.name.to_string(),
                root.join("registries").join(format!("{}.toml", s.name)),
            ));
        }
    }
    let (mut unreadable, mut rejected) = (false, false);
    // BD-079's two registries also load as a pair: the acts a class names and the classes an act names must exist.
    let mut authority: BTreeMap<String, (String, Vec<u8>)> = BTreeMap::new();
    for (name, path) in &files {
        let Some(info) = forl_registry::schema(name) else {
            return err(&format!("lint registries: no schema named {name:?}"));
        };
        let base = json!({"kind": "registry", "registry": name, "file": path.display().to_string(),
                          "phase": info.phase.as_str(), "owner": info.owner, "installed": installed.as_str()});
        let mut rec = base.clone();
        if !info.phase.reached(installed) {
            rec["verdict"] = json!("not_installed");
            print_json(&rec);
            continue;
        }
        let bytes = match forl_store::read_registry_file(name, path) {
            Ok(b) => b,
            Err(e) => {
                // A missing file is the loader's 506, not a 902.
                rec["verdict"] = json!("unreadable");
                rec["detail"] = json!(e.to_string());
                rec["refusal"] = match e.to_refusal() {
                    Ok(r) => refusal_record(&r),
                    Err(a) => json!({"adapter_error": a.to_string()}),
                };
                eprintln!("registries: {e}");
                print_json(&rec);
                unreadable = true;
                continue;
            }
        };
        rec["blake3"] = json!(format!("blake3:{}", blake3::hash(&bytes).to_hex()));
        match forl_registry::load(name, installed, &bytes) {
            Ok(rows) => {
                rec["verdict"] = json!("loaded");
                rec["rows"] = json!(rows);
                if matches!(name.as_str(), "decision_classes" | "human_acts") {
                    authority.insert(name.clone(), (path.display().to_string(), bytes.clone()));
                }
            }
            Err(e) if matches!(e.kind, ErrorKind::NotInstalled { .. }) => {
                rec["verdict"] = json!("not_installed")
            }
            Err(e) => {
                rejected = true;
                rec["verdict"] = json!("rejected");
                rec["lint_id"] = json!(e.lint_id());
                rec["row"] = json!(e.row);
                rec["path"] = json!(e.path);
                rec["detail"] = json!(e.detail);
                rec["refusal"] = match e.refusal() {
                    Some(Ok(r)) => refusal_record(&r),
                    Some(Err(c)) => json!({"catalogue_error": c.detail}),
                    None => Value::Null,
                };
                eprintln!("registries: {e}");
            }
        }
        print_json(&rec);
        if name == "owner_rulings" {
            // A file the Day-1 lint consults. --inputs stands in for planning/, which an rch worker does not get.
            let inputs = opt(args, "--inputs").map(PathBuf::from);
            let find = |rel: &str| -> PathBuf {
                match (&inputs, rel.strip_prefix("planning/")) {
                    (Some(d), Some(sub)) => d.join(sub),
                    _ => root.join(rel),
                }
            };
            let plan_path = opt(args, "--plan")
                .map(PathBuf::from)
                .unwrap_or_else(|| find("planning/plan_parts/13_partX.md"));
            let plan_bytes = read(&plan_path);
            let plan_text = plan_bytes.as_ref().map_err(Clone::clone).and_then(|b| {
                String::from_utf8(b.clone()).map_err(|e| format!("{}: {e}", plan_path.display()))
            });
            let bead_map = opt(args, "--bead-map")
                .map(PathBuf::from)
                .or_else(|| {
                    Some(find("planning/beads_conversion/bd_map.json")).filter(|p| p.exists())
                })
                .map(|p| {
                    read(&p).and_then(|b| {
                        serde_json::from_slice::<Value>(&b)
                            .map_err(|e| format!("{}: {e}", p.display()))
                            .map(|v| match v {
                                Value::Object(m) => m.keys().cloned().collect(),
                                Value::Array(a) => a
                                    .iter()
                                    .filter_map(|x| x.as_str().map(str::to_string))
                                    .collect(),
                                _ => Default::default(),
                            })
                    })
                });
            let rf = |p: &str| -> Option<Vec<u8>> {
                let full = find(p);
                if full.is_file() {
                    std::fs::read(full).ok()
                } else {
                    None
                }
            };
            let plan_rel = plan_path
                .strip_prefix(&root)
                .unwrap_or(&plan_path)
                .display()
                .to_string();
            let v = owner_lint::check(
                Ok(&bytes),
                &owner_lint::Inputs {
                    plan: plan_text.as_deref().map_err(Clone::clone),
                    plan_path: &plan_rel,
                    repo_file: &rf,
                    bead_map,
                },
            );
            let exit = v.exit_code();
            for r in &v.rejections {
                eprintln!("day-1: {} {}: {}: {}", r.row, r.field, r.rule, r.detail);
            }
            print_json(&json!({
                "kind": "day1", "registry": name, "check": "owner-rulings Day-1 lint (compiled)",
                "verdict": if exit == 0 { "accepted" } else { "rejected" }, "exit": exit,
                "plan_blake3": plan_bytes.as_ref().ok().map(|b| format!("blake3:{}", blake3::hash(b).to_hex())),
                "rejections": v.rejections.iter().map(|r| json!({"row": r.row, "field": r.field, "rule": r.rule,
                    "detail": r.detail, "kind": r.kind.as_str()})).collect::<Vec<_>>(),
            }));
            match exit {
                0 => {}
                5 => unreadable = true,
                _ => rejected = true,
            }
        }
    }
    if let (Some((cf, cb)), Some((af, ab))) = (
        authority.get("decision_classes"),
        authority.get("human_acts"),
    ) {
        let mut rec = json!({"kind": "registry_pair", "registries": ["decision_classes", "human_acts"],
                             "files": [cf, af], "owner": "BD-079", "installed": installed.as_str()});
        match forl_registry::schemas::load_authority(cb, ab) {
            Ok(a) => {
                rec["verdict"] = json!("loaded");
                rec["epochs"] = json!({"decision_classes": a.classes_epoch.to_string(),
                                       "human_acts": a.acts_epoch.to_string()});
            }
            Err(e) => {
                rejected = true;
                rec["verdict"] = json!("rejected");
                rec["registry"] = json!(e.registry);
                rec["lint_id"] = json!(e.lint_id());
                rec["row"] = json!(e.row);
                rec["path"] = json!(e.path);
                rec["detail"] = json!(e.detail);
                rec["refusal"] = match e.refusal() {
                    Some(Ok(r)) => refusal_record(&r),
                    Some(Err(c)) => json!({"catalogue_error": c.detail}),
                    None => Value::Null,
                };
                eprintln!("registries: {e}");
            }
        }
        print_json(&rec);
    }
    if unreadable {
        5
    } else if rejected {
        8
    } else {
        0
    }
}

fn lint_list(args: &[String]) -> i32 {
    let root = root_of(args);
    let issues = opt(args, "--issues")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(".beads/issues.jsonl"));
    let status = match roster::owner_status(&issues) {
        Ok(s) => s,
        Err((code, msg)) => {
            eprintln!("xtask: lint --list: {msg}");
            return code;
        }
    };
    let findings = roster::roster_findings(roster::ROSTER, &status, IMPLEMENTED);
    let rows: Vec<Value> = roster::ROSTER
        .iter()
        .map(|r| {
            let mut v = r.to_json();
            v["owner_status"] = json!(status.get(r.owner).map(String::as_str).unwrap_or("unknown"));
            v["implemented"] = json!(roster::implemented(r, IMPLEMENTED));
            v
        })
        .collect();
    for f in &findings {
        eprintln!("roster: {} {}: {}", f.rule, f.id, f.detail);
    }
    let exit = if findings.is_empty() { 0 } else { 8 };
    print_json(&json!({
        "kind": "roster", "roster_digest": roster::roster_digest(roster::ROSTER), "rows": rows,
        "findings": findings.iter().map(roster::RosterFinding::to_json).collect::<Vec<_>>(), "exit": exit,
    }));
    exit
}

fn lint_all(args: &[String]) -> i32 {
    let root = root_of(args);
    let at = |flag: &str, default: &str| {
        opt(args, flag)
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(default))
    };
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("xtask: lint all: cannot locate this binary: {e}");
            return 5;
        }
    };
    let o = roster::AllOptions {
        issues: at("--issues", ".beads/issues.jsonl"),
        milestones: at("--milestones", "registries/milestones.toml"),
        gates: at("--gates", "registries/gates.toml"),
        gate: opt(args, "--gate"),
        revision: opt(args, "--revision"),
        inputs: opt(args, "--inputs").map(PathBuf::from),
        root,
        exe,
    };
    let rep = match roster::lint_all(&o, IMPLEMENTED) {
        Ok(r) => r,
        Err((code, msg)) => {
            eprintln!("xtask: lint all: {msg}");
            return code;
        }
    };
    for f in &rep.roster_findings {
        print_json(&f.to_json());
        eprintln!("roster: {} {}: {}", f.rule, f.id, f.detail);
    }
    for r in &rep.runs {
        let by_row: BTreeMap<String, usize> =
            r.findings.iter().fold(BTreeMap::new(), |mut m, (_, at)| {
                *m.entry(at.clone().unwrap_or_else(|| "(unattributed)".into()))
                    .or_default() += 1;
                m
            });
        print_json(&json!({
            "kind": "command", "argv": r.argv, "exit": r.exit, "findings": r.findings.len(), "by_row": by_row,
            "stdout_blake3": r.stdout_blake3, "stderr_tail": if r.exit == 0 { Vec::new() } else { r.stderr_tail.clone() },
        }));
    }
    for r in &rep.rows {
        print_json(&r.to_json());
        if r.verdict == "fail" || r.verdict == "error" {
            eprintln!(
                "lint all: {} ({}, owner {}): {}: {}",
                r.row.id, r.row.command, r.row.owner, r.verdict, r.why
            );
        }
    }
    if let Some(g) = &rep.gate_run_ref {
        print_json(g);
        if let Some(p) = opt(args, "--ref-out") {
            let text = serde_json::to_string_pretty(g).unwrap_or_default() + "\n";
            if let Err(e) = std::fs::write(&p, text) {
                eprintln!("xtask: lint all: cannot write {p}: {e}");
                return 5;
            }
        }
    }
    let ids = |pred: &dyn Fn(&roster::RowResult) -> bool| -> Vec<&str> {
        rep.rows
            .iter()
            .filter(|r| pred(r))
            .map(|r| r.row.id)
            .collect()
    };
    print_json(&json!({
        "kind": "summary", "tool": "xtask lint all", "gate": o.gate,
        "online": ids(&|r| r.online()), "pending": ids(&|r| r.verdict == "pending"),
        "failed": ids(&|r| r.verdict == "fail"), "errors": ids(&|r| r.verdict == "error"),
        "roster_findings": rep.roster_findings.len(), "exit": rep.exit,
    }));
    rep.exit
}

fn lint_gate_ref(file: &Path, args: &[String]) -> i32 {
    let gates = opt(args, "--gates")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("registries/gates.toml"));
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("xtask: lint gate-ref: unreadable {}: {e}", file.display());
            return 5;
        }
    };
    let rref: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("xtask: lint gate-ref: {} is not JSON: {e}", file.display());
            return 2;
        }
    };
    match roster::verify_gate_run_ref(&rref, &gates) {
        Ok(()) => {
            print_json(
                &json!({"kind": "summary", "gate": rref["gate"], "predicate_digest": "matches", "exit": 0}),
            );
            0
        }
        Err((code, msg)) => {
            eprintln!("xtask: lint gate-ref: {msg}");
            print_json(
                &json!({"kind": "summary", "gate": rref["gate"], "detail": msg, "exit": code}),
            );
            code
        }
    }
}

/// `lint gates`: L-GATE's registry form (BD-086, §71.2 rule 4) over `registries/gates.toml` and the `br` export. One
/// JSON line per finding, then a summary. Exit 0 when no finding is due at the installed milestone (`--all-phases`:
/// none at all), 8 when one is, 5 when an input cannot be read or the register is refused (its 902), 2 on bad usage.
fn lint_gates(args: &[String]) -> i32 {
    use forl_registry::{Milestone, RegistrySchema};
    let root = root_of(args);
    let at = |flag: &str, default: &str| {
        opt(args, flag)
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join(default))
    };
    let (gates, issues) = (
        at("--gates", "registries/gates.toml"),
        at("--issues", ".beads/issues.jsonl"),
    );
    let installed = match opt(args, "--installed") {
        Some(p) => match Milestone::parse(&p) {
            Some(m) => m,
            None => return err(&format!("lint gates: {p:?} is not a milestone")),
        },
        None => {
            let path = root.join("registries/milestones.toml");
            let parsed = std::fs::read(&path)
                .map_err(|e| (5, format!("{}: {e}", path.display())))
                .and_then(|b| {
                    forl_registry::schemas::Milestones::parse(&b).map_err(|e| (2, e.to_string()))
                });
            match parsed {
                Ok(m) => m.current,
                Err((code, msg)) => {
                    eprintln!("xtask: lint gates: the installed phase: {msg}");
                    return code;
                }
            }
        }
    };
    let rows = match forl_store::read_registry_file("gates", &gates) {
        Ok(bytes) => match forl_registry::schemas::Gates::parse(&bytes) {
            Ok(rows) => rows,
            Err(e) => {
                eprintln!("xtask: lint gates: {}", e.diagnostic());
                print_json(
                    &json!({"kind": "summary", "rule": "L-GATE", "file": gates.display().to_string(),
                                   "verdict": "register_refused", "lint_id": e.lint_id(), "row": e.row,
                                   "detail": e.detail, "exit": 5}),
                );
                return 5;
            }
        },
        Err(e) => {
            eprintln!("xtask: lint gates: {e}");
            return 5;
        }
    };
    let text = match std::fs::read_to_string(&issues) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("xtask: lint gates: unreadable {}: {e}", issues.display());
            return 5;
        }
    };
    let parsed = match crate::close_lint::parse_issues(&text) {
        Ok(i) => i,
        Err((code, msg)) => {
            eprintln!("xtask: lint gates: {}: {msg}", issues.display());
            return code;
        }
    };
    let all_phases = args.iter().any(|a| a == "--all-phases");
    let report = crate::gate_lint::check(&rows, &parsed, installed, all_phases);
    for f in &report.findings {
        print_json(&f.to_json());
    }
    let code = if report.due() > 0 { 8 } else { 0 };
    print_json(
        &json!({"kind": "summary", "rule": "L-GATE", "installed": installed.as_str(),
                       "all_phases": all_phases, "gates": rows.gates.len(), "targets": report.targets,
                       "covered": report.covered, "via_pointer": report.via_pointer,
                       "folded_epics": report.folded_epics, "held": report.held,
                       "findings": report.findings.len(), "due_findings": report.due(), "exit": code}),
    );
    code
}

const GOAL_FILES: [&str; 5] = ["--goals", "--gates", "--issues", "--plan", "--runs"];

fn goal_inputs(args: &[String]) -> crate::goal_lint::Inputs {
    let root = root_of(args);
    let at = |flag: &str, default: &str| {
        opt(args, flag).map_or_else(|| root.join(default), PathBuf::from)
    };
    crate::goal_lint::Inputs {
        goals: at("--goals", "registries/goals.toml"),
        gates: at("--gates", "registries/gates.toml"),
        issues: at("--issues", ".beads/issues.jsonl"),
        plan: at("--plan", "COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md"),
        runs: at("--runs", "evidence"),
    }
}

fn lint_goals(args: &[String]) -> i32 {
    let files = [&["--root"][..], &GOAL_FILES].concat();
    if let Err(code) = validate_flags("lint goals", args, &files, &["--table"]) {
        return code;
    }
    crate::goal_lint::run(&goal_inputs(args), args.iter().any(|a| a == "--table"))
}

fn lint_docs(args: &[String]) -> i32 {
    let files = [&["--root", "--docs"][..], &GOAL_FILES].concat();
    if let Err(code) = validate_flags("lint docs", args, &files, &["--write"]) {
        return code;
    }
    let root = root_of(args);
    let docs = opt(args, "--docs").map_or_else(|| root.clone(), PathBuf::from);
    crate::docs_lint::run(
        &root,
        &docs,
        &goal_inputs(args),
        args.iter().any(|a| a == "--write"),
    )
}

fn lint_deps_transcription(args: &[String]) -> i32 {
    let root = root_of(args);
    let registry = opt(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/crates.toml"));
    let mech = opt(args, "--transcription")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("tests/fixtures/bd_023/sec_60_3_deps.toml"));
    let read = |p: &Path| {
        std::fs::read_to_string(p).map_err(|e| format!("unreadable {}: {e}", p.display()))
    };
    let (reg_text, mech_text) = match (read(&registry), read(&mech)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("xtask: lint deps-transcription: {e}");
            return 5;
        }
    };
    let reg = match deps_lint::parse_registry(&reg_text) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("xtask: lint deps-transcription: {}", e.message());
            return e.exit_code();
        }
    };
    match deps_lint::transcription_diff(&reg, &mech_text) {
        Ok(diffs) => {
            for d in &diffs {
                eprintln!("transcription drift: {d}");
            }
            print_json(
                &json!({"check": "registries/crates.toml against the mechanical §60.3 transcription",
                "rows": reg.crates.len(), "differences": diffs, "exit": if diffs.is_empty() { 0 } else { 8 }}),
            );
            if diffs.is_empty() { 0 } else { 8 }
        }
        Err(e) => err(&format!("lint deps-transcription: {e}")),
    }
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
        match Command::new(check_deps::cargo())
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

fn validate_flags(
    cmd: &str,
    args: &[String],
    value_flags: &[&str],
    bool_flags: &[&str],
) -> Result<(), i32> {
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if value_flags.contains(&flag) {
            match args.get(i + 1) {
                Some(v) if !v.starts_with("--") => i += 2,
                _ => {
                    return Err(err(&format!("{cmd}: `{flag}` requires a value")));
                }
            }
        } else if bool_flags.contains(&flag) {
            i += 1;
        } else {
            return Err(err(&format!("{cmd}: unknown argument `{flag}`")));
        }
    }
    Ok(())
}

fn check_claims_cmd(args: &[String]) -> i32 {
    if let Err(code) = validate_flags(
        "check-claims",
        args,
        &["--root", "--registry", "--only", "--crate"],
        &["--json"],
    ) {
        return code;
    }
    let root = root_of(args);
    let registry = opt(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/crates.toml"));
    let filter_crate = opt(args, "--crate");
    let mut only = Vec::new();
    for raw in multi(args, "--only") {
        let Some(r) = check_claims::Rule::parse(&raw) else {
            return err(&format!(
                "check-claims: unknown rule `{raw}` (expected L-6 or INV-RET-01)"
            ));
        };
        only.push(r);
    }
    match check_claims::check_workspace(&root, &registry, &only, filter_crate.as_deref()) {
        Ok(rep) => {
            print_json(&json!({
                "kind": "header",
                "schema": check_claims::SCHEMA,
                "rules": rep.rules,
                "crates": rep.crates_checked,
                "files": rep.files_checked,
            }));
            for f in &rep.findings {
                eprintln!(
                    "{} {} {}: {} ({})",
                    f.rule, f.file, f.item, f.detail, f.signature
                );
                print_json(&f.to_json());
            }
            let exit = if rep.findings.is_empty() { 0 } else { 8 };
            print_json(&json!({
                "kind": "summary",
                "findings": rep.findings.len(),
                "exit": exit,
            }));
            exit
        }
        Err((code, msg)) => {
            eprintln!("xtask: check-claims: {msg}");
            code
        }
    }
}

fn check_budget_parity_cmd(args: &[String]) -> i32 {
    if let Err(code) = validate_flags("check-budget-parity", args, &["--root"], &["--json"]) {
        return code;
    }
    let root = root_of(args);
    match budget_parity::check_workspace(&root) {
        Ok(findings) => {
            for f in &findings {
                eprintln!("{} {}: {}", f.pair, f.field, f.detail);
                print_json(&f.to_json());
            }
            let exit = if findings.is_empty() { 0 } else { 8 };
            print_json(&json!({
                "kind": "summary",
                "schema": budget_parity::SCHEMA,
                "findings": findings.len(),
                "exit": exit,
            }));
            exit
        }
        Err((code, msg)) => {
            eprintln!("xtask: check-budget-parity: {msg}");
            code
        }
    }
}

fn readme_examples_cmd(args: &[String]) -> i32 {
    let (verb, flags) = args
        .split_first()
        .map_or(("", args), |(verb, rest)| (verb.as_str(), rest));
    let known: &[&str] = match verb {
        "check" => &["--root"],
        "run" => &["--root", "--folder", "--jobs", "--out", "--accept"],
        _ => return err("readme-examples: `check` or `run`"),
    };
    if let Err(code) = validate_flags("readme-examples", flags, known, &[]) {
        return code;
    }
    let root = root_of(flags);
    let read =
        |path: &str| std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let unreadable = |error: String| {
        eprintln!("xtask: readme-examples: {error}");
        5
    };
    let found = |finding: &readme_examples::Finding| {
        eprintln!("{}:{}: {}", finding.file, finding.line, finding.text);
        8
    };
    let sections =
        match read(readme_examples::README_REL).map(|text| readme_examples::read_readme(&text)) {
            Ok(Ok(sections)) => sections,
            Ok(Err(finding)) => return found(&finding),
            Err(error) => return unreadable(error),
        };
    let accept = opt(flags, "--accept");
    let mut outputs =
        match read(readme_examples::OUTPUTS_REL).map(|text| readme_examples::read_outputs(&text)) {
            Ok(Ok(outputs)) => outputs,
            Ok(Err(finding)) => return found(&finding),
            Err(_) if accept.is_some() => readme_examples::Outputs::default(),
            Err(error) => return unreadable(error),
        };
    let mut wrong = 0;
    if verb == "run" {
        let Some(folder) = opt(flags, "--folder") else {
            return err("readme-examples run: --folder DIR, where the built examples are");
        };
        let Ok(jobs) = opt(flags, "--jobs").map_or(Ok(8), |jobs| jobs.parse::<usize>()) else {
            return err("readme-examples run: --jobs N");
        };
        let done = readme_examples::perform_all(Path::new(&folder), &sections, jobs);
        let arch = std::env::consts::ARCH;
        let mut table = String::from("line\tcommand\texit\trefusal\tseconds\tblake3\tverdict\n");
        let mut fresh = BTreeMap::new();
        for (example, seconds, output) in done {
            let output = match output {
                Ok(output) => output,
                Err(error) => return unreadable(error),
            };
            let name = example.name();
            let differences = outputs
                .of
                .get(&name)
                .map(|was| readme_examples::differences(was, &output));
            let verdict = match &differences {
                None => "not recorded",
                Some(all) if all.is_empty() => "same",
                Some(all) if outputs.arch != arch && all.iter().all(|one| one.c1) => {
                    "same but for C1"
                }
                Some(_) => "differs",
            };
            for one in differences.iter().flatten() {
                let class = if one.c1 { "C1" } else { "exact" };
                eprintln!(
                    "{name}: {} was {}, is {} ({class})",
                    one.place, one.was, one.is
                );
            }
            wrong += usize::from(!verdict.starts_with("same"));
            let refusal = output
                .refusal()
                .map_or(String::new(), |code| code.to_string());
            let (line, exit, digest) = (example.line, output.exit, output.digest());
            table +=
                &format!("{line}\t{name}\t{exit}\t{refusal}\t{seconds:.3}\t{digest}\t{verdict}\n");
            fresh.insert(name, output);
        }
        print!("{table}");
        if let Some(out) = opt(flags, "--out")
            && let Err(error) = std::fs::write(&out, &table)
        {
            return unreadable(format!("{out}: {error}"));
        }
        if let Some(reason) = accept {
            outputs
                .reasons
                .push(format!("{} of {} on {arch}: {reason}", wrong, fresh.len()));
            (outputs.arch, outputs.of, wrong) = (arch.to_owned(), fresh, 0);
            let text = readme_examples::write_outputs(&outputs, &sections);
            if let Err(error) = std::fs::write(root.join(readme_examples::OUTPUTS_REL), text) {
                return unreadable(format!("{}: {error}", readme_examples::OUTPUTS_REL));
            }
        }
    }
    let rows =
        match read(readme_examples::NUMBERS_REL).map(|text| readme_examples::read_numbers(&text)) {
            Ok(Ok(rows)) => rows,
            Ok(Err(finding)) => return found(&finding),
            Err(error) => return unreadable(error),
        };
    let findings = readme_examples::check(&sections, &outputs, &rows);
    findings.iter().for_each(|finding| _ = found(finding));
    let numbers: usize = sections.iter().map(|section| section.numbers.len()).sum();
    let exit = if wrong + findings.len() == 0 { 0 } else { 8 };
    print_json(&json!({
        "kind": "summary", "schema": "forl.readme_examples.v1", "commands": outputs.of.len(), "numbers": numbers,
        "outputs_that_differ": wrong, "findings": findings.len(), "exit": exit,
    }));
    exit
}

fn check_caps_cmd(args: &[String]) -> i32 {
    if let Err(code) = validate_flags(
        "check-caps",
        args,
        &[
            "--root",
            "--registry",
            "--tags",
            "--metadata",
            "--target",
            "--only",
            "--crate",
        ],
        &["--json"],
    ) {
        return code;
    }
    let root = root_of(args);
    let registry = opt(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/crates.toml"));
    let tags = opt(args, "--tags").map(PathBuf::from);
    let metadata = opt(args, "--metadata").map(PathBuf::from);
    let targets = multi(args, "--target");
    let filter_crate = opt(args, "--crate");
    let mut only = Vec::new();
    for raw in multi(args, "--only") {
        let Some(r) = check_caps::CapRule::parse(&raw) else {
            return err(&format!(
                "check-caps: unknown rule `{raw}` (expected L-3, L-3-E, or INV-TIME-06)"
            ));
        };
        only.push(r);
    }
    match check_caps::check_workspace(
        &root,
        &registry,
        tags.as_deref(),
        metadata.as_deref(),
        &targets,
        &only,
        filter_crate.as_deref(),
    ) {
        Ok(rep) => {
            print_json(&json!({
                "kind": "header",
                "schema": check_caps::SCHEMA,
                "k_crates": rep.k_crates_checked,
                "e_crates": rep.e_crates_checked,
                "targets": rep.targets_checked,
                "dev_asupersync": rep.dev_asupersync,
                "untagged_e_modules": rep.untagged_e_modules,
            }));
            for f in &rep.findings {
                eprintln!(
                    "{} {} {}:{} [{}]: {}",
                    f.rule, f.file, f.symbol, f.line, f.scope, f.detail
                );
                print_json(&f.to_json());
            }
            let exit = if rep.findings.is_empty() { 0 } else { 8 };
            print_json(&json!({
                "kind": "summary",
                "findings": rep.findings.len(),
                "exit": exit,
            }));
            exit
        }
        Err((code, msg)) => {
            eprintln!("xtask: check-caps: {msg}");
            code
        }
    }
}

fn check_libm_cmd(args: &[String]) -> i32 {
    if let Err(code) = validate_flags(
        "check-libm",
        args,
        &["--root", "--registry", "--tags", "--crate"],
        &["--json"],
    ) {
        return code;
    }
    let root = root_of(args);
    let registry = opt(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/crates.toml"));
    let tags = opt(args, "--tags").map(PathBuf::from);
    let filter_crate = opt(args, "--crate");
    match check_libm::check_workspace(&root, &registry, tags.as_deref(), filter_crate.as_deref()) {
        Ok(rep) => {
            print_json(&json!({
                "kind": "header",
                "schema": check_libm::SCHEMA,
                "crates": rep.crates_checked,
                "tagged_modules": rep.tagged_modules.iter().map(|m| json!({
                    "crate": m.krate,
                    "file": m.file,
                    "tag": m.tag,
                })).collect::<Vec<_>>(),
            }));
            for f in &rep.findings {
                eprintln!(
                    "{} {}:{} [{}] {}: {}",
                    f.rule, f.file, f.line, f.tag, f.symbol, f.detail
                );
                print_json(&f.to_json());
            }
            let exit = if rep.findings.is_empty() { 0 } else { 8 };
            print_json(&json!({
                "kind": "summary",
                "findings": rep.findings.len(),
                "exit": exit,
            }));
            exit
        }
        Err((code, msg)) => {
            eprintln!("xtask: check-libm: {msg}");
            code
        }
    }
}

fn check_scope_cmd(args: &[String]) -> i32 {
    if let Err(code) = validate_flags("check-scope", args, &["--root", "--crate"], &["--json"]) {
        return code;
    }
    let root = root_of(args);
    let filter_crate = opt(args, "--crate");
    match check_scope::check_workspace(&root, filter_crate.as_deref()) {
        Ok(rep) => {
            print_json(&json!({
                "kind": "header",
                "schema": check_scope::SCHEMA,
                "crates": rep.crates_checked,
                "modules_checked": rep.modules_checked,
            }));
            for w in &rep.warnings {
                eprintln!(
                    "warning: {} [{}] {}: {}",
                    w.rule, w.krate, w.family, w.detail
                );
                print_json(&w.to_json());
            }
            for f in &rep.findings {
                eprintln!(
                    "{} {}:{} [{} -> {}]: {}",
                    f.rule, f.file, f.line, f.from_family, f.to_family, f.detail
                );
                print_json(&f.to_json());
            }
            let exit = if rep.findings.is_empty() { 0 } else { 8 };
            print_json(&json!({
                "kind": "summary",
                "warnings": rep.warnings.len(),
                "findings": rep.findings.len(),
                "exit": exit,
            }));
            exit
        }
        Err((code, msg)) => {
            eprintln!("xtask: check-scope: {msg}");
            code
        }
    }
}

fn loc_cmd(args: &[String]) -> i32 {
    if let Err(code) = validate_flags(
        "loc",
        args,
        &[
            "--root",
            "--budget",
            "--crates",
            "--issues",
            "--milestone",
            "--slot",
            "--commit",
            "--cap-hits",
            "--ceiling-hits",
            "--delta",
            "--base",
            "--program-ceiling-kloc",
        ],
        &["--skip-bead-size", "--json"],
    ) {
        return code;
    }
    let root = root_of(args);
    let budget_path = opt(args, "--budget")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/loc_budget.toml"));
    let crates_path = opt(args, "--crates")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/crates.toml"));
    let issues_path = match opt(args, "--issues") {
        Some(p) => Some(PathBuf::from(p)),
        None => {
            let def = root.join(".beads/issues.jsonl");
            def.is_file().then_some(def)
        }
    };
    let milestone = opt(args, "--milestone").unwrap_or_else(|| "WK0".to_string());
    let slot = opt(args, "--slot");
    let commit = opt(args, "--commit").unwrap_or_else(|| "working-tree".to_string());
    let cap_hits_path = opt(args, "--cap-hits").map(PathBuf::from);
    let ceiling_hits_path = opt(args, "--ceiling-hits").map(PathBuf::from);
    let base_root = opt(args, "--base").map(PathBuf::from);
    let skip_bead_size = args.iter().any(|a| a == "--skip-bead-size");

    let mut deltas = BTreeMap::new();
    for raw in multi(args, "--delta") {
        let Some((k, v)) = raw.split_once('=') else {
            return err(&format!("loc: --delta `{raw}` must be CRATE=SIGNED_INT"));
        };
        let Ok(n) = v.parse::<i64>() else {
            return err(&format!("loc: --delta `{raw}` has invalid integer `{v}`"));
        };
        deltas.insert(k.to_string(), n);
    }
    let program_ceiling_override_kloc = match opt(args, "--program-ceiling-kloc") {
        Some(raw) => match raw.parse::<f64>() {
            Ok(v) if v.is_finite() && v > 0.0 => Some(v),
            _ => {
                return err(&format!(
                    "loc: --program-ceiling-kloc `{raw}` must be positive float"
                ));
            }
        },
        None => None,
    };

    let opts = loc::LocOptions {
        root,
        budget_path,
        crates_path,
        issues_path,
        milestone,
        slot,
        commit,
        cap_hits_path,
        ceiling_hits_path,
        deltas,
        base_root,
        program_ceiling_override_kloc,
        skip_bead_size,
    };
    match loc::run_loc(&opts) {
        Ok(rep) => {
            print_json(&json!({
                "kind": "header",
                "schema": loc::SCHEMA,
                "counting_rule": rep.counting_rule,
                "total_loc": rep.total_loc,
                "ceremony_loc": rep.ceremony_loc,
                "ceremony_share": (rep.ceremony_share * 10000.0).round() / 10000.0,
                "ceremony_cap_pct": rep.ceremony_cap_pct,
                "program_ceiling_kloc": rep.program_ceiling_kloc,
                "program_freeze": rep.program_freeze,
                "fixture_bytes": rep.fixture_bytes,
                "fixture_bytes_budget": rep.fixture_bytes_budget,
                "cap_hits_in_milestone": rep.cap_hits_in_milestone,
            }));
            for row in &rep.crate_rows {
                print_json(&row.to_json());
            }
            for hit in &rep.ceiling_hits {
                print_json(&hit.to_json());
            }
            if let Some(hit) = &rep.cap_hit_emitted {
                print_json(&hit.to_json());
            }
            for w in &rep.warnings {
                eprintln!("warning: loc: {w}");
                print_json(&json!({"kind": "warning", "rule": "loc/warn-80", "detail": w}));
            }
            for f in &rep.findings {
                eprintln!("{} [{}]: {}", f.rule, f.krate, f.detail);
                print_json(&f.to_json());
            }
            let exit = if rep.findings.is_empty() { 0 } else { 8 };
            print_json(&json!({
                "kind": "summary",
                "warnings": rep.warnings.len(),
                "findings": rep.findings.len(),
                "exit": exit,
            }));
            exit
        }
        Err((code, msg)) => {
            eprintln!("xtask: loc: {msg}");
            code
        }
    }
}
