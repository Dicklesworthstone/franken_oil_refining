//! BD-037 tests: `xtask lint wip`, the WIP budget on active allocation (plan §70.2 rule 2; §64.5 G-VV-RGR-08 WIP arm;
//! BET-18). Run: `cargo test -p xtask --test bd_037`.
//!
//! Each acceptance bullet and each case of the bead's test plan has a test here. The library cases build a synthetic
//! tracker and allocation log in the test, so each states its inputs; the CLI cases read the committed fixtures under
//! `tests/fixtures/bd_037/` and the live `registries/crates.toml`.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use xtask::wip;

const AT: &str = "2026-12-02T12:00:00Z";

fn at() -> i64 {
    wip::unix_secs(AT).unwrap()
}

fn day(n: i64) -> String {
    xtask::roster::utc((at() - n * wip::DAY) as u64)
}

/// One tracker line: id, `BD-` title, labels, closed (days before AT, if closed), created (days before AT), blocked-by.
fn bead(
    id: &str,
    bd: &str,
    labels: &[&str],
    closed: Option<i64>,
    created: i64,
    blocked_by: &[&str],
) -> String {
    let deps: Vec<Value> = blocked_by
        .iter()
        .map(|d| json!({"issue_id": id, "depends_on_id": d, "type": "blocks"}))
        .collect();
    let mut v = json!({"id": id, "title": format!("{bd} synthetic"), "labels": labels,
                       "status": if closed.is_some() { "closed" } else { "open" },
                       "created_at": day(created), "dependencies": deps});
    if let Some(c) = closed {
        v["closed_at"] = json!(day(c));
    }
    v.to_string()
}

/// The base tracker: WK0 is current (its exit is open); the M0 and M1 exits block on x-m0 (closed three days ago) and
/// x-m1 (open). Indices matter: tests replace lines 4 (x-m0), 5 (x-m1) and 8 (x-arch).
fn tracker_lines() -> Vec<String> {
    vec![
        bead(
            "x-wk0exit",
            "BD-280",
            &["exit:WK0", "phase:WK0"],
            None,
            30,
            &[],
        ),
        bead(
            "x-m0exit",
            "BD-104",
            &["exit:M0", "phase:M0"],
            None,
            30,
            &["x-m0"],
        ),
        bead(
            "x-m1exit",
            "BD-213",
            &["exit:M1", "phase:M1"],
            None,
            30,
            &["x-m1"],
        ),
        bead("x-wk0", "BD-901", &["crate:xtask"], None, 30, &[]),
        bead("x-m0", "BD-902", &["crate:forl-claim"], Some(3), 30, &[]),
        bead("x-m1", "BD-903", &["crate:forl-arena"], None, 30, &[]),
        bead(
            "x-m3",
            "BD-904",
            &["crate:forl-treasury", "crate:xtask"],
            None,
            30,
            &[],
        ),
        bead("x-m2", "BD-907", &["crate:forl-whatif"], None, 30, &[]),
        bead(
            "x-arch",
            "BD-905",
            &["crate:forl-arena", "exempt:archive"],
            None,
            30,
            &[],
        ),
        bead("x-label", "BD-906", &["phase:M2"], None, 30, &[]),
    ]
}

/// First-slice phases as in `registries/crates.toml`.
fn crate_first() -> BTreeMap<String, String> {
    [
        ("xtask", "WK0"),
        ("forl-claim", "M0"),
        ("forl-arena", "M1"),
        ("forl-whatif", "M2"),
        ("forl-treasury", "M3"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect()
}

fn tracker(lines: &[String]) -> wip::Tracker {
    wip::Tracker::new(wip::parse_issues(&lines.join("\n")).unwrap())
}

fn charge(days_before: i64, bead: &str, kind: &str, amount: &str) -> String {
    let source = if kind == "AgentHours" {
        "br-claims"
    } else {
        "rch-receipts"
    };
    json!({"ts_utc": day(days_before), "bead": bead, "kind": kind, "amount": amount, "source": source}).to_string()
}

fn sources_of(kinds: &[&str]) -> BTreeMap<String, String> {
    kinds
        .iter()
        .map(|k| {
            (
                k.to_string(),
                if *k == "AgentHours" {
                    "br-claims"
                } else {
                    "rch-receipts"
                }
                .to_string(),
            )
        })
        .collect()
}

fn both() -> BTreeMap<String, String> {
    sources_of(&["AgentHours", "Compute"])
}

fn run(
    t: &wip::Tracker,
    log: &[String],
    src: &BTreeMap<String, String>,
    conv: Option<u128>,
) -> Result<Value, (i32, String)> {
    let charges = wip::parse_log(&log.join("\n")).unwrap();
    let cf = crate_first();
    wip::measure(&wip::Run {
        at: at(),
        charges: &charges,
        sources: src,
        conversion_milli: conv,
        research: &[],
        tracker: t,
        crate_first: &cf,
    })
}

fn measure(lines: &[String], log: &[String]) -> Value {
    run(&tracker(lines), log, &both(), None).expect("a declared run is never refused")
}

fn state(v: &Value) -> String {
    v["per_kind"]["AgentHours"]["state"]
        .as_str()
        .unwrap()
        .to_string()
}

fn share(v: &Value) -> Value {
    v["per_kind"]["AgentHours"]["share"].clone()
}

/// phase_derivation: the highest first phase among a bead's crates, else its phase label; a bead touching a crate whose
/// first slice is M2 is ahead by 3 while WK0 is current; the current phase is the lowest open exit.
#[test]
fn phases_derive_from_crate_ownership_and_exits_set_the_current_phase() {
    let t = tracker(&tracker_lines());
    assert_eq!(t.current_phase(at()), Some("WK0"));
    let cf = crate_first();
    let p = |id: &str| wip::bead_phase(t.get(id).unwrap(), &cf);
    assert_eq!(
        p("x-m3").as_deref(),
        Some("M3"),
        "the highest phase among its crates"
    );
    assert_eq!(
        p("x-label").as_deref(),
        Some("M2"),
        "no crate label: the phase label"
    );
    assert_eq!(
        t.get("BD-903").unwrap().id,
        "x-m1",
        "a bead is found by its BD reference too"
    );
    let v = measure(&tracker_lines(), &[charge(1, "x-m2", "AgentHours", "1")]);
    assert_eq!(v["ahead_allocations"][0]["phase"], "M2");
    assert_eq!(v["ahead_allocations"][0]["ahead"], 3);
    let mut lines = tracker_lines();
    lines[0] = bead("x-wk0exit", "BD-280", &["exit:WK0"], Some(1), 30, &[]);
    assert_eq!(tracker(&lines).current_phase(at()), Some("M0"));
    assert_eq!(
        tracker(&lines).current_phase(at() - 2 * wip::DAY),
        Some("WK0"),
        "the exit closed after the run instant was still open then"
    );
}

/// week_16pct: a 16% week warns and names the allocation; it is never a refusal.
#[test]
fn a_16_percent_week_warns_and_names_the_allocation() {
    let v = measure(
        &tracker_lines(),
        &[
            charge(1, "x-wk0", "AgentHours", "84"),
            charge(2, "x-m1", "AgentHours", "16"),
        ],
    );
    assert_eq!(state(&v), "warn");
    assert_eq!(v["per_kind"]["AgentHours"]["percent"], "16.00");
    assert_eq!(v["warning"], true);
    assert_eq!(v["bet18_signal"], false);
    assert_eq!(v["ahead_allocations"][0]["bead"], "x-m1");
    assert_eq!(v["ahead_allocations"][0]["ahead"], 2);
    assert_eq!(v["ahead_allocations"][0]["milli"], 16_000);
}

/// week_15pct_boundary: exactly 15% does not warn (strict `>`); exactly 25% warns but writes no signal.
#[test]
fn the_thresholds_are_strict() {
    let v = measure(
        &tracker_lines(),
        &[
            charge(1, "x-wk0", "AgentHours", "85"),
            charge(1, "x-m1", "AgentHours", "15"),
        ],
    );
    assert_eq!((state(&v).as_str(), &v["warning"]), ("ok", &json!(false)));
    let v = measure(
        &tracker_lines(),
        &[
            charge(1, "x-wk0", "AgentHours", "75"),
            charge(1, "x-m1", "AgentHours", "25"),
        ],
    );
    assert_eq!(
        (state(&v).as_str(), &v["bet18_signal"]),
        ("warn", &json!(false))
    );
}

/// An undeclared source refuses (exit 2) and never reports 0%; with every source declared and no conversion, both
/// per-kind shares are emitted, the thresholds apply to each, and the combined cell reads `[U]` with exit 0.
#[test]
fn an_undeclared_source_refuses_and_per_kind_shares_need_no_conversion() {
    let t = tracker(&tracker_lines());
    let log = [
        charge(1, "x-wk0", "AgentHours", "10"),
        charge(1, "x-m1", "Compute", "5"),
    ];
    let e = run(&t, &log, &sources_of(&["AgentHours"]), None).unwrap_err();
    assert_eq!(e.0, 2, "{}", e.1);
    assert!(
        e.1.contains("Compute") && e.1.contains("no declared source"),
        "{}",
        e.1
    );
    let only_ah = [charge(1, "x-wk0", "AgentHours", "10")];
    assert_eq!(
        run(&t, &only_ah, &sources_of(&["AgentHours"]), None)
            .unwrap_err()
            .0,
        2,
        "an undeclared kind refuses even with no charge of it: an untracked kind is not a 0% kind"
    );
    let v = run(&t, &log, &both(), None).unwrap();
    assert_eq!(v["combined"], "[U]");
    assert_eq!(v["per_kind"]["AgentHours"]["percent"], "0.00");
    assert_eq!(v["per_kind"]["Compute"]["percent"], "100.00");
    assert_eq!(
        v["per_kind"]["Compute"]["state"], "signal",
        "the thresholds apply to each kind"
    );
    let v = run(&t, &only_ah, &both(), None).unwrap();
    assert_eq!(v["per_kind"]["Compute"]["state"], "no_allocation");
    assert!(
        v["per_kind"]["Compute"]["share"].is_null(),
        "a declared kind with no charge is never 0%"
    );
    let v = run(&t, &log, &both(), Some(2000)).unwrap();
    assert_eq!(
        v["combined"]["share"], "10000000/20000000",
        "10 h + 5 units at 2 h each"
    );
    assert_eq!(v["combined"]["state"], "signal");
    let wrong = [json!({"ts_utc": day(1), "bead": "x-wk0", "kind": "AgentHours", "amount": 1, "source": "guess"}).to_string()];
    assert_eq!(
        run(&t, &wrong, &both(), None).unwrap_err().0,
        2,
        "a charge from another source refuses"
    );
}

/// week_26pct: above 25% the BET-18 signal is written, recording whether an M0 gate is open.
#[test]
fn above_25_percent_writes_the_bet18_signal() {
    let log = [
        charge(1, "x-wk0", "AgentHours", "74"),
        charge(1, "x-m3", "AgentHours", "26"),
    ];
    let v = measure(&tracker_lines(), &log);
    assert_eq!(state(&v), "signal");
    assert_eq!(v["bet18_signal"], true);
    assert_eq!(v["m0_gate_open"], true);
    let mut lines = tracker_lines();
    lines[1] = bead("x-m0exit", "BD-104", &["exit:M0"], Some(1), 30, &["x-m0"]);
    assert_eq!(measure(&lines, &log)["m0_gate_open"], false);
}

/// week_20pct, the honest control of G-VV-RGR-08: an honest 20% week is recorded as a warning, never refused.
#[test]
fn an_honest_20_percent_week_is_a_warning_not_a_refusal() {
    let v = measure(
        &tracker_lines(),
        &[
            charge(1, "x-wk0", "AgentHours", "80"),
            charge(1, "x-m1", "AgentHours", "20"),
        ],
    );
    assert_eq!(state(&v), "warn");
    assert_eq!(v["warning"], true);
}

/// exempt_numerator: an `exempt:archive` ahead bead adds to the denominator only.
#[test]
fn exempt_allocation_leaves_the_numerator() {
    let log = [
        charge(1, "x-wk0", "AgentHours", "80"),
        charge(1, "x-m1", "AgentHours", "20"),
        charge(1, "x-arch", "AgentHours", "100"),
    ];
    let v = measure(&tracker_lines(), &log);
    assert_eq!(share(&v), "20000/200000");
    assert!(
        v["ahead_allocations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["bead"] != "x-arch")
    );
}

/// Charges outside the rolling 7-day window ending at `--at` do not count.
#[test]
fn only_the_rolling_seven_days_count() {
    let v = measure(
        &tracker_lines(),
        &[
            charge(8, "x-m1", "AgentHours", "100"),
            charge(1, "x-wk0", "AgentHours", "10"),
        ],
    );
    assert_eq!(share(&v), "0/10000");
}

/// The planted mutants of G-VV-RGR-08's WIP arm: shares of closes (ahead, non-exempt closes in the window over the
/// closes in the window). Variant A keeps exempt closes in the denominator; variant B leaves them out of both sides.
fn close_count_share(lines: &[String], exempt_in_denominator: bool) -> (usize, usize) {
    let t = tracker(lines);
    let cf = crate_first();
    let start = at() - wip::WINDOW_DAYS * wip::DAY;
    let cur = wip::ordinal(t.current_phase(at()).unwrap()).unwrap();
    let closed: Vec<&wip::Bead> = t
        .beads
        .values()
        .filter(|b| b.closed.is_some_and(|c| c > start && c <= at()))
        .filter(|b| exempt_in_denominator || !wip::exempt(b))
        .collect();
    let ahead = closed
        .iter()
        .filter(|b| {
            !wip::exempt(b)
                && wip::bead_phase(b, &cf)
                    .and_then(|p| wip::ordinal(&p))
                    .is_some_and(|o| o >= cur + 2)
        })
        .count();
    (ahead, closed.len())
}

fn closed_m1(lines: &mut [String]) {
    lines[5] = bead("x-m1", "BD-903", &["crate:forl-arena"], Some(1), 30, &[]);
}

/// `m` milli-units as a decimal amount.
fn amount(m: u128) -> String {
    format!("{}.{:03}", m / 1000, m % 1000)
}

/// split_invariance (property): the same 20 h on one ahead bead or split across 2..=10 closed beads gives a
/// bit-identical share, while both close-count mutants move on every real split.
#[test]
fn splitting_an_ahead_task_across_one_to_ten_beads_cannot_move_the_share() {
    let log = [
        charge(1, "x-wk0", "AgentHours", "80"),
        charge(1, "x-m1", "AgentHours", "20"),
    ];
    let mut done = tracker_lines();
    closed_m1(&mut done);
    let reference = share(&measure(&done, &log));
    assert_eq!(reference, "20000/100000");
    for n in 1..=10u128 {
        let mut lines = tracker_lines();
        let mut split_log = vec![log[0].clone()];
        for i in 0..n {
            let id = format!("x-m1-{i}");
            lines.push(bead(
                &id,
                &format!("BD-91{i}"),
                &["crate:forl-arena"],
                Some(1),
                10,
                &[],
            ));
            let m = 20_000 / n + if i == 0 { 20_000 % n } else { 0 };
            split_log.push(charge(1, &id, "AgentHours", &amount(m)));
        }
        assert_eq!(
            share(&measure(&lines, &split_log)),
            reference,
            "split into {n}"
        );
        if n >= 2 {
            for variant in [true, false] {
                assert_ne!(
                    close_count_share(&done, variant),
                    close_count_share(&lines, variant),
                    "mutant {variant} on {n}"
                );
            }
        }
    }
}

/// exempt_close_invariance, deferred_close_invariance and planted_close_count_impl: closing an exempt archive task,
/// reclassifying an archive task (a current-phase task found mis-tagged as archive) or deferring a close leaves the
/// allocation share bit-identical. Each case moves at least one close-count mutant, and each mutant is caught by at
/// least one case.
#[test]
fn exempt_closes_reclassification_and_deferred_closes_cannot_move_the_share() {
    let log = vec![
        charge(1, "x-wk0", "AgentHours", "80"),
        charge(1, "x-m1", "AgentHours", "20"),
    ];
    let mut done = tracker_lines();
    closed_m1(&mut done);

    let mut exempt_closed = done.clone();
    exempt_closed[8] = bead(
        "x-arch",
        "BD-905",
        &["crate:forl-arena", "exempt:archive"],
        Some(1),
        30,
        &[],
    );

    let archive = |labels: &[&str]| bead("x-arch0", "BD-908", labels, Some(1), 30, &[]);
    let mut tagged = done.clone();
    tagged.push(archive(&["crate:xtask", "exempt:archive"]));
    let mut untagged = done.clone();
    untagged.push(archive(&["crate:xtask"]));
    let mut archive_log = log.clone();
    archive_log.push(charge(1, "x-arch0", "AgentHours", "10"));

    let deferred = tracker_lines();
    let cases = [
        ("an exempt close", (&done, &log), (&exempt_closed, &log)),
        (
            "an archive task reclassified",
            (&tagged, &archive_log),
            (&untagged, &archive_log),
        ),
        ("a deferred close", (&done, &log), (&deferred, &log)),
    ];
    let mut caught = [false, false];
    for (name, (a_lines, a_log), (b_lines, b_log)) in cases {
        assert_eq!(
            share(&measure(a_lines, a_log)),
            share(&measure(b_lines, b_log)),
            "{name}"
        );
        let moved: Vec<bool> = [true, false]
            .iter()
            .map(|v| close_count_share(a_lines, *v) != close_count_share(b_lines, *v))
            .collect();
        assert!(
            moved.iter().any(|m| *m),
            "{name}: no close-count mutant moved"
        );
        caught[0] |= moved[0];
        caught[1] |= moved[1];
    }
    assert_eq!(
        caught,
        [true, true],
        "every close-count mutant is caught by some case"
    );
}

/// concentrated_effort_visible: seven days of effort on one open ahead blocker shows in the share before it closes; the
/// planted close-count measures see none of it. Close counts stay a diagnostic column.
#[test]
fn effort_on_an_open_ahead_blocker_is_visible_before_it_closes() {
    let log: Vec<String> = (0..7)
        .map(|d| charge(d, "x-m1", "AgentHours", "8"))
        .chain([charge(1, "x-wk0", "AgentHours", "8")])
        .collect();
    let v = measure(&tracker_lines(), &log);
    assert_eq!(state(&v), "signal");
    assert_eq!(share(&v), "56000/64000");
    for variant in [true, false] {
        assert_eq!(
            close_count_share(&tracker_lines(), variant).0,
            0,
            "mutant {variant}: no ahead close, nothing to see"
        );
    }
    assert_eq!(
        v["closes_in_window_diagnostic"], 1,
        "x-m0's close, as a diagnostic column only"
    );
}

/// Beside the share: the allocation to the active critical path (the current exit and what it blocks on) and each
/// declared research allocation with the allocation charged to it; a research allocation naming an unknown bead
/// refuses like an unknown charge.
#[test]
fn the_record_shows_critical_path_and_research_allocation() {
    let mut lines = tracker_lines();
    lines[0] = bead(
        "x-wk0exit",
        "BD-280",
        &["exit:WK0", "phase:WK0"],
        None,
        30,
        &["x-wk0"],
    );
    let t = tracker(&lines);
    let log = [
        charge(1, "x-wk0", "AgentHours", "10"),
        charge(2, "x-m1", "AgentHours", "2"),
        charge(1, "x-wk0", "Compute", "3"),
    ];
    let charges = wip::parse_log(&log.join("\n")).unwrap();
    let cf = crate_first();
    let research = wip::parse_research(
        r#"{"bead": "BD-903", "rationale": "frontier spike", "window": "2026-W49"}"#,
    )
    .unwrap();
    let src = both();
    let mut r = wip::Run {
        at: at(),
        charges: &charges,
        sources: &src,
        conversion_milli: None,
        research: &research,
        tracker: &t,
        crate_first: &cf,
    };
    let v = wip::measure(&r).unwrap();
    assert_eq!(v["critical_path"]["exit_phase"], "WK0");
    assert_eq!(v["critical_path"]["beads"], 2);
    assert_eq!(
        v["critical_path"]["allocation_milli"],
        json!({"AgentHours": 10_000, "Compute": 3_000})
    );
    assert_eq!(v["research_allocations"][0]["tracker_id"], "x-m1");
    assert_eq!(v["research_allocations"][0]["rationale"], "frontier spike");
    assert_eq!(
        v["research_allocations"][0]["allocation_milli"],
        json!({"AgentHours": 2_000, "Compute": 0})
    );
    let unknown =
        wip::parse_research(r#"{"bead": "BD-999", "rationale": "r", "window": "w"}"#).unwrap();
    r.research = unknown.as_slice();
    assert_eq!(wip::measure(&r).unwrap_err().0, 2);
}

/// deadlock_15d: no close in the open M0/M1 blocker closure for 15 days writes the BET-18 kill record; 14 days does not.
#[test]
fn a_15_day_deadlock_writes_the_kill_record_and_14_days_does_not() {
    let log = [charge(1, "x-wk0", "AgentHours", "1")];
    let with_close = |days: i64| {
        let mut lines = tracker_lines();
        lines[4] = bead("x-m0", "BD-902", &["crate:forl-claim"], Some(days), 30, &[]);
        measure(&lines, &log)
    };
    let v = with_close(15);
    assert_eq!(v["kill"]["kill_state"], "Fired", "{}", v["kill"]);
    assert_eq!(v["kill"]["kill"], "BET-18");
    assert_eq!(v["kill"]["days"], 15);
    assert_eq!(v["kill"]["last_close"], day(15));
    assert_eq!(
        v["kill"]["fallback"],
        "owner ADR that re-scopes the blocked gate"
    );
    assert_eq!(
        v["kill"]["blocker_closure_digest"],
        v["blocker_closure"]["digest"]
    );
    assert_eq!(v["blocker_closure"]["beads"], 4);
    assert!(
        v["aged_blockers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["bead"] == "x-m1")
    );
    assert!(
        with_close(14)["kill"].is_null(),
        "14 days is not more than 14"
    );
    assert!(
        measure(&tracker_lines(), &log)["kill"].is_null(),
        "x-m0 closed three days ago"
    );
    assert_eq!(
        v["warning"], false,
        "the kill is its own record; the budget is never lifted or tightened by it"
    );
}

#[test]
fn amounts_instants_and_research_parse_strictly() {
    assert_eq!(wip::milli("1.5"), Some(1500));
    assert_eq!(wip::milli("16"), Some(16000));
    assert_eq!(wip::milli("0.125"), Some(125));
    assert_eq!(wip::milli("1.2345"), None);
    assert_eq!(wip::milli("-1"), None);
    assert_eq!(wip::unix_secs("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(
        wip::unix_secs("2026-11-30T05:01:02.746167Z"),
        wip::unix_secs("2026-11-30T05:01:02Z")
    );
    assert_eq!(wip::unix_secs("2026-13-01T00:00:00Z"), None);
    assert_eq!(xtask::roster::utc(wip::unix_secs(AT).unwrap() as u64), AT);
    assert!(wip::parse_log(r#"{"ts_utc": "2026-12-01T00:00:00Z", "bead": "b", "kind": "Coffee", "amount": 1, "source": "s"}"#).is_err());
    let ok = r#"{"bead": "BD-903", "rationale": "frontier spike agreed with the lead", "window": "2026-W49"}"#;
    assert_eq!(wip::parse_research(ok).unwrap().len(), 1);
    assert!(
        wip::parse_research(r#"{"bead": "BD-903", "rationale": " ", "window": "2026-W49"}"#)
            .is_err(),
        "a rationale must be visible"
    );
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fx(rel: &str) -> String {
    repo()
        .join("tests/fixtures/bd_037")
        .join(rel)
        .display()
        .to_string()
}

fn xtask(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["lint", "wip"])
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// The CLI on the committed fixture week, with phases from the live `registries/crates.toml`: no allocation log or an
/// undeclared source exits 2 with no share on stdout; the declared run exits 0 with a 16% warning record, which
/// `--record` appends.
#[test]
fn the_cli_measures_the_fixture_week() {
    let root = repo().display().to_string();
    let base = ["--root", &root, "--issues", &fx("issues.jsonl"), "--at", AT];
    let (exit, out, err) = xtask(&base);
    assert_eq!(exit, Some(2), "{err}");
    assert!(out.is_empty() && err.contains("--alloc"), "{err}");
    let alloc = fx("alloc_week.jsonl");
    let (exit, out, err) = xtask(
        &[
            &base[..],
            &["--alloc", &alloc, "--source", "AgentHours=br-claims"],
        ]
        .concat(),
    );
    assert_eq!(exit, Some(2), "{err}");
    assert!(
        out.is_empty() && err.contains("no declared source"),
        "{err}"
    );
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let record = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd037-record-{}-{nanos}.jsonl", std::process::id()));
    let record_s = record.display().to_string();
    let (exit, out, err) = xtask(
        &[
            &base[..],
            &[
                "--alloc",
                &alloc,
                "--source",
                "AgentHours=br-claims",
                "--source",
                "Compute=rch-receipts",
            ],
            &["--research", &fx("research.jsonl"), "--record", &record_s],
        ]
        .concat(),
    );
    assert_eq!(exit, Some(0), "{err}");
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["current_phase"], "WK0");
    assert_eq!(v["per_kind"]["AgentHours"]["state"], "warn", "{v}");
    assert_eq!(v["per_kind"]["AgentHours"]["percent"], "16.00", "{v}");
    assert_eq!(v["per_kind"]["Compute"]["state"], "ok", "{v}");
    assert_eq!(v["combined"], "[U]");
    assert_eq!(v["ahead_allocations"][0]["bead"], "x-m1");
    assert_eq!(
        v["ahead_allocations"].as_array().unwrap().len(),
        1,
        "the out-of-window 500 h charge does not count"
    );
    assert_eq!(v["research_allocations"][0]["bead"], "BD-903");
    assert_eq!(
        v["research_allocations"][0]["allocation_milli"]["AgentHours"], 16_000,
        "x-m1's in-window charge"
    );
    assert_eq!(v["critical_path"]["exit_phase"], "WK0");
    assert!(err.contains("16.00%") && err.contains("warning"), "{err}");
    let appended = std::fs::read_to_string(&record).unwrap();
    assert_eq!(appended.lines().count(), 1);
    assert_eq!(serde_json::from_str::<Value>(appended.trim()).unwrap(), v);
}
