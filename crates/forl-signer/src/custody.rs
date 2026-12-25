//! `OPEN-OWN-19` production-operation custody gate (`BD-083`, `P1 G03-I28 / G10-I9`).
//!
//! While `registries/owner_rulings.toml` shows `OPEN-OWN-19` unruled (or if the registry is
//! missing/unreadable), `create_production_key`, `run_production_ceremony`, and
//! `activate_signature_slot` ALWAYS refuse `304 custody_adr_missing` (exit 7), naming both
//! the refused operation and `OPEN-OWN-19`.

use forl_types::{Fix, Refusal, RefusalPayload, refusal_catalogue};
use std::collections::BTreeMap;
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

/// The rows of an array of tables such as `[[ruling]]`: each row's own keys with their raw values, comments cut off. A row
/// ends where the next table begins, so the keys of a table inside it do not count. This is not a TOML parser: it reads
/// two registries of this repository, and keeps a parser out of the signer. A value with a `#` in it is cut short and then
/// reads as no text.
pub fn rows<'a>(toml: &'a str, table: &str) -> Vec<BTreeMap<&'a str, &'a str>> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in toml.lines() {
        let line = line.split('#').next().unwrap_or(line).trim();
        if line.starts_with('[') {
            inside = line == table;
            if inside {
                rows.push(BTreeMap::new());
            }
        } else if inside
            && let Some((key, value)) = line.split_once('=')
            && let Some(row) = rows.last_mut()
        {
            row.insert(key.trim(), value.trim());
        }
    }
    rows
}

/// What a row says under `key`, if it is a text between quotation marks that is not blank.
pub fn text_of<'a>(row: &BTreeMap<&str, &'a str>, key: &str) -> Option<&'a str> {
    let text = row.get(key)?.strip_prefix('"')?.strip_suffix('"')?;
    (!text.trim().is_empty()).then_some(text)
}

/// The status of the row `id = "OPEN-OWN-19"`. It is ruled only if the row says `Ruled` and names a decision record.
pub fn parse_open_own_19_from_toml(toml: &str) -> OpenOwn19Status {
    let rows = rows(toml, "[[ruling]]");
    let Some(row) = rows
        .iter()
        .find(|row| text_of(row, "id") == Some("OPEN-OWN-19"))
    else {
        return OpenOwn19Status::Unruled {
            status: "MissingRow".into(),
        };
    };
    match (text_of(row, "status"), text_of(row, "adr")) {
        (Some("Ruled"), Some(adr)) => OpenOwn19Status::Ruled { adr: adr.into() },
        (status, _) => OpenOwn19Status::Unruled {
            status: status.unwrap_or("Default").into(),
        },
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever is not plainly a ruling with its decision record counts as unruled.
    #[test]
    fn open_own_19_is_ruled_only_by_its_own_row_with_a_decision_record() {
        let unruled = |status: &str| OpenOwn19Status::Unruled {
            status: status.into(),
        };
        let ruled = OpenOwn19Status::Ruled {
            adr: "ADR-099".into(),
        };
        let other = "[[ruling]]\nid = \"OPEN-OWN-18\"\nstatus = \"Ruled\"\nadr = \"ADR-017\"\n";
        let id = "[[ruling]]\nid = \"OPEN-OWN-19\"\n";
        let yes = "status = \"Ruled\"\nadr = \"ADR-099\"\n";
        for (toml, want) in [
            (format!("{id}{yes}"), ruled.clone()),
            (format!("{other}{id}{yes}{other}"), ruled.clone()),
            (format!("{id}# asked for twice\n\n{yes}"), ruled.clone()),
            (
                format!("[[ruling]] # the signer\n{}{yes}", &id[11..]),
                ruled,
            ),
            (String::new(), unruled("MissingRow")),
            (other.into(), unruled("MissingRow")),
            // Keys that stand in no row at all, and a row that is only a comment.
            (format!("{}{yes}", &id[11..]), unruled("MissingRow")),
            (format!("# {}{yes}", &id[11..]), unruled("MissingRow")),
            (id.into(), unruled("Default")),
            (format!("{id}{other}"), unruled("Default")),
            (
                format!("{id}status = \"Default\"\nadr = \"ADR-099\"\n"),
                unruled("Default"),
            ),
            (
                format!("{id}status = \"ruled\"\nadr = \"ADR-099\"\n"),
                unruled("ruled"),
            ),
            (format!("{id}status = \"Ruled\"\n"), unruled("Ruled")),
            (
                format!("{id}status = \"Ruled\"\nadr = \" \"\n"),
                unruled("Ruled"),
            ),
            (
                format!("{id}status = \"Ruled\"\nadr = ADR-099\n"),
                unruled("Ruled"),
            ),
            // A table inside the row, or after it, is not the row.
            (format!("{id}[ruling.draft]\n{yes}"), unruled("Default")),
            (format!("{id}[notes]\n{yes}"), unruled("Default")),
        ] {
            assert_eq!(parse_open_own_19_from_toml(&toml), want, "{toml}");
        }
        let nowhere = Path::new("no/such/folder/owner_rulings.toml");
        let status = read_open_own_19_status(nowhere);
        assert_eq!(status, unruled("UnreadableOrMissing"));
    }
}
