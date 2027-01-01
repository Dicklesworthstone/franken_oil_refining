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

impl GateRow {
    /// The crates that the row names as its owners. What stands there in brackets is a phase or a remark.
    pub fn owner_crates(&self) -> impl Iterator<Item = &str> {
        let owner = self.owner.as_deref().unwrap_or_default();
        let outside = owner.split('(').filter_map(|part| part.rsplit(')').next());
        outside
            .flat_map(|part| part.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')))
            .filter(|w| w.starts_with("forl-") || *w == "xtask")
    }
}

/// Refuse a gate that comes before the slice it tests (INV-VV-06): one of the crates that its row names has to exist in
/// the phase of the row, and of each of its arms. A row that names no crate is not judged.
pub fn admit_gates(gates: &GatesRows, milestones: &super::MilestonesRows) -> R<()> {
    let first = |krate: &str| {
        let mut all = milestones.milestones.values();
        all.find(|m| m.creates.iter().any(|c| c == krate))
            .map(|m| m.id.ordinal())
    };
    let rule = "gates/before-its-slice";
    for row in gates.gates.values() {
        let owners: Vec<&str> = row.owner_crates().collect();
        let Some(there) = owners.iter().filter_map(|c| first(c)).min() else {
            if owners.is_empty() {
                continue;
            }
            let what = format!("no milestone creates {}", owners.join(" or "));
            return Err(invariant(NAME, rule, &row.id, "owner", what));
        };
        let arms = row.arms.iter().map(|(arm, b)| (arm.as_str(), b.phase));
        for (arm, phase) in arms.chain([("-", row.phase)]) {
            if phase.ordinal() < there {
                let what = format!(
                    "arm {arm} is due at {}, before any of {} exists",
                    phase.as_str(),
                    owners.join(", ")
                );
                return Err(invariant(NAME, rule, &row.id, "phase", what));
            }
        }
    }
    Ok(())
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

fn hex64(o: &mut Obj, k: &str) -> R<Digest32> {
    let s = o.str(k)?;
    match s.parse() {
        Ok(digest) if s.len() == 64 => Ok(digest),
        _ => o.bad(k, format!("{s:?} is not 64 lowercase hex digits")),
    }
}

/// A gate's register key.
pub(super) fn key(o: &mut Obj, k: &str) -> R<String> {
    let s = o.str(k)?;
    match is_gate_key(&s) {
        true => Ok(s),
        false => o.fail(ErrorKind::BadId, k, format!("{s:?} is not a gate key")),
    }
}

pub(super) fn arm(o: &mut Obj, k: &str) -> R<String> {
    let s = o.str(k)?;
    match is_arm(&s) {
        true => Ok(s),
        false => o.fail(ErrorKind::BadId, k, format!("{s:?} is not an arm id")),
    }
}

pub(super) fn phase(o: &mut Obj, k: &str) -> R<GatePhase> {
    let s = o.str(k)?;
    match GatePhase::parse(&s) {
        Some(p) => Ok(p),
        None => o.bad(k, format!("{s:?} is not a gate phase")),
    }
}

fn binding(mut b: Obj) -> R<(Option<String>, GateBinding)> {
    let arm = b.opt("arm", arm)?;
    let bind = GateBinding {
        phase: phase(&mut b, "phase")?,
        producers: b.ids("producers", IdKind::Bead)?,
        disposition: b.text("disposition")?,
        via_alias: b.opt("via_alias", key)?,
        source: b.opt("source", Obj::text)?,
    };
    b.finish()?;
    Ok((arm, bind))
}

fn rate(o: &mut Obj, k: &str) -> R<u16> {
    let parts = o.float(k)? * 10_000.0;
    if (0.0..=10_000.0).contains(&parts) && (parts - parts.round()).abs() < 1e-6 {
        Ok(parts.round() as u16)
    } else {
        o.bad(k, "not a probability in whole parts of ten thousand")
    }
}

fn oc(g: &mut Obj) -> R<Option<OperatingCharacteristic>> {
    if g.opt_bool("statistical")? != Some(true) {
        return Ok(None);
    }
    if !g.has("oc") {
        let what = "a statistical gate declares its operating characteristic (§66.1); none is ever assumed";
        return Err(g.invariant("gates/oc-undeclared", "oc", what));
    }
    let mut o = g.table("oc")?;
    if o.opt_bool("study_decl")? == Some(true) {
        o.finish()?;
        return Ok(Some(OperatingCharacteristic::InStudyDecl));
    }
    let trials = o.uint("trials")?;
    let rule = CountedRule {
        trials,
        at_least: o.opt_uint("at_least")?.unwrap_or(0),
        at_most: o.opt_uint("at_most")?.unwrap_or(trials),
        good: (rate(&mut o, "p_good")?, rate(&mut o, "pass_at_good")?),
        bad: o.opt("p_bad", |o, k| Ok((rate(o, k)?, rate(o, "pass_at_bad")?)))?,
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
    let kind = g.opt("kind", |g, k| {
        let s = g.str(k)?;
        let mut all = GATE_KINDS.into_iter();
        match all.find(|(letter, _)| s.len() == 1 && s.starts_with(*letter)) {
            Some(found) => Ok(found),
            None => g.bad(k, format!("{s:?} is not one of P K R F I A D X")),
        }
    })?;
    let (kind, want) = kind.unzip();
    let want = want.flatten();
    let claim_kind = g.opt_str("claim_kind")?;
    let kind_source = g.opt("kind_source", Obj::text)?;
    let authority = g.opt_str("predicate_authority")?;
    let home = g.opt("predicate_home", Obj::text)?;
    let text = g.opt("predicate_text", Obj::text)?;
    let digest = g.opt("predicate_digest", hex64)?;
    let cited_only = g.opt_bool("cited_only")?;
    let cited_note = g.opt("cited_note", Obj::text)?;
    let pointer_to = g.opt("pointer_to", key)?;
    let cross_reference = g.opt("cross_reference", Obj::text)?;
    let fail_to = g.opt("fail_to", Obj::text)?;
    let owner = g.opt("owner", Obj::text)?;
    let planted_honest = g.opt("planted_honest", Obj::text)?;
    let subject = g.opt("subject", Obj::text)?;
    let oc = oc(&mut g)?;
    let aliases = g.opt_strs("aliases")?.unwrap_or_default();
    if let Some(bad) = aliases.iter().find(|x| !is_gate_key(x)) {
        let what = format!("{bad:?} is not a gate key");
        return g.fail(ErrorKind::BadId, "aliases", what);
    }
    let mut index = Vec::new();
    for b in g.opt_tables("index")? {
        let (None, bind) = binding(b)? else {
            let what = "an arm belongs in `arms`, not `index`";
            return Err(g.invariant("gates/index-arm", "index", what));
        };
        index.push(bind);
    }
    let mut arms = BTreeMap::new();
    for b in g.opt_tables("arms")? {
        let (Some(arm), bind) = binding(b)? else {
            let what = "every registered arm names its id";
            return g.fail(ErrorKind::MissingField, "arms.arm", what);
        };
        if arms.insert(arm.clone(), bind).is_some() {
            let what = format!("arm {id}:{arm} is registered twice");
            return Err(g.invariant("gates/duplicate-arm", "arms", what));
        }
    }
    // §64.2: a claim gate names exactly its letter's claim kind; a control gate names none.
    if claim_kind.as_deref() != want {
        let what = format!("kind {kind:?} requires claim kind {want:?}, found {claim_kind:?}");
        return Err(g.invariant("gates/claim-kind", "claim_kind", what));
    }
    if kind.is_some() != kind_source.is_some() {
        let what = "a kind names its source, and only a kind does";
        return Err(g.invariant("gates/claim-kind", "kind_source", what));
    }
    if section == "index" && kind.is_some() {
        let what = "an index-only key has no register kind";
        return Err(g.invariant("gates/index-only", "kind", what));
    }
    if section != "index" && kind.is_none() {
        let what = "a register row carries its kind letter";
        return g.fail(ErrorKind::MissingField, "kind", what);
    }
    let predicate = match (text, digest, authority.as_deref(), cited_only, cited_note) {
        (Some(text), Some(digest), Some(a @ ("register" | "summary")), None, None) => {
            // `predicate_home` is the register's § column; a summary row must name it, since that Part's
            // predicate is the authoritative one (§66.9)
            let summary_home = home.filter(|_| a == "summary");
            if a == "summary" && summary_home.is_none() {
                let what = "a summary row names the Part whose predicate is authoritative";
                return Err(g.invariant("gates/summary-home", "predicate_home", what));
            }
            let recomputed = Digest32::of_content(text.as_bytes());
            if recomputed != digest {
                let what = format!("registered {digest}, the text's BLAKE3 is {recomputed}");
                return Err(g.invariant("gates/predicate-digest", "predicate_digest", what));
            }
            GatePredicate::Registered {
                text,
                digest,
                summary_home,
            }
        }
        (None, None, None, Some(true), Some(note)) => GatePredicate::CitedOnly { note },
        (_, _, Some(a), _, _) if a != "register" && a != "summary" => {
            let what = format!("{a:?} is not register or summary");
            return g.bad("predicate_authority", what);
        }
        _ => {
            let what = "a row either registers a predicate (text, digest, authority) or is cited only (cited_only = true \
                        and a note), never both and never neither";
            return Err(g.invariant("gates/predicate", "predicate_text", what));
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
        let mut rows = GatesRows {
            predicate_digest_rule: root.text("predicate_digest_rule")?,
            predicate_canonical_form: root.text("predicate_canonical_form")?,
            alias_rule: root.text("alias_rule")?,
            source_register: root.text("source_register")?,
            source_register_blake3: hex64(&mut root, "source_register_blake3")?,
            source_index: root.text("source_index")?,
            source_index_blake3: hex64(&mut root, "source_index_blake3")?,
            gates: BTreeMap::new(),
            splits: Vec::new(),
            retired: Vec::new(),
            id_less_rows: Vec::new(),
        };
        let gates = &mut rows.gates;
        let gate_count: usize = root.uint("gate_count")?;
        for g in root.tables("gate")? {
            let row = gate_row(g)?;
            if gates.contains_key(&row.id) {
                let what = "a second row for this gate";
                return Err(invariant(NAME, "gates/duplicate-id", &row.id, "id", what));
            }
            gates.insert(row.id.clone(), row);
        }
        for mut s in root.opt_tables("split")? {
            let from = key(&mut s, "from")?;
            s.set_row(from.clone());
            let into = s.strs("into")?;
            if let Some(bad) = into.iter().find(|x| !gates.contains_key(*x)) {
                return Err(s.invariant("gates/split", "into", format!("{bad} has no gate row")));
            }
            let note = s.text("note")?;
            s.finish()?;
            rows.splits.push(GateSplit { from, into, note });
        }
        for mut r in root.opt_tables("retired")? {
            let from = key(&mut r, "from")?;
            r.set_row(from.clone());
            if gates.contains_key(&from) {
                let what = "a retired id is not a canonical key";
                return Err(r.invariant("gates/alias", "from", what));
            }
            let replacement = r.text("replacement")?;
            r.finish()?;
            rows.retired.push((from, replacement));
        }
        for mut r in root.opt_tables("id_less_row")? {
            let row = (r.text("section")?, r.text("cell")?);
            r.text("note")?;
            r.finish()?;
            rows.id_less_rows.push(row);
        }
        root.finish()?;
        if gate_count != gates.len() {
            let what = format!("gate_count {gate_count}, {} rows", gates.len());
            return Err(invariant(NAME, "gates/gate-count", "-", "gate_count", what));
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for row in gates.values() {
            for a in &row.aliases {
                if gates.contains_key(a) || !seen.insert(a) {
                    let what = format!("{a} is a canonical key or an alias of two rows");
                    return Err(invariant(NAME, "gates/alias", &row.id, "aliases", what));
                }
            }
            if let Some(p) = &row.pointer_to
                && !gates.contains_key(p)
            {
                let what = format!("{p} has no row");
                return Err(invariant(
                    NAME,
                    "gates/pointer",
                    &row.id,
                    "pointer_to",
                    what,
                ));
            }
        }
        Ok(rows)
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
