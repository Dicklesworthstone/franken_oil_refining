//! The L-11 unsafe-clause lint (plan §60.5; P1 ruling S1 G02-6; BD-021).
//!
//! Every `forl-*` crate and `xtask`, in the main workspace and in each island workspace present, must declare the inner
//! attribute `#![forbid(unsafe_code)]` at every crate root (`[lib]` and every `[[bin]]`): not `deny`, and not behind
//! `cfg_attr`. Anywhere in the crate, an `allow`, `expect` or `warn` of `unsafe_code`, or the `unsafe` keyword
//! (which `forbid` already rejects at compile time), is a finding: the lint names the file before the build does.
//!
//! Exits (§69.7): 0 clean; 8 on a finding (crate, file, line); 2 on an unparseable crate root or workspace; 5 on an
//! unreadable one.

use crate::lexer::{LexError, Tok, Token, lex};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Island workspaces (ADR-013, §60.6) scanned when present.
pub const ISLANDS: &[&str] = &["surfaces/mcp", "annex/gymnasium"];
/// Directories whose immediate subdirectories may each be an island workspace.
pub const ISLAND_PARENTS: &[&str] = &["workers"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub krate: String,
    pub file: String,
    pub line: usize,
    pub rule: &'static str,
    pub detail: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub workspaces: Vec<String>,
    pub crates: Vec<String>,
    pub findings: Vec<Finding>,
    pub unparseable: Vec<Finding>,
    pub unreadable: Vec<Finding>,
}

impl Report {
    pub fn exit_code(&self) -> i32 {
        if !self.unreadable.is_empty() {
            5
        } else if !self.unparseable.is_empty() {
            2
        } else if !self.findings.is_empty() {
            8
        } else {
            0
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        let f = |v: &Vec<Finding>| {
            v.iter()
                .map(|x| {
                    serde_json::json!({"crate": x.krate, "file": x.file, "line": x.line, "rule": x.rule,
                                       "detail": x.detail})
                })
                .collect::<Vec<_>>()
        };
        serde_json::json!({
            "lint": "unsafe (L-11)", "workspaces": self.workspaces, "crates": self.crates,
            "findings": f(&self.findings), "unparseable": f(&self.unparseable), "unreadable": f(&self.unreadable),
            "exit": self.exit_code(),
        })
    }
}

/// One crate to lint: its name, directory and crate-root files.
#[derive(Debug, Clone)]
pub struct CrateSpec {
    pub name: String,
    pub dir: PathBuf,
    pub roots: Vec<PathBuf>,
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// The workspace manifests to lint under `root`: the main one and each island present.
pub fn workspace_manifests(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![root.join("Cargo.toml")];
    for island in ISLANDS {
        let m = root.join(island).join("Cargo.toml");
        if m.is_file() {
            out.push(m);
        }
    }
    for parent in ISLAND_PARENTS {
        if let Ok(rd) = std::fs::read_dir(root.join(parent)) {
            let mut subs: Vec<PathBuf> = rd
                .filter_map(|e| e.ok())
                .map(|e| e.path().join("Cargo.toml"))
                .collect();
            subs.sort();
            out.extend(subs.into_iter().filter(|m| m.is_file()));
        }
    }
    out
}

/// The `forl-*` and `xtask` packages of one workspace, from `cargo metadata --no-deps`.
pub fn crates_of(manifest: &Path) -> Result<Vec<CrateSpec>, String> {
    let out = Command::new(cargo())
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()
        .map_err(|e| format!("cannot run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("cargo metadata output is not JSON: {e}"))?;
    let mut specs = Vec::new();
    for p in v["packages"].as_array().cloned().unwrap_or_default() {
        let name = p["name"].as_str().unwrap_or_default().to_string();
        if !(name.starts_with("forl-") || name == "xtask") {
            continue;
        }
        let manifest_path = PathBuf::from(p["manifest_path"].as_str().unwrap_or_default());
        let dir = manifest_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let mut roots = Vec::new();
        for t in p["targets"].as_array().cloned().unwrap_or_default() {
            let kinds: Vec<String> = t["kind"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(|k| k.as_str().map(str::to_string))
                .collect();
            let is_root = kinds.iter().any(|k| {
                matches!(
                    k.as_str(),
                    "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro" | "bin"
                )
            });
            if is_root && let Some(sp) = t["src_path"].as_str() {
                roots.push(PathBuf::from(sp));
            }
        }
        roots.sort();
        roots.dedup();
        specs.push(CrateSpec { name, dir, roots });
    }
    specs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(specs)
}

/// Every `.rs` file of a crate: its directory tree, minus `target/` and nested packages (fixtures included).
pub fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if name == "target" || name.starts_with('.') || p.join("Cargo.toml").is_file() {
                    continue;
                }
                todo.push(p);
            } else if name.ends_with(".rs") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// The lint levels that can name `unsafe_code`.
const LEVELS: &[&str] = &["forbid", "deny", "allow", "expect", "warn"];

/// What an attribute says about `unsafe_code`: `(level, behind_cfg_attr)` for each mention.
fn unsafe_code_levels(content: &[Token]) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let behind = matches!(content.first().map(|t| &t.tok), Some(Tok::Ident(s)) if s == "cfg_attr");
    for (k, t) in content.iter().enumerate() {
        if let Tok::Ident(level) = &t.tok
            && LEVELS.contains(&level.as_str())
            && matches!(content.get(k + 1).map(|t| &t.tok), Some(Tok::Punct('(')))
        {
            let mut depth = 0i32;
            for u in &content[k + 1..] {
                match &u.tok {
                    Tok::Punct('(') => depth += 1,
                    Tok::Punct(')') => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    Tok::Ident(s) if s == "unsafe_code" => out.push((level.clone(), behind)),
                    _ => {}
                }
            }
        }
    }
    out
}

/// One attribute: inner or outer, its line, the brace depth it sits at, and its content tokens.
struct Attr {
    inner: bool,
    line: usize,
    depth: i32,
    content: Vec<Token>,
}

fn attributes(toks: &[Token]) -> Vec<Attr> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut k = 0usize;
    while k < toks.len() {
        match toks[k].tok {
            Tok::Punct('{') => depth += 1,
            Tok::Punct('}') => depth -= 1,
            Tok::Punct('#') => {
                let inner = matches!(toks.get(k + 1).map(|t| &t.tok), Some(Tok::Punct('!')));
                let open = if inner { k + 2 } else { k + 1 };
                if matches!(toks.get(open).map(|t| &t.tok), Some(Tok::Punct('['))) {
                    let mut d = 0i32;
                    let mut end = open;
                    for (m, t) in toks.iter().enumerate().skip(open) {
                        match t.tok {
                            Tok::Punct('[') | Tok::Punct('(') | Tok::Punct('{') => d += 1,
                            Tok::Punct(']') | Tok::Punct(')') | Tok::Punct('}') => {
                                d -= 1;
                                if d == 0 {
                                    end = m;
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    out.push(Attr {
                        inner,
                        line: toks[k].line,
                        depth,
                        content: toks[open + 1..end].to_vec(),
                    });
                    k = end + 1;
                    continue;
                }
            }
            _ => {}
        }
        k += 1;
    }
    out
}

/// Check one file. `is_root` applies the crate-root rule.
pub fn check_source(
    krate: &str,
    file: &str,
    src: &str,
    is_root: bool,
) -> Result<Vec<Finding>, LexError> {
    let toks = lex(src)?;
    let attrs = attributes(&toks);
    let mut out = Vec::new();
    let finding = |line: usize, rule: &'static str, detail: String| Finding {
        krate: krate.to_string(),
        file: file.to_string(),
        line,
        rule,
        detail,
    };
    for a in &attrs {
        for (level, behind) in unsafe_code_levels(&a.content) {
            if matches!(level.as_str(), "allow" | "expect" | "warn") {
                let how = if behind { " behind cfg_attr" } else { "" };
                out.push(finding(
                    a.line,
                    "unsafe_code_allowed",
                    format!("`{level}(unsafe_code)`{how}"),
                ));
            }
        }
    }
    for t in &toks {
        if t.tok == Tok::Ident("unsafe".into()) {
            out.push(finding(
                t.line,
                "unsafe_keyword",
                "the `unsafe` keyword".to_string(),
            ));
        }
    }
    if is_root {
        let crate_level: Vec<&Attr> = attrs.iter().filter(|a| a.inner && a.depth == 0).collect();
        let direct = crate_level.iter().any(|a| {
            unsafe_code_levels(&a.content)
                .iter()
                .any(|(l, behind)| l == "forbid" && !behind)
        });
        if !direct {
            let mut said = false;
            for a in &crate_level {
                for (level, behind) in unsafe_code_levels(&a.content) {
                    if level == "forbid" && behind {
                        out.push(finding(a.line, "forbid_behind_cfg_attr",
                                         "`#![cfg_attr(…, forbid(unsafe_code))]` is conditional; L-11 needs `#![forbid(unsafe_code)]`".into()));
                        said = true;
                    } else if level == "deny" {
                        out.push(finding(a.line, "deny_is_not_forbid",
                                         "`deny(unsafe_code)` can be overridden; L-11 needs `#![forbid(unsafe_code)]`".into()));
                        said = true;
                    }
                }
            }
            if !said {
                out.push(finding(
                    1,
                    "forbid_unsafe_code_missing",
                    "the crate root does not declare `#![forbid(unsafe_code)]`".into(),
                ));
            }
        }
    }
    out.sort_by(|a, b| (a.line, a.rule).cmp(&(b.line, b.rule)));
    Ok(out)
}

/// `p` relative to `root` (both canonicalised when needed), so reports and logs never carry an absolute path.
fn rel(root: &Path, p: &Path) -> String {
    if let Ok(r) = p.strip_prefix(root) {
        return r.to_string_lossy().to_string();
    }
    if let Ok(c) = p.canonicalize()
        && let Ok(r) = c.strip_prefix(root)
    {
        return r.to_string_lossy().to_string();
    }
    p.to_string_lossy().to_string()
}

/// Lint every `forl-*` crate and `xtask` in the workspaces under `root`.
pub fn lint(root: &Path) -> Report {
    let root_buf = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let root = root_buf.as_path();
    let mut report = Report::default();
    for manifest in workspace_manifests(root) {
        let ws = rel(root, &manifest);
        if !manifest.is_file() {
            report.unreadable.push(Finding {
                krate: "-".into(),
                file: ws,
                line: 0,
                rule: "workspace_unreadable",
                detail: "no Cargo.toml".into(),
            });
            continue;
        }
        let specs = match crates_of(&manifest) {
            Ok(s) => s,
            Err(e) => {
                report.unparseable.push(Finding {
                    krate: "-".into(),
                    file: ws,
                    line: 0,
                    rule: "workspace_unparseable",
                    detail: e,
                });
                continue;
            }
        };
        report.workspaces.push(ws);
        for spec in specs {
            report.crates.push(spec.name.clone());
            let mut files = rust_files(&spec.dir);
            for r in &spec.roots {
                if !files.contains(r) {
                    files.push(r.clone());
                }
            }
            for f in files {
                let is_root = spec.roots.contains(&f);
                let name = rel(root, &f);
                let src = match std::fs::read(&f).map(String::from_utf8) {
                    Ok(Ok(s)) => s,
                    Ok(Err(_)) => {
                        report.unparseable.push(Finding {
                            krate: spec.name.clone(),
                            file: name,
                            line: 0,
                            rule: "not_utf8",
                            detail: "the file is not UTF-8".into(),
                        });
                        continue;
                    }
                    Err(e) => {
                        report.unreadable.push(Finding {
                            krate: spec.name.clone(),
                            file: name,
                            line: 0,
                            rule: if is_root {
                                "crate_root_unreadable"
                            } else {
                                "file_unreadable"
                            },
                            detail: e.to_string(),
                        });
                        continue;
                    }
                };
                match check_source(&spec.name, &name, &src, is_root) {
                    Ok(mut fs) => report.findings.append(&mut fs),
                    Err(e) => report.unparseable.push(Finding {
                        krate: spec.name.clone(),
                        file: name,
                        line: e.line,
                        rule: if is_root {
                            "crate_root_unparseable"
                        } else {
                            "file_unparseable"
                        },
                        detail: e.what,
                    }),
                }
            }
        }
    }
    report.crates.sort();
    report.crates.dedup();
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(src: &str, root: bool) -> Vec<&'static str> {
        check_source("forl-x", "src/lib.rs", src, root)
            .unwrap()
            .into_iter()
            .map(|f| f.rule)
            .collect()
    }

    #[test]
    fn honest_root_is_clean() {
        assert!(rules("//! docs\n#![forbid(unsafe_code)]\npub fn f() {}\n", true).is_empty());
        assert!(rules("#![forbid(missing_docs, unsafe_code)]\n", true).is_empty());
    }

    #[test]
    fn each_planted_variant_is_a_finding() {
        assert_eq!(
            rules("#![deny(unsafe_code)]\n", true),
            vec!["deny_is_not_forbid"]
        );
        assert_eq!(
            rules("#![cfg_attr(feature = \"x\", forbid(unsafe_code))]\n", true),
            vec!["forbid_behind_cfg_attr"]
        );
        assert_eq!(
            rules("pub fn f() {}\n", true),
            vec!["forbid_unsafe_code_missing"]
        );
        assert_eq!(
            rules(
                "#![forbid(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n",
                true
            ),
            vec!["unsafe_code_allowed"]
        );
        assert_eq!(
            rules("#![forbid(unsafe_code)]\nfn f() { unsafe { g() } }\n", true),
            vec!["unsafe_keyword"]
        );
        assert_eq!(
            rules("#![forbid(unsafe_code)]\nunsafe impl Send for X {}\n", true),
            vec!["unsafe_keyword"]
        );
    }

    #[test]
    fn inner_attribute_of_an_inline_module_does_not_count_for_the_root() {
        assert_eq!(
            rules("mod m {\n#![forbid(unsafe_code)]\n}\n", true),
            vec!["forbid_unsafe_code_missing"]
        );
    }

    #[test]
    fn non_root_files_need_no_forbid_but_are_still_scanned() {
        assert!(rules("pub fn f() {}\n", false).is_empty());
        assert_eq!(
            rules("#[expect(unsafe_code)]\nfn f() {}\n", false),
            vec!["unsafe_code_allowed"]
        );
    }

    #[test]
    fn mentions_in_comments_and_strings_are_ignored() {
        assert!(rules("#![forbid(unsafe_code)]\n// #[allow(unsafe_code)] unsafe\nconst S: &str = \"unsafe { }\";\n", true).is_empty());
    }
}
