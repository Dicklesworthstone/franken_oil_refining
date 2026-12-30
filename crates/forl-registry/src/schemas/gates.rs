//! `registries/gates.toml` (schema owner BD-086; plan §64.5, §66, §70.17): the gate register, one row per canonical
//! gate id, written by `scripts/gates/gen_gates.py` from the plan's register tables and the gate-to-producer index.
//!
//! The parse is strict, and every refusal is a 902 `registry_load_rejected` naming file, row and lint id:
//! - an unknown field, a missing field, a schema version other than 1 (`SchemaVersion`);
//! - a gate key or arm outside the register's grammar, or a producer that is not a bead id (`BadId`);
//! - a phase outside WK0, M0, M1, M2 (the shared M2 work), M2-PILOT, M2-PUBLIC, M3–M6, or a kind letter outside
//!   §66.1's P K R F I A D X (`BadValue`);
//! - a second row for a key (`gates/duplicate-id`), an arm registered twice on one row (`gates/duplicate-arm`), an
//!   alias that is also a canonical key or is listed on two rows (`gates/alias`), and a `gate_count` other than the
//!   row count (`gates/gate-count`);
//! - a claim kind absent from a P/K/R/F row, present on a control row, or not the kind letter's (`gates/claim-kind`,
//!   §64.2: one claim kind per gate, none for a control gate);
//! - a row that both registers a predicate and is cited only, or does neither (`gates/predicate`); a summary row
//!   without its home (`gates/summary-home`); an index-only key with a kind (`gates/index-only`);
//! - a statistical gate without its operating characteristic (`gates/oc-undeclared`), or one whose rule or rates cannot be
//!   (`gates/oc`);
//! - a `predicate_digest` that is not the BLAKE3 of its `predicate_text` (`gates/predicate-digest`). A hand edit to
//!   either is refused at load, so a GateRunRef can only bind the digest of the text the register holds.
//!
//! The predicate digest is the plain BLAKE3 of the text's UTF-8 bytes ([`Digest32::of_content`]), written as 64
//! lowercase hex digits: the form `xtask lint gate-ref` compares and a `GateRunRef` carries (§66.1, FE-41).

use crate::ids::{self, IdKind};
use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::Digest32;
use std::collections::{BTreeMap, BTreeSet};

/// The gate register's schema.
pub struct Gates;

/// §66.1's kind letters: P parity, K known answers, R reconciliation/plausibility, F performance (the claim gates),
/// then I integrity, A admission, D data acquisition, X program (the control gates).
pub const GATE_KINDS: [(char, Option<&str>); 8] = [
    ('P', Some("Parity")),
    ('K', Some("KnownAnswers")),
    ('R', Some("ReconciliationPlausibility")),
    ('F', Some("Performance")),
    ('I', None),
    ('A', None),
    ('D', None),
    ('X', None),
];

/// The phase a gate or arm is registered at. `M2` is the M2 work both branches share (the index's "M2 shared"),
/// at §70.2's ordinal 3 with the two branches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GatePhase {
    Exit(Milestone),
    M2Shared,
}

impl GatePhase {
    pub fn parse(s: &str) -> Option<GatePhase> {
        if s == "M2" {
            Some(GatePhase::M2Shared)
        } else {
            Milestone::parse(s).map(GatePhase::Exit)
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            GatePhase::Exit(m) => m.as_str(),
            GatePhase::M2Shared => "M2",
        }
    }

    /// §70.2's ordinal: WK0 0, M0 1, M1 2, M2 (shared and both branches) 3, M3 4 … M6 7.
    pub const fn ordinal(self) -> u8 {
        match self {
            GatePhase::Exit(m) => m.ordinal(),
            GatePhase::M2Shared => 3,
        }
    }
}

/// Where a row's predicate stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GatePredicate {
    /// A registered predicate: the canonical text and its digest. `summary_home` is set when the register holds a
    /// §66.9 summary of a predicate whose authoritative text is in the named Part.
    Registered {
        text: String,
        digest: Digest32,
        summary_home: Option<String>,
    },
    /// No predicate yet (§66.9 "cited only", or an index key with no register row): it fails closed, and whatever it
    /// would unlock stays locked.
    CitedOnly { note: String },
}

/// A producer binding from §70.17's index: the phase it is due, the producer beads and the permitted disposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateBinding {
    pub phase: GatePhase,
    pub producers: Vec<String>,
    pub disposition: String,
    /// The index cites the gate by this alias.
    pub via_alias: Option<String>,
    /// Where the plan registers an arm outside the index table (§70.7's G-GYM-01:M2); `None` for a table row.
    pub source: Option<String>,
}

/// How often a statistical gate passes a subject that deserves it, and one that does not (§66.1; EDR GA-14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatingCharacteristic {
    /// The plan leaves it open: the run's `StudyDecl` declares it before the run, or the run is refused (715).
    InStudyDecl,
    /// The gate counts hits in independent trials and passes when their number lies in a range.
    Counted(CountedRule),
}

/// Rates and probabilities are whole parts of ten thousand: 2.5% is 250.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CountedRule {
    pub trials: u32,
    pub at_least: u32,
    pub at_most: u32,
    /// The hit rate that the gate should pass, and P(pass) there.
    pub good: (u16, u16),
    /// The hit rate that it must fail, and P(pass) there. `None` leaves both to the `StudyDecl`.
    pub bad: Option<(u16, u16)>,
}

/// One gate row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRow {
    pub id: String,
    /// The plan section the row is transcribed from (`64.5`, `66.3`, …), or `index` for an index-only key.
    pub section: String,
    pub phase: GatePhase,
    pub phase_text: String,
    /// The kind letter; `None` only for an index-only key.
    pub kind: Option<char>,
    pub claim_kind: Option<String>,
    pub kind_source: Option<String>,
    pub predicate: GatePredicate,
    pub pointer_to: Option<String>,
    pub cross_reference: Option<String>,
    pub fail_to: Option<String>,
    pub owner: Option<String>,
    pub planted_honest: Option<String>,
    pub subject: Option<String>,
    /// `None` for a gate that is not statistical.
    pub oc: Option<OperatingCharacteristic>,
    pub aliases: Vec<String>,
    /// Bindings of the key without an arm.
    pub index: Vec<GateBinding>,
    /// The registered arms, by arm id. A run naming any other arm is a missing binding.
    pub arms: BTreeMap<String, GateBinding>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateSplit {
    pub from: String,
    pub into: Vec<String>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GatesRows {
    pub predicate_digest_rule: String,
    pub predicate_canonical_form: String,
    pub alias_rule: String,
    pub source_register: String,
    pub source_register_blake3: Digest32,
    pub source_index: String,
    pub source_index_blake3: Digest32,
    /// The rows, keyed by gate id.
    pub gates: BTreeMap<String, GateRow>,
    pub splits: Vec<GateSplit>,
    /// Retired ids and what replaced them.
    pub retired: Vec<(String, String)>,
    /// Register rows that carry no gate id, as (section, cell): listed so nothing is dropped silently.
    pub id_less_rows: Vec<(String, String)>,
}

impl GatesRows {
    /// The registered predicate digest of `gate`, or `None` when the row is cited only (or absent).
    pub fn predicate_digest(&self, gate: &str) -> Option<Digest32> {
        match &self.gates.get(gate)?.predicate {
            GatePredicate::Registered { digest, .. } => Some(*digest),
            GatePredicate::CitedOnly { .. } => None,
        }
    }
}

const NAME: &str = "gates";

/// A register key: `[A-Z][A-Z0-9]*(-[A-Z0-9]+)*` with at most one trailing lowercase letter (`G-SP-03a`,
/// `GRD-PUB-01`, `INT-AS-001`, `W-4`, `FIRST-CONTRAST`). Wider than [`IdKind::Gate`], because the register also
/// holds the §70.17 index's non-`G-` keys and §60.9's split suffixes.
pub fn is_gate_key(s: &str) -> bool {
    let body = match s.strip_suffix(|c: char| c.is_ascii_lowercase()) {
        Some(b) => b,
        None => s,
    };
    !ids::is_adjudication_citation(s)
        && body.starts_with(|c: char| c.is_ascii_uppercase())
        && body.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
}

/// An arm id: alphanumeric runs joined by single hyphens (`00a`, `M0`, `qty`, `in-season`, `M2-PUBLIC`).
pub fn is_arm(s: &str) -> bool {
    s.split('-')
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

fn hex64(o: &Obj, k: &str, s: &str) -> R<Digest32> {
    if s.len() != 64 {
        return o.fail(
            ErrorKind::BadValue,
            k,
            format!("{s:?} is not 64 lowercase hex digits"),
        );
    }
    s.parse().or_else(|_| {
        o.fail(
            ErrorKind::BadValue,
            k,
            format!("{s:?} is not 64 lowercase hex digits"),
        )
    })
}

fn key(o: &mut Obj, k: &str) -> R<String> {
    let s = o.str(k)?;
    if is_gate_key(&s) {
        Ok(s)
    } else {
        o.fail(ErrorKind::BadId, k, format!("{s:?} is not a gate key"))
    }
}

fn opt_key(o: &mut Obj, k: &str) -> R<Option<String>> {
    if o.has(k) {
        key(o, k).map(Some)
    } else {
        Ok(None)
    }
}

fn phase(o: &mut Obj, k: &str) -> R<GatePhase> {
    let s = o.str(k)?;
    match GatePhase::parse(&s) {
        Some(p) => Ok(p),
        None => o.fail(ErrorKind::BadValue, k, format!("{s:?} is not a gate phase")),
    }
}

fn opt_text(o: &mut Obj, k: &str) -> R<Option<String>> {
    if o.has(k) {
        o.text(k).map(Some)
    } else {
        Ok(None)
    }
}

fn binding(mut b: Obj) -> R<(Option<String>, GateBinding)> {
    let arm = match b.opt_str("arm")? {
        Some(a) if is_arm(&a) => Some(a),
        Some(a) => return b.fail(ErrorKind::BadId, "arm", format!("{a:?} is not an arm id")),
        None => None,
    };
    let phase = phase(&mut b, "phase")?;
    let producers = b.ids("producers", IdKind::Bead)?;
    let disposition = b.text("disposition")?;
    let via_alias = opt_key(&mut b, "via_alias")?;
    let source = opt_text(&mut b, "source")?;
    b.finish()?;
    Ok((
        arm,
        GateBinding {
            phase,
            producers,
            disposition,
            via_alias,
            source,
        },
    ))
}

fn rate(o: &mut Obj, k: &str) -> R<u16> {
    let parts = o.float(k)? * 10_000.0;
    if (0.0..=10_000.0).contains(&parts) && (parts - parts.round()).abs() < 1e-6 {
        Ok(parts.round() as u16)
    } else {
        o.fail(
            ErrorKind::BadValue,
            k,
            "not a probability in whole parts of ten thousand",
        )
    }
}

fn oc(g: &mut Obj) -> R<Option<OperatingCharacteristic>> {
    if g.opt_bool("statistical")? != Some(true) {
        return Ok(None);
    }
    if !g.has("oc") {
        return Err(g.invariant(
            "gates/oc-undeclared",
            "oc",
            "a statistical gate declares its operating characteristic (§66.1); none is ever assumed",
        ));
    }
    let mut o = g.table("oc")?;
    if o.opt_bool("study_decl")? == Some(true) {
        o.finish()?;
        return Ok(Some(OperatingCharacteristic::InStudyDecl));
    }
    let good = (rate(&mut o, "p_good")?, rate(&mut o, "pass_at_good")?);
    let bad = if o.has("p_bad") {
        Some((rate(&mut o, "p_bad")?, rate(&mut o, "pass_at_bad")?))
    } else {
        None
    };
    let rule = CountedRule {
        trials: o.uint("trials")?,
        at_least: o.opt_uint("at_least")?.unwrap_or(0),
        at_most: match o.opt_uint("at_most")? {
            Some(n) => n,
            None => o.uint("trials")?,
        },
        good,
        bad,
    };
    if rule.trials == 0 || rule.at_least > rule.at_most || rule.at_most > rule.trials {
        return Err(o.invariant("gates/oc", "trials", "no number of hits could pass"));
    }
    o.finish()?;
    Ok(Some(OperatingCharacteristic::Counted(rule)))
}

fn gate_row(mut g: Obj) -> R<GateRow> {
    let id = key(&mut g, "id")?;
    g.set_row(id.clone());
    let section = g.text("section")?;
    let phase = phase(&mut g, "phase")?;
    let phase_text = g.text("phase_text")?;
    let kind = match g.opt_str("kind")? {
        Some(k) => match GATE_KINDS
            .iter()
            .find(|(c, _)| k.len() == 1 && k.starts_with(*c))
        {
            Some((c, _)) => Some(*c),
            None => {
                return g.fail(
                    ErrorKind::BadValue,
                    "kind",
                    format!("{k:?} is not one of P K R F I A D X"),
                );
            }
        },
        None => None,
    };
    let claim_kind = g.opt_str("claim_kind")?;
    let kind_source = opt_text(&mut g, "kind_source")?;
    let authority = g.opt_str("predicate_authority")?;
    let home = opt_text(&mut g, "predicate_home")?;
    let text = opt_text(&mut g, "predicate_text")?;
    let digest = match g.opt_str("predicate_digest")? {
        Some(d) => Some(hex64(&g, "predicate_digest", &d)?),
        None => None,
    };
    let cited_only = g.opt_bool("cited_only")?;
    let cited_note = opt_text(&mut g, "cited_note")?;
    let pointer_to = opt_key(&mut g, "pointer_to")?;
    let cross_reference = opt_text(&mut g, "cross_reference")?;
    let fail_to = opt_text(&mut g, "fail_to")?;
    let owner = opt_text(&mut g, "owner")?;
    let planted_honest = opt_text(&mut g, "planted_honest")?;
    let subject = opt_text(&mut g, "subject")?;
    let oc = oc(&mut g)?;
    let aliases = match g.opt_strs("aliases")? {
        Some(a) => {
            if let Some(bad) = a.iter().find(|x| !is_gate_key(x)) {
                return g.fail(
                    ErrorKind::BadId,
                    "aliases",
                    format!("{bad:?} is not a gate key"),
                );
            }
            a
        }
        None => Vec::new(),
    };
    let mut index = Vec::new();
    for b in g.opt_tables("index")? {
        let (arm, bind) = binding(b)?;
        if arm.is_some() {
            return Err(g.invariant(
                "gates/index-arm",
                "index",
                "an arm belongs in `arms`, not `index`",
            ));
        }
        index.push(bind);
    }
    let mut arms = BTreeMap::new();
    for b in g.opt_tables("arms")? {
        let (arm, bind) = binding(b)?;
        let Some(arm) = arm else {
            return g.fail(
                ErrorKind::MissingField,
                "arms.arm",
                "every registered arm names its id",
            );
        };
        if arms.insert(arm.clone(), bind).is_some() {
            return Err(g.invariant(
                "gates/duplicate-arm",
                "arms",
                format!("arm {id}:{arm} is registered twice"),
            ));
        }
    }
    // §64.2: a claim gate names exactly its letter's claim kind; a control gate names none.
    let want = kind.and_then(|k| {
        GATE_KINDS
            .iter()
            .find(|(c, _)| *c == k)
            .and_then(|(_, ck)| *ck)
    });
    if claim_kind.as_deref() != want {
        return Err(g.invariant(
            "gates/claim-kind",
            "claim_kind",
            format!("kind {kind:?} requires claim kind {want:?}, found {claim_kind:?}"),
        ));
    }
    if kind.is_some() != kind_source.is_some() {
        return Err(g.invariant(
            "gates/claim-kind",
            "kind_source",
            "a kind names its source, and only a kind does",
        ));
    }
    if section == "index" && kind.is_some() {
        return Err(g.invariant(
            "gates/index-only",
            "kind",
            "an index-only key has no register kind",
        ));
    }
    if section != "index" && kind.is_none() {
        return g.fail(
            ErrorKind::MissingField,
            "kind",
            "a register row carries its kind letter",
        );
    }
    let predicate = match (text, digest, authority.as_deref(), cited_only, cited_note) {
        (Some(text), Some(digest), Some(a @ ("register" | "summary")), None, None) => {
            // `predicate_home` is the register's § column; a summary row must name it, since that Part's
            // predicate is the authoritative one (§66.9)
            let summary_home = match (a, home) {
                ("summary", Some(h)) => Some(h),
                ("summary", None) => {
                    return Err(g.invariant(
                        "gates/summary-home",
                        "predicate_home",
                        "a summary row names the Part whose predicate is authoritative",
                    ));
                }
                _ => None,
            };
            let recomputed = Digest32::of_content(text.as_bytes());
            if recomputed != digest {
                return Err(g.invariant(
                    "gates/predicate-digest",
                    "predicate_digest",
                    format!("registered {digest}, the text's BLAKE3 is {recomputed}"),
                ));
            }
            GatePredicate::Registered {
                text,
                digest,
                summary_home,
            }
        }
        (None, None, None, Some(true), Some(note)) => GatePredicate::CitedOnly { note },
        (_, _, Some(a), _, _) if a != "register" && a != "summary" => {
            return g.fail(
                ErrorKind::BadValue,
                "predicate_authority",
                format!("{a:?} is not register or summary"),
            );
        }
        _ => {
            return Err(g.invariant(
                "gates/predicate",
                "predicate_text",
                "a row either registers a predicate (text, digest, authority) or is cited only (cited_only = true \
                 and a note), never both and never neither",
            ));
        }
    };
    g.finish()?;
    Ok(GateRow {
        id,
        section,
        phase,
        phase_text,
        kind,
        claim_kind,
        kind_source,
        predicate,
        pointer_to,
        cross_reference,
        fail_to,
        owner,
        planted_honest,
        subject,
        oc,
        aliases,
        index,
        arms,
    })
}

impl RegistrySchema for Gates {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    /// The register holds WK0 gates (G-WS-01, G-DATA-SNAP-00) whose runs bind its digests at WK0.
    const PHASE: Milestone = Milestone::Wk0;
    const OWNER: &'static str = "BD-086";
    type Rows = GatesRows;

    fn parse(bytes: &[u8]) -> R<GatesRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        root.version("schema_version", 1)?;
        let predicate_digest_rule = root.text("predicate_digest_rule")?;
        let predicate_canonical_form = root.text("predicate_canonical_form")?;
        let alias_rule = root.text("alias_rule")?;
        let source_register = root.text("source_register")?;
        let s = root.str("source_register_blake3")?;
        let source_register_blake3 = hex64(&root, "source_register_blake3", &s)?;
        let source_index = root.text("source_index")?;
        let s = root.str("source_index_blake3")?;
        let source_index_blake3 = hex64(&root, "source_index_blake3", &s)?;
        let gate_count: usize = root.uint("gate_count")?;
        let mut gates = BTreeMap::new();
        for g in root.tables("gate")? {
            let row = gate_row(g)?;
            if gates.contains_key(&row.id) {
                return Err(invariant(
                    NAME,
                    "gates/duplicate-id",
                    &row.id,
                    "id",
                    "a second row for this gate",
                ));
            }
            gates.insert(row.id.clone(), row);
        }
        let mut splits = Vec::new();
        for mut s in root.opt_tables("split")? {
            let from = key(&mut s, "from")?;
            s.set_row(from.clone());
            let into = s.strs("into")?;
            if let Some(bad) = into.iter().find(|x| !gates.contains_key(*x)) {
                return Err(s.invariant("gates/split", "into", format!("{bad} has no gate row")));
            }
            let note = s.text("note")?;
            s.finish()?;
            splits.push(GateSplit { from, into, note });
        }
        let mut retired = Vec::new();
        for mut r in root.opt_tables("retired")? {
            let from = key(&mut r, "from")?;
            r.set_row(from.clone());
            if gates.contains_key(&from) {
                return Err(r.invariant(
                    "gates/alias",
                    "from",
                    "a retired id is not a canonical key",
                ));
            }
            let replacement = r.text("replacement")?;
            r.finish()?;
            retired.push((from, replacement));
        }
        let mut id_less_rows = Vec::new();
        for mut r in root.opt_tables("id_less_row")? {
            let section = r.text("section")?;
            let cell = r.text("cell")?;
            r.text("note")?;
            r.finish()?;
            id_less_rows.push((section, cell));
        }
        root.finish()?;
        if gate_count != gates.len() {
            return Err(invariant(
                NAME,
                "gates/gate-count",
                "-",
                "gate_count",
                format!("gate_count {gate_count}, {} rows", gates.len()),
            ));
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for row in gates.values() {
            for a in &row.aliases {
                if gates.contains_key(a) || !seen.insert(a) {
                    return Err(invariant(
                        NAME,
                        "gates/alias",
                        &row.id,
                        "aliases",
                        format!("{a} is a canonical key or an alias of two rows"),
                    ));
                }
            }
            if let Some(p) = &row.pointer_to
                && !gates.contains_key(p)
            {
                return Err(invariant(
                    NAME,
                    "gates/pointer",
                    &row.id,
                    "pointer_to",
                    format!("{p} has no row"),
                ));
            }
        }
        Ok(GatesRows {
            predicate_digest_rule,
            predicate_canonical_form,
            alias_rule,
            source_register,
            source_register_blake3,
            source_index,
            source_index_blake3,
            gates,
            splits,
            retired,
            id_less_rows,
        })
    }

    fn count(rows: &GatesRows) -> usize {
        rows.gates.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_keys_and_arms() {
        for k in [
            "G-WS-01",
            "G-SP-03a",
            "GRD-PUB-01",
            "INT-AS-001",
            "W-4",
            "FIRST-CONTRAST",
            "G-M2P-PARITY",
            "PD-08",
            "INV-RT-03",
        ] {
            assert!(is_gate_key(k), "{k}");
        }
        for k in [
            "G-SP-03ab",
            "g-ws-01",
            "G--WS",
            "G-WS-",
            "INT-cc3-5",
            "G-WS 01",
            "",
        ] {
            assert!(!is_gate_key(k), "{k:?}");
        }
        for a in [
            "00a",
            "M0",
            "qty",
            "in-season",
            "M2-PUBLIC",
            "M1-preparation",
        ] {
            assert!(is_arm(a), "{a}");
        }
        for a in ["", "-M0", "M0-", "a b", "M0:1"] {
            assert!(!is_arm(a), "{a:?}");
        }
    }

    #[test]
    fn phases() {
        assert_eq!(GatePhase::parse("M2"), Some(GatePhase::M2Shared));
        assert_eq!(
            GatePhase::parse("M2-PILOT").map(GatePhase::ordinal),
            Some(3)
        );
        assert_eq!(GatePhase::parse("M2′"), None);
        assert_eq!(GatePhase::parse("WK0").map(GatePhase::as_str), Some("WK0"));
    }
}
