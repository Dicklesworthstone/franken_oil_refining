//! `registries/decision_classes.toml` and `registries/human_acts.toml` (BD-079; plan §44.5–§44.8, FE-14): how far
//! software may go per decision class and jurisdiction, and which acts only a named human performs.
//!
//! Both parses are bytes in, typed rows out (FE-02). Each row keeps the plan's cells verbatim beside its typed reading
//! (`scripts/registry/import_authority.py` writes both files). The load-time rules, each a 902
//! `registry_load_rejected` under its own lint id:
//! - `decision_classes/worst-case-unspecified`: a `worst_case` severity without its consequence horizon and reversal
//!   model (§44.5, EDR GA-19);
//! - `decision_classes/canadian-above-a2p`: a CA-federal or CA-provinces row above A2, or on lane E, while
//!   OPEN-OWN-21 is unruled (§44.6);
//! - `decision_classes/jurisdiction-out-of-grammar` and `decision_classes/jurisdiction-rows`: a token outside
//!   {US-federal, US-CA, CA-federal, CA-provinces}, or a class without exactly one row for each;
//! - `decision_classes/band-a-ceiling`: a Band A class with a ceiling (no agent path; ADR-020);
//! - `human_acts/delegation-forbidden`: HA-SEC-CERT, HA-NI52109-CERT or HA-BOARD-RESOLUTION delegable (§44.7);
//! - `human_acts/jurisdiction-out-of-grammar` and `human_acts/unknown-selector`: a token outside the P1 S2 G03-I24/I25
//!   grammars;
//! - `decision_classes/duplicate-id` and `human_acts/duplicate-id`.
//!
//! The rules that need both files are [`check_authority`]'s: `human_acts/unknown-class`, `decision_classes/unknown-act`
//! and `decision_classes/act-outside-jurisdiction`. [`load_authority`] runs every rule and returns each registry's
//! epoch (§44.11 `EpochSet.registry`). INV-WAR-12 (ceiling admissibility, the verb sets of closed classes) is
//! [`load_classes`](super::load_classes)'s rule: a table that breaks it is well formed here.

use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistryError, RegistrySchema};
use forl_types::Digest32;
use std::collections::BTreeSet;

/// `registries/decision_classes.toml` (§44.6).
pub struct DecisionClasses;

/// `registries/human_acts.toml` (§44.7).
pub struct HumanActs;

const CLASSES: &str = "decision_classes";
const ACTS: &str = "human_acts";

/// The acts §44.7 makes non-delegable by rule (SEC Rule 13a-14, NI 52-109, the board).
pub const NO_DELEGATION: [&str; 3] = ["HA-SEC-CERT", "HA-NI52109-CERT", "HA-BOARD-RESOLUTION"];

/// §44.4's autonomy levels. P and G are lanes, not levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AutonomyLevel {
    A0,
    A1,
    A2,
    A3,
    A4,
}

const LEVELS: &[(&str, AutonomyLevel)] = &[
    ("A0", AutonomyLevel::A0),
    ("A1", AutonomyLevel::A1),
    ("A2", AutonomyLevel::A2),
    ("A3", AutonomyLevel::A3),
    ("A4", AutonomyLevel::A4),
];

/// A class's static ADR ceiling (§44.6), or a jurisdiction row's cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ceiling {
    /// No agent path (Band A).
    None,
    Level {
        level: AutonomyLevel,
        /// DC-CRUDE's "A2 permanent".
        permanent: bool,
    },
    /// A2-draft: the agent drafts a Band B package and the human performs the act.
    Draft,
    Range {
        low: AutonomyLevel,
        high: AutonomyLevel,
    },
    /// DC-SCHED: one level for SEV1 instances, another for SEV2.
    BySev {
        sev1: AutonomyLevel,
        sev2: AutonomyLevel,
    },
    /// DC-FIN-CLOSE's FA agent profile (C102): branch-confined, a dry run on every write, never approve, close or
    /// restate.
    FaProfile,
    /// A0, barred (DC-PRA).
    Barred,
}

impl Ceiling {
    /// The highest level the ceiling admits. A draft and the FA profile prepare at most (A2); a barred class, or one
    /// with no agent path, observes at most (A0).
    pub fn max_level(self) -> AutonomyLevel {
        match self {
            Ceiling::None | Ceiling::Barred => AutonomyLevel::A0,
            Ceiling::Level { level, .. } => level,
            Ceiling::Draft | Ceiling::FaProfile => AutonomyLevel::A2,
            Ceiling::Range { high, .. } => high,
            Ceiling::BySev { sev1, sev2 } => sev1.max(sev2),
        }
    }
}

/// Reversibility (§44.5), the worst case of the cell's range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rev {
    Rev0,
    Rev1,
    Rev2,
    Rev3,
    /// DC-FIN-CLOSE: "per FA".
    PerFa,
}

/// Severity (§44.5), the worst case of the cell's range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sev {
    Sev1,
    Sev2,
    Sev3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SevRule {
    Fixed,
    /// Sized by `Envelope::worst_case_bound(T_detect)` (§44.5, DR-X5-3); both fields are required (EDR GA-19).
    WorstCase {
        consequence_horizon: String,
        reversal_model: String,
    },
}

/// Legal bands (§44.5; P03, C110, C111).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegalBand {
    A,
    B,
    C,
}

/// The B4 / lane column: E (A3/A4 via warrantd), P (ratified policy), or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassLane {
    E,
    P,
    None,
}

/// What sets a ceiling (C110): legal fact, prudential judgement, owner value or product preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CeilingBasis {
    LegalFact,
    Prudence,
    OwnerValue,
    ProductPreference,
}

/// A row's §0.1 label: FACT, DESIGN or [U].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowLabel {
    Fact,
    Design,
    Unverified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassStatus {
    Active,
    Proposed,
    Ratified,
}

/// A class's jurisdiction row (§44.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Jurisdiction {
    UsFederal,
    UsCa,
    CaFederal,
    /// Every province (rows [U] until OPEN-OWN-21; FE-14).
    CaProvinces,
}

const JURISDICTIONS: &[(&str, Jurisdiction)] = &[
    ("US-federal", Jurisdiction::UsFederal),
    ("US-CA", Jurisdiction::UsCa),
    ("CA-federal", Jurisdiction::CaFederal),
    ("CA-provinces", Jurisdiction::CaProvinces),
];

impl Jurisdiction {
    pub const ALL: [Jurisdiction; 4] = [
        Jurisdiction::UsFederal,
        Jurisdiction::UsCa,
        Jurisdiction::CaFederal,
        Jurisdiction::CaProvinces,
    ];

    pub fn is_canadian(self) -> bool {
        matches!(self, Jurisdiction::CaFederal | Jurisdiction::CaProvinces)
    }
}

/// The §44.8 effect-level legal controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlId {
    Tag50AtsOperator,
    PositionAggregation,
    BonaFideHedgeStatus,
    PraBarred,
    OrdinaryCourseGuard,
    VerifiedReceiptCapacity,
    ObligationRegister,
    RinUsageRules,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegalControl {
    pub id: ControlId,
    /// Where the control applies within the class ("futures legs", "M&A", "US-CA").
    pub scope: Option<String>,
    pub applies: String,
    pub mechanism: String,
    pub source: String,
}

/// A California statutory package (8 CCR 5189.1; FE-14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageId {
    /// MOOC under (t).
    MoocT,
    /// MOC under (n).
    MocN,
    /// Damage mechanism review and hierarchy of hazard controls analysis, (n)(3).
    DmrHcaN3,
    /// Human factors, (s)(5).
    HfS5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub id: PackageId,
    /// The condition, when the package is not always required.
    pub when: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JurisdictionRow {
    pub j: Jurisdiction,
    pub cap: Ceiling,
    pub lane: ClassLane,
    pub label: RowLabel,
    pub basis: CeilingBasis,
    pub acts: Vec<String>,
    pub packages: Vec<Package>,
    pub note: Option<String>,
}

/// One §44.6 row: the plan's cells (`*_text`, `cell`, `decision`, `test_lane`, `controls_text`, `on_demotion`) and
/// their typed reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionClass {
    pub id: String,
    pub cell: String,
    pub decision: String,
    pub status: ClassStatus,
    pub status_ref: Option<String>,
    pub plan_refs: Vec<String>,
    pub rev_text: String,
    pub rev: Rev,
    pub sev_text: String,
    pub sev: Sev,
    pub sev_rule: SevRule,
    pub sev_condition: Option<String>,
    pub band_text: String,
    pub bands: Vec<LegalBand>,
    pub ceiling_text: String,
    pub ceiling: Ceiling,
    pub ceiling_basis: CeilingBasis,
    pub b4_ceiling: Option<String>,
    pub lane_text: String,
    pub lane: ClassLane,
    pub test_lane: String,
    pub acts: Vec<String>,
    pub controls_text: String,
    pub on_demotion: String,
    pub refusals: Vec<u16>,
    /// `None` until declared (verb ids arrive with BD-196); `Some([])` is "no verb".
    pub verbs_real: Option<Vec<String>>,
    pub verbs_gym: Option<Vec<String>>,
    pub controls: Vec<LegalControl>,
    pub jurisdictions: Vec<JurisdictionRow>,
}

impl DecisionClass {
    pub fn jurisdiction(&self, j: Jurisdiction) -> Option<&JurisdictionRow> {
        self.jurisdictions.iter().find(|r| r.j == j)
    }
}

/// The class rows, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionClassesRows {
    pub source: String,
    pub classes: Vec<DecisionClass>,
}

impl DecisionClassesRows {
    pub fn get(&self, id: &str) -> Option<&DecisionClass> {
        self.classes.iter().find(|c| c.id == id)
    }
}

/// An act's jurisdiction selector (P1 S2 G03-I24).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActJurisdiction {
    All,
    /// US-federal and every state row.
    Us,
    UsCa,
    /// CA-federal and every province.
    Ca,
    CaFederal,
    /// [U] until the carrier row names it, so required wherever its classes apply.
    PerCarrier,
}

const ACT_JURISDICTIONS: &[(&str, ActJurisdiction)] = &[
    ("all", ActJurisdiction::All),
    ("US", ActJurisdiction::Us),
    ("US-CA", ActJurisdiction::UsCa),
    ("CA", ActJurisdiction::Ca),
    ("CA-federal", ActJurisdiction::CaFederal),
    ("per carrier", ActJurisdiction::PerCarrier),
];

impl ActJurisdiction {
    pub fn covers(self, j: Jurisdiction) -> bool {
        match self {
            ActJurisdiction::All | ActJurisdiction::PerCarrier => true,
            ActJurisdiction::Us => !j.is_canadian(),
            ActJurisdiction::UsCa => j == Jurisdiction::UsCa,
            ActJurisdiction::Ca => j.is_canadian(),
            ActJurisdiction::CaFederal => j == Jurisdiction::CaFederal,
        }
    }
}

/// §44.7's `delegation`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Delegation {
    /// No designee pattern exists.
    None,
    /// A signed human-to-human chain checked against `rule`.
    Designee {
        rule: String,
        conditions: String,
    },
    SitePolicy,
}

/// A Classes token: a class id or one of the closed selectors (P1 S2 G03-I25).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClassSelector {
    Class(String),
    Promotions,
    EveryELane,
    EveryPLane,
    EveryA2,
    All,
    /// The act is the human step a §60.9 remedy names, not one a class requires (ADR-030).
    RefusalRemedies,
}

const SELECTORS: &[(&str, u8)] = &[
    ("promotions", 0),
    ("every E-lane class", 1),
    ("every P-lane class", 2),
    ("every A2 class", 3),
    ("all", 4),
    ("refusal remedies", 5),
];

impl ClassSelector {
    /// Whether the selector names `c`. Promotions are flows and refusal remedies name no class. "Every A2 class" reads as a class whose
    /// ceiling is a level, range or per-SEV split reaching A2 or above (it prepares effects under per-effect tokens);
    /// drafts, the FA profile and barred classes are not (lead reading).
    pub fn covers(&self, c: &DecisionClass) -> bool {
        match self {
            ClassSelector::Class(id) => *id == c.id,
            ClassSelector::Promotions | ClassSelector::RefusalRemedies => false,
            ClassSelector::EveryELane => c.lane == ClassLane::E,
            ClassSelector::EveryPLane => c.lane == ClassLane::P,
            ClassSelector::EveryA2 => {
                matches!(
                    c.ceiling,
                    Ceiling::Level { .. } | Ceiling::Range { .. } | Ceiling::BySev { .. }
                ) && c.ceiling.max_level() >= AutonomyLevel::A2
            }
            ClassSelector::All => true,
        }
    }
}

/// One §44.7 row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HumanAct {
    pub id: String,
    pub cell: String,
    pub act: String,
    pub rule: String,
    pub jurisdiction: Vec<ActJurisdiction>,
    pub jurisdiction_text: String,
    pub jurisdiction_note: Option<String>,
    pub role: String,
    pub role_text: String,
    pub delegation: Delegation,
    pub classes: Vec<ClassSelector>,
    pub classes_text: String,
    pub classes_note: Option<String>,
    pub refusals: Vec<u16>,
}

impl HumanAct {
    pub fn applies_in(&self, j: Jurisdiction) -> bool {
        self.jurisdiction.iter().any(|s| s.covers(j))
    }
}

/// The act rows, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HumanActsRows {
    pub source: String,
    pub acts: Vec<HumanAct>,
}

impl HumanActsRows {
    pub fn get(&self, id: &str) -> Option<&HumanAct> {
        self.acts.iter().find(|a| a.id == id)
    }
}

/// Both registries, cross-checked, with their epochs: `Digest32::of` over each file's canonical rendering, the
/// "registry epoch" a `CheckReceipt` binds (§44.3, §44.11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
    pub classes: DecisionClassesRows,
    pub acts: HumanActsRows,
    pub classes_epoch: Digest32,
    pub acts_epoch: Digest32,
}

impl Authority {
    /// The acts required for `class` in `j`: those its row names or whose selector covers it, in force in `j`.
    pub fn acts_for(&self, class: &str, j: Jurisdiction) -> Vec<&HumanAct> {
        let Some(c) = self.classes.get(class) else {
            return Vec::new();
        };
        self.acts
            .acts
            .iter()
            .filter(|a| {
                a.applies_in(j) && (c.acts.contains(&a.id) || a.classes.iter().any(|s| s.covers(c)))
            })
            .collect()
    }
}

/// Parse both registries, then [`check_authority`].
pub fn load_authority(classes: &[u8], acts: &[u8]) -> Result<Authority, RegistryError> {
    let c = DecisionClasses::parse(classes)?;
    let a = HumanActs::parse(acts)?;
    check_authority(&c, &a)?;
    Ok(Authority {
        classes_epoch: epoch(CLASSES, "forl.registry.decision_classes.v1", classes)?,
        acts_epoch: epoch(ACTS, "forl.registry.human_acts.v1", acts)?,
        classes: c,
        acts: a,
    })
}

fn epoch(name: &'static str, tag: &'static str, bytes: &[u8]) -> R<Digest32> {
    let t = document(name, bytes)?;
    Ok(Digest32::of(tag, crate::toml::render(&t).as_bytes()))
}

/// The rules over both files: every class an act names exists, every act a class or jurisdiction row names exists,
/// and a jurisdiction row names only acts in force there.
pub fn check_authority(
    classes: &DecisionClassesRows,
    acts: &HumanActsRows,
) -> Result<(), RegistryError> {
    for a in &acts.acts {
        for s in &a.classes {
            if let ClassSelector::Class(id) = s
                && classes.get(id).is_none()
            {
                return Err(invariant(
                    ACTS,
                    "human_acts/unknown-class",
                    &a.id,
                    "classes",
                    format!("{id} is not a class in registries/decision_classes.toml"),
                ));
            }
        }
    }
    let unknown = |c: &DecisionClass, path: String, id: &str| {
        invariant(
            CLASSES,
            "decision_classes/unknown-act",
            &c.id,
            &path,
            format!("{id} is not an act in registries/human_acts.toml"),
        )
    };
    for c in &classes.classes {
        if let Some(id) = c.acts.iter().find(|id| acts.get(id).is_none()) {
            return Err(unknown(c, "acts".into(), id));
        }
        for (i, r) in c.jurisdictions.iter().enumerate() {
            for id in &r.acts {
                let Some(a) = acts.get(id) else {
                    return Err(unknown(c, format!("jurisdiction[{i}].acts"), id));
                };
                if !a.applies_in(r.j) {
                    return Err(invariant(
                        CLASSES,
                        "decision_classes/act-outside-jurisdiction",
                        &c.id,
                        &format!("jurisdiction[{i}].acts"),
                        format!(
                            "{id} is not in force in {:?} ({})",
                            r.j, a.jurisdiction_text
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

impl RegistrySchema for DecisionClasses {
    const NAME: &'static str = CLASSES;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-079";
    type Rows = DecisionClassesRows;

    fn parse(bytes: &[u8]) -> R<DecisionClassesRows> {
        let t = document(CLASSES, bytes)?;
        let mut root = Obj::root(CLASSES, &t);
        root.version("schema_version", 1)?;
        let source = root.text("source")?;
        let mut classes = Vec::new();
        let mut seen = BTreeSet::new();
        for o in root.tables("class")? {
            let c = class_row(o)?;
            if !seen.insert(c.id.clone()) {
                return Err(invariant(
                    CLASSES,
                    "decision_classes/duplicate-id",
                    &c.id,
                    "id",
                    "a second row with this id",
                ));
            }
            classes.push(c);
        }
        root.finish()?;
        Ok(DecisionClassesRows { source, classes })
    }

    fn count(rows: &DecisionClassesRows) -> usize {
        rows.classes.len()
    }
}

impl RegistrySchema for HumanActs {
    const NAME: &'static str = ACTS;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M0;
    const OWNER: &'static str = "BD-079";
    type Rows = HumanActsRows;

    fn parse(bytes: &[u8]) -> R<HumanActsRows> {
        let t = document(ACTS, bytes)?;
        let mut root = Obj::root(ACTS, &t);
        root.version("schema_version", 1)?;
        let source = root.text("source")?;
        let mut acts = Vec::new();
        let mut seen = BTreeSet::new();
        for o in root.tables("act")? {
            let a = act_row(o)?;
            if !seen.insert(a.id.clone()) {
                return Err(invariant(
                    ACTS,
                    "human_acts/duplicate-id",
                    &a.id,
                    "id",
                    "a second row with this id",
                ));
            }
            acts.push(a);
        }
        root.finish()?;
        Ok(HumanActsRows { source, acts })
    }

    fn count(rows: &HumanActsRows) -> usize {
        rows.acts.len()
    }
}

/// `<prefix><SEG>(-<SEG>)*` with SEG one or more of `A-Z0-9`.
fn well_formed(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix).is_some_and(|rest| {
        rest.split('-').all(|seg| {
            !seg.is_empty()
                && seg
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        })
    })
}

fn checked_id(o: &Obj<'_>, path: &str, s: String, prefix: &str) -> R<String> {
    if well_formed(&s, prefix) {
        Ok(s)
    } else {
        o.fail(
            ErrorKind::BadId,
            path,
            format!("{s:?} is not {prefix}<SEG>(-<SEG>)*"),
        )
    }
}

fn act_ids(o: &mut Obj<'_>, k: &str) -> R<Vec<String>> {
    let ids = o.strs(k)?;
    ids.into_iter()
        .enumerate()
        .map(|(i, s)| checked_id(o, &format!("{k}[{i}]"), s, "HA-"))
        .collect()
}

fn one_of<T: Copy>(o: &Obj<'_>, path: &str, s: &str, options: &[(&str, T)]) -> R<T> {
    match options.iter().find(|(n, _)| *n == s) {
        Some((_, t)) => Ok(*t),
        None => {
            let names: Vec<&str> = options.iter().map(|(n, _)| *n).collect();
            o.fail(
                ErrorKind::BadValue,
                path,
                format!("{s:?} is not one of {}", names.join(", ")),
            )
        }
    }
}

fn codes(o: &mut Obj<'_>, k: &str) -> R<Vec<u16>> {
    if !o.has(k) {
        return Ok(Vec::new());
    }
    let xs = o.ints(k)?;
    xs.into_iter()
        .enumerate()
        .map(|(i, x)| match u16::try_from(x) {
            Ok(c) if (100..=999).contains(&c) => Ok(c),
            _ => o.fail(
                ErrorKind::BadValue,
                &format!("{k}[{i}]"),
                format!("{x} is not a refusal code"),
            ),
        })
        .collect()
}

/// A ceiling table. A class row's carries the plan cell as `text`; a jurisdiction row's cap has none.
fn read_ceiling(o: &mut Obj<'_>, k: &str, with_text: bool) -> R<(String, Ceiling)> {
    let mut t = o.table(k)?;
    let text = if with_text {
        t.text("text")?
    } else {
        String::new()
    };
    let kind = t.pick(
        "kind",
        &[
            ("none", 0),
            ("level", 1),
            ("draft", 2),
            ("range", 3),
            ("by_sev", 4),
            ("fa_profile", 5),
            ("barred", 6),
        ],
    )?;
    let c = match kind {
        0 => Ceiling::None,
        1 => Ceiling::Level {
            level: t.pick("level", LEVELS)?,
            permanent: t.opt_bool("permanent")?.unwrap_or(false),
        },
        2 => Ceiling::Draft,
        3 => {
            let (low, high) = (t.pick("low", LEVELS)?, t.pick("high", LEVELS)?);
            if low >= high {
                return t.fail(ErrorKind::BadValue, "high", "a range rises");
            }
            Ceiling::Range { low, high }
        }
        4 => Ceiling::BySev {
            sev1: t.pick("sev1", LEVELS)?,
            sev2: t.pick("sev2", LEVELS)?,
        },
        5 => Ceiling::FaProfile,
        _ => Ceiling::Barred,
    };
    t.finish()?;
    Ok((text, c))
}

const BASES: &[(&str, CeilingBasis)] = &[
    ("legal_fact", CeilingBasis::LegalFact),
    ("prudence", CeilingBasis::Prudence),
    ("owner_value", CeilingBasis::OwnerValue),
    ("product_preference", CeilingBasis::ProductPreference),
];

const LANES: &[(&str, ClassLane)] = &[
    ("E", ClassLane::E),
    ("P", ClassLane::P),
    ("none", ClassLane::None),
];

fn class_row(mut o: Obj<'_>) -> R<DecisionClass> {
    let id = o.text("id")?;
    let id = checked_id(&o, "id", id, "DC-")?;
    o.set_row(&id);
    let cell = o.text("cell")?;
    let decision = o.text("decision")?;
    let status = o.pick(
        "status",
        &[
            ("active", ClassStatus::Active),
            ("proposed", ClassStatus::Proposed),
            ("ratified", ClassStatus::Ratified),
        ],
    )?;
    let status_ref = o.opt_str("status_ref")?;
    let plan_refs = o.opt_strs("plan_refs")?.unwrap_or_default();

    let mut t = o.table("rev")?;
    let rev_text = t.text("text")?;
    let rev = t.pick(
        "worst",
        &[
            ("REV0", Rev::Rev0),
            ("REV1", Rev::Rev1),
            ("REV2", Rev::Rev2),
            ("REV3", Rev::Rev3),
            ("per_fa", Rev::PerFa),
        ],
    )?;
    t.finish()?;

    let mut t = o.table("sev")?;
    let sev_text = t.text("text")?;
    let worst_case = t.pick("rule", &[("fixed", false), ("worst_case", true)])?;
    let sev = t.pick(
        "worst",
        &[
            ("SEV1", Sev::Sev1),
            ("SEV2", Sev::Sev2),
            ("SEV3", Sev::Sev3),
        ],
    )?;
    let sev_condition = t.opt_str("condition")?;
    let sev_rule = if worst_case {
        let nonblank = |s: Option<String>| s.filter(|s| !s.trim().is_empty());
        let horizon = nonblank(t.opt_str("consequence_horizon")?);
        let reversal = nonblank(t.opt_str("reversal_model")?);
        match (horizon, reversal) {
            (Some(consequence_horizon), Some(reversal_model)) => SevRule::WorstCase {
                consequence_horizon,
                reversal_model,
            },
            (h, _) => {
                let missing = if h.is_none() {
                    "consequence_horizon"
                } else {
                    "reversal_model"
                };
                return Err(t.invariant(
                    "decision_classes/worst-case-unspecified",
                    missing,
                    "a worst_case severity names its consequence horizon and reversal model (§44.5, EDR GA-19)",
                ));
            }
        }
    } else {
        SevRule::Fixed
    };
    t.finish()?;

    let mut t = o.table("band")?;
    let band_text = t.text("text")?;
    t.finish()?;
    let names = o.strs("bands")?;
    let bands = names
        .iter()
        .enumerate()
        .map(|(i, s)| {
            one_of(
                &o,
                &format!("bands[{i}]"),
                s,
                &[
                    ("A", LegalBand::A),
                    ("B", LegalBand::B),
                    ("C", LegalBand::C),
                ],
            )
        })
        .collect::<R<Vec<_>>>()?;
    if bands.is_empty() {
        return o.fail(ErrorKind::MissingField, "bands", "a class has a legal band");
    }
    let (ceiling_text, ceiling) = read_ceiling(&mut o, "ceiling", true)?;
    let ceiling_basis = o.pick("ceiling_basis", BASES)?;
    let b4_ceiling = o.opt_str("b4_ceiling")?;
    let mut t = o.table("lane")?;
    let lane_text = t.text("text")?;
    let lane = t.pick("lane", LANES)?;
    t.finish()?;
    let test_lane = o.text("test_lane")?;
    let acts = act_ids(&mut o, "acts")?;
    let controls_text = o.text("controls_text")?;
    let on_demotion = o.text("on_demotion")?;
    let refusals = codes(&mut o, "refusals")?;
    let verbs_real = o.opt_strs("verbs_real")?;
    let verbs_gym = o.opt_strs("verbs_gym")?;

    let mut controls = Vec::new();
    for mut t in o.opt_tables("control")? {
        controls.push(LegalControl {
            id: t.pick(
                "id",
                &[
                    ("tag50_ats_operator", ControlId::Tag50AtsOperator),
                    ("position_aggregation", ControlId::PositionAggregation),
                    ("bona_fide_hedge_status", ControlId::BonaFideHedgeStatus),
                    ("pra_barred", ControlId::PraBarred),
                    ("ordinary_course_guard", ControlId::OrdinaryCourseGuard),
                    (
                        "verified_receipt_capacity",
                        ControlId::VerifiedReceiptCapacity,
                    ),
                    ("obligation_register", ControlId::ObligationRegister),
                    ("rin_usage_rules", ControlId::RinUsageRules),
                ],
            )?,
            scope: t.opt_str("scope")?,
            applies: t.text("applies")?,
            mechanism: t.text("mechanism")?,
            source: t.text("source")?,
        });
        t.finish()?;
    }

    let mut jurisdictions: Vec<JurisdictionRow> = Vec::new();
    for (i, mut t) in o.tables("jurisdiction")?.into_iter().enumerate() {
        let token = t.str("j")?;
        let Some(&(_, j)) = JURISDICTIONS.iter().find(|(n, _)| *n == token) else {
            return Err(t.invariant(
                "decision_classes/jurisdiction-out-of-grammar",
                "j",
                format!("{token:?} is not US-federal, US-CA, CA-federal or CA-provinces"),
            ));
        };
        let (_, cap) = read_ceiling(&mut t, "cap", false)?;
        let lane = t.pick("lane", LANES)?;
        if j.is_canadian() && (cap.max_level() > AutonomyLevel::A2 || lane == ClassLane::E) {
            return Err(t.invariant(
                "decision_classes/canadian-above-a2p",
                "cap",
                format!(
                    "jurisdiction[{i}] {token} admits {:?} on lane {lane:?}; Canadian sites run at A2 + P until \
                     OPEN-OWN-21 is ruled (§44.6)",
                    cap.max_level()
                ),
            ));
        }
        let label = t.pick(
            "label",
            &[
                ("FACT", RowLabel::Fact),
                ("DESIGN", RowLabel::Design),
                ("[U]", RowLabel::Unverified),
            ],
        )?;
        let basis = t.pick("basis", BASES)?;
        let acts = act_ids(&mut t, "acts")?;
        let mut packages = Vec::new();
        for mut p in t.opt_tables("packages")? {
            packages.push(Package {
                id: p.pick(
                    "id",
                    &[
                        ("MOOC (t)", PackageId::MoocT),
                        ("MOC (n)", PackageId::MocN),
                        ("DMR/HCA (n)(3)", PackageId::DmrHcaN3),
                        ("HF (s)(5)", PackageId::HfS5),
                    ],
                )?,
                when: p.opt_str("when")?,
            });
            p.finish()?;
        }
        let note = t.opt_str("note")?;
        t.finish()?;
        if jurisdictions.iter().any(|r| r.j == j) {
            return Err(o.invariant(
                "decision_classes/jurisdiction-rows",
                "jurisdiction",
                format!("two {token} rows"),
            ));
        }
        jurisdictions.push(JurisdictionRow {
            j,
            cap,
            lane,
            label,
            basis,
            acts,
            packages,
            note,
        });
    }
    if let Some(&(name, _)) = JURISDICTIONS
        .iter()
        .find(|(_, j)| !jurisdictions.iter().any(|r| r.j == *j))
    {
        return Err(o.invariant(
            "decision_classes/jurisdiction-rows",
            "jurisdiction",
            format!("no {name} row; every class carries US-federal, US-CA, CA-federal and CA-provinces (§44.6)"),
        ));
    }
    if bands.contains(&LegalBand::A)
        && (ceiling != Ceiling::None || jurisdictions.iter().any(|r| r.cap != Ceiling::None))
    {
        return Err(o.invariant(
            "decision_classes/band-a-ceiling",
            "ceiling",
            "a Band A class has no agent path in either universe (ADR-020; §44.5)",
        ));
    }
    o.finish()?;
    Ok(DecisionClass {
        id,
        cell,
        decision,
        status,
        status_ref,
        plan_refs,
        rev_text,
        rev,
        sev_text,
        sev,
        sev_rule,
        sev_condition,
        band_text,
        bands,
        ceiling_text,
        ceiling,
        ceiling_basis,
        b4_ceiling,
        lane_text,
        lane,
        test_lane,
        acts,
        controls_text,
        on_demotion,
        refusals,
        verbs_real,
        verbs_gym,
        controls,
        jurisdictions,
    })
}

fn act_row(mut o: Obj<'_>) -> R<HumanAct> {
    let id = o.text("id")?;
    let id = checked_id(&o, "id", id, "HA-")?;
    o.set_row(&id);
    let cell = o.text("cell")?;
    let act = o.text("act")?;
    let rule = o.text("rule")?;
    let tokens = o.strs("jurisdiction")?;
    let mut jurisdiction = Vec::new();
    for (i, s) in tokens.iter().enumerate() {
        match ACT_JURISDICTIONS.iter().find(|(n, _)| n == s) {
            Some(&(_, j)) => jurisdiction.push(j),
            None => {
                return Err(o.invariant(
                    "human_acts/jurisdiction-out-of-grammar",
                    &format!("jurisdiction[{i}]"),
                    format!(
                        "{s:?} is not all, US, US-CA, CA, CA-federal or per carrier (P1 S2 G03-I24)"
                    ),
                ));
            }
        }
    }
    if jurisdiction.is_empty() {
        return o.fail(
            ErrorKind::MissingField,
            "jurisdiction",
            "an act is in force somewhere",
        );
    }
    let jurisdiction_text = o.text("jurisdiction_text")?;
    let jurisdiction_note = o.opt_str("jurisdiction_note")?;
    let role = o.text("role")?;
    let role_text = o.text("role_text")?;
    let mut t = o.table("delegation")?;
    let delegation = match t.pick("kind", &[("none", 0), ("designee", 1), ("site_policy", 2)])? {
        0 => Delegation::None,
        1 => Delegation::Designee {
            rule: t.text("rule")?,
            conditions: t.text("conditions")?,
        },
        _ => Delegation::SitePolicy,
    };
    t.finish()?;
    if NO_DELEGATION.contains(&id.as_str()) && delegation != Delegation::None {
        return Err(o.invariant(
            "human_acts/delegation-forbidden",
            "delegation",
            format!("{id} admits no delegation (§44.7: SEC Rule 13a-14, NI 52-109, the board)"),
        ));
    }
    let tokens = o.strs("classes")?;
    let mut classes = Vec::new();
    for (i, s) in tokens.into_iter().enumerate() {
        if well_formed(&s, "DC-") {
            classes.push(ClassSelector::Class(s));
            continue;
        }
        match SELECTORS.iter().find(|(n, _)| *n == s) {
            Some(&(_, k)) => classes.push(match k {
                0 => ClassSelector::Promotions,
                1 => ClassSelector::EveryELane,
                2 => ClassSelector::EveryPLane,
                3 => ClassSelector::EveryA2,
                4 => ClassSelector::All,
                _ => ClassSelector::RefusalRemedies,
            }),
            None => {
                return Err(o.invariant(
                    "human_acts/unknown-selector",
                    &format!("classes[{i}]"),
                    format!(
                        "{s:?} is neither a class id nor promotions, every E-lane class, every P-lane class, every \
                         A2 class, all or refusal remedies (P1 S2 G03-I25; ADR-030)"
                    ),
                ));
            }
        }
    }
    if classes.is_empty() {
        return o.fail(
            ErrorKind::MissingField,
            "classes",
            "an act names its classes",
        );
    }
    let classes_text = o.text("classes_text")?;
    let classes_note = o.opt_str("classes_note")?;
    let refusals = codes(&mut o, "refusals")?;
    o.finish()?;
    Ok(HumanAct {
        id,
        cell,
        act,
        rule,
        jurisdiction,
        jurisdiction_text,
        jurisdiction_note,
        role,
        role_text,
        delegation,
        classes,
        classes_text,
        classes_note,
        refusals,
    })
}
