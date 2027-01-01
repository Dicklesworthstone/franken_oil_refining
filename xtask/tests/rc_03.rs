//! RC-03.1: what the push gate decides. `scripts/e2e/rc_03_push_gate.sh` runs it on real commits.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use xtask::milestone::{DeclDep, WsPkg, members_from_metadata, metadata_no_deps};
use xtask::prepush::{
    GATE_REL, Gate, Lists, Names, Step, builds, compare, documented, errors, is_rule,
    late_features, listed, lists_from_json, lists_to_json, lowered, mentions, passed_so_far,
    raised, ran, read_gate, ruled, scope, silenced, touches_gate, vanished, verdict, weakened,
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn words(text: &str) -> BTreeSet<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn paths(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn counts(rows: &[(&str, u64)]) -> BTreeMap<String, u64> {
    rows.iter()
        .map(|(entry, count)| ((*entry).to_owned(), *count))
        .collect()
}

fn gate(rows: &[(&str, u64)], slow: &[&str]) -> Gate {
    let slow = slow
        .iter()
        .map(|program| ((*program).to_owned(), "it builds".to_owned()))
        .collect();
    Gate {
        allowed: counts(rows),
        slow,
        defects: Vec::new(),
    }
}

/// `base` is used by `middle`, that by `top`, and `alone` by nobody.
fn members() -> Vec<WsPkg> {
    let member = |name: &str, needs: &[&str]| WsPkg {
        name: name.to_owned(),
        deps: needs
            .iter()
            .map(|need| DeclDep {
                name: (*need).to_owned(),
                key: (*need).to_owned(),
                kind: "dev".to_owned(),
                optional: false,
                features: Vec::new(),
                default_features: true,
            })
            .collect(),
        features: BTreeMap::new(),
        asked: Vec::new(),
    };
    vec![
        member("alone", &[]),
        member("base", &["serde"]),
        member("middle", &["base"]),
        member("top", &["middle"]),
    ]
}

#[test]
fn the_scope_is_what_changed_and_all_that_leans_on_it() {
    let of = |changed: &str, readers: &str| scope(&paths(changed), &words(readers), &members());
    assert_eq!(of("crates/top/src/lib.rs", ""), words("top"));
    assert_eq!(of("crates/base/src/lib.rs", ""), words("base middle top"));
    assert_eq!(
        of("crates/middle/tests/x.rs docs/a.md", ""),
        words("middle top")
    );
    // A changed file that only a crate's tests read brings that crate in.
    assert_eq!(of("tests/fixtures/a.tsv", "alone"), words("alone"));
    assert_eq!(of("docs/a.md", ""), words(""));
    for whole in [
        "Cargo.lock",
        "Cargo.toml",
        "crates/top/Cargo.toml",
        "rust-toolchain.toml",
        ".cargo/config.toml",
    ] {
        assert_eq!(of(whole, ""), words("alone base middle top"), "{whole}");
    }
}

#[test]
fn a_changed_file_is_looked_for_by_its_name_and_its_folders() {
    let all =
        |path: &str| mentions(&paths(path)).map(|words| words.into_iter().collect::<Vec<_>>());
    let of = |path: &str| all(path)[0].clone();
    assert_eq!(all("README.md"), [vec!["README.md"], vec![]]);
    assert_eq!(
        all("registries/goals.toml"),
        [
            vec!["goals.toml", "registries/\""],
            vec!["\"registries\"", "/registries\""]
        ]
    );
    let deep = [
        "a.tsv",
        "fixtures/plant\"",
        "fixtures/plant/\"",
        "fixtures/plant/{",
        "tests/\"",
        "tests/fixtures\"",
        "tests/fixtures/\"",
    ];
    assert_eq!(
        all("tests/fixtures/plant/a.tsv"),
        [deep.to_vec(), vec!["\"tests\"", "/tests\""]]
    );
    // Every commit that closes a bead changes evidence/, and prose that ends in that word is in half the crates.
    let [words, bare] = all("evidence/close_receipts.jsonl");
    let named = |text: &str| words.iter().chain(&bare).any(|word| text.contains(word));
    assert!(named(r#"root.join("evidence")"#) && named(r#"concat!(env!("X"), "/../evidence")"#));
    assert!(!named(r#"fs::write(&path, b"corrupt evidence")"#));
    let own = of("crates/forl-world/src/lib.rs");
    assert!(
        own.contains(&"forl-world/src/lib.rs".to_owned()) && !own.contains(&"lib.rs".to_owned()),
        "{own:?}"
    );
    assert!(of("xtask/src/wip.rs").contains(&"xtask/src/wip.rs".to_owned()));
}

/// Nobody gets a late edge unasked, so a build without its feature says nothing about the code behind it.
#[test]
fn what_stands_behind_a_late_edge_is_tested_too() {
    let mut members = members();
    let on = |what: &str| vec![what.to_owned()];
    members[1].features = [
        ("default".to_owned(), Vec::new()),
        ("late".to_owned(), on("dep:serde")),
        ("plain".to_owned(), Vec::new()),
        ("through".to_owned(), on("late")),
    ]
    .into();
    members[3].features = [("late".to_owned(), on("dep:middle"))].into();
    assert_eq!(late_features(&members, &words("base alone")), ["base/late"]);
    assert_eq!(
        late_features(&members, &words("base top")),
        ["base/late", "top/late"]
    );
    // A test program that asks for a feature is skipped without it, and nobody would hear of it.
    members[1].asked = on("plain");
    assert_eq!(
        late_features(&members, &words("base")),
        ["base/late", "base/plain"]
    );
    let real = members_from_metadata(&metadata_no_deps(root()).unwrap()).unwrap();
    let all = real.iter().map(|member| member.name.clone()).collect();
    let found = late_features(&real, &all);
    // The first opens an edge, and the second only a constructor that a test of its own crate asks for.
    for late in ["forl-cli/refinery", "forl-claim/c0-exact"] {
        assert!(found.contains(&late.to_owned()), "{late}: {found:?}");
    }
}

/// With the feature alone, `forl`'s test of a build without it would have vanished, and no commit that touches the crate could be pushed.
#[test]
fn a_crate_with_a_late_feature_is_built_both_ways() {
    let crates = words("base top");
    let late = ["base/late".to_owned(), "base/later".to_owned()];
    let [(plain, unmarked), (behind, mark)] = builds(&crates, &late);
    assert_eq!((plain.join(" ").as_str(), unmarked), ("-p base -p top", ""));
    assert_eq!(
        behind.join(" "),
        "-p base --features base/late -p base --features base/later"
    );
    // The two programs of one name are told apart, and both still belong to their crate.
    assert!(!mark.is_empty() && !mark.contains('/') && !mark.contains("::"));
    let [_, (nothing, _)] = builds(&crates, &[]);
    assert!(nothing.is_empty());
}

#[test]
fn every_changed_crate_of_this_workspace_is_in_scope() {
    let members = members_from_metadata(&metadata_no_deps(root()).unwrap()).unwrap();
    assert!(members.len() > 20);
    let folder = |name: &str| {
        if name == "xtask" {
            "xtask".to_owned()
        } else {
            format!("crates/{name}")
        }
    };
    let mut seed = 7_u64;
    for _ in 0..200 {
        let mut picked = BTreeSet::new();
        for member in &members {
            // Knuth's MMIX generator.
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            if (seed >> 60) == 0 {
                picked.insert(member.name.clone());
            }
        }
        let changed: Vec<String> = picked
            .iter()
            .map(|name| format!("{}/src/lib.rs", folder(name)))
            .collect();
        let scope = scope(&changed, &BTreeSet::new(), &members);
        assert!(picked.is_subset(&scope));
        // Nothing outside leans on anything inside, and everything inside has a reason.
        for member in &members {
            let leans = member.deps.iter().any(|dep| scope.contains(&dep.name));
            assert_eq!(
                scope.contains(&member.name),
                leans || picked.contains(&member.name),
                "{}",
                member.name
            );
        }
    }
}

#[test]
fn a_count_may_fall_and_never_rise() {
    let none = BTreeSet::new();
    let old = gate(&[("lint loc", 2), ("format a.rs", 1)], &["x/slow"]);
    assert!(raised(&old, &old, &none).is_empty());
    assert!(raised(&old, &gate(&[("lint loc", 1)], &[]), &none).is_empty());
    let more = raised(
        &old,
        &gate(
            &[("lint loc", 3), ("format b.rs", 1)],
            &["x/slow", "x/other"],
        ),
        &none,
    );
    assert_eq!(
        more,
        [
            "`format b.rs` rises from 0 to 1",
            "`lint loc` rises from 2 to 3",
            "`x/other` becomes a slow program"
        ]
    );
}

#[test]
fn only_a_row_of_the_owner_that_names_the_entry_lets_it_rise() {
    let (old, new) = (gate(&[], &[]), gate(&[("lint loc", 1)], &["x/other"]));
    let left = |owner: &[&str]| {
        raised(
            &old,
            &new,
            &owner.iter().map(|one| one.to_string()).collect(),
        )
    };
    assert_eq!(left(&["lint loc"]), ["`x/other` becomes a slow program"]);
    assert_eq!(left(&["lint loc and more", "x/other"]).len(), 2);
    assert!(left(&["lint loc", "slow x/other"]).is_empty());
}

/// A sentence, a remark or a proposal is no ruling.
#[test]
fn a_row_counts_once_the_owner_has_decided_it() {
    let ruling = |status: &str| {
        format!(
            "[[ruling]]\nid = \"OPEN-1\"\nstatus = \"{status}\"\nnotes = [\"x\", \"the lint grows; push-gate: lint loc\"]\n"
        )
    };
    let amendment = "[[amendment]]\nid = \"AMEND-1\"\nnew_scope = \"push-gate: slow x/other\"\n";
    let record = |status: &str, names: &str| {
        vec![format!(
            "# ADR\n\n- **Status:** {status}\n\nIt settles {names}.\n"
        )]
    };
    let yes = record("accepted", "`OPEN-1` and AMEND-1");
    assert_eq!(
        ruled(&ruling("Ruled"), &yes),
        BTreeSet::from(["lint loc".to_owned()])
    );
    assert_eq!(
        ruled(amendment, &yes),
        BTreeSet::from(["slow x/other".to_owned()])
    );
    for (rows, records) in [
        (ruling("Default"), yes.clone()),
        (ruling("Superseded"), yes.clone()),
        (ruling("Ruled"), record("proposed", "OPEN-1")),
        (ruling("Ruled"), record("accepted", "OPEN-11 and OPEN-1-B")),
        (ruling("Ruled"), Vec::new()),
        (amendment.into(), Vec::new()),
        (amendment.replace("id = \"AMEND-1\"\n", ""), yes.clone()),
        (
            "# push-gate: lint loc\"\n[other]\nx = \"push-gate: lint loc\"\n".into(),
            yes.clone(),
        ),
        (format!("{amendment}[broken\n"), yes.clone()),
    ] {
        assert!(ruled(&rows, &records).is_empty(), "{rows}");
    }
}

#[test]
fn the_lint_table_only_gets_stricter() {
    let table = |rows: &str| format!("[workspace.lints.clippy]\n{rows}\n");
    let less = |old: &str, new: &str| lowered(&table(old), &table(new));
    let name = ["lint-table clippy::x"];
    assert_eq!(less("", "x = \"allow\""), name);
    assert_eq!(less("x = \"deny\"", "x = \"warn\""), name);
    assert_eq!(less("x = \"warn\"", ""), name);
    assert_eq!(less("x = \"deny\"", "x = \"nonsense\""), name);
    assert_eq!(less("", "x = { level = \"allow\", priority = -1 }"), name);
    for (old, new) in [
        ("x = \"allow\"", "x = \"allow\""),
        ("x = \"allow\"", ""),
        ("x = \"warn\"", "x = \"deny\""),
        ("", "x = \"warn\""),
    ] {
        assert!(less(old, new).is_empty(), "{old} to {new}");
    }
    let unsafe_code = "[workspace.lints.rust]\nunsafe_code = \"forbid\"\n";
    assert_eq!(lowered(unsafe_code, ""), ["lint-table rust::unsafe_code"]);
}

#[test]
fn a_lint_is_let_pass_by_its_name_and_with_a_reason() {
    let one = |lints: &str| silenced(&format!("#[allow({lints})]\nfn x() {{}}\n"));
    assert_eq!(one("clippy::modulo_one, reason = \"it is the unit\""), 0);
    assert_eq!(one("dead_code"), 0);
    assert_eq!(one("clippy::modulo_one"), 1);
    assert_eq!(one("clippy::modulo_one, reason = \"\""), 1);
    assert_eq!(one("clippy::all, reason = \"all warnings\""), 1);
    assert_eq!(one("dead_code, reason = \"warnings, unused\""), 0);
    assert_eq!(one("\n    warnings\n"), 1);
    let others = "#![allow(unused)]\n#![cfg_attr(test, allow(clippy::x))]\n#[expect(clippy::x)]\nfn y() {}\n";
    assert_eq!(silenced(others), 3);
    let none = "// #[allow(clippy::x)]\n#[test]\nfn z() { a.expect(\"clippy::x\"); b[0] = [(1)]; }\n#[cfg(test)]\n";
    assert_eq!(silenced(none), 0);
}

#[test]
fn what_is_found_has_to_be_what_the_list_allows() {
    let allowed = counts(&[("lint loc", 2), ("clippy a", 3), ("lint-like", 1)]);
    assert!(compare("lint", &allowed, &counts(&[("lint loc", 2)])).is_empty());
    let more = compare(
        "lint",
        &allowed,
        &counts(&[("lint loc", 3), ("lint docs", 1)]),
    );
    assert_eq!(
        more,
        [
            "lint docs: 1, and 0 is allowed",
            "lint loc: 3, and 2 is allowed"
        ]
    );
    // An entry that turned green has to leave the list, or it could go red again unseen.
    let less = compare("lint", &allowed, &counts(&[]));
    assert_eq!(less.len(), 1);
    assert!(less[0].starts_with("lint loc: 0 now"), "{less:?}");
}

#[test]
fn a_test_cannot_vanish() {
    let names = |run: &str, ignored: &str| Names {
        run: words(run),
        ignored: words(ignored),
    };
    let old: Lists = [
        ("a/one".to_owned(), names("x y", "z")),
        ("b/two".to_owned(), names("p", "")),
    ]
    .into();
    let with = |one: Option<Names>, message: &str, owner: &str| {
        let mut new = old.clone();
        new.remove("a/one");
        new.extend(one.map(|names| ("a/one".to_owned(), names)));
        new.insert("a/three".to_owned(), names("x y w", "v"));
        let owner = BTreeSet::from([owner.to_owned()]);
        vanished(&old, &new, &words("a"), message, &owner)
    };
    assert!(with(Some(names("x y more", "")), "", "").is_empty());
    let gone = ["a/one::y ran on origin/main and does not run here"];
    assert_eq!(with(Some(names("x", "")), "", ""), gone, "deleted");
    assert_eq!(with(Some(names("x", "y z")), "", ""), gone, "ignored");
    assert_eq!(
        with(None, "", "").len(),
        2,
        "a program that is gone is all its tests"
    );
    // A replacement has to be named, and to run.
    assert!(
        with(
            Some(names("x", "")),
            "replaces-test: a/one::y => a/three::w",
            ""
        )
        .is_empty()
    );
    assert_eq!(
        with(
            Some(names("x", "")),
            "replaces-test: a/one::y => a/three::v",
            ""
        ),
        gone
    );
    assert_eq!(
        with(
            Some(names("x", "")),
            "replaces-test: a/one::x => a/three::w",
            ""
        ),
        gone
    );
    assert!(with(None, "Move them\n\nreplaces-test: a/one => a/three\n", "").is_empty());
    assert!(with(Some(names("x", "")), "", "test a/one::y").is_empty());
    // A crate out of scope was not listed again, so nothing is said about it.
    assert!(vanished(&old, &Lists::new(), &words("c"), "", &words("")).is_empty());
}

#[test]
fn the_tally_is_read_and_not_the_last_line_alone() {
    let names = Names {
        run: listed("a::x: test\na::y: test\nz: benchmark\n\n2 tests, 1 benchmark\n"),
        ignored: BTreeSet::new(),
    };
    assert_eq!(names.run, words("a::x a::y"));
    let good = ran(
        "running 2 tests\ntest result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.01s\n",
        &names,
    );
    assert!(good.whole && good.passed == 2 && good.failed.is_empty());
    let short = ran(
        "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s\n",
        &names,
    );
    assert!(!short.whole, "one test did not run");
    assert!(!ran("running 2 tests\n", &names).whole, "it broke off");
    let text = "failures:\n\n---- a::x stdout ----\nboom\n\n\nfailures:\n    a::x\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n";
    let bad = ran(&format!("\n{text}"), &names);
    assert_eq!(bad.failed, words("a::x"));
    assert!(bad.whole);
}

#[test]
fn a_program_that_the_clock_stopped_has_not_failed() {
    let begun = "running 3 tests\ntest a::x ... ok\ntest a::y - should panic ... ok\n";
    assert_eq!(passed_so_far(begun), Some(2));
    assert_eq!(passed_so_far("running 3 tests\n"), Some(0));
    let failed = format!("{begun}test z ... FAILED\n");
    assert_eq!(passed_so_far(&failed), None, "what failed is a finding");
}

#[test]
fn a_profile_that_takes_the_checks_out_is_named() {
    assert!(
        weakened(
            "Cargo.toml",
            "[profile.dev]\nopt-level = 1\noverflow-checks = true\n"
        )
        .is_empty()
    );
    assert_eq!(
        weakened("Cargo.toml", "[profile.dev]\noverflow-checks = false\n"),
        ["Cargo.toml sets profile.dev.overflow-checks"]
    );
    let one = "[profile.test.package.forl-qty]\ndebug-assertions = false\n";
    assert_eq!(
        weakened("Cargo.toml", one),
        ["Cargo.toml sets profile.test.package.forl-qty.debug-assertions"]
    );
    assert_eq!(
        weakened("Cargo.toml", "[profile\n").len(),
        1,
        "what cannot be read is no pass"
    );
    let member = "[package]\nname = \"a\"\n";
    assert!(
        weakened(
            "crates/a/Cargo.toml",
            &format!("{member}[lints]\nworkspace = true\n")
        )
        .is_empty()
    );
    assert_eq!(
        weakened("crates/a/Cargo.toml", member),
        ["crates/a/Cargo.toml does not take the workspace's lint table"]
    );
    assert_eq!(
        weakened(
            "crates/a/Cargo.toml",
            &format!("{member}[lints.clippy]\nall = \"allow\"\n")
        )
        .len(),
        1
    );
    assert!(weakened("tests/fixtures/x/crates/a/Cargo.toml", member).is_empty());
}

#[test]
fn what_judges_a_commit_is_the_gate() {
    for path in [
        "xtask/src/wip.rs",
        "xtask/tests/bd_024.rs",
        "scripts/gate/prepush.sh",
        "rustfmt.toml",
        "crates/forl-world/rustfmt.toml",
        "clippy.toml",
        ".cargo/config.toml",
        "crates/a/.cargo/config.toml",
        "rust-toolchain.toml",
        "Cargo.toml",
    ] {
        assert!(touches_gate(&paths(path), true), "{path}");
    }
    assert!(!touches_gate(
        &paths(
            "crates/a/src/lib.rs crates/a/Cargo.toml docs/xtask/x.md web/motion/.cargo/config.toml"
        ),
        false
    ));
    assert!(
        is_rule(".cargo/config.toml") && !is_rule("Cargo.toml") && !is_rule("xtask/src/wip.rs")
    );
    // Taking an entry off the list is ordinary work.
    assert!(!touches_gate(&paths(GATE_REL), true));
    assert!(touches_gate(&paths(GATE_REL), false));
}

#[test]
fn a_receipt_that_waits_is_no_pass() {
    let step = |findings: &[&str]| Step {
        name: "tests",
        tenths: 1,
        findings: findings.iter().map(|text| (*text).to_owned()).collect(),
    };
    assert_eq!(verdict(&[step(&[])], &[]), "pass");
    assert_eq!(verdict(&[step(&[])], &["xtask/bd_024".to_owned()]), "open");
    assert_eq!(
        verdict(&[step(&[]), step(&["x"])], &["xtask/bd_024".to_owned()]),
        "fail"
    );
}

#[test]
fn a_receipt_gives_its_lists_back() {
    let lists: Lists = [
        (
            "a/one".to_owned(),
            Names {
                run: words("x y"),
                ignored: words("z"),
            },
        ),
        ("b/lib".to_owned(), Names::default()),
    ]
    .into();
    let text = lists_to_json(&lists).to_string();
    assert_eq!(
        lists_from_json(&serde_json::from_str(&text).unwrap()),
        Some(lists)
    );
    assert_eq!(
        lists_from_json(&serde_json::json!({"a/one": [["x"]]})),
        None
    );
    assert_eq!(lists_from_json(&serde_json::Value::Null), None);
}

#[test]
fn the_list_is_read_strictly() {
    let bad = |text: &str| read_gate(text).unwrap_err();
    assert!(bad("[allowed]\n\"lint loc\" = 0\n").contains("above 0"));
    assert!(bad("[allowed]\n\"lint loc\" = \"many\"\n").contains("above 0"));
    assert!(bad("[slow]\n\"xtask/bd_024\" = \" \"\n").contains("what reason"));
    assert!(
        bad("[[defect]]\nstep = \"fmt\"\nfile = \"a\"\nfind = \"b\"\nput = \"c\"\n")
            .contains("no step")
    );
    assert!(bad("[[defect]]\nstep = \"format\"\n").contains("`file`"));
}

/// Without the compiler's own words nobody can tell a broken commit from a full disk.
#[test]
fn a_build_that_fails_says_why() {
    let message = |level: &str, rendered: &str| {
        serde_json::json!({"reason": "compiler-message", "message": {"level": level, "rendered": rendered}}).to_string()
    };
    let linker: String = (1..=30).map(|n| format!("line {n}\n\n")).collect();
    let text = [
        message("warning", "warning: unused"),
        "no JSON".into(),
        message("error", &linker),
        r#"{"reason":"compiler-artifact","executable":null}"#.into(),
        message("error", &format!("error[E0283]: {}", "é".repeat(400))),
    ];
    let found = errors(&text.join("\n"));
    assert_eq!(found.len(), 2);
    let ends = "line 1\nline 2\nline 3\n…\nline 23\nline 24\nline 25\nline 26\nline 27\nline 28\nline 29\nline 30";
    assert_eq!(found[0], ends);
    assert!(found[1].starts_with("error[E0283]: é") && found[1].chars().count() == 300);
    let many = vec![message("error", "error: no"); 9].join("\n");
    assert_eq!(errors(&many), ["error: no"; 3]);
    assert!(errors("").is_empty());
}

#[test]
fn a_test_of_the_documentation_has_a_name_without_its_line() {
    let text = "crates/a/src/lib.rs - (line 8) - compile fail: test\ncrates/a/src/lib.rs - (line 26): test\n\
        crates/a/src/x.rs - x::Y (line 3): test\ncrates/a/src/x.rs - x::Y (line 30): test\n\n4 tests, 0 benchmarks\n\
        crates/b/src/lib.rs - z (line 1): test\n\n1 test, 0 benchmarks\n";
    let lists = documented(text);
    assert_eq!(lists.keys().collect::<Vec<_>>(), ["a/doc", "b/doc"]);
    let names: Vec<&str> = lists["a/doc"].run.iter().map(String::as_str).collect();
    let expected = [
        "lib.rs - #1",
        "lib.rs - - compile fail #1",
        "x.rs - x::Y #1",
        "x.rs - x::Y #2",
    ];
    assert_eq!(names, expected.map(|name| format!("crates/a/src/{name}")));
    // Ten lines further down they are the same tests. One of two that is gone is missed.
    assert_eq!(
        documented(
            &text
                .replace("(line 8)", "(line 18)")
                .replace("(line 3)", "(line 13)")
        ),
        lists
    );
    let less = documented(&text.replace("crates/a/src/x.rs - x::Y (line 30): test\n", ""));
    assert_eq!(
        vanished(&lists, &less, &words("a b"), "", &words("")).len(),
        1
    );
}

/// The list that is in force: its programs exist, and each fault still fits its file and has a step of its own.
#[test]
fn the_list_in_force_fits_the_tree() {
    let gate = read_gate(&std::fs::read_to_string(root().join(GATE_REL)).unwrap()).unwrap();
    for program in gate.slow.keys() {
        let (name, test) = program.split_once('/').unwrap();
        let folder = if name == "xtask" {
            "xtask".to_owned()
        } else {
            format!("crates/{name}")
        };
        assert!(
            root().join(format!("{folder}/tests/{test}.rs")).exists(),
            "{program}"
        );
    }
    for defect in &gate.defects {
        let text = std::fs::read_to_string(root().join(&defect.file)).unwrap();
        assert_eq!(
            text.matches(&defect.find).count(),
            1,
            "{}: {}",
            defect.file,
            defect.find
        );
        assert!(!defect.put.is_empty() && defect.put != defect.find);
    }
    let steps: BTreeSet<&str> = gate
        .defects
        .iter()
        .map(|defect| defect.step.as_str())
        .collect();
    assert_eq!(
        steps,
        xtask::prepush::STEPS.into_iter().collect(),
        "a fault for each step"
    );
}
