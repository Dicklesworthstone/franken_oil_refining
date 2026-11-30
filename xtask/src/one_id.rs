//! INV-RT-01 and L-4/L-5 at WK0 (plan §58.8, §60.5; BD-021).
//!
//! - Exactly one `asupersync` package id in the main closure: registry `=0.7.0`, with no path, git or other-source
//!   duplicate at any version.
//! - Only `forl-runtime` names it (INV-RT-02, L-4).
//! - Its `sqlite` feature is never enabled (L-5).
//!
//! BD-025's `xtask check-deps` extends this with the full ban list; this module is the WK0 core it cites.

use serde_json::Value;

/// The one admitted asupersync version (§58.1, FD-01).
pub const ASUPERSYNC_VERSION: &str = "0.7.0";
/// The only crate allowed to name asupersync (§60.2, L-4).
pub const RUNTIME_CRATE: &str = "forl-runtime";
/// Source strings `cargo metadata` uses for crates.io (git index and sparse index).
pub const CRATES_IO: &[&str] = &[
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkgId {
    pub id: String,
    pub version: String,
    pub source: String,
}

#[derive(Debug, Default)]
pub struct OneIdReport {
    pub asupersync: Vec<PkgId>,
    /// Workspace members whose manifest lists asupersync (any dependency kind, renamed or not).
    pub namers: Vec<String>,
    pub enabled_features: Vec<String>,
    pub problems: Vec<String>,
}

impl OneIdReport {
    pub fn exit_code(&self) -> i32 {
        if self.problems.is_empty() { 0 } else { 8 }
    }

    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "check": "one asupersync id (INV-RT-01, L-4, L-5)",
            "asupersync": self.asupersync.iter()
                .map(|p| serde_json::json!({"id": p.id, "version": p.version, "source": p.source}))
                .collect::<Vec<_>>(),
            "namers": self.namers, "enabled_features": self.enabled_features, "problems": self.problems,
            "exit": self.exit_code(),
        })
    }
}

/// Check the output of `cargo metadata --format-version 1` (with dependencies resolved).
pub fn check_metadata(meta: &Value) -> Result<OneIdReport, String> {
    let packages = meta["packages"]
        .as_array()
        .ok_or("metadata has no `packages` array")?;
    let members: Vec<&str> = meta["workspace_members"]
        .as_array()
        .ok_or("metadata has no `workspace_members` array")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut r = OneIdReport::default();
    for p in packages {
        let name = p["name"].as_str().unwrap_or_default();
        let id = p["id"].as_str().unwrap_or_default().to_string();
        if name == "asupersync" {
            r.asupersync.push(PkgId {
                id: id.clone(),
                version: p["version"].as_str().unwrap_or_default().to_string(),
                source: p["source"].as_str().unwrap_or("(path)").to_string(),
            });
        }
        if members.contains(&id.as_str()) {
            let deps = p["dependencies"].as_array().cloned().unwrap_or_default();
            if deps
                .iter()
                .any(|d| d["name"].as_str() == Some("asupersync"))
            {
                r.namers.push(name.to_string());
            }
        }
    }
    r.namers.sort();
    r.namers.dedup();
    match r.asupersync.len() {
        0 => r
            .problems
            .push("no asupersync package in the closure (the workspace pin is not used)".into()),
        1 => {
            let p = &r.asupersync[0];
            if p.version != ASUPERSYNC_VERSION {
                r.problems.push(format!(
                    "asupersync {} resolved; the pin is ={ASUPERSYNC_VERSION}",
                    p.version
                ));
            }
            if !CRATES_IO.contains(&p.source.as_str()) {
                r.problems.push(format!(
                    "asupersync comes from `{}`, not the crates.io registry",
                    p.source
                ));
            }
        }
        n => {
            let ids: Vec<&str> = r.asupersync.iter().map(|p| p.id.as_str()).collect();
            r.problems.push(format!(
                "{n} asupersync package ids (INV-RT-01 allows one): {}",
                ids.join(" | ")
            ));
        }
    }
    for n in &r.namers {
        if n != RUNTIME_CRATE {
            r.problems.push(format!(
                "`{n}` names asupersync; only `{RUNTIME_CRATE}` may (L-4)"
            ));
        }
    }
    if let Some(nodes) = meta["resolve"]["nodes"].as_array() {
        for node in nodes {
            let id = node["id"].as_str().unwrap_or_default();
            if r.asupersync.iter().any(|p| p.id == id) {
                for f in node["features"].as_array().cloned().unwrap_or_default() {
                    if let Some(f) = f.as_str() {
                        r.enabled_features.push(f.to_string());
                        if f == "sqlite" {
                            r.problems.push(format!(
                                "asupersync feature `sqlite` is enabled on {id} (L-5)"
                            ));
                        }
                    }
                }
            }
        }
    } else {
        r.problems
            .push("metadata has no `resolve` graph (run without --no-deps)".into());
    }
    r.enabled_features.sort();
    r.enabled_features.dedup();
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(pkgs: Value, members: Value, nodes: Value) -> Value {
        serde_json::json!({"packages": pkgs, "workspace_members": members, "resolve": {"nodes": nodes}})
    }

    const REG: &str = "registry+https://github.com/rust-lang/crates.io-index";

    #[test]
    fn honest_single_registry_id_passes() {
        let m = meta(
            serde_json::json!([
                {"name": "forl-runtime", "id": "rt", "version": "0.0.0", "source": null,
                 "dependencies": [{"name": "asupersync"}]},
                {"name": "asupersync", "id": "as", "version": "0.7.0", "source": REG, "dependencies": []}
            ]),
            serde_json::json!(["rt"]),
            serde_json::json!([{"id": "as", "features": ["std"]}]),
        );
        let r = check_metadata(&m).unwrap();
        assert_eq!(r.exit_code(), 0, "{:?}", r.problems);
    }

    #[test]
    fn duplicate_wrong_namer_and_sqlite_are_named() {
        let m = meta(
            serde_json::json!([
                {"name": "forl-types", "id": "ty", "version": "0.0.0", "source": null,
                 "dependencies": [{"name": "asupersync"}]},
                {"name": "asupersync", "id": "as1", "version": "0.7.0", "source": REG, "dependencies": []},
                {"name": "asupersync", "id": "as2", "version": "0.7.0", "source": null, "dependencies": []}
            ]),
            serde_json::json!(["ty"]),
            serde_json::json!([{"id": "as1", "features": ["sqlite"]}]),
        );
        let r = check_metadata(&m).unwrap();
        let all = r.problems.join("\n");
        assert!(all.contains("as1 | as2"), "{all}");
        assert!(all.contains("`forl-types` names asupersync"), "{all}");
        assert!(all.contains("`sqlite`"), "{all}");
        assert_eq!(r.exit_code(), 8);
    }
}
