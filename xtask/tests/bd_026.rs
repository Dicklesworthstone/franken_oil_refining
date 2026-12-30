//! BD-026: the two lanes, their budgets and their receipts. The tests run the real `scripts/gate/lane.py` and the real xtask on small jobs.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER: &str = "89abcdef0123456789abcdef0123456789abcdef";
const BUDGET: &str = "cores = 2\nmem_gb = 1\nwall_min = 5\n";
const HEAD: &str = "schema = \"forl.lanes.v1\"\ncap_core_hours = 32\n[every_commit]\nusual = [\"RG0\", \"RGR\"]\nfallback = [\"RG0\", \"RGR\"]\n";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn work(tag: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("forl-bd026-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn lane(args: &[&str]) -> Output {
    Command::new("python3")
        .arg("-B")
        .arg(root().join("scripts/gate/lane.py"))
        .args(args)
        .env("GH_TOKEN", "planted")
        .env("CARGO_REGISTRY_TOKEN", "planted")
        .output()
        .expect("python3 runs")
}

/// One job of the lane of every commit, whose command is a line of Python, and one of the night.
fn table(folder: &Path, python: &str, budget: &str) -> String {
    let job = |name: &str, lane: &str| {
        format!(
            "[[job]]\nname = \"{name}\"\nlane = \"{lane}\"\ntiers = [\"RG0\", \"RGR\"]\ncommand = [\"python3\", \"-c\", '''{python}''']\n{budget}"
        )
    };
    let file = folder.join("lanes.toml");
    let text = format!(
        "{HEAD}{}{}",
        job("small", "every-commit"),
        job("dark", "nightly")
    );
    std::fs::write(&file, text).unwrap();
    file.display().to_string()
}

fn run(job: &str, folder: &Path, lanes: &str, commit: &str, runner: &str) -> Output {
    let (folder, root) = (folder.display().to_string(), root().display().to_string());
    lane(&[
        "run",
        job,
        &folder,
        "--xtask",
        env!("CARGO_BIN_EXE_xtask"),
        "--commit",
        commit,
        "--runner",
        runner,
        "--lanes",
        lanes,
        "--root",
        &root,
    ])
}

fn last_line(file: &Path) -> Value {
    let text = std::fs::read_to_string(file).unwrap();
    serde_json::from_str(text.lines().last().unwrap()).unwrap()
}

fn says(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_job_without_a_budget_is_refused_before_it_runs() {
    let folder = work("budget");
    let mark = folder.join("ran");
    let python = format!("open(r\"{}\", \"w\")", mark.display());
    for (budget, lacks) in [
        ("", "cores, mem_gb, wall_min"),
        ("cores = 2\nmem_gb = 1\n", "wall_min"),
        ("cores = 0\nmem_gb = 1\nwall_min = 5\n", "cores"),
        ("cores = 2\nmem_gb = -1\nwall_min = 5\n", "mem_gb"),
    ] {
        let lanes = table(&folder, &python, budget);
        let out = run("small", &folder, &lanes, COMMIT, "dsr");
        assert_eq!(out.status.code(), Some(2), "{}", says(&out));
        assert!(
            says(&out).contains("919 job_budget_undeclared") && says(&out).contains(lacks),
            "{}",
            says(&out)
        );
        assert!(!mark.exists(), "the job ran without a budget");
    }
    let lanes = table(&folder, &python, BUDGET);
    let out = run("small", &folder, &lanes, COMMIT, "dsr");
    assert_eq!(out.status.code(), Some(0), "{}", says(&out));
    assert!(mark.exists());
}

#[test]
fn each_run_leaves_a_receipt_and_what_it_used() {
    let folder = work("receipt");
    let lanes = table(
        &folder,
        "print(\"tests: 0 findings in 1.2 s\"); sum(range(30000000))",
        BUDGET,
    );
    let out = run("small", &folder, &lanes, COMMIT, "dsr");
    assert_eq!(out.status.code(), Some(0), "{}", says(&out));
    let checked = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["receipt", "validate"])
        .arg(folder.join("receipts.jsonl"))
        .output()
        .unwrap();
    assert_eq!(checked.status.code(), Some(0), "{}", says(&checked));
    let receipt = last_line(&folder.join("receipts.jsonl"));
    assert_eq!(receipt["schema"], "forl.receipt.v1");
    assert_eq!(receipt["run"]["source_commit"], COMMIT);
    assert_eq!(receipt["run"]["result"]["status"], "pass");
    assert_eq!(receipt["run"]["job_budget"]["cores"], 2);
    let used = last_line(&folder.join("runs.jsonl"));
    for key in ["wall_s", "cores_used", "largest_process_gb"] {
        assert!(used[key].as_f64().unwrap() > 0.0, "{key}: {used}");
    }
    assert!(used["core_hours"].as_f64().is_some());
    for file in used["artifacts"].as_object().unwrap().values() {
        assert!(folder.join(file.as_str().unwrap()).exists(), "{file}");
    }
    let verdict = std::fs::read_to_string(folder.join("small.verdict.json")).unwrap();
    assert!(
        verdict.contains("\"tests\": \"0 findings\"") && !verdict.contains("1.2"),
        "{verdict}"
    );
}

#[test]
fn an_unfinished_job_is_never_called_passed() {
    let folder = work("open");
    // `{` and `}` are doubled, because the runner fills in names between them.
    let lanes = table(
        &folder,
        "print(\"{{\\\"verdict\\\":\\\"open\\\"}}\")",
        BUDGET,
    );
    let out = run("small", &folder, &lanes, COMMIT, "dsr");
    assert_eq!(out.status.code(), Some(0), "{}", says(&out));
    assert!(!folder.join("receipts.jsonl").exists());
    let used = last_line(&folder.join("runs.jsonl"));
    assert_eq!(
        (&used["open"], &used["receipt"]),
        (&true.into(), &false.into())
    );
}

#[test]
fn a_red_job_stays_red_and_its_receipt_says_so() {
    let folder = work("red");
    let lanes = table(&folder, "raise SystemExit(8)", BUDGET);
    let out = run("small", &folder, &lanes, COMMIT, "dsr");
    assert_eq!(out.status.code(), Some(8), "{}", says(&out));
    assert_eq!(
        last_line(&folder.join("receipts.jsonl"))["run"]["result"]["status"],
        "fail"
    );
}

#[test]
fn two_runners_claim_the_same_and_another_result_is_another_claim() {
    let (one, two, red, moved) = (work("one"), work("two"), work("three"), work("four"));
    let lanes = table(
        &one,
        "import os; raise SystemExit(int(os.environ.get(\"PLANTED\", \"0\")))",
        BUDGET,
    );
    for (folder, commit, runner) in [
        (&one, COMMIT, "dsr"),
        (&two, COMMIT, "a person at a terminal"),
        (&moved, OTHER, "dsr"),
    ] {
        let out = run("small", folder, &lanes, commit, runner);
        assert_eq!(out.status.code(), Some(0), "{}", says(&out));
    }
    let other = table(&red, "raise SystemExit(1)", BUDGET);
    assert_eq!(
        run("small", &red, &other, COMMIT, "dsr").status.code(),
        Some(1)
    );
    let same = |a: &Path, b: &Path| {
        let files = [a, b].map(|folder| folder.join("receipts.jsonl").display().to_string());
        let out = lane(&["same", &files[0], &files[1]]);
        (
            out.status.code(),
            serde_json::from_slice::<Value>(&out.stdout).unwrap(),
        )
    };
    assert_eq!(same(&one, &two).0, Some(0));
    let (code, said) = same(&one, &moved);
    assert_eq!(
        (code, said["differs_in"].to_string()),
        (Some(8), "[\"source_commit\"]".to_owned())
    );
    let (code, said) = same(&one, &red);
    assert_eq!(code, Some(8));
    assert!(
        said["differs_in"].to_string().contains("\"result\""),
        "{said}"
    );
}

#[test]
fn a_night_is_summed_over_its_hosts_and_an_excess_is_written_down_but_fires_nothing_yet() {
    let folder = work("night");
    let row = |night: &str, lane: &str, host: &str, hours: f64| {
        serde_json::json!({"night": night, "lane": lane, "job": "dark", "host": host, "core_hours": hours, "wall_s": 60.0,
                           "largest_process_gb": 1.0, "exit": 0})
        .to_string()
    };
    let record = |name: &str, rows: &[String]| {
        let file = folder.join(name);
        std::fs::write(&file, rows.join("\n")).unwrap();
        let out = lane(&["night", &file.display().to_string()]);
        (
            out.status.code(),
            serde_json::from_slice::<Value>(&out.stdout).unwrap(),
        )
    };
    let push = row("2026-12-29", "every-commit", "x86_64-linux", 90.0);
    let (code, none) = record("none.jsonl", std::slice::from_ref(&push));
    assert_eq!((code, &none["state"]), (Some(0), &Value::from("Pending")));
    let under = [
        row("2026-12-29", "nightly", "x86_64-linux", 18.0),
        row("2026-12-29", "nightly", "arm64-darwin", 14.0),
        push,
    ];
    let (code, fine) = record("under.jsonl", &under);
    assert_eq!((code, &fine["state"]), (Some(0), &Value::from("NotFired")));
    assert_eq!(fine["nights"][0]["core_hours"], 32.0);
    let mut over = under.to_vec();
    over.push(row("2026-12-29", "nightly", "arm64-darwin", 0.5));
    let (code, much) = record("over.jsonl", &over);
    assert_eq!((code, &much["state"]), (Some(8), &Value::from("NotFired")));
    assert_eq!(much["over_the_cap"][0], "2026-12-29");
}

#[test]
fn the_two_tiers_never_leave_the_lane_of_every_commit() {
    let folder = work("tiers");
    let lanes = table(&folder, "pass", BUDGET);
    let text = std::fs::read_to_string(&lanes).unwrap();
    assert_eq!(
        lane(&["check", "--lanes", &lanes]).status.code(),
        Some(0),
        "the table as it is"
    );
    for (from, to) in [
        ("usual = [\"RG0\", \"RGR\"]", "usual = [\"RG0\"]"),
        ("fallback = [\"RG0\", \"RGR\"]", "fallback = [\"RGR\"]"),
        ("lane = \"every-commit\"", "lane = \"nightly\""),
    ] {
        assert!(text.contains(from));
        std::fs::write(&lanes, text.replacen(from, to, 1)).unwrap();
        let out = lane(&["check", "--lanes", &lanes]);
        assert_eq!(out.status.code(), Some(2), "{to}: {}", says(&out));
    }
}

#[test]
fn a_job_never_sees_a_credential_that_could_publish() {
    let folder = work("tokens");
    let python = "import os; raise SystemExit(3 if {\"GH_TOKEN\", \"CARGO_REGISTRY_TOKEN\"} & os.environ.keys() else 0)";
    // `{` and `}` are doubled, because the runner fills in names between them.
    let lanes = table(
        &folder,
        &python.replace('{', "{{").replace('}', "}}"),
        BUDGET,
    );
    let out = run("small", &folder, &lanes, COMMIT, "dsr");
    assert_eq!(out.status.code(), Some(0), "{}", says(&out));
}

#[test]
fn the_live_table_holds_the_owners_cap_and_agents_md_names_the_orchestrator() {
    assert_eq!(lane(&["check"]).status.code(), Some(0));
    let text = std::fs::read_to_string(root().join("scripts/gate/lanes.toml")).unwrap();
    assert!(text.contains("\ncap_core_hours = 32\n"));
    let agents = std::fs::read_to_string(root().join("AGENTS.md")).unwrap();
    assert!(agents.contains("the one named orchestrator is `dsr`"));
}
