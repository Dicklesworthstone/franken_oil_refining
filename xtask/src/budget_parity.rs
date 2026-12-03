//! `xtask check-budget-parity`: AST field-for-field parity check between S0
//! `forl_wire::JobBudgetDecl` and S1 `forl_runtime::JobBudgetDecl` (P1 ruling S1 G02-44; BD-045).
//!
//! Verifies both top-level `JobBudgetDecl` fields and nested struct fields
//! (`RetryPolicyDecl` <-> `RetryPolicy`, `ScratchQuotaDecl` <-> `ScratchQuota`), including
//! field names, ordering, and types, without introducing any dependency edge between
//! `forl-wire` (S0) and `forl-runtime` (S1).
//!
//! Exits per §69.7 with NO `FORL-REF` code printed:
//! - `0`: exact parity;
//! - `8`: any top-level or nested field/type drift;
//! - `2`: malformed Rust source file;
//! - `5`: unreadable source file.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use syn::{Fields, Item};

pub const SCHEMA: &str = "forl.budget_parity.v1";
pub const WIRE_BUDGET_REL: &str = "crates/forl-wire/src/budget.rs";
pub const RUNTIME_BUDGET_REL: &str = "crates/forl-runtime/src/budget.rs";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DriftFinding {
    pub pair: String,
    pub field: String,
    pub wire: String,
    pub runtime: String,
    pub detail: String,
}

impl DriftFinding {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": "finding",
            "rule": "JobBudgetDecl parity",
            "pair": self.pair,
            "field": self.field,
            "wire": self.wire,
            "runtime": self.runtime,
            "detail": self.detail,
        })
    }
}

fn compact_ty(ty: &syn::Type) -> String {
    crate::check_claims::fmt_type(ty)
}

type StructFieldsMap = BTreeMap<String, Vec<(String, String)>>;

/// Extract `struct Name { field: Type, ... }` definitions from a Rust source file.
fn extract_structs(source: &str, label: &str) -> Result<StructFieldsMap, (i32, String)> {
    let ast =
        syn::parse_file(source).map_err(|e| (2, format!("malformed Rust source {label}: {e}")))?;
    let mut structs = BTreeMap::new();
    for item in ast.items {
        let Item::Struct(st) = item else {
            continue;
        };
        let Fields::Named(named) = st.fields else {
            continue;
        };
        let fields = named
            .named
            .into_iter()
            .filter_map(|f| {
                let name = f.ident?.to_string();
                let ty = compact_ty(&f.ty);
                Some((name, ty))
            })
            .collect();
        structs.insert(st.ident.to_string(), fields);
    }
    Ok(structs)
}

/// Normalize mirror type names between S0 `forl-wire` and S1 `forl-runtime`.
fn normalize_wire_ty(ty: &str) -> &str {
    match ty {
        "RetryPolicyDecl" => "RetryPolicy",
        "ScratchQuotaDecl" => "ScratchQuota",
        other => other,
    }
}

/// Compare parsed `forl-wire` and `forl-runtime` budget source texts.
pub fn check_sources(
    wire_src: &str,
    runtime_src: &str,
) -> Result<Vec<DriftFinding>, (i32, String)> {
    let wire = extract_structs(wire_src, WIRE_BUDGET_REL)?;
    let runtime = extract_structs(runtime_src, RUNTIME_BUDGET_REL)?;
    let mut findings = Vec::new();

    let pairs = [
        ("JobBudgetDecl", "JobBudgetDecl"),
        ("RetryPolicyDecl", "RetryPolicy"),
        ("ScratchQuotaDecl", "ScratchQuota"),
    ];

    for (w_name, r_name) in pairs {
        let pair_label = format!("{w_name}<->{r_name}");
        let (Some(w_fields), Some(r_fields)) = (wire.get(w_name), runtime.get(r_name)) else {
            findings.push(DriftFinding {
                pair: pair_label,
                field: "<struct>".into(),
                wire: if wire.contains_key(w_name) {
                    "present"
                } else {
                    "missing"
                }
                .into(),
                runtime: if runtime.contains_key(r_name) {
                    "present"
                } else {
                    "missing"
                }
                .into(),
                detail: format!("required mirror struct pair ({w_name}, {r_name}) missing"),
            });
            continue;
        };

        let w_map: BTreeMap<&str, &str> = w_fields
            .iter()
            .map(|(k, v)| (k.as_str(), normalize_wire_ty(v.as_str())))
            .collect();
        let r_map: BTreeMap<&str, &str> = r_fields
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();

        for (k, w_ty) in &w_map {
            match r_map.get(k) {
                None => findings.push(DriftFinding {
                    pair: pair_label.clone(),
                    field: (*k).to_string(),
                    wire: (*w_ty).to_string(),
                    runtime: "<missing>".into(),
                    detail: format!(
                        "field `{k}` exists in forl-wire::{w_name} but not forl-runtime::{r_name}"
                    ),
                }),
                Some(r_ty) if r_ty != w_ty => findings.push(DriftFinding {
                    pair: pair_label.clone(),
                    field: (*k).to_string(),
                    wire: (*w_ty).to_string(),
                    runtime: (*r_ty).to_string(),
                    detail: format!("field `{k}` type drift: wire={w_ty} vs runtime={r_ty}"),
                }),
                Some(_) => {}
            }
        }
        for (k, r_ty) in &r_map {
            if !w_map.contains_key(k) {
                findings.push(DriftFinding {
                    pair: pair_label.clone(),
                    field: (*k).to_string(),
                    wire: "<missing>".into(),
                    runtime: (*r_ty).to_string(),
                    detail: format!(
                        "field `{k}` exists in forl-runtime::{r_name} but not forl-wire::{w_name}"
                    ),
                });
            }
        }

        // Also enforce identical field ordering when field sets match.
        if w_map.len() == r_map.len() && w_map.keys().eq(r_map.keys()) {
            let w_order: Vec<&str> = w_fields.iter().map(|(k, _)| k.as_str()).collect();
            let r_order: Vec<&str> = r_fields.iter().map(|(k, _)| k.as_str()).collect();
            if w_order != r_order {
                findings.push(DriftFinding {
                    pair: pair_label,
                    field: "<order>".into(),
                    wire: w_order.join(","),
                    runtime: r_order.join(","),
                    detail: "field declaration order drifted between wire and runtime mirrors"
                        .into(),
                });
            }
        }
    }

    findings.sort();
    Ok(findings)
}

/// Run the parity check over `root`.
pub fn check_workspace(root: &Path) -> Result<Vec<DriftFinding>, (i32, String)> {
    let wire_path = root.join(WIRE_BUDGET_REL);
    let runtime_path = root.join(RUNTIME_BUDGET_REL);
    let wire_src = std::fs::read_to_string(&wire_path)
        .map_err(|e| (5, format!("unreadable {}: {e}", wire_path.display())))?;
    let runtime_src = std::fs::read_to_string(&runtime_path)
        .map_err(|e| (5, format!("unreadable {}: {e}", runtime_path.display())))?;
    check_sources(&wire_src, &runtime_src)
}
