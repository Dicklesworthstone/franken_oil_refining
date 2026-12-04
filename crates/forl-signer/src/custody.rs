//! `OPEN-OWN-19` production-operation custody gate (`BD-083`, `P1 G03-I28 / G10-I9`).
//!
//! While `registries/owner_rulings.toml` shows `OPEN-OWN-19` unruled (or if the registry is
//! missing/unreadable), `create_production_key`, `run_production_ceremony`, and
//! `activate_signature_slot` ALWAYS refuse `304 custody_adr_missing` (exit 7), naming both
//! the refused operation and `OPEN-OWN-19`.

use forl_types::{Fix, Refusal, RefusalPayload, refusal_catalogue};
use std::fs;
use std::path::Path;

/// Operations blocked by `OPEN-OWN-19` until an owner ADR lands (§60.9, §69.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProductionOp {
    CreateProductionKey,
    RunProductionCeremony,
    ActivateSignatureSlot,
}

impl ProductionOp {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CreateProductionKey => "create_production_key",
            Self::RunProductionCeremony => "run_production_ceremony",
            Self::ActivateSignatureSlot => "activate_signature_slot",
        }
    }
}

/// Outcome of reading `OPEN-OWN-19` from `registries/owner_rulings.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpenOwn19Status {
    Unruled { status: String },
    Ruled { adr: String },
}

/// Read `OPEN-OWN-19` status from `owner_rulings_path` (fails closed as `Unruled` on any absence).
pub fn read_open_own_19_status(owner_rulings_path: &Path) -> OpenOwn19Status {
    let Ok(text) = fs::read_to_string(owner_rulings_path) else {
        return OpenOwn19Status::Unruled {
            status: "UnreadableOrMissing".into(),
        };
    };
    parse_open_own_19_from_toml(&text)
}

/// Lightweight fail-closed parser for the `[[ruling]]` stanza `id = "OPEN-OWN-19"`.
pub fn parse_open_own_19_from_toml(text: &str) -> OpenOwn19Status {
    let mut in_ruling = false;
    let mut in_subtable = false;
    let mut current_id: Option<String> = None;
    let mut current_status: Option<String> = None;
    let mut current_adr: Option<String> = None;

    let evaluate = |id: &Option<String>,
                    status: &Option<String>,
                    adr: &Option<String>|
     -> Option<OpenOwn19Status> {
        if id.as_deref() != Some("OPEN-OWN-19") {
            return None;
        }
        let st = status.as_deref().unwrap_or("Default");
        if st == "Ruled"
            && let Some(a) = adr.as_deref()
            && !a.trim().is_empty()
        {
            return Some(OpenOwn19Status::Ruled {
                adr: a.trim().to_owned(),
            });
        }
        Some(OpenOwn19Status::Unruled {
            status: st.to_owned(),
        })
    };

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[ruling]]" {
            if let Some(found) = evaluate(&current_id, &current_status, &current_adr) {
                return found;
            }
            in_ruling = true;
            in_subtable = false;
            current_id = None;
            current_status = None;
            current_adr = None;
            continue;
        }
        if line.starts_with('[') {
            in_subtable = true;
            continue;
        }
        if !in_ruling || in_subtable {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = parse_toml_basic_str(v.trim());
            match key {
                "id" => current_id = val,
                "status" => current_status = val,
                "adr" => current_adr = val,
                _ => {}
            }
        }
    }

    if let Some(found) = evaluate(&current_id, &current_status, &current_adr) {
        return found;
    }
    OpenOwn19Status::Unruled {
        status: "MissingRow".into(),
    }
}

fn parse_toml_basic_str(raw: &str) -> Option<String> {
    let trimmed = raw.split('#').next().unwrap_or(raw).trim();
    let inner = trimmed.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner.to_owned())
}

/// Gate a production operation against `OPEN-OWN-19`.
///
/// At M0 (`custody-proof` slice), production operations are ALWAYS refused with `304 custody_adr_missing`
/// while `OPEN-OWN-19` is unruled (and even if ruled, M0 never implements the BD-286 production ceremony).
pub fn gate_production_op(
    op: ProductionOp,
    owner_rulings_path: &Path,
) -> Result<(), Box<RefusalPayload>> {
    let status = read_open_own_19_status(owner_rulings_path);
    match status {
        OpenOwn19Status::Unruled { status } => Err(Box::new(custody_adr_refusal(
            op,
            &format!(
                "refused `{}`: OPEN-OWN-19 is `{status}` (unruled); durable production keys, ceremony, and signature-slot activation stay blocked until owner ruling OPEN-OWN-19 lands",
                op.as_str()
            ),
        ))),
        OpenOwn19Status::Ruled { adr } => Err(Box::new(custody_adr_refusal(
            op,
            &format!(
                "refused `{}`: M0 custody-proof slice mints non-durable dev keys only; production activation under OPEN-OWN-19 ({adr}) is owned by BD-286",
                op.as_str()
            ),
        ))),
    }
}

/// Build the registered §60.9 `304 custody_adr_missing` `RefusalPayload` (exit 7, `forl-signer`).
pub fn custody_adr_refusal(op: ProductionOp, detail: &str) -> RefusalPayload {
    let full = if detail.contains(op.as_str()) && detail.contains("OPEN-OWN-19") {
        detail.to_owned()
    } else {
        format!("{}: {detail} (OPEN-OWN-19)", op.as_str())
    };
    let refusal = Refusal::new(304, Some("custody_adr_missing"), "forl-signer", full)
        .expect("304/custody_adr_missing is registered for forl-signer");
    let payload = RefusalPayload::from_refusal(
        &refusal,
        Some(Fix::HumanAct {
            act: "owner ruling OPEN-OWN-19".into(),
            role: "owner / security lead".into(),
        }),
        Vec::new(),
        Vec::new(),
    )
    .expect("304/custody_adr_missing payload is valid");
    let cat = refusal_catalogue().expect("compiled refusal catalogue is valid");
    payload
        .check_registered(cat)
        .expect("304/custody_adr_missing matches catalogue");
    payload
}
