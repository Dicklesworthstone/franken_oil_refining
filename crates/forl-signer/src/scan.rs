//! Reverse-dependency & island workspace custody scan (`BD-083`, `INV-WAR-7`, `INV-SEC-01`, `X2 #109`).
//!
//! Verifies across the main workspace and every declared island workspace that ZERO agent-facing
//! binaries have a normal or build dependency path reaching `forl-signer`. Fails closed on empty
//! scope lists, missing required M0 binaries (`forl-cli`, `forl-fsim-worker`), unexpected Cargo
//! errors (e.g. missing island lockfile), or any reverse path into `forl-signer`.

use crate::custody::{rows, text_of};
use forl_types::{Digest32, JsonValue};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Required M0 agent-facing binary scope list (`BD-083`: must never be omitted -> no vacuous pass).
pub const REQUIRED_M0_BINARIES: [&str; 2] = ["forl-cli", "forl-fsim-worker"];

/// One entry in the checked-in agent-facing binary scope file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentBinarySpec {
    pub name: String,
    pub manifest: String,
    pub phase: String,
    pub island: bool,
}

/// Outcome of scanning one agent-facing binary against `forl-signer`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BinaryScanResult {
    pub name: String,
    pub manifest: String,
    pub phase: String,
    pub island: bool,
    pub status: String,
    pub passed: bool,
    pub cargo_tree_digest: Digest32,
    pub edge_path: Option<String>,
    pub detail: String,
}

/// Overall result of running the custody reverse-dependency scan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustodyScanReport {
    pub passed: bool,
    pub entries: Vec<BinaryScanResult>,
    pub errors: Vec<String>,
}

impl CustodyScanReport {
    pub fn to_json_value(&self) -> JsonValue {
        let entries = self
            .entries
            .iter()
            .map(|e| {
                let mut fields = vec![
                    ("name".into(), JsonValue::String(e.name.clone())),
                    ("manifest".into(), JsonValue::String(e.manifest.clone())),
                    ("phase".into(), JsonValue::String(e.phase.clone())),
                    ("island".into(), JsonValue::Bool(e.island)),
                    ("status".into(), JsonValue::String(e.status.clone())),
                    ("passed".into(), JsonValue::Bool(e.passed)),
                    (
                        "cargo_tree_digest".into(),
                        JsonValue::String(e.cargo_tree_digest.to_string()),
                    ),
                    ("detail".into(), JsonValue::String(e.detail.clone())),
                ];
                if let Some(path) = &e.edge_path {
                    fields.push(("edge_path".into(), JsonValue::String(path.clone())));
                }
                JsonValue::Object(fields)
            })
            .collect();
        let errors = self
            .errors
            .iter()
            .map(|s| JsonValue::String(s.clone()))
            .collect();
        JsonValue::Object(vec![
            (
                "schema".into(),
                JsonValue::String("forl.signer.custody-scan.v1".into()),
            ),
            ("passed".into(), JsonValue::Bool(self.passed)),
            ("entries".into(), JsonValue::Array(entries)),
            ("errors".into(), JsonValue::Array(errors)),
        ])
    }
}

/// Parse a checked-in agent-facing binary scope TOML file (`[[binary]]` tables).
pub fn parse_scope_file(path: &Path) -> Result<Vec<AgentBinarySpec>, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("failed to read scope file {}: {e}", path.display()))?;
    parse_scope_toml(&text)
}

pub fn parse_scope_toml(toml: &str) -> Result<Vec<AgentBinarySpec>, String> {
    let read = |row: &BTreeMap<&str, &str>| {
        let need = |key: &str| {
            text_of(row, key)
                .map(str::to_owned)
                .ok_or_else(|| format!("a [[binary]] row needs `{key}`, a text that is not blank"))
        };
        Ok(AgentBinarySpec {
            name: need("name")?,
            manifest: need("manifest")?,
            phase: need("phase")?,
            island: match row.get("island").copied() {
                None | Some("false") => false,
                Some("true") => true,
                Some(other) => return Err(format!("invalid bool for island: `{other}`")),
            },
        })
    };
    rows(toml, "[[binary]]").iter().map(read).collect()
}

/// Validate that the scope list is non-empty and includes every required M0 binary (no vacuous pass).
pub fn validate_m0_scope_complete(specs: &[AgentBinarySpec]) -> Result<(), String> {
    if specs.is_empty() {
        return Err("agent-facing binary scope list is empty (vacuous pass refused)".into());
    }
    let names: BTreeSet<&str> = specs.iter().map(|s| s.name.as_str()).collect();
    for req in REQUIRED_M0_BINARIES {
        if !names.contains(req) {
            return Err(format!(
                "agent-facing binary scope list omits required M0 binary `{req}` (vacuous pass refused)"
            ));
        }
    }
    Ok(())
}

/// Run the reverse-dependency & island scan across every declared binary in `specs`.
pub fn run_custody_scan(
    workspace_root: &Path,
    specs: &[AgentBinarySpec],
    enforce_m0_completeness: bool,
    allow_uncreated_manifests: bool,
) -> CustodyScanReport {
    let mut errors = Vec::new();
    if enforce_m0_completeness && let Err(e) = validate_m0_scope_complete(specs) {
        errors.push(e);
        return CustodyScanReport {
            passed: false,
            entries: Vec::new(),
            errors,
        };
    }
    if specs.is_empty() {
        errors.push("agent-facing binary scope list is empty".into());
        return CustodyScanReport {
            passed: false,
            entries: Vec::new(),
            errors,
        };
    }

    let mut entries = Vec::with_capacity(specs.len());
    for spec in specs {
        let manifest_path = workspace_root.join(&spec.manifest);
        let result = scan_one_binary(spec, &manifest_path, allow_uncreated_manifests);
        if !result.passed {
            errors.push(format!(
                "{} ({}): {}",
                result.name, result.manifest, result.detail
            ));
        }
        entries.push(result);
    }

    let passed = errors.is_empty() && entries.iter().all(|e| e.passed);
    CustodyScanReport {
        passed,
        entries,
        errors,
    }
}

fn scan_one_binary(
    spec: &AgentBinarySpec,
    manifest_path: &Path,
    allow_uncreated_manifests: bool,
) -> BinaryScanResult {
    if !manifest_path.exists() {
        if allow_uncreated_manifests {
            return BinaryScanResult {
                name: spec.name.clone(),
                manifest: spec.manifest.clone(),
                phase: spec.phase.clone(),
                island: spec.island,
                status: "absent_uncreated".into(),
                passed: true,
                cargo_tree_digest: Digest32::of("forl.signer.tree.v1", b"absent_uncreated"),
                edge_path: None,
                detail: format!(
                    "manifest `{}` not yet created on disk (recorded absent_uncreated)",
                    spec.manifest
                ),
            };
        }
        return BinaryScanResult {
            name: spec.name.clone(),
            manifest: spec.manifest.clone(),
            phase: spec.phase.clone(),
            island: spec.island,
            status: "error".into(),
            passed: false,
            cargo_tree_digest: Digest32::of("forl.signer.tree.v1", b"missing_manifest"),
            edge_path: None,
            detail: format!("manifest `{}` does not exist", spec.manifest),
        };
    }

    let cargo_bin = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(&cargo_bin)
        .args([
            "tree",
            "--offline",
            "--locked",
            "--manifest-path",
            &manifest_path.to_string_lossy(),
            "-i",
            "forl-signer",
            "-e",
            "normal,build",
        ])
        .output();

    let output = match out {
        Ok(o) => o,
        Err(e) => {
            return BinaryScanResult {
                name: spec.name.clone(),
                manifest: spec.manifest.clone(),
                phase: spec.phase.clone(),
                island: spec.island,
                status: "error".into(),
                passed: false,
                cargo_tree_digest: Digest32::of("forl.signer.tree.v1", e.to_string().as_bytes()),
                edge_path: None,
                detail: format!("failed to execute cargo tree: {e}"),
            };
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    // The tree alone, where there is one: cargo's other messages differ from run to run.
    let said = if output.status.success() {
        &stdout
    } else {
        &stderr
    };
    let digest = Digest32::of("forl.signer.tree.v1", said.as_bytes());

    if !output.status.success() {
        // In an island (or non-signer workspace), "did not match any packages" means `forl-signer`
        // is completely absent from that workspace's dependency graph -> PASS (`absent`).
        // Any OTHER cargo error (e.g. missing Cargo.lock, malformed manifest) FAILS the scan!
        if stderr.contains("package ID specification `forl-signer` did not match any packages") {
            return BinaryScanResult {
                name: spec.name.clone(),
                manifest: spec.manifest.clone(),
                phase: spec.phase.clone(),
                island: spec.island,
                status: "absent".into(),
                passed: true,
                cargo_tree_digest: digest,
                edge_path: None,
                detail: "forl-signer absent from workspace dependency graph".into(),
            };
        }
        return BinaryScanResult {
            name: spec.name.clone(),
            manifest: spec.manifest.clone(),
            phase: spec.phase.clone(),
            island: spec.island,
            status: "cargo_error".into(),
            passed: false,
            cargo_tree_digest: digest,
            edge_path: None,
            detail: format!("cargo tree failed: {}", stderr.trim()),
        };
    }

    // Parse inverted `cargo tree -i forl-signer` lines:
    // A sole signer root (`forl-signer v0.0.0 (...)`) with zero children means ZERO reverse dependents!
    // Any child line (e.g., `├── forl-cli v0.0.0` or `└── ...`) is a reverse dependency path!
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return BinaryScanResult {
            name: spec.name.clone(),
            manifest: spec.manifest.clone(),
            phase: spec.phase.clone(),
            island: spec.island,
            status: "cargo_error".into(),
            passed: false,
            cargo_tree_digest: digest,
            edge_path: None,
            detail: "cargo tree returned empty output unexpectedly (fail closed)".into(),
        };
    }
    let mut reverse_edges: Vec<String> = Vec::new();
    for line in &lines {
        let trimmed = line.trim();
        if trimmed.starts_with("forl-signer ") {
            continue;
        }
        // Any non-root line in `-i forl-signer` is a reverse importer or build-edge dependent.
        reverse_edges.push(trimmed.to_owned());
    }

    if !reverse_edges.is_empty() {
        let joined = reverse_edges.join(" | ");
        return BinaryScanResult {
            name: spec.name.clone(),
            manifest: spec.manifest.clone(),
            phase: spec.phase.clone(),
            island: spec.island,
            status: "reverse_edge_found".into(),
            passed: false,
            cargo_tree_digest: digest,
            edge_path: Some(joined.clone()),
            detail: format!(
                "INC0 custody violation: reverse dependency path to forl-signer: {joined}"
            ),
        };
    }

    BinaryScanResult {
        name: spec.name.clone(),
        manifest: spec.manifest.clone(),
        phase: spec.phase.clone(),
        island: spec.island,
        status: "empty".into(),
        passed: true,
        cargo_tree_digest: digest,
        edge_path: None,
        detail: "zero normal/build reverse paths to forl-signer (sole signer root)".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: &str =
        "[[binary]]\nname = \"forl-cli\"\nmanifest = \"Cargo.toml\"\nphase = \"M0\"\n";

    #[test]
    fn a_scope_file_reads_whole_or_not_at_all() {
        let spec = |name: &str, island| AgentBinarySpec {
            name: name.into(),
            manifest: "Cargo.toml".into(),
            phase: "M0".into(),
            island,
        };
        let worker = ROW.replace("forl-cli", "forl-fsim-worker");
        let (cli, far) = (spec("forl-cli", false), spec("forl-fsim-worker", true));
        for (toml, want) in [
            (String::new(), vec![]),
            (ROW.into(), vec![cli.clone()]),
            (format!("{ROW}island = false\n"), vec![cli.clone()]),
            (
                format!("schema_version = 1\n# two\n{ROW}\n{worker}island = true # apart\n"),
                vec![cli.clone(), far.clone()],
            ),
            // A comment behind the table's name does not hide the row, and another table's keys are not the row's.
            (
                ROW.replace("[[binary]]", "[[binary]] # the CLI") + "[notes]\nname = \"x\"\n",
                vec![cli],
            ),
        ] {
            assert_eq!(parse_scope_toml(&toml), Ok(want), "{toml}");
        }
        for bad in [
            ROW.replace("name = \"forl-cli\"\n", ""),
            ROW.replace("\"forl-cli\"", "\" \""),
            ROW.replace("\"forl-cli\"", "forl-cli"),
            ROW.replace("\"Cargo.toml\"", "\"\""),
            ROW.replace("phase = \"M0\"\n", ""),
            format!("{ROW}island = \"true\"\n"),
            format!("{ROW}island = yes\n"),
        ] {
            assert!(parse_scope_toml(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_scan_of_nothing_never_passes() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let specs = parse_scope_toml(ROW).expect("a scope");
        assert!(validate_m0_scope_complete(&[]).is_err_and(|e| e.contains("empty")));
        assert!(validate_m0_scope_complete(&specs).is_err_and(|e| e.contains("forl-fsim-worker")));
        for enforce in [true, false] {
            let report = run_custody_scan(here, &[], enforce, true);
            assert!(!report.passed && report.entries.is_empty());
            assert!(report.errors[0].contains("empty"), "{:?}", report.errors);
        }
        // A program that is not there yet passes only if the caller allows it, and the report says what it is.
        let specs = parse_scope_toml(&ROW.replace("Cargo.toml", "no/Cargo.toml")).expect("a scope");
        for allow in [true, false] {
            let report = run_custody_scan(here, &specs, false, allow);
            assert_eq!(report.passed, allow);
            assert_eq!(report.errors.is_empty(), allow);
            let status = if allow { "absent_uncreated" } else { "error" };
            assert_eq!(report.entries[0].status, status);
            assert_eq!(report.entries[0].passed, allow);
            let json = report.to_json_value();
            assert_eq!(json.get("passed"), Some(&JsonValue::Bool(allow)));
        }
    }
}
