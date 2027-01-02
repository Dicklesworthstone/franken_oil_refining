//! The time in a receipt, the exit of many lints together, and what each command is given. These tests stand inside `xtask/src/roster.rs`, whose helpers they need.

use super::*;

#[test]
fn utc_formats() {
    assert_eq!(utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(utc(1_796_083_200), "2026-12-01T00:00:00Z");
    assert_eq!(utc(1_796_083_200 + 86_399), "2026-12-01T23:59:59Z");
}

#[test]
fn aggregate_follows_rule_4() {
    assert_eq!(aggregate(&[8, 5]), 5);
    assert_eq!(aggregate(&[8]), 8);
    assert_eq!(aggregate(&[0, 0]), 0);
    assert_eq!(aggregate(&[2, 6]), 2);
    assert_eq!(aggregate(&[6, 8]), 6);
    assert_eq!(aggregate(&[]), 0);
    assert_eq!(aggregate(&[0, 101]), 2);
    assert_eq!(aggregate(&[-1]), 2);
}

#[test]
fn feeds_parse() {
    let l1 = ROSTER.iter().find(|r| r.id == "L-1").unwrap();
    assert!(l1.feeds_gate("G-WS-01"));
    let cr = ROSTER.iter().find(|r| r.id == "close reasons").unwrap();
    assert!(!cr.feeds_gate("G-WS-01"));
    assert!(cr.feeds_gate("G-VV-RGR-08"));
    let reg = ROSTER.iter().find(|r| r.id == "registries").unwrap();
    assert_eq!(reg.owner, "BD-032");
    assert!(
        !reg.feeds_gate("G-WS-01"),
        "§60.5 does not list the registry lint"
    );
}

#[test]
fn only_args_restrict_a_shared_command_to_the_selected_rows() {
    let row = |id: &str| ROSTER.iter().find(|r| r.id == id).unwrap();
    let (l6, ret) = (row("L-6"), row("INV-RET-01"));
    assert_eq!(only_args(&["check-claims"], &[l6]), ["--only", "L-6"]);
    assert_eq!(
        only_args(&["check-claims"], &[ret]),
        ["--only", "INV-RET-01"]
    );
    assert!(only_args(&["check-claims"], &[l6, ret]).is_empty());
    let deps: Vec<&Row> = ROSTER
        .iter()
        .filter(|r| r.argv == Some(&["lint", "deps"][..]))
        .collect();
    assert!(deps.len() > 1, "lint deps serves several rows");
    assert!(only_args(&["lint", "deps"], &deps).is_empty());
    assert_eq!(
        only_args(&["lint", "deps"], &deps[..1]),
        ["--only", deps[0].claims[0]]
    );
    let cd: Vec<&Row> = ROSTER
        .iter()
        .filter(|r| r.argv == Some(&["check-deps"][..]))
        .collect();
    assert!(
        only_args(&["check-deps"], &cd[..1]).is_empty(),
        "check-deps takes no --only"
    );
}

#[test]
fn extra_args_per_command() {
    let dir = Path::new("inputs/planning");
    let issues = Path::new("inputs/issues.jsonl");
    assert_eq!(
        extra_args(&["lint", "milestone"], Some(dir), issues),
        ["--build"]
    );
    assert_eq!(
        extra_args(&["lint", "registries"], Some(dir), issues),
        ["--inputs", "inputs/planning"]
    );
    assert!(extra_args(&["lint", "registries"], None, issues).is_empty());
    assert!(extra_args(&["lint", "deps"], Some(dir), issues).is_empty());
    for argv in [["lint", "close-reasons"], ["lint", "wip"]] {
        assert_eq!(
            extra_args(&argv, None, issues),
            ["--issues", "inputs/issues.jsonl"],
            "{argv:?} reads the tracker export lint all was given"
        );
    }
}
