//! RC-16: the BET-18 stall check runs from the tracker alone. `scripts/e2e/rc_16_stall_guard.sh` replays the day on which the
//! line was crossed.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use xtask::roster::utc;
use xtask::wip::{self, DAY};

const AT: i64 = 1_798_000_000;

struct Line {
    id: &'static str,
    labels: &'static [&'static str],
    /// Seconds before `AT`.
    closed: Option<i64>,
    created: i64,
    blocked_by: &'static [&'static str],
}

const EXIT: Line = Line {
    id: "exit",
    labels: &["exit:M0"],
    closed: None,
    created: 40 * DAY,
    blocked_by: &["work", "talk"],
};
const WORK: Line = Line {
    id: "work",
    labels: &["crate:forl-claim"],
    closed: None,
    created: 40 * DAY,
    blocked_by: &[],
};
const TALK: Line = Line {
    id: "talk",
    labels: &["exempt:outreach"],
    closed: None,
    created: 40 * DAY,
    blocked_by: &[],
};
/// Blocks nothing.
const ASIDE: Line = Line {
    id: "aside",
    labels: &["exempt:archive"],
    closed: Some(DAY),
    created: 40 * DAY,
    blocked_by: &[],
};

fn text(lines: &[Line]) -> String {
    let row = |line: &Line| {
        let blocked = line.blocked_by.iter();
        let deps: Vec<Value> = blocked
            .map(|on| json!({"issue_id": line.id, "depends_on_id": on, "type": "blocks"}))
            .collect();
        let mut row = json!({"id": line.id, "title": format!("BD-9 {}", line.id), "labels": line.labels,
            "status": "open", "created_at": utc((AT - line.created) as u64), "dependencies": deps});
        if let Some(ago) = line.closed {
            row["status"] = json!("closed");
            row["closed_at"] = json!(utc((AT - ago) as u64));
            row["close_reason"] = json!("record:a test:b/c blake3:12 receipt:blake3:34");
        }
        format!("{row}\n")
    };
    lines.iter().map(row).collect()
}

fn stall(lines: &[Line]) -> Value {
    stall_at(lines, AT)
}

fn stall_at(lines: &[Line], at: i64) -> Value {
    let beads = wip::parse_issues(&text(lines)).unwrap();
    wip::stall(&wip::Tracker::new(beads), at)
}

fn closed(line: Line, ago: i64) -> Line {
    Line {
        closed: Some(ago),
        ..line
    }
}

/// Fourteen days to the second are no stall, and one second more is.
#[test]
fn the_line_falls_after_fourteen_days() {
    let on_the_line = stall(&[EXIT, closed(WORK, 14 * DAY), TALK]);
    assert_eq!(
        (&on_the_line["state"], &on_the_line["days"]),
        (&json!("moving"), &json!(14))
    );
    assert_eq!(on_the_line["line_falls_at"], utc(AT as u64));
    assert!(on_the_line["kill"].is_null());

    let past = stall(&[EXIT, closed(WORK, 14 * DAY + 1), TALK]);
    assert_eq!(
        (&past["state"], &past["days"]),
        (&json!("stalled"), &json!(14))
    );
    assert_eq!(past["last_close"], utc((AT - 14 * DAY - 1) as u64));
    assert_eq!(
        (&past["kill"]["kill"], &past["kill"]["kill_state"]),
        (&json!("BET-18"), &json!("Fired"))
    );
    assert_eq!(past["closes"], json!([]));
}

/// A close after the line ends the stall from then on. Looking back at the day before it, the stall is still there.
#[test]
fn a_late_close_ends_the_stall_and_does_not_undo_it() {
    let lines = [EXIT, closed(WORK, 20 * DAY), closed(TALK, 2 * DAY)];
    assert_eq!(stall(&lines)["state"], "moving");
    let before = stall_at(&lines, AT - 3 * DAY);
    assert_eq!(
        (&before["state"], &before["days"]),
        (&json!("stalled"), &json!(17))
    );
    // The bead that closes later was open then.
    assert_eq!(before["blocker_closure"]["open"], 2);
}

/// The rule names no exemption, so an outreach bead that blocks an exit counts. One beside the closure does not.
#[test]
fn an_exempt_bead_counts_only_inside_the_closure() {
    let inside = stall(&[EXIT, closed(WORK, 30 * DAY), closed(TALK, DAY)]);
    assert_eq!(
        (&inside["state"], &inside["days"]),
        (&json!("moving"), &json!(1))
    );
    let beside = stall(&[EXIT, closed(WORK, 30 * DAY), TALK, ASIDE]);
    assert_eq!(
        (&beside["state"], &beside["days"]),
        (&json!("stalled"), &json!(30))
    );
}

/// If nothing has ever closed, the days count from the first bead. A bead that did not exist yet is not part of the past.
#[test]
fn without_a_close_the_days_count_from_the_first_bead() {
    let young = Line {
        created: 5 * DAY,
        ..TALK
    };
    let lines = [EXIT, WORK, young];
    let now = stall(&lines);
    assert_eq!(
        (&now["state"], &now["days"], &now["last_close"]),
        (&json!("stalled"), &json!(40), &Value::Null)
    );
    assert_eq!(now["blocker_closure"]["beads"], 3);
    assert_eq!(
        stall_at(&lines, AT - 6 * DAY)["blocker_closure"]["beads"],
        2
    );
}

/// Without an open bead there is no stall, and the check says that it saw nothing instead of saying that all is well.
#[test]
fn an_empty_closure_is_named() {
    for lines in [vec![], vec![WORK, ASIDE]] {
        let empty = stall(&lines);
        assert_eq!(
            (&empty["state"], &empty["blocker_closure"]["beads"]),
            (&json!("nothing_open"), &json!(0))
        );
        assert!(empty["kill"].is_null() && empty["days"].is_null());
    }
    let done = stall(&[
        closed(EXIT, 30 * DAY),
        closed(WORK, 31 * DAY),
        closed(TALK, 31 * DAY),
    ]);
    assert_eq!(
        (&done["state"], &done["kill"]),
        (&json!("nothing_open"), &Value::Null)
    );
}

/// Every close of the last fourteen days is listed with its receipt, the oldest first, so closing many at once shows.
#[test]
fn closes_are_listed_with_their_receipts() {
    let found = stall(&[EXIT, closed(WORK, 3 * DAY), closed(TALK, 9 * DAY), ASIDE]);
    let closes = found["closes"].as_array().unwrap();
    assert_eq!(
        closes
            .iter()
            .map(|close| &close["bead"])
            .collect::<Vec<_>>(),
        ["talk", "work"]
    );
    assert!(closes.iter().all(|close| close["receipt"] == "blake3:34"));
    assert_eq!(closes[1]["closed_at"], utc((AT - 3 * DAY) as u64));
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn xtask(args: &[&str]) -> (Option<i32>, String, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_xtask"));
    let done = { run }.args(["lint", "wip"]).args(args).output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (done.status.code(), text(done.stdout), text(done.stderr))
}

/// No allocation log exists in this repository. The check runs all the same, writes its record and leaves the share alone.
#[test]
fn the_command_needs_no_allocation_log() {
    let issues = root().join("tests/fixtures/bd_037/issues.jsonl");
    let issues = issues.to_str().unwrap();
    let base = ["--stall", "--issues", issues, "--at"];
    let (code, out, said) = xtask(&[&base[..], &["2027-06-01T00:00:00Z"]].concat());
    assert_eq!(code, Some(0), "{said}");
    let record: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (&record["kind"], &record["state"]),
        (&json!("wip_stall"), &json!("stalled"))
    );
    assert!(
        said.contains("BET-18 kill") && said.contains(record["last_close"].as_str().unwrap()),
        "{said}"
    );
    assert!(record.get("per_kind").is_none());

    let (code, out, _) = xtask(&[&base[..], &["2026-12-02T12:00:00Z"]].concat());
    let record: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((code, &record["state"]), (Some(0), &json!("moving")));
}

#[test]
fn bad_input_refuses() {
    let issues = root().join("tests/fixtures/bd_037/issues.jsonl");
    let issues = issues.to_str().unwrap();
    for (args, code, words) in [
        (["--issues", issues, "--at", "yesterday"], 2, "--at"),
        (
            ["--issues", issues, "--alloc", "log"],
            2,
            "takes no --alloc",
        ),
        (
            ["--issues", "no/such/file", "--at", "2026-12-02T12:00:00Z"],
            5,
            "unreadable",
        ),
        (
            ["--issues", "Cargo.toml", "--at", "2026-12-02T12:00:00Z"],
            2,
            "issues line 1",
        ),
    ] {
        let (found, out, said) = xtask(&[&["--stall"], &args[..]].concat());
        assert_eq!((found, out.as_str()), (Some(code), ""), "{args:?}: {said}");
        assert!(said.contains(words), "{args:?}: {said}");
    }
}
