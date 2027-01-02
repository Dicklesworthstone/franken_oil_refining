//! BD-002: the two durable stores that the archive register names, and what the tool refuses in their place. The real
//! `scripts/archive/forl_archive.py` runs on copies of the live register. `scripts/archive/test_bd_002.py` has the cases that need folders on two disks.

#[path = "support/scratch.rs"]
mod scratch;

use forl_src::ArchiveRegister;
use scratch::Scratch;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};

const REGISTER: &str = "registries/archive_snapshots.toml";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

/// The live register's text with its stores at a place that is mounted nowhere, so that no host's own folders count.
fn live() -> String {
    let text = std::fs::read_to_string(root().join(REGISTER)).unwrap();
    assert_eq!(text.matches("/home/ubuntu/forl-archive-mounts/").count(), 2);
    text.replace("/home/ubuntu/forl-archive-mounts/", "/forl-bd002-nowhere/")
}

fn work(tag: &str) -> Scratch {
    Scratch::new(&format!("bd002-{tag}"))
}

/// The folders of these tests once stood on the gate's host by the thousand.
#[test]
fn the_folder_of_a_test_goes_with_it() {
    let folder = work("gone");
    std::fs::write(folder.join("file"), "left").unwrap();
    let path = folder.to_path_buf();
    drop(folder);
    assert!(!path.exists());
}

fn tool(verb: &str, folder: &Path, register: &str, more: &[&str]) -> (Option<i32>, Value) {
    let file = folder.join("archive_snapshots.toml");
    std::fs::write(&file, register).unwrap();
    let out: Output = Command::new("python3")
        .arg("-B")
        .arg(root().join("scripts/archive/forl_archive.py"))
        .args([verb, "--registry"])
        .arg(&file)
        .args(more)
        .env_remove("FORL_JOB_CORES")
        .env_remove("FORL_JOB_MEM_GB")
        .env_remove("FORL_JOB_WALL_MIN")
        .env_remove("BIG_SCRATCH")
        .env_remove("BUILD_SSD")
        .output()
        .expect("python3 runs");
    let said = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
    (out.status.code(), said)
}

#[test]
fn the_live_register_names_two_stores_that_meet_the_default() {
    let folder = work("live");
    let (code, said) = tool("stores", &folder, &live(), &[]);
    assert_eq!(
        (code, &said["designation_ok"]),
        (Some(0), &Value::from(true)),
        "{said}"
    );
    assert_eq!(said["open_data_03"]["status"], "default");

    let registries = root().join("registries");
    let installed = forl_store::installed_phase(&registries).unwrap();
    let register = ArchiveRegister::load(&registries, installed).unwrap();
    let stores = register.stores();
    assert_eq!(stores.len(), 2);
    assert_ne!(stores[0].media, stores[1].media);
    assert_ne!(stores[0].device_id, stores[1].device_id);
    assert_eq!(stores.iter().filter(|store| store.offsite).count(), 1);
    for store in stores {
        assert_eq!(store.owner_role, "operator");
        assert!(
            store.sentinel_blake3.is_some(),
            "{} has no marker, so nothing would show that it is mounted",
            store.store_id
        );
    }
}

#[test]
fn whatever_falls_short_of_the_default_is_refused() {
    let folder = work("planted");
    let live = live();
    let second = live
        .lines()
        .find(|line| line.contains("store_id = \"S2\""))
        .unwrap()
        .to_owned();
    let insufficient = "store_designation_insufficient";
    let scratch = "scratch_store_designated";
    for (from, to, name) in [
        (second.as_str(), "", insufficient),
        ("media = \"ssd\"", "media = \"hdd\"", insufficient),
        (
            "device_id = \"rented-server-ssd\"",
            "device_id = \"workstation-hard-disk-mirror\"",
            insufficient,
        ),
        ("offsite = true", "offsite = false", insufficient),
        (
            "offsite = true, owner_role = \"operator\"",
            "offsite = true, owner_role = \"a friend\"",
            insufficient,
        ),
        ("/forl-bd002-nowhere/S1", "/tmp/forl-archive", scratch),
        (
            "\nintake = \"file:///Users/Shared/forl-archive/intake\"",
            "\nintake = \"file:///tmp/forl-archive/intake\"",
            scratch,
        ),
    ] {
        assert!(live.contains(from), "nothing to change: {from}");
        let (code, said) = tool("stores", &folder, &live.replacen(from, to, 1), &[]);
        assert_eq!((code, &said["code"]), (Some(5), &Value::from(506)), "{to}");
        assert_eq!(said["name"], name, "{to}");
        assert_eq!(said["fix"]["kind"], "SupplyInput");
        assert_eq!(said["fix"]["field"], "store_locator");
    }
}

#[test]
fn a_dry_run_needs_a_budget_and_both_stores() {
    let folder = work("dry");
    let small = folder.join("small.txt");
    std::fs::write(&small, "one small file\n").unwrap();
    let small = small.display().to_string();
    let (code, said) = tool("dryrun", &folder, &live(), &["--file", &small]);
    assert_eq!((code, &said["code"]), (Some(2), &Value::from(919)));
    let budget = [
        "--file",
        &small,
        "--cores",
        "1",
        "--mem-gb",
        "0.1",
        "--wall-min",
        "2",
    ];
    let (code, said) = tool("dryrun", &folder, &live(), &budget);
    assert_eq!(
        (code, &said["name"]),
        (Some(5), &Value::from("store_unreachable"))
    );
    assert_eq!(said["stores"], serde_json::json!(["S1", "S2"]));
}
