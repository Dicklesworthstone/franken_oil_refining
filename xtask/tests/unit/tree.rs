//! What counts as a path to somebody's disk. These tests stand inside `xtask/src/tree.rs`, whose helpers they need.

use super::*;

fn hit(line: &str) -> bool {
    volume_patterns().iter().any(|p| {
        line.match_indices(p.as_str()).any(|(at, _)| {
            let before = &line[..at];
            let exempt = p.ends_with("t/") && before.ends_with(EXEMPT_PREFIX);
            !exempt && starts_path(before) && shape_follows(p, &line[at + p.len()..])
        })
    })
}

#[test]
fn mount_shapes_are_hits_and_url_paths_are_not() {
    let v = ["/Vol", "umes/"].concat();
    let m = ["/mn", "t/"].concat();
    let d = ["/me", "dia/"].concat();
    assert!(hit(&format!("export CARGO_TARGET_DIR={v}DISK/build")));
    assert!(hit(&format!("file://{v}DISK/x")));
    assert!(hit(&format!("cd {m}scratch/job")));
    assert!(hit(&format!("{d}user/LABEL/tmp")));
    assert!(!hit(&format!("https://www.energy.ca.gov{d}6522")));
    assert!(!hit(&format!("request `{d}6522`, follow redirects")));
    assert!(!hit(&format!("[csv](sandbox:{m}data/x.csv)")));
    assert!(!hit(&format!("https://api.org/-{d}files/a")));
}
