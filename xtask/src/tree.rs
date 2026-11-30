//! Repository-tree helpers: the hardcoded-volume-path scan (§60.7, §72.2 rule 8) and the source-tree digest recorded
//! as a receipt's `transcript_or_input_root` (BD-021).

use crate::receipt::blake3_hex;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Absolute volume roots that must never appear as build or scratch locations. They are assembled from parts, so
/// this file does not trip its own scan. Each root has a mount shape (see [`shape_follows`]).
pub fn volume_patterns() -> Vec<String> {
    vec![
        ["/Vol", "umes/"].concat(),
        ["/me", "dia/"].concat(),
        ["/mn", "t/"].concat(),
    ]
}

/// A mount-root hit under the chat-sandbox prefix is exempt. A quoted research artefact links `sandbox:` plus the
/// mnt root plus `data/…`, which names a file inside a remote chat sandbox, not a build or scratch location on any
/// host this project uses.
const EXEMPT_PREFIX: &str = "sandbox:";

fn seg_len(s: &str) -> usize {
    s.bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        .count()
}

/// Whether the text after a root has that root's mount shape:
/// - the macOS volumes root: `<name>`;
/// - the mnt root: `<name>/`;
/// - the media root: `<user>/<label>`.
///
/// A site-relative URL such as a CEC `…/6522` page therefore does not count.
fn shape_follows(pattern: &str, rest: &str) -> bool {
    let a = seg_len(rest);
    if a == 0 {
        return false;
    }
    if pattern.ends_with("umes/") {
        return true;
    }
    let after = &rest[a..];
    let Some(tail) = after.strip_prefix('/') else {
        return false;
    };
    pattern.ends_with("t/") || seg_len(tail) > 0
}

/// Whether the match at `at` starts a path token: the start of the line, a `file://` URL, or a character that cannot
/// continue a URL path or a host name.
fn starts_path(before: &str) -> bool {
    if before.is_empty() || before.ends_with("file://") {
        return true;
    }
    let c = before.chars().next_back().unwrap_or(' ');
    !(c.is_alphanumeric() || matches!(c, '.' | '_' | '~' | '-' | '/'))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub file: String,
    pub line: usize,
    pub pattern: String,
}

/// The Cache Directory Tagging signature (<https://bford.info/cachedir/>). Cargo writes a `CACHEDIR.TAG` that starts
/// with it in every target directory, including the per-worker pools rch places inside a checkout.
const CACHEDIR_SIGNATURE: &[u8] = b"Signature: 8a477f597d28d172789f06886806bc55";

/// A directory tagged as a cache: build output, never source. A tag without the signature does not count.
fn is_cache_dir(dir: &Path) -> bool {
    std::fs::read(dir.join("CACHEDIR.TAG")).is_ok_and(|b| b.starts_with(CACHEDIR_SIGNATURE))
}

/// Directory patterns of the root `.gitignore` that a walk can honour without a gitignore engine: `name/` and
/// `**/name/` (any depth) and `/path/` (anchored at the root). Wildcard and negated patterns are left to git.
fn gitignored_dirs(root: &Path) -> (Vec<String>, Vec<String>) {
    let (mut anywhere, mut anchored) = (Vec::new(), Vec::new());
    let Ok(text) = std::fs::read_to_string(root.join(".gitignore")) else {
        return (anywhere, anchored);
    };
    let wild = |s: &str| s.contains(['*', '?', '[', '\\']);
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') || line.starts_with('!') || !line.ends_with('/') {
            continue;
        }
        let body = line.trim_end_matches('/');
        if let Some(rest) = body.strip_prefix("**/") {
            if !wild(rest) && !rest.contains('/') && !rest.is_empty() {
                anywhere.push(rest.to_string());
            }
        } else if let Some(rest) = body.strip_prefix('/') {
            if !wild(rest) && !rest.is_empty() {
                anchored.push(rest.to_string());
            }
        } else if !wild(body) && !body.is_empty() {
            if body.contains('/') {
                anchored.push(body.to_string());
            } else {
                anywhere.push(body.to_string());
            }
        }
    }
    (anywhere, anchored)
}

/// The files to scan: `git ls-files` in a git work tree. Without git (rch workers get no `.git`), a tree walk that
/// approximates it: it skips `.git`, `target`, `tests/.work`, rch's own `.rch-*` work directories, every tagged cache
/// directory, and the root `.gitignore`'s plain directory patterns, so build output and test scratch are never read
/// as source.
pub fn listed_files(root: &Path) -> (Vec<PathBuf>, &'static str) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output();
    if let Ok(o) = out
        && o.status.success()
    {
        let mut v: Vec<PathBuf> = o
            .stdout
            .split(|b| *b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| root.join(String::from_utf8_lossy(s).as_ref()))
            .collect();
        v.sort();
        return (v, "git ls-files");
    }
    let (anywhere, anchored) = gitignored_dirs(root);
    let mut v = Vec::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                let rel = p
                    .strip_prefix(root)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .to_string();
                if name == ".git"
                    || name == "target"
                    || rel == "tests/.work"
                    || name.starts_with(".rch-")
                    || anywhere.contains(&name)
                    || anchored.contains(&rel)
                    || is_cache_dir(&p)
                {
                    continue;
                }
                todo.push(p);
            } else {
                v.push(p);
            }
        }
    }
    v.sort();
    (v, "tree walk")
}

/// Every line of every listed file that names a volume root (see [`volume_patterns`]).
pub fn scan_volume_paths(root: &Path) -> (Vec<Hit>, usize, &'static str) {
    let pats = volume_patterns();
    let (files, how) = listed_files(root);
    let mut hits = Vec::new();
    for f in &files {
        let Ok(bytes) = std::fs::read(f) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        for (i, line) in text.lines().enumerate() {
            for pat in &pats {
                let mut from = 0;
                while let Some(at) = line[from..].find(pat.as_str()) {
                    let abs = from + at;
                    let before = &line[..abs];
                    let exempt = pat.ends_with("t/") && before.ends_with(EXEMPT_PREFIX);
                    if !exempt
                        && starts_path(before)
                        && shape_follows(pat, &line[abs + pat.len()..])
                    {
                        hits.push(Hit {
                            file: f
                                .strip_prefix(root)
                                .unwrap_or(f)
                                .to_string_lossy()
                                .to_string(),
                            line: i + 1,
                            pattern: pat.clone(),
                        });
                    }
                    from = abs + pat.len();
                }
            }
        }
    }
    (hits, files.len(), how)
}

/// The paths whose bytes make up the BD-021 build input.
pub const SOURCE_ROOTS: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "crates",
    "xtask",
    "scripts/env",
    "scripts/e2e/bd_021_week1_receipt.sh",
    "tests/fixtures/bd_021",
];

/// BLAKE3 of `forl.source_tree.v1\n`, then `<relative path> <blake3>\n` for every file under [`SOURCE_ROOTS`],
/// sorted by path and skipping `target` directories. Returns `(digest, file count)`.
pub fn source_digest(root: &Path) -> std::io::Result<(String, usize)> {
    let mut files = Vec::new();
    for r in SOURCE_ROOTS {
        let p = root.join(r);
        if p.is_file() {
            files.push(p);
        } else if p.is_dir() {
            let mut todo = vec![p];
            while let Some(d) = todo.pop() {
                for e in std::fs::read_dir(&d)?.filter_map(|e| e.ok()) {
                    let q = e.path();
                    if q.is_dir() {
                        if e.file_name() != "target" {
                            todo.push(q);
                        }
                    } else {
                        files.push(q);
                    }
                }
            }
        }
    }
    let mut rows: Vec<(String, String)> = Vec::new();
    for f in &files {
        let rel = f
            .strip_prefix(root)
            .unwrap_or(f)
            .to_string_lossy()
            .replace('\\', "/");
        rows.push((rel, blake3_hex(&std::fs::read(f)?)));
    }
    rows.sort();
    let mut s = String::from("forl.source_tree.v1\n");
    for (rel, d) in &rows {
        s.push_str(&format!("{rel} {d}\n"));
    }
    Ok((blake3_hex(s.as_bytes()), rows.len()))
}

#[cfg(test)]
mod tests {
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
}
