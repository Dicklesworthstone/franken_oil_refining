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

use crate::check_claims::fmt_expr_compact;
use crate::deps_source::attrs_mark_test;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use syn::{Fields, GenericArgument, Item, PathArguments, ReturnType, Type};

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

/// Format a field type normalized for cross-crate mirror comparison:
/// strips qualifying module prefixes (e.g. `forl_types::WorkUnits` -> `WorkUnits`),
/// preserves exact array lengths and generic arguments, and on the wire side normalizes
/// mirror struct names (`RetryPolicyDecl` -> `RetryPolicy`, `ScratchQuotaDecl` -> `ScratchQuota`).
fn normalize_ty(ty: &Type, is_wire: bool) -> String {
    match ty {
        Type::Path(tp) => {
            let Some(last) = tp.path.segments.last() else {
                return "_".into();
            };
            let raw_name = last.ident.to_string();
            let mut s = if is_wire {
                match raw_name.as_str() {
                    "RetryPolicyDecl" => "RetryPolicy".to_string(),
                    "ScratchQuotaDecl" => "ScratchQuota".to_string(),
                    _ => raw_name,
                }
            } else {
                raw_name
            };
            match &last.arguments {
                PathArguments::AngleBracketed(ab) => {
                    let args: Vec<String> = ab
                        .args
                        .iter()
                        .map(|a| match a {
                            GenericArgument::Type(t) => normalize_ty(t, is_wire),
                            GenericArgument::Lifetime(l) => format!("'{}", l.ident),
                            GenericArgument::Const(e) => fmt_expr_compact(e),
                            GenericArgument::AssocType(at) => {
                                format!("{} = {}", at.ident, normalize_ty(&at.ty, is_wire))
                            }
                            _ => "_".into(),
                        })
                        .collect();
                    s.push('<');
                    s.push_str(&args.join(", "));
                    s.push('>');
                }
                PathArguments::Parenthesized(p) => {
                    let ins: Vec<String> =
                        p.inputs.iter().map(|t| normalize_ty(t, is_wire)).collect();
                    s.push('(');
                    s.push_str(&ins.join(", "));
                    s.push(')');
                    if let ReturnType::Type(_, out_ty) = &p.output {
                        s.push_str(" -> ");
                        s.push_str(&normalize_ty(out_ty, is_wire));
                    }
                }
                PathArguments::None => {}
            }
            s
        }
        Type::Reference(r) => {
            let mut s = String::from("&");
            if let Some(lt) = &r.lifetime {
                s.push('\'');
                s.push_str(&lt.ident.to_string());
                s.push(' ');
            }
            if r.mutability.is_some() {
                s.push_str("mut ");
            }
            s.push_str(&normalize_ty(&r.elem, is_wire));
            s
        }
        Type::Slice(s) => format!("[{}]", normalize_ty(&s.elem, is_wire)),
        Type::Array(a) => format!(
            "[{}; {}]",
            normalize_ty(&a.elem, is_wire),
            fmt_expr_compact(&a.len)
        ),
        Type::Tuple(t) => {
            let elems: Vec<String> = t.elems.iter().map(|e| normalize_ty(e, is_wire)).collect();
            format!("({})", elems.join(", "))
        }
        Type::Group(g) => normalize_ty(&g.elem, is_wire),
        Type::Paren(p) => format!("({})", normalize_ty(&p.elem, is_wire)),
        Type::Never(_) => "!".into(),
        _ => "_".into(),
    }
}

type StructFieldsMap = BTreeMap<String, Vec<(String, String)>>;

/// Extract non-test `struct Name { field: Type, ... }` definitions from a Rust source file.
fn extract_structs(
    source: &str,
    label: &str,
    is_wire: bool,
) -> Result<StructFieldsMap, (i32, String)> {
    let ast =
        syn::parse_file(source).map_err(|e| (2, format!("malformed Rust source {label}: {e}")))?;
    let mut structs = BTreeMap::new();
    for item in ast.items {
        let Item::Struct(st) = item else {
            continue;
        };
        if attrs_mark_test(&st.attrs) {
            continue;
        }
        let Fields::Named(named) = st.fields else {
            continue;
        };
        let name = st.ident.to_string();
        if structs.contains_key(&name) {
            return Err((
                2,
                format!("malformed Rust source {label}: duplicate struct `{name}`"),
            ));
        }
        let fields = named
            .named
            .into_iter()
            .filter_map(|f| {
                let field_name = f.ident?.to_string();
                let ty = normalize_ty(&f.ty, is_wire);
                Some((field_name, ty))
            })
            .collect();
        structs.insert(name, fields);
    }
    Ok(structs)
}

/// Compare parsed `forl-wire` and `forl-runtime` budget source texts.
pub fn check_sources(
    wire_src: &str,
    runtime_src: &str,
) -> Result<Vec<DriftFinding>, (i32, String)> {
    let wire = extract_structs(wire_src, WIRE_BUDGET_REL, true)?;
    let runtime = extract_structs(runtime_src, RUNTIME_BUDGET_REL, false)?;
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
            .map(|(k, v)| (k.as_str(), v.as_str()))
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
