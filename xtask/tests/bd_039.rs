//! BD-039 tests: the stack lock, the inventory of unsafe code and the record of INT-AS-001 (`xtask check-deps`). Run:
//! `cargo test -p xtask --test bd_039`.
//!
//! - **The workspace under test** is written by [`workspace`] into a fresh folder: four crates with names of the live
//!   registry over stand-ins for asupersync, FrankenSim and fsqlite. Each test edits one line of it, so the change and
//!   what it must cause stand side by side. The live `deny.toml` and `registries/crates.toml` judge it.
//! - **No mocks.** Every case runs the real `xtask` binary over a real `cargo metadata` and `cargo tree`. Only the rules
//!   that need a registry checksum are called in the library, on documents like cargo's.
//! - **The live tree** is resolved once, in [`stack_lock_candidate_has_all_required_fields`].

use forl_runtime::{ExpectedLockClosure, LockClosureMode, verify_lock_closure_preflight};
use forl_types::Digest32;
use forl_wire::stack_lock_preflight;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use xtask::check_deps::Pkg;
use xtask::one_id::{OneIdReport, check_metadata};
use xtask::receipt::{self, ReceiptSpec};
use xtask::stack_lock::{self, Foundation, Package, Stack};

const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn root() -> PathBuf {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask.parent().expect("the repository").to_path_buf()
}

fn write(ws: &Path, path: &str, text: &str) {
    let file = ws.join(path);
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("create the folder");
    std::fs::write(file, text).expect("write the file");
}

fn read(ws: &Path, path: &str) -> String {
    std::fs::read_to_string(ws.join(path)).expect(path)
}

/// Changes one thing in one file, and says so if it is not there.
fn edit(ws: &Path, path: &str, old: &str, new: &str) {
    let text = read(ws, path);
    assert_eq!(text.matches(old).count(), 1, "{path} holds {old:?} once");
    write(ws, path, &text.replace(old, new));
}

fn package(ws: &Path, dir: &str, version: &str, more: &str) {
    let name = dir.rsplit('/').next().expect("a name");
    let name = name.split("-as-").next().expect("a name");
    let head = format!(
        "[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\npublish = false\n"
    );
    write(ws, &format!("{dir}/Cargo.toml"), &format!("{head}{more}"));
    write(ws, &format!("{dir}/src/lib.rs"), "//! A stand-in.\n");
}

/// What the stand-in for fsqlite holds: two `unsafe` and one foreign block in code, and two words that are none.
const FOREIGN: &str = "\
//! This comment says unsafe.
unsafe extern \"C\" {
    fn fsq_open() -> i32;
}
pub extern \"C\" fn not_a_block() -> &'static str {
    \"unsafe\"
}
pub fn open() -> i32 {
    unsafe { fsq_open() }
}
";

static N: AtomicUsize = AtomicUsize::new(0);

/// A fresh workspace. In production `fs-qty` is reached through forl-qty and forl-claim; forl-store reaches it in tests
/// alone.
fn workspace(tag: &str) -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let name = format!("bd_039-{}-{n}-{tag}", std::process::id());
    let ws = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let members =
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\nexclude = [\"stubs\"]\n";
    write(&ws, "Cargo.toml", members);
    write(
        &ws,
        "rust-toolchain.toml",
        &read(&root(), "rust-toolchain.toml"),
    );
    write(&ws, "allow.toml", "");
    package(&ws, "stubs/asupersync", "0.7.0", "");
    package(&ws, "stubs/asupersync-as-062", "0.6.2", "");
    package(&ws, "stubs/fs/crates/fs-math", "0.1.0", "");
    package(&ws, "stubs/fs/crates/fs-qty", "0.1.0", "");
    let on_qty = "[dependencies]\nfs-qty = { path = \"../fs-qty\" }\n";
    package(&ws, "stubs/fs/crates/fs-evidence", "0.1.0", on_qty);
    for (dir, runtime) in [
        ("fsqlite", "asupersync"),
        ("fsqlite-as-062", "asupersync-as-062"),
    ] {
        let more = format!(
            "links = \"fsq\"\nbuild = \"build.rs\"\n[features]\nnative = []\nextra = []\n\
             [dependencies]\nasupersync = {{ path = \"../{runtime}\" }}\n"
        );
        package(&ws, &format!("stubs/{dir}"), "0.5.1", &more);
        write(&ws, &format!("stubs/{dir}/build.rs"), "fn main() {}\n");
        write(&ws, &format!("stubs/{dir}/src/ffi.rs"), FOREIGN);
    }
    let runtime = "[dependencies]\nasupersync = { path = \"../../stubs/asupersync\" }\n";
    package(&ws, "crates/forl-runtime", "0.0.0", runtime);
    let qty = "[dependencies]\nfs-math = { path = \"../../stubs/fs/crates/fs-math\" }\n\
               fs-qty = { path = \"../../stubs/fs/crates/fs-qty\" }\n";
    package(&ws, "crates/forl-qty", "0.0.0", qty);
    let claim = "[dependencies]\nfs-evidence = { path = \"../../stubs/fs/crates/fs-evidence\" }\n";
    package(&ws, "crates/forl-claim", "0.0.0", claim);
    let store = "[dependencies]\nfsqlite = { path = \"../../stubs/fsqlite\", features = [\"native\"] }\n\
                 [dev-dependencies]\nfs-qty = { path = \"../../stubs/fs/crates/fs-qty\" }\n";
    package(&ws, "crates/forl-store", "0.0.0", store);
    ws
}

struct Said {
    exit: Option<i32>,
    lines: Vec<Value>,
}

impl Said {
    fn of(&self, kind: &str) -> Vec<&Value> {
        self.lines.iter().filter(|v| v["kind"] == kind).collect()
    }

    /// The details of the findings under `rule`.
    fn found(&self, rule: &str) -> Vec<&str> {
        let findings = self.of("finding").into_iter();
        let of_rule = findings.filter(|f| f["rule"] == rule);
        of_rule.filter_map(|f| f["detail"].as_str()).collect()
    }
}

/// `xtask check-deps` on `ws`, judged by the live policy and registry.
fn check(test: &str, ws: &Path, more: &[&str]) -> Said {
    let live = root();
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.current_dir(ws).args(["check-deps", "--root", "."]);
    c.arg("--registry").arg(live.join("registries/crates.toml"));
    c.arg("--policy").arg(live.join("deny.toml"));
    let out = c.args(["--allowlist", "allow.toml"]).args(more).output();
    let out = out.expect("run xtask");
    let text = String::from_utf8_lossy(&out.stdout);
    let one = |l: &str| serde_json::from_str(l).expect("every line of the output is JSON");
    let said = Said {
        exit: out.status.code(),
        lines: text.lines().map(one).collect(),
    };
    println!(
        "{}",
        json!({"bead": "BD-039", "test": test, "args": more, "exit": said.exit, "lines": said.lines,
               "stderr": String::from_utf8_lossy(&out.stderr)})
    );
    said
}

/// Writes the lock of a fresh workspace, lets `change` loose on it, has cargo resolve it anew, and compares.
fn after(test: &str, change: impl Fn(&Path)) -> Said {
    let ws = workspace(test);
    let written = check(test, &ws, &["--write-lock", "admitted.lock"]);
    assert_eq!(written.exit, Some(0), "the workspace is clean at first");
    change(&ws);
    std::fs::remove_file(ws.join("Cargo.lock")).expect("the lockfile that cargo wrote");
    check(test, &ws, &["--lock", "admitted.lock"])
}

/// The one refusal of `said` is forl-runtime's 901 with exit 8, and so is the command's own exit.
fn is_refused(said: &Said) {
    let refusals = said.of("refusal");
    assert_eq!(refusals.len(), 1, "one refusal: {:?}", said.lines);
    let r = &refusals[0]["refusal"];
    assert_eq!(r["code"], 901);
    assert_eq!(r["key"], "stack_lock_mismatch");
    assert_eq!(r["raised_by"], "forl-runtime");
    assert_eq!((&r["exit"], said.exit), (&json!(8), Some(8)));
}

fn rows(lock: &str, array: &str) -> Vec<toml::Value> {
    let lock: toml::Value = toml::from_str(lock).expect("the stack lock is TOML");
    lock[array].as_array().expect(array).clone()
}

// ---------------------------------------------------------------------------------------------------------------------
// INT-AS-001
// ---------------------------------------------------------------------------------------------------------------------

/// Cargo's document of a workspace in which forl-runtime names asupersync, which comes from `sources`.
fn document(sources: &[(&str, &str)]) -> OneIdReport {
    let id = |v: &str, s: &str| format!("{s}#asupersync@{v}");
    let mut packages = vec![
        json!({"name": "forl-runtime", "version": "0.0.0", "id": "forl-runtime",
                                   "dependencies": [{"name": "asupersync"}]}),
    ];
    for (version, source) in sources {
        packages.push(
            json!({"name": "asupersync", "version": version, "id": id(version, source),
                             "source": source, "dependencies": []}),
        );
    }
    let nodes: Vec<Value> = packages
        .iter()
        .map(|p| json!({"id": p["id"], "features": [], "deps": []}))
        .collect();
    let document = json!({"packages": packages, "workspace_members": ["forl-runtime"], "resolve": {"nodes": nodes}});
    check_metadata(&document).expect("a document like cargo's")
}

/// The end of what `cargo deny check bans sources` prints when it finds nothing.
const BANS: &str = "bans ok, sources ok\n";

const LOCK: &str = "\
version = 4

[[package]]
name = \"asupersync\"
version = \"0.7.0\"
source = \"registry+https://github.com/rust-lang/crates.io-index\"
checksum = \"dd9be531\"
";

#[test]
fn one_asupersync_package_id_honest() {
    let one = [document(&[("0.7.0", CRATES_IO)])];
    let record = stack_lock::int_as_001(Some(LOCK), Some(BANS), &one);
    assert_eq!(record["status"], "PASS", "{record}");
    assert_eq!(
        record["cargo_lock"],
        Digest32::of_content(LOCK.as_bytes()).to_string()
    );
    // Each of the things that G-VV-RGR-07 asks for is asked for.
    fn status(lock: Option<&str>, deny: Option<&str>, ids: &[OneIdReport]) -> Value {
        stack_lock::int_as_001(lock, deny, ids)["status"].clone()
    }
    assert_eq!(status(None, Some(BANS), &one), "NOT_APPLICABLE");
    assert_eq!(status(Some(LOCK), None, &one), "PENDING");
    let banned =
        "error[banned]: crate 'tokio = 1.0.0' is explicitly banned\nbans FAILED, sources ok\n";
    assert_eq!(status(Some(LOCK), Some(banned), &one), "PENDING");
    assert_eq!(status(Some(LOCK), Some(BANS), &[]), "PENDING");
    let without = LOCK.replace("0.7.0", "0.6.2");
    assert_eq!(status(Some(&without), Some(BANS), &one), "PENDING");
    let unsummed = LOCK.replace("checksum", "note");
    assert_eq!(status(Some(&unsummed), Some(BANS), &one), "PENDING");
}

#[test]
fn second_asupersync_identity_fails_int_as_001() {
    let git = "git+https://example.org/asupersync#d6364ac476";
    for second in [("0.7.0", git), ("0.6.2", CRATES_IO)] {
        // One target with two is enough, wherever it stands.
        let clean = || document(&[("0.7.0", CRATES_IO)]);
        let two = || document(&[("0.7.0", CRATES_IO), second]);
        for ids in [[clean(), two()], [two(), clean()]] {
            let record = stack_lock::int_as_001(Some(LOCK), Some(BANS), &ids);
            assert_eq!(record["status"], "PENDING", "{second:?}");
        }
    }
    let test = "second_asupersync_identity_fails_int_as_001";
    let ws = workspace(test);
    edit(
        &ws,
        "crates/forl-store/Cargo.toml",
        "stubs/fsqlite\"",
        "stubs/fsqlite-as-062\"",
    );
    let said = check(test, &ws, &["--int-as-001"]);
    assert_eq!(said.exit, Some(8));
    assert!(
        !said.found("L-10/asupersync").is_empty(),
        "L-10 names the two ids"
    );
    let record = said.of("int")[0];
    assert_ne!(record["status"], "PASS");
    let problems = record["targets"][0]["problems"].to_string();
    assert!(problems.contains("2 asupersync package ids"), "{problems}");
}

#[test]
fn int_record_pass_before_pin_in_lock_rejected() {
    let test = "int_record_pass_before_pin_in_lock_rejected";
    let ws = workspace(test);
    // The stand-in comes from a folder, so no lockfile can hold its checksum, and there is no lockfile yet.
    let rejected = |status: &str| {
        let record = json!({"kind": "int", "id": "INT-AS-001", "status": status});
        write(&ws, "int.json", &record.to_string());
        let said = check(test, &ws, &["--int-as-001", "--int-record", "int.json"]);
        let details = said.found("INT-AS-001").len();
        (said.exit, details)
    };
    assert_eq!(rejected("PASS"), (Some(8), 1));
    assert_eq!(rejected("PENDING"), (Some(0), 0));
    // A PASS that was true of another lockfile is not true of this one.
    let one = [document(&[("0.7.0", CRATES_IO)])];
    let now = stack_lock::int_as_001(Some(LOCK), Some(BANS), &one);
    let same = now.to_string();
    assert!(stack_lock::early_pass(&same, &now).is_none());
    let other = format!("{LOCK}\n");
    let other = stack_lock::int_as_001(Some(&other), Some(BANS), &one).to_string();
    assert!(stack_lock::early_pass(&other, &now).is_some());
    assert!(stack_lock::early_pass("no record", &now).is_some());
}

// ---------------------------------------------------------------------------------------------------------------------
// The stack lock
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn fs_qty_paths_recorded_prod_and_dev_separately() {
    let test = "fs_qty_paths_recorded_prod_and_dev_separately";
    let ws = workspace(test);
    assert_eq!(check(test, &ws, &["--write-lock", "a.lock"]).exit, Some(0));
    let paths = rows(&read(&ws, "a.lock"), "fs_qty");
    let paths: BTreeMap<&str, &str> = paths
        .iter()
        .map(|r| (r["path"].as_str().unwrap(), r["in"].as_str().unwrap()))
        .collect();
    let both = "main/dev main/production main/production-all-features";
    let want = [
        ("fs-qty <- forl-qty", both),
        ("fs-qty <- forl-store", "main/dev"),
        ("fs-qty <- fs-evidence <- forl-claim", both),
    ];
    assert_eq!(paths, BTreeMap::from(want));
}

#[test]
fn lock_diff_adding_fs_qty_path_reopens_gate() {
    let said = after("lock_diff_adding_fs_qty_path_reopens_gate", |ws| {
        // From a dev edge to a normal one: the same packages, one more way in production.
        let manifest = "crates/forl-store/Cargo.toml";
        edit(ws, manifest, "[dev-dependencies]\n", "");
    });
    is_refused(&said);
    let found = said.found(stack_lock::TUPLE);
    let new = "not admitted, which reopens G-SUB-RESOLVE: { path = \"fs-qty <- forl-store\"";
    assert!(found.iter().any(|d| d.starts_with(new)), "{found:?}");
}

#[test]
fn admission_tuple_unchanged_stays_green() {
    let test = "admission_tuple_unchanged_stays_green";
    let said = after(test, |ws| {
        // FORL's own code is no part of what is admitted.
        write(ws, "crates/forl-qty/src/lib.rs", "//! Another text.\n");
    });
    assert_eq!(said.exit, Some(0));
    assert!(said.of("refusal").is_empty());
    // The same tree in another folder gives the same bytes, and the one at the root is compared without being asked.
    let (one, two) = (workspace(test), workspace(test));
    for ws in [&one, &two] {
        let at_root = ["--write-lock", stack_lock::FILE];
        assert_eq!(check(test, ws, &at_root).exit, Some(0));
    }
    assert_eq!(read(&one, stack_lock::FILE), read(&two, stack_lock::FILE));
    assert_eq!(check(test, &one, &[]).exit, Some(0));
    edit(
        &one,
        "crates/forl-store/Cargo.toml",
        "\"native\"",
        "\"extra\"",
    );
    is_refused(&check(test, &one, &[]));
}

#[test]
fn fsqlite_051_on_as062_swapped_for_070_source_reopens() {
    let test = "fsqlite_051_on_as062_swapped_for_070_source_reopens";
    let said = after(test, |ws| {
        let manifest = "crates/forl-store/Cargo.toml";
        edit(ws, manifest, "stubs/fsqlite\"", "stubs/fsqlite-as-062\"");
    });
    is_refused(&said);
    let found = said.found(stack_lock::TUPLE);
    let names = |what: &str| found.iter().any(|d| d.contains(what));
    let same_version =
        "name = \"fsqlite\", version = \"0.5.1\", source = \"path:stubs/fsqlite-as-062\"";
    assert!(names(same_version), "{found:?}");
    assert!(names("name = \"asupersync\", version = \"0.6.2\""));
}

#[test]
fn feature_closure_change_reopens() {
    let said = after("feature_closure_change_reopens", |ws| {
        let manifest = "crates/forl-store/Cargo.toml";
        edit(ws, manifest, "[\"native\"]", "[\"native\", \"extra\"]");
    });
    is_refused(&said);
    let found = said.found(stack_lock::TUPLE);
    let has =
        |d: &&str| d.contains("name = \"fsqlite\"") && d.contains("features = \"extra,native\"");
    assert_eq!(found.iter().filter(|d| has(d)).count(), 1, "{found:?}");
}

/// A package from a folder has no commit and no checksum, so it is held to what the folder contains: code, and whatever else
/// code may read.
#[test]
fn a_changed_folder_reopens() {
    let of_fs_math =
        |d: &&str| d.contains("fs-math 0.1.0 blake3:") || d.contains("name = \"fs-math\"");
    for file in ["src/lib.rs", "data/table.csv"] {
        let said = after("a_changed_folder_reopens", |ws| {
            let file = format!("stubs/fs/crates/fs-math/{file}");
            write(ws, &file, "//! The same version, and other code.\n");
        });
        is_refused(&said);
        let found = said.found(stack_lock::TUPLE);
        assert!(found.iter().all(of_fs_math), "{file}: {found:?}");
        // The package has a line of its own, and its foundation's line names it: each as it was, and as it is.
        assert_eq!(found.len(), 4, "{file}: {found:?}");
    }
}

/// Outside the repository a folder is another one on every host, and nothing says what it holds.
#[test]
fn a_folder_outside_the_repository_is_not_admitted() {
    let test = "a_folder_outside_the_repository_is_not_admitted";
    let ws = workspace(test);
    let name = format!("{}-outside", ws.file_name().unwrap().to_str().unwrap());
    let beside = ws.parent().expect("the folder of all workspaces");
    package(beside, &format!("{name}/fs-math"), "0.1.0", "");
    let there = format!("../../../{name}/fs-math\"");
    edit(
        &ws,
        "crates/forl-qty/Cargo.toml",
        "../../stubs/fs/crates/fs-math\"",
        &there,
    );
    let said = check(test, &ws, &["--write-lock", "a.lock"]);
    assert_eq!(said.exit, Some(2));
    let why = said.of("refusal")[0]["why"].to_string();
    assert!(why.contains("fs-math lies outside the repository"), "{why}");
    assert!(!ws.join("a.lock").exists());
}

/// The lock at the root is compared whatever else is asked for, and before anything takes its place.
#[test]
fn the_admitted_lock_at_the_root_is_never_passed_over() {
    let test = "the_admitted_lock_at_the_root_is_never_passed_over";
    let ws = workspace(test);
    let at_root = ["--write-lock", stack_lock::FILE];
    assert_eq!(check(test, &ws, &at_root).exit, Some(0));
    edit(
        &ws,
        "crates/forl-store/Cargo.toml",
        "\"native\"",
        "\"extra\"",
    );
    is_refused(&check(test, &ws, &["--write-lock", "now.lock"]));
    is_refused(&check(test, &ws, &["--lock", "now.lock"]));
    is_refused(&check(test, &ws, &at_root));
    assert_eq!(
        check(test, &ws, &[]).exit,
        Some(0),
        "it has been written anew"
    );
    for flag in ["--lock", "--write-lock"] {
        assert_eq!(
            check(test, &ws, &[flag]).exit,
            Some(2),
            "{flag} without a file"
        );
    }
}

/// The toolchain and the build profile are part of the identity too.
#[test]
fn toolchain_or_profile_change_reopens() {
    let test = "toolchain_or_profile_change_reopens";
    let said = after(test, |ws| {
        let members = read(ws, "Cargo.toml");
        let slower = format!("{members}[profile.dev]\noverflow-checks = false\n");
        write(ws, "Cargo.toml", &slower);
    });
    is_refused(&said);
    // Another toolchain need not be installed for this: the lock is changed, not the tree.
    let said = after(test, |ws| {
        let lock = read(ws, "admitted.lock");
        let channel = rows(&lock, "closure")[0]["toolchain"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(read(ws, "rust-toolchain.toml").contains(&channel));
        edit(ws, "admitted.lock", &channel, "nightly-2026-07-06");
    });
    is_refused(&said);
}

#[test]
fn a_file_that_is_no_stack_lock_is_no_match() {
    let test = "a_file_that_is_no_stack_lock_is_no_match";
    let ws = workspace(test);
    assert_eq!(check(test, &ws, &["--lock", "absent.lock"]).exit, Some(5));
    write(&ws, "empty.lock", "");
    assert_eq!(check(test, &ws, &["--lock", "empty.lock"]).exit, Some(2));
    check(test, &ws, &["--write-lock", "admitted.lock"]);
    edit(
        &ws,
        "admitted.lock",
        "state = \"candidate\"",
        "state = \"selected\"",
    );
    let said = check(test, &ws, &["--lock", "admitted.lock"]);
    assert_eq!(said.exit, Some(2));
    // `committed` is BD-281's word for the same tree.
    edit(
        &ws,
        "admitted.lock",
        "state = \"selected\"",
        "state = \"committed\"",
    );
    let said = check(test, &ws, &["--lock", "admitted.lock"]);
    assert_eq!(said.exit, Some(0));
}

/// The commit or the version that a row of the registry pins is held to what is linked.
#[test]
fn a_pin_that_the_tree_does_not_keep_is_a_finding() {
    let commit = "3a08c110133de5a4a1ea29dd11e98ae9df349c22";
    let findings = |pin: &str, source: &str, identity: &str| {
        let linked = Package {
            name: "fs-qty".to_string(),
            version: "0.7.0".to_string(),
            source: source.to_string(),
            identity: identity.to_string(),
            features: String::new(),
        };
        let foundation = Foundation {
            name: "fs-qty".to_string(),
            pin: pin.to_string(),
            linked: BTreeSet::from([linked]),
        };
        let stack = Stack {
            foundations: vec![foundation],
            ..Stack::default()
        };
        stack.pins().len()
    };
    let git = "git+https://example.org/frankensim.git";
    let fs = format!("FS @{commit}");
    assert_eq!(findings(&fs, git, commit), 0);
    assert_eq!(findings("@3a08c11013, an island", git, commit), 0);
    assert_eq!(findings("@3a08c11014", git, commit), 1);
    assert_eq!(findings(&fs, "crates.io", "sha256:00"), 0);
    assert_eq!(
        findings("=0.7.0 (tag d6364ac476)", "crates.io", "sha256:00"),
        0
    );
    assert_eq!(findings("=0.6.2", "crates.io", "sha256:00"), 1);
    // The live registry pins every row that has a commit or a version to have.
    let live: toml::Value = toml::from_str(&read(&root(), "registries/crates.toml")).unwrap();
    let mut without = BTreeSet::new();
    for row in live["upstream"].as_array().expect("the upstream rows") {
        let pin = row["pin"].as_str().unwrap();
        let hex = |w: &str| w.len() > 9 && w.bytes().all(|b| b.is_ascii_hexdigit());
        let commit = pin.split([' ', ',', ';', '(', ')', '@']).any(hex);
        if !commit && !pin.starts_with('=') {
            without.insert(row["name"].as_str().unwrap());
        }
    }
    let open = ["clarabel", "fmine-lp", "frankensim", "signature"];
    assert_eq!(without, BTreeSet::from(open));
}

/// cargo's two commands have to agree about each package, or the lock would name the wrong one.
#[test]
fn a_line_of_cargo_tree_finds_its_package_or_nothing_does() {
    let pkg = |name: &str, version: &str, source: &str, dir: &str| Pkg {
        name: name.to_string(),
        version: version.to_string(),
        source: source.to_string(),
        dir: PathBuf::from(dir),
        member: false,
        names_signer: false,
        links: None,
        build: false,
    };
    let git = "git+https://example.org/fs.git?rev=3a08#3a08c110";
    let known = BTreeMap::from([
        (
            "a".to_string(),
            pkg("serde", "1.0.0", "crates.io", "/c/serde"),
        ),
        ("b".to_string(), pkg("fs-qty", "0.1.0", git, "/g/fs-qty")),
        (
            "c".to_string(),
            pkg("fs-qty", "0.1.0", "path:fs-qty", "/w/fs-qty"),
        ),
    ]);
    let read = |tree: &str| stack_lock::features_of(tree, &known);
    let tree = "serde v1.0.0|default,std\nserde v1.0.0 (proc-macro)|std\nserde v1.0.0|default,std (*)\n\
                fs-qty v0.1.0 (https://example.org/fs.git?rev=3a08#3a08c110)|\n\nfs-qty v0.1.0 (/w/fs-qty)|x\n\
                winapi v0.3.9|default\n";
    let want = [("a", "default,std"), ("a", "std"), ("b", ""), ("c", "x")];
    let want = want.map(|(id, features)| (id.to_string(), features.to_string()));
    assert_eq!(read(tree), Ok(BTreeSet::from(want)));
    for odd in [
        "serde v1.0.0 (/elsewhere/serde)|std",
        "fs-qty v0.1.0|",
        "serde 1.0.0|std",
        "serde v1.0.0",
    ] {
        assert!(read(odd).is_err(), "{odd}");
    }
}

/// The live tree: every field that §60.7 asks for, INT-AS-001 with one id, and an inventory of every row.
#[test]
fn stack_lock_candidate_has_all_required_fields() {
    let live = root();
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let out = out.join(format!("bd_039-{}-live.lock", std::process::id()));
    let deny = out.with_extension("deny.txt");
    std::fs::write(&deny, "advisories ok, bans ok, licenses ok, sources ok\n").unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_xtask"));
    c.current_dir(&live)
        .args(["check-deps", "--inventory", "--int-as-001"]);
    c.arg("--deny-output")
        .arg(&deny)
        .arg("--write-lock")
        .arg(&out);
    let ran = c.output().expect("run xtask");
    let text = String::from_utf8_lossy(&ran.stdout);
    println!("{text}\n{}", String::from_utf8_lossy(&ran.stderr));
    assert_eq!(ran.status.code(), Some(0), "the live tree keeps its pins");
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("JSON"))
        .collect();

    let int = lines.iter().find(|v| v["kind"] == "int").expect("a record");
    assert_eq!(int["status"], "PASS");
    let registry: toml::Value = toml::from_str(&read(&live, "registries/crates.toml")).unwrap();
    let upstream = registry["upstream"].as_array().expect("the upstream rows");
    let upstream: BTreeSet<&str> = upstream
        .iter()
        .map(|u| u["name"].as_str().unwrap())
        .collect();
    let inventory = lines.iter().filter(|v| v["kind"] == "inventory");
    let counted: BTreeSet<&str> = inventory
        .map(|v| v["foundation"].as_str().unwrap())
        .collect();
    assert!(upstream.is_subset(&counted), "{counted:?}");
    let siblings = counted.difference(&upstream);
    assert!(
        siblings.clone().all(|s| s.starts_with("git+")),
        "{counted:?}"
    );

    let lock = std::fs::read_to_string(&out).expect("the written lock");
    let head: toml::Value = toml::from_str(&lock).expect("TOML");
    assert_eq!(head["schema"].as_str(), Some(stack_lock::SCHEMA));
    assert_eq!(head["state"].as_str(), Some("candidate"));
    let frankensim = head["frankensim"].as_str().unwrap();
    assert!(frankensim.len() == 40 && frankensim.bytes().all(|b| b.is_ascii_hexdigit()));
    let main = &rows(&lock, "closure")[0];
    assert_eq!(main["closure"].as_str(), Some("main"));
    assert_eq!(main["toolchain"].as_str(), Some("nightly-2026-08-31"));
    assert!(main["profile"].as_str().unwrap().contains("opt-level"));

    let foundations = rows(&lock, "foundation");
    let text_of = |row: &toml::Value, key: &str| row[key].as_str().unwrap_or("").to_string();
    let named = foundations
        .iter()
        .map(|f| f["foundation"].as_str().unwrap());
    assert_eq!(named.collect::<BTreeSet<&str>>(), upstream);
    assert!(foundations.iter().all(|f| !text_of(f, "pin").is_empty()));
    let asupersync = foundations
        .iter()
        .find(|f| text_of(f, "foundation") == "asupersync");
    let linked = text_of(asupersync.expect("its row"), "linked");
    assert!(
        linked.starts_with("asupersync 0.7.0 sha256:dd9be531"),
        "{linked}"
    );

    let packages = rows(&lock, "package");
    for p in &packages {
        for key in ["name", "version", "source", "identity", "in"] {
            assert!(!text_of(p, key).is_empty(), "{key} of {p}");
        }
        assert!(p.get("features").is_some());
        assert!(
            !text_of(p, "source").contains(live.to_str().unwrap()),
            "{p}"
        );
    }
    let fs = packages
        .iter()
        .filter(|p| text_of(p, "source").contains("/frankensim.git"));
    assert!(
        fs.clone().count() >= 6,
        "FORL's direct leaves and what they need"
    );
    assert!(fs.clone().all(|p| text_of(p, "identity") == frankensim));
    assert!(!rows(&lock, "fs_qty").is_empty());
}

// ---------------------------------------------------------------------------------------------------------------------
// The inventory
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn check_deps_inventories_unsafe_ffi_per_fd_row() {
    let test = "check_deps_inventories_unsafe_ffi_per_fd_row";
    let ws = workspace(test);
    // This library stands beside `src`. The test beside it is linked by nobody and does not count.
    let beside = "[lib]\npath = \"lib.rs\"\n[features]\n";
    edit(&ws, "stubs/fsqlite/Cargo.toml", "[features]\n", beside);
    write(&ws, "stubs/fsqlite/lib.rs", "pub unsafe fn read() {}\n");
    write(&ws, "stubs/fsqlite/tests/t.rs", "unsafe fn tries() {}\n");
    let said = check(test, &ws, &["--inventory"]);
    assert_eq!(said.exit, Some(0));
    let of = |name: &str| {
        let rows = said.of("inventory").into_iter();
        let rows: Vec<&Value> = rows.filter(|r| r["foundation"] == name).collect();
        assert_eq!(rows.len(), 1, "{name} has one row");
        rows[0].clone()
    };
    let fsqlite = of("fsqlite");
    let counts = ["files", "unsafe", "extern_blocks"].map(|k| fsqlite[k].as_u64());
    assert_eq!(counts, [Some(4), Some(3), Some(1)], "build.rs counts");
    assert_eq!(fsqlite["links"], "fsq");
    assert_eq!(fsqlite["build_script"], true);
    let qty = of("fs-qty");
    assert_eq!(
        (&qty["unsafe"], &qty["build_script"]),
        (&json!(0), &json!(false))
    );
    // Nothing links these here, and that is said.
    for absent in ["clarabel", "fastmcp"] {
        assert_eq!(of(absent)["linked"], false);
    }
    // What cannot be read is no zero.
    write(&ws, "stubs/fsqlite/src/ffi.rs", "fn open( {\n");
    let said = check(test, &ws, &["--inventory"]);
    assert_eq!(said.exit, Some(8));
    let found = said.found(stack_lock::INVENTORY);
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("fsqlite has no inventory: src/ffi.rs"));
}

// ---------------------------------------------------------------------------------------------------------------------
// The preflight
// ---------------------------------------------------------------------------------------------------------------------

/// The published vectors (`tests/fixtures/bd_039/preflight.json`): what a locked M0 receipt admits, what is presented,
/// and the verdict. BD-099's `WorkRequest` boundary reads the same file.
fn vectors() -> Vec<Value> {
    let text = read(&root(), "tests/fixtures/bd_039/preflight.json");
    let vectors: Value = serde_json::from_str(&text).expect("the vectors are JSON");
    vectors["cases"].as_array().expect("cases").clone()
}

fn digest(v: &Value) -> Digest32 {
    Digest32::of_content(v.as_str().expect("a text").as_bytes())
}

/// forl-runtime's answer to a vector, and forl-wire's.
fn answers(case: &Value) -> [Option<(u16, u8)>; 2] {
    let (admitted, presented) = (&case["admitted"], &case["presented"]);
    let mode = match case["state"].as_str() {
        Some("committed") => LockClosureMode::Committed,
        _ => LockClosureMode::Candidate,
    };
    let expected = ExpectedLockClosure {
        mode,
        lock_set_digest: digest(&admitted["lock_set"]),
        stack_digest: digest(&admitted["stack_lock"]),
    };
    let lock_set = digest(&presented["lock_set"]);
    let stack = digest(&presented["stack_lock"]);
    let runtime = verify_lock_closure_preflight(&expected, lock_set, stack).err();
    let catalogue = Digest32::of_content(b"one catalogue");
    // What forl-wire carries as `stack_lock` is the digest of the lock set, as in a receipt.
    let wire = stack_lock_preflight(expected.lock_set_digest, lock_set, catalogue, catalogue);
    let wire = wire.into_refusal().expect("901 is registered");
    let said = |r: &forl_types::Refusal| (r.code().value(), r.exit().value());
    [runtime.as_deref().map(said), wire.as_ref().map(said)]
}

#[test]
fn preflight_matching_digest_proceeds() {
    let matching: Vec<Value> = vectors()
        .into_iter()
        .filter(|c| c["verdict"] == "proceeds")
        .collect();
    assert!(!matching.is_empty());
    for case in &matching {
        assert_eq!(answers(case), [None, None], "{}", case["name"]);
    }
}

#[test]
fn preflight_changed_stack_lock_refuses_901_exit8_before_allocation() {
    let mut refused = 0;
    for case in vectors().iter().filter(|c| c["verdict"] == "refused") {
        let [runtime, wire] = answers(case);
        assert_eq!(runtime, Some((901, 8)), "{}", case["name"]);
        assert_eq!(wire, Some((901, 8)), "{}", case["name"]);
        refused += 1;
    }
    assert!(refused >= 5);
    // The verdict needs nothing but digests: no region, no worker and no store exists here to be allocated.
    let zero = Digest32::from_bytes([0; 32]);
    let expected = ExpectedLockClosure {
        mode: LockClosureMode::Candidate,
        lock_set_digest: zero,
        stack_digest: zero,
    };
    let refused = verify_lock_closure_preflight(&expected, zero, zero);
    assert!(refused.is_err(), "an empty place holder admits nothing");
}

/// A receipt binds every lock of the run, and nothing else that it read (plan section 62.6).
#[test]
fn a_receipt_binds_the_whole_lock_set() {
    let of = |text: &str| Digest32::of_content(text.as_bytes()).to_string();
    let inputs = [
        "Cargo.lock",
        "franken-stack.lock",
        "surfaces/mcp/Cargo.lock",
        "deny.toml",
    ];
    let stack_lock = |inputs: &[&str]| {
        let spec = ReceiptSpec {
            rustc_vv: "host: x\nrelease: 1\ncommit-hash: 2\nLLVM version: 3\n".into(),
            cargo_lock: "Cargo.lock".into(),
            inputs: inputs.iter().map(|i| (i.to_string(), of(i))).collect(),
            ..ReceiptSpec::default()
        };
        receipt::build(&spec).expect("a receipt")["stack_lock"].clone()
    };
    let recipe = |locks: &[&str]| {
        let lines = locks.iter().map(|l| format!("{l} {}\n", of(l)));
        json!(of(&format!(
            "forl.stack_lock.v1\n{}",
            lines.collect::<String>()
        )))
    };
    assert_eq!(stack_lock(&inputs), recipe(&inputs[..3]));
    // A run that reads no stack lock says so: this is the digest that every receipt had before BD-039.
    assert_eq!(stack_lock(&inputs[..1]), recipe(&inputs[..1]));
}

/// Does this source judge a stack lock by itself, instead of asking forl-runtime?
fn judges_by_itself(source: &str) -> bool {
    let code: String = source.split_whitespace().collect();
    let code = code.replace("!=", "==");
    let of_operand = |c: char| c.is_alphanumeric() || "_.*&".contains(c);
    let sides: Vec<&str> = code.split("==").collect();
    let compares = sides.windows(2).any(|w| {
        let left = w[0].rsplit(|c| !of_operand(c)).next();
        let right = w[1].split(|c| !of_operand(c)).next();
        let of_lock = |s: &str| s.contains("stack_digest") || s.contains("lock_set");
        [left, right].into_iter().flatten().any(of_lock)
    });
    compares || code.contains("Refusal::new(901") || code.contains("StackLockMismatch")
}

#[test]
fn preflight_is_runtime_function() {
    // What the command prints is forl-runtime's refusal, word for word.
    let admitted = "schema = \"forl.stack-lock.v1\"\nstate = \"candidate\"\n";
    let present = format!("{admitted}  {{ name = \"x\" }},\n");
    let relayed = stack_lock::compare(LockClosureMode::Candidate, admitted, &present);
    let (lock_set_digest, stack_digest) = stack_lock::digests(admitted);
    let expected = ExpectedLockClosure {
        mode: LockClosureMode::Candidate,
        lock_set_digest,
        stack_digest,
    };
    let (lock_set, stack) = stack_lock::digests(&present);
    let own = verify_lock_closure_preflight(&expected, lock_set, stack).unwrap_err();
    let relayed = relayed.expect("a refusal");
    assert_eq!(
        (relayed.what(), relayed.raised_by()),
        (own.what(), own.raised_by())
    );
    // And xtask has no second judge. The planted ones are seen.
    for planted in [
        "if expected.stack_digest != actual { return refused(); }",
        "let same = actual == &admitted.lock_set_digest;",
        "Refusal::new(\n    901,\n    None,",
    ] {
        assert!(judges_by_itself(planted), "{planted}");
    }
    assert!(!judges_by_itself(
        "let (lock_set, stack) = digests(present); if a == b {}"
    ));
    let mut todo = vec![root().join("xtask/src")];
    let mut files = 0;
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(dir).expect("xtask's sources") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                todo.push(path);
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).expect("a source file");
            assert!(!judges_by_itself(&text), "{}", path.display());
        }
    }
    assert!(files > 20);
}

/// No byte of an admitted lock can change unseen: each is flipped in turn.
#[test]
fn every_changed_byte_is_refused() {
    let test = "every_changed_byte_is_refused";
    let ws = workspace(test);
    check(test, &ws, &["--write-lock", "a.lock"]);
    let lock = read(&ws, "a.lock");
    let mode = LockClosureMode::Candidate;
    assert!(stack_lock::compare(mode, &lock, &lock).is_none());
    assert!(lock.is_ascii());
    let mut bytes = lock.clone().into_bytes();
    for i in 0..bytes.len() {
        bytes[i] ^= 1;
        let changed = std::str::from_utf8(&bytes).expect("still ASCII");
        assert!(
            stack_lock::compare(mode, changed, &lock).is_some(),
            "byte {i}"
        );
        assert!(
            !stack_lock::differences(changed, &lock).is_empty(),
            "byte {i}"
        );
        bytes[i] ^= 1;
    }
    // Two lines in another order hold the same words, and are still another file.
    let mut lines: Vec<&str> = lock.lines().collect();
    let first = lines
        .iter()
        .position(|l| l.starts_with("  { name"))
        .expect("a package");
    lines.swap(first, first + 1);
    let turned = lines.join("\n") + "\n";
    assert!(stack_lock::compare(mode, &turned, &lock).is_some());
    assert_eq!(stack_lock::differences(&turned, &lock).len(), 1);
}
