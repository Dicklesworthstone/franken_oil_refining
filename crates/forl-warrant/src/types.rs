//! Canonical §44.3 authority types for `forl-warrant` (K1, pure, C0).
//!
//! Verification only (`INV-WAR-7`): no mint, sign, ratify or approve API exists here.
//! Every checker output carries `forl_types::NoAuthorityFlags` (all five fields hard false).

use crate::envelope::Envelope;
use forl_claim::{Claim, ClaimError, ClaimId, ClaimPayload};
use forl_types::{
    AxisInstant, Digest32, Encoder, NoAuthorityFlags, Refusal, SceFlags, SeatId, SeatScope,
    UtcInstant, WallId, WoCriticality,
};
use std::collections::{BTreeMap, BTreeSet};

/// §44.3 / §44.4 autonomy levels (`P` and `G` are lanes, never levels).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
#[repr(u8)]
pub enum AutonomyLevel {
    A0 = 0,
    A1 = 1,
    A2 = 2,
    A3 = 3,
    A4 = 4,
}

impl AutonomyLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A0 => "A0",
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::A3 => "A3",
            Self::A4 => "A4",
        }
    }
}

/// §44.3 execution lanes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Lane {
    A(AutonomyLevel),
    /// Delegated execution (`A3`/`A4` via `forl-warrantd`).
    E,
    /// Ratified deterministic policy.
    P,
    /// Gym simulation lane.
    G,
}

/// §44.5 legal bands (`A` safety layers, `B` statutory human acts, `C` commercial).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum LegalBand {
    A,
    B,
    C,
}

/// §44.5 reversibility class (`Rev0` most irreversible .. `Rev3` cheapest reversal).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
#[repr(u8)]
pub enum Rev {
    Rev0 = 0,
    Rev1 = 1,
    Rev2 = 2,
    Rev3 = 3,
}

/// Range reversibility (`2->1` or `1-0`); `INV-WAR-12` evaluates strictly at `worst`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RevRange {
    pub worst: Rev,
    pub best: Rev,
}

impl RevRange {
    pub const fn fixed(rev: Rev) -> Self {
        Self {
            worst: rev,
            best: rev,
        }
    }

    pub const fn range(a: Rev, b: Rev) -> Self {
        if (a as u8) <= (b as u8) {
            Self { worst: a, best: b }
        } else {
            Self { worst: b, best: a }
        }
    }
}

/// §44.5 severity tier (`Sev1 <= $10k`, `Sev2 <= $1M`, `Sev3 > $1M` or safety/regulatory).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
#[repr(u8)]
pub enum SevLevel {
    Sev1 = 1,
    Sev2 = 2,
    Sev3 = 3,
}

impl SevLevel {
    /// Classify integer US dollar cents per §44.5 (`TARGET` defaults).
    pub const fn from_worst_case_cents(cents: i128) -> Self {
        if cents <= 1_000_000 {
            Self::Sev1
        } else if cents <= 100_000_000 {
            Self::Sev2
        } else {
            Self::Sev3
        }
    }
}

/// §44.5 severity rule (EDR GA-19: `WorstCase` requires consequence horizon and reversal model).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SevRule {
    Fixed(SevLevel),
    WorstCase {
        /// The worst severity the row declares.
        worst: SevLevel,
        /// Which consequences count, in the registry's words.
        consequence_horizon: String,
        reversal_model: String,
    },
}

impl SevRule {
    /// The worst severity that the row declares for its class.
    pub const fn worst(&self) -> SevLevel {
        match self {
            Self::Fixed(worst) | Self::WorstCase { worst, .. } => *worst,
        }
    }
}

/// §44.4 / §44.6 witness requirement governing `A3`/`A4` admissibility under `INV-WAR-12`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum WitnessRule {
    None,
    FeasibilityWitness,
}

/// §44.2 two authority universes (`Real` and `Gym` never cross; `309`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum AuthorityUniverse {
    Real,
    Gym,
}

/// `OPEN-OWN-01` deployment option (default `(a)`: `forl-warrantd` dormant, null dispatch only).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DeploymentOption {
    A,
    B,
    C,
}

/// §44.6 jurisdiction selector (Canadian sites capped at `A2 + P` until `OPEN-OWN-21`).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub enum Jurisdiction {
    UsFederal,
    UsCa,
    CaFederal,
    CaProvince(String),
}

impl Jurisdiction {
    pub fn is_canadian(&self) -> bool {
        matches!(self, Self::CaFederal | Self::CaProvince(_))
    }
}

/// §44.6 per-jurisdiction row attached to a `DecisionClass`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JurisdictionRow {
    pub jurisdiction: Jurisdiction,
    pub max_level: AutonomyLevel,
    pub note: String,
}

/// §44.6 demotion behavior when a class demotes (`INV-WAR-6`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DemotionAction {
    None,
    RevertToPriorPolicy,
    StandLastRatified,
    CancelQueued,
    FreezePriorities,
    FreezeBranch,
    WithdrawOpenOrders,
}

/// §44.3 / §44.6 decision-class row validated by `INV-WAR-12`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisionClass {
    pub id: String,
    pub band: LegalBand,
    pub rev: RevRange,
    pub sev: SevRule,
    pub ceiling: AutonomyLevel,
    /// The ceiling of a SEV2 instance, for a row that gives it one of its own (DC-SCHED: A3 for SEV1, A2 for SEV2).
    pub ceiling_sev2: Option<AutonomyLevel>,
    pub allow_a2_draft: bool,
    pub real_lane_verbs: BTreeSet<String>,
    pub gym_lane_verbs: BTreeSet<String>,
    pub jurisdictions: Vec<JurisdictionRow>,
    pub human_acts: Vec<String>,
    pub on_demotion: DemotionAction,
    pub witness: WitnessRule,
    pub refusals: Vec<u16>,
}

impl DecisionClass {
    /// The ceiling of one instance whose worst case is `sev` (§44.5, §44.6). An instance worse than the row declares stays at A2.
    /// For SEV3 the plan says so ("never promotable"). For a SEV2 instance of a SEV1 class it is our reading, the strict one.
    pub fn ceiling_at(&self, sev: SevLevel) -> AutonomyLevel {
        let ceiling = match self.ceiling_sev2 {
            Some(level) if sev >= SevLevel::Sev2 => level,
            _ => self.ceiling,
        };
        if sev > self.sev.worst() {
            ceiling.min(AutonomyLevel::A2)
        } else {
            ceiling
        }
    }
}

/// §44.3 agent principal identity (`INV-WAR-8`: any digest change voids grants).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentPrincipal {
    pub agent: String,
    pub model: String,
    pub version_digest: Digest32,
    pub harness_digest: Digest32,
    pub operator: String,
}

impl AgentPrincipal {
    fn encode_into(&self, enc: &mut Encoder) {
        let Self {
            agent,
            model,
            version_digest,
            harness_digest,
            operator,
        } = self;
        enc.field(agent.as_bytes());
        enc.field(model.as_bytes());
        enc.field(version_digest.as_bytes());
        enc.field(harness_digest.as_bytes());
        enc.field(operator.as_bytes());
    }
}

/// A list is its length and then its entries, so that no entry can move to the list beside it.
fn encode_list<'a>(enc: &mut Encoder, entries: impl ExactSizeIterator<Item = &'a str>) {
    enc.field(&(entries.len() as u64).to_le_bytes());
    entries.for_each(|entry| enc.field(entry.as_bytes()));
}

/// §44.3 approver session certificate (presence ceremony on `Z-SIGNER`, TTL <= 12h).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApproverSessionCert {
    pub id: String,
    pub role: String,
    pub scope: SeatScope,
    pub device_key: Digest32,
    pub issued_utc: UtcInstant,
    pub expires_utc: UtcInstant,
    pub root_sig: Vec<u8>,
}

/// Public-key-only verification hook (`INV-WAR-7`: no mint/sign/ratify/approve APIs exist in `forl-warrant`).
/// Every method answers for all fields of what it is given: a field that the signature does not cover has to make it say no.
pub trait PublicKeyVerifier {
    /// `root_sig` is the signature of Z-SIGNER's root key.
    fn verify_session_cert(&self, cert: &ApproverSessionCert) -> bool;
    /// `sig` is the signature of the certificate's `device_key`.
    fn verify_token(&self, cert: &ApproverSessionCert, token: &HumanAuthorityToken) -> bool;
    /// `sig` is the signature of `key` over the grant's own fields and its [`DelegationGrant::subject`], **and** Z-SIGNER knows `key` as a device of the named `signer`. Whoever makes a key can sign
    /// a grant with it, so the signature alone says nothing.
    fn verify_grant(&self, grant: &DelegationGrant) -> bool;
}

/// §44.3 single-use A2 human release token (`INV-WAR-14`). `effect` is the [`EffectIntent::digest`] of what the person was shown.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HumanAuthorityToken {
    pub id: String,
    pub human: String,
    pub role: String,
    pub scope: SeatScope,
    pub class: String,
    pub effect: Digest32,
    pub nonce: [u8; 32],
    pub issued_utc: UtcInstant,
    pub expires_utc: UtcInstant,
    pub session_cert: String,
    pub key: Digest32,
    pub sig: Vec<u8>,
}

/// §44.3 ex-ante signed delegation grant (`A3`/`A4`, `Z-SIGNER`, SoD witness required).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DelegationGrant {
    pub id: String,
    pub class: String,
    /// The one site, or the company, that the grant is for.
    pub scope: SeatScope,
    pub level: AutonomyLevel,
    pub principal: AgentPrincipal,
    pub envelope: Envelope,
    pub doa_ref: String,
    pub veto_window_secs: Option<u64>,
    /// Whole seconds, like `expires`: the signature holds no fraction.
    pub issued: UtcInstant,
    pub expires: UtcInstant,
    pub nonce: [u8; 32],
    pub signer: String,
    pub sod_witness: String,
    pub key: Digest32,
    pub sig: Vec<u8>,
}

impl DelegationGrant {
    /// Digest of what the signer's own message has no field for. That message names the id, class, scope, signer, key, nonce and both
    /// times itself and holds this digest as its subject. Numbers are little endian, a list is its length and then its entries.
    pub fn subject(&self) -> Digest32 {
        // No `..` in these patterns: whoever adds a field has to say here whether it is signed.
        let Self {
            level,
            principal,
            envelope,
            doa_ref,
            veto_window_secs,
            sod_witness,
            id: _,
            class: _,
            scope: _,
            issued: _,
            expires: _,
            nonce: _,
            signer: _,
            key: _,
            sig: _,
        } = self;
        let Envelope {
            per_action_cents,
            cumulative_cents,
            window_secs,
            detection_secs,
            counterparties,
            regime_ok,
            walls,
            post_detection_obligation_cents,
            reversal_cost_cents,
            margin_call_cents,
            correlation_bps,
        } = envelope;
        let mut enc = Encoder::new();
        enc.field(&[*level as u8]);
        principal.encode_into(&mut enc);
        enc.field(&per_action_cents.to_le_bytes());
        enc.field(&cumulative_cents.to_le_bytes());
        enc.field(&window_secs.to_le_bytes());
        enc.field(&detection_secs.to_le_bytes());
        enc.field(&post_detection_obligation_cents.to_le_bytes());
        enc.field(&reversal_cost_cents.to_le_bytes());
        enc.field(&margin_call_cents.to_le_bytes());
        enc.field(&correlation_bps.to_le_bytes());
        enc.field(&[u8::from(*regime_ok)]);
        encode_list(&mut enc, counterparties.iter().map(String::as_str));
        encode_list(&mut enc, walls.iter().map(WallId::as_str));
        enc.field(doa_ref.as_bytes());
        match veto_window_secs {
            Some(secs) => enc.field(&secs.to_le_bytes()),
            None => enc.field(&[]),
        }
        enc.field(sod_witness.as_bytes());
        Digest32::of("forl.warrant.grant-subject.v1", &enc.into_bytes())
    }
}

/// §44.3 policy ratification proving human approval of a policy artifact digest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ratification {
    pub id: String,
    pub artifact_id: String,
    pub body_digest: Digest32,
    pub signer: String,
    pub key: Digest32,
    pub sig: Vec<u8>,
}

/// §44.3 gym-only approval. Intentionally implements NO `From`/`Into` conversion into
/// `AuthorityProof` or `EffectIntent` (`INV-WAR-3`, enforced by `compile_fail` doctests).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GymApproval {
    pub season: String,
    pub seat: SeatId,
    pub principal: String,
    pub card: String,
    pub act: String,
}

/// K1 effect kind classified by `classify_effect`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EffectKind {
    RoutineWorkOrder,
    MaintenanceDeferral,
    MocPackage,
    RegulatedAttestation {
        human_act: String,
    },
    CommercialOrder,
    LabRequest,
    ScheduleRelease,
    /// A quarantine tag, a forecast or a Claim in FORL's own ledger.
    LedgerEntry,
    OperatingChange,
    PolicyDraft,
}

/// K1 target classification (`IsaL0`, `IsaL1`, `IsaL2`, `Sis`, `Unresolvable` always refuse `401`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum TargetKind {
    ForlLedger,
    ExternalAdapter,
    NullAdapter,
    FileExport,
    IsaL3L4,
    IsaL0,
    IsaL1,
    IsaL2,
    Sis,
    Unresolvable,
}

impl TargetKind {
    /// True iff this target lies in ISA L0–L2 / SIS or cannot be proven outside it (`401`).
    pub const fn is_ot_forbidden(self) -> bool {
        matches!(
            self,
            Self::IsaL0 | Self::IsaL1 | Self::IsaL2 | Self::Sis | Self::Unresolvable
        )
    }
}

/// §22.3 / §45.8 covered-process changes that derive an MOC trigger independently of agent declaration (`BD-082`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub enum CoveredChangeKind {
    Promotion,
    IowChange,
    SolChange,
    OutOfOperatingWindow,
    RatifiedPolicyLogicChange,
    EnvelopeChange,
    ProcessChemistry,
    Procedure,
    ControlSoftware,
    Staffing,
    /// A record that no register knows. Nobody can say what it is to change it.
    Unregistered,
}

impl CoveredChangeKind {
    pub const fn trigger_id(self) -> &'static str {
        match self {
            Self::Promotion => "MOC-TRG-PROMOTION",
            Self::IowChange => "MOC-TRG-IOW",
            Self::SolChange => "MOC-TRG-SOL",
            Self::OutOfOperatingWindow => "MOC-TRG-OUT-OF-WINDOW",
            Self::RatifiedPolicyLogicChange => "MOC-TRG-POLICY-LOGIC",
            Self::EnvelopeChange => "MOC-TRG-ENVELOPE",
            Self::ProcessChemistry => "MOC-TRG-PROCESS-CHEMISTRY",
            Self::Procedure => "MOC-TRG-PROCEDURE",
            Self::ControlSoftware => "MOC-TRG-CONTROL-SOFTWARE",
            Self::Staffing => "MOC-TRG-STAFFING",
            Self::Unregistered => "MOC-TRG-UNREGISTERED",
        }
    }
}

/// What a site runs by, as its registers have it at one revision (§22.3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteRegister {
    pub rev: Digest32,
    pub records: BTreeMap<String, SiteRecord>,
    /// The lowest and the highest value of each operating variable, both allowed, counted in the register's smallest step.
    pub windows: BTreeMap<String, (i64, i64)>,
    /// The level at which each decision class acts today.
    pub levels: BTreeMap<String, AutonomyLevel>,
}

/// One record in force: a limit, a procedure, a program, a staffing plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteRecord {
    /// What it is to change this record.
    pub change: CoveredChangeKind,
    /// Whether what runs by it is a covered process (29 CFR 1910.119).
    pub covered_process: bool,
    pub content: Digest32,
}

/// One thing that an effect changes, as its payload has it: what will be there afterwards. Which kind of change that is, the register says.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SiteChange {
    Record { id: String, content: Digest32 },
    Variable { tag: String, value: i64 },
    Level { class: String, level: AutonomyLevel },
}

/// The covered changes that an effect makes. Only [`MocScreen::of`] can say so, by holding the changes against the register.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MocScreen {
    pub(crate) register_rev: Digest32,
    pub(crate) found: BTreeSet<CoveredChangeKind>,
}

/// Recorded `HA-MOC-APPROVE` human act reference (`BD-082`; software never attests).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MocApprovalRef {
    pub act_id: String,
    pub approver: String,
    pub approver_role: String,
    pub package_digest: Digest32,
}

/// A claim that decides an effect. Only [`DecisiveClaim::of`] makes one, and it asks the claim itself. So nobody can say here that a
/// quote was measured, or leave out the wall that the number stands behind.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisiveClaim {
    pub(crate) id: ClaimId,
    /// Its evidence contains a statement that nobody reviewed.
    pub(crate) asserted: bool,
    /// It has no value, because that was refused.
    pub(crate) empty: bool,
    /// Why it may decide no A3 or A4 effect (§8.3), if that is so.
    pub(crate) barred: Option<Refusal>,
    pub(crate) walls: BTreeSet<WallId>,
}

impl DecisiveClaim {
    #[must_use]
    pub fn of<T: ClaimPayload>(claim: &Claim<T>) -> Self {
        let registered = |why: ClaimError| {
            why.refusal()
                .expect("each reason of `Claim::may_decide` has a row in §60.9")
        };
        Self {
            id: claim.id(),
            asserted: claim.body().evidence.contains_assertion(),
            empty: claim.body().value.refusal().is_some(),
            barred: claim.may_decide().err().map(registered),
            walls: claim.body().rights.walls.clone(),
        }
    }
}

/// §44.3 `VerifiedEffect<T: AxisInstant>`: `due` and `proposed_at` are locked to one sealed time
/// axis (`UtcInstant` in real universe, `SimTimeNs` in gym; mixing is a compile error, EDR GA-17).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedEffect<T: AxisInstant> {
    pub payload_digest: Digest32,
    /// Where the effect takes place and whose law holds there, as the registers have it. `check()` refuses an intent for another scope or
    /// under another law, so a grant for one site releases nothing at another, and no site declares itself out of its cap.
    pub scope: SeatScope,
    pub jurisdiction: Jurisdiction,
    /// Each thing whose state the effect changes, with all that it belongs to, as the registers have it: `SITE-000412/AREA-3/UNIT-CDU-1`.
    /// Whatever acts on a whole unit or site lists each part that it changes. A stop-work is held against these names; left empty, the
    /// effect is stopped by every one.
    pub reaches: BTreeSet<String>,
    pub kind: EffectKind,
    pub criticality: Option<WoCriticality>,
    pub sce_flags: SceFlags,
    pub due: Option<T>,
    pub proposed_at: Option<T>,
    pub moc_triggers: Vec<String>,
    pub target_kind: TargetKind,
    pub classification_verified: bool,
    pub moc_screen: MocScreen,
    pub moc_approval: Option<MocApprovalRef>,
    pub requires_dry_run: bool,
    pub dry_run_digest: Option<Digest32>,
    pub per_action_loss_cents: i128,
    pub counterparty: Option<String>,
    pub regime_ok: bool,
    /// The walls that the effect touches beside those of its deciding claims.
    pub touched_walls: BTreeSet<WallId>,
    pub has_unadjudicated_import: bool,
    pub decisive_claims: Vec<DecisiveClaim>,
    pub has_verified_witness: bool,
}

impl<T: AxisInstant> VerifiedEffect<T> {
    /// True for an effect on safety equipment. §44.5 makes it SEV3 at any amount of money. No fact here tells of a regulatory
    /// consequence; only an attestation is known, and step 5 refuses that.
    pub fn is_safety_or_regulatory(&self) -> bool {
        !self.sce_flags.flags().is_empty()
            || self
                .criticality
                .is_some_and(|c| c != WoCriticality::Routine)
            || matches!(self.kind, EffectKind::RegulatedAttestation { .. })
    }
}

/// §44.3 agent-prepared effect intent submitted to `check()`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectIntent {
    pub card: String,
    pub scope: SeatScope,
    pub jurisdiction: Jurisdiction,
    pub class: String,
    pub verb: String,
    pub requested_level: AutonomyLevel,
    pub payload_digest: Digest32,
    pub target: String,
    pub prepared_by: AgentPrincipal,
    pub witness_ref: Option<Digest32>,
    pub universe: AuthorityUniverse,
    pub active_walls: BTreeSet<WallId>,
}

impl EffectIntent {
    /// Digest of the whole frozen intent and of the loss that it was shown with: what a person's token releases (`INV-WAR-14`).
    pub fn digest(&self, loss_cents: i128) -> Digest32 {
        // No `..` in this pattern: whoever adds a field has to say here whether the person approves it.
        let Self {
            card,
            scope,
            jurisdiction,
            class,
            verb,
            requested_level,
            payload_digest,
            target,
            prepared_by,
            witness_ref,
            universe,
            active_walls,
        } = self;
        let (place, site) = match scope {
            SeatScope::Site(site) => ("site", site.as_str()),
            SeatScope::Company => ("company", ""),
        };
        let (law, province) = match jurisdiction {
            Jurisdiction::UsFederal => ("US", ""),
            Jurisdiction::UsCa => ("US-CA", ""),
            Jurisdiction::CaFederal => ("CA", ""),
            Jurisdiction::CaProvince(province) => ("CA-PROVINCE", province.as_str()),
        };
        let mut enc = Encoder::new();
        for text in [card.as_str(), place, site, law, province, class, verb] {
            enc.field(text.as_bytes());
        }
        enc.field(&[*requested_level as u8]);
        enc.field(payload_digest.as_bytes());
        enc.field(target.as_bytes());
        prepared_by.encode_into(&mut enc);
        match witness_ref {
            Some(witness) => enc.field(witness.as_bytes()),
            None => enc.field(&[]),
        }
        enc.field(&[u8::from(*universe == AuthorityUniverse::Real)]);
        encode_list(&mut enc, active_walls.iter().map(WallId::as_str));
        enc.field(&loss_cents.to_le_bytes());
        Digest32::of("forl.warrant.effect-intent.v1", &enc.into_bytes())
    }
}

/// §44.3 authority proof carried by an `EffectDispatch`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AuthorityProof {
    HumanToken(HumanAuthorityToken),
    Granted {
        grant_id: String,
        receipt: Box<WarrantCheckReceipt>,
    },
    Ratified {
        policy_version: String,
        ratification: Ratification,
    },
}

impl From<HumanAuthorityToken> for AuthorityProof {
    fn from(token: HumanAuthorityToken) -> Self {
        Self::HumanToken(token)
    }
}

/// §44.3 authority root presented to `check()`.
#[derive(Clone, Copy, Debug)]
pub enum AuthorityRoot<'a> {
    None,
    HumanToken(&'a HumanAuthorityToken),
    Grant(&'a DelegationGrant),
}

/// FE-39 / P2R ruling R3 T7_2-PE1: seven epochs bound into every `WarrantCheckReceipt` plus
/// the cumulative revision (which re-evaluates on CAS movement rather than firing `epoch_stale`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct EpochBindings {
    pub grant_epoch: u64,
    pub policy_epoch: u64,
    pub deployment_epoch: u64,
    pub registry_epoch: u64,
    pub kill_epoch: u64,
    pub stop_work_epoch: u64,
    pub moc_epoch: u64,
    pub cumulative_rev: u64,
}

impl EpochBindings {
    pub(crate) fn encode_into(&self, enc: &mut Encoder) {
        let Self {
            grant_epoch,
            policy_epoch,
            deployment_epoch,
            registry_epoch,
            kill_epoch,
            stop_work_epoch,
            moc_epoch,
            cumulative_rev,
        } = self;
        for count in [
            grant_epoch,
            policy_epoch,
            deployment_epoch,
            registry_epoch,
            kill_epoch,
            stop_work_epoch,
            moc_epoch,
            cumulative_rev,
        ] {
            enc.field(&count.to_le_bytes());
        }
    }

    /// Returns the name of the first changed epoch among the seven bound epochs, ignoring `cumulative_rev`.
    pub fn first_stale_epoch(&self, current: &Self) -> Option<&'static str> {
        if self.grant_epoch != current.grant_epoch {
            Some("grant_epoch")
        } else if self.policy_epoch != current.policy_epoch {
            Some("policy_epoch")
        } else if self.deployment_epoch != current.deployment_epoch {
            Some("deployment_epoch")
        } else if self.registry_epoch != current.registry_epoch {
            Some("registry_epoch")
        } else if self.kill_epoch != current.kill_epoch {
            Some("kill_epoch")
        } else if self.stop_work_epoch != current.stop_work_epoch {
            Some("stop_work_epoch")
        } else if self.moc_epoch != current.moc_epoch {
            Some("moc_epoch")
        } else {
            None
        }
    }
}

/// §44.11 alias for the seven bound epochs plus cumulative revision.
pub type EpochSet = EpochBindings;

/// §44.3 cumulative exposure and spent single-use tokens observed at `check()` time.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CumulativeState {
    pub used_cents: i128,
    pub spent_tokens: BTreeSet<String>,
    /// Full session certificates keyed by `cert.id` for chain verification (`BD-081`).
    pub session_certs: BTreeMap<String, ApproverSessionCert>,
    pub epochs: EpochBindings,
}

/// §44.3 kill / suspension / revoked-device state (`307 grant_suspended`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KillState {
    pub global_kill: bool,
    pub suspended_classes: BTreeSet<String>,
    /// Revoked approver signing device keys (`BD-081`: refuses `307`, never `303`).
    pub revoked_devices: BTreeSet<Digest32>,
    pub reason: Option<String>,
}

/// §44.3 / INV-WAR-13 active stop-work or shutdown state on targets.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StopWorkState {
    pub site_shutdown: bool,
    pub halted_targets: BTreeSet<String>,
    pub notice: Option<String>,
    /// The scopes with more open obligations than they bear (INV-WAR-19): `ObligationQueue::overflowing`. Nothing new starts there.
    #[cfg(feature = "full")]
    pub overflowing: Vec<SeatScope>,
}

impl StopWorkState {
    /// The subcase of 411 if one of these scopes has too many open obligations. A build without the feature `full` knows none.
    #[cfg(feature = "full")]
    pub(crate) fn overflow(&self, scopes: [&SeatScope; 2]) -> Option<&'static str> {
        crate::obligation::overflow_at(&self.overflowing, scopes)
    }

    #[cfg(not(feature = "full"))]
    pub(crate) fn overflow(&self, _: [&SeatScope; 2]) -> Option<&'static str> {
        None
    }
}

/// §23.10 / BD-080 approver review capacity descriptor (type exists at M0; enqueue enforcement at M1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReviewCapacity {
    pub role: String,
    pub max_cards_per_shift: u32,
    pub queued_cards: u32,
}

/// One evaluated check step recorded in `WarrantCheckReceipt`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepRecord {
    pub step: &'static str,
    pub code: u16,
    pub passed: bool,
    pub detail: String,
}

/// One failing check step recorded in `WarrantRefusal` (all failing steps recorded in §44.3 order).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepFailure {
    pub step: &'static str,
    pub code: u16,
    pub subcase: Option<&'static str>,
    /// This crate, or whoever refused the claim that decides the effect (step 13).
    pub raised_by: &'static str,
    pub detail: String,
}

impl StepFailure {
    /// A reason of this crate's own.
    pub(crate) fn ours(
        step: &'static str,
        code: u16,
        subcase: Option<&'static str>,
        detail: String,
    ) -> Self {
        Self {
            step,
            code,
            subcase,
            raised_by: "forl-warrant",
            detail,
        }
    }

    pub(crate) fn refusal(&self) -> Refusal {
        let detail = self.detail.clone();
        Refusal::new(self.code, self.subcase, self.raised_by, detail)
            .expect("every step's code and subcase are registered for whoever raises them")
    }
}

/// What released the effect that a receipt names. A reservation spends exactly this.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReleasedBy {
    /// Nothing: a draft at any level. A person performs the act, and FORL dispatches nothing (§44.4).
    Draft,
    Token {
        id: String,
        expires: UtcInstant,
    },
    /// `veto_window_secs` is 0 where nobody has to be given the time for a veto.
    Grant {
        id: String,
        expires: UtcInstant,
        veto_window_secs: u64,
        cumulative_cents: i128,
        window_secs: u64,
    },
}

/// `now` plus a span; a moment that no clock can reach never comes.
pub(crate) fn after(now: UtcInstant, secs: u64) -> UtcInstant {
    let nanos = i64::try_from(secs)
        .ok()
        .and_then(|s| s.checked_mul(1_000_000_000));
    UtcInstant(nanos.and_then(|n| now.0.checked_add(n)).unwrap_or(i64::MAX))
}

/// Output of a passing `check()` call. Always carries `NoAuthorityFlags` (five hard-false fields).
///
/// Only `check()` can make one, and nobody can change it: its fields are private to this crate. One that was stored or sent is a
/// record and releases nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WarrantCheckReceipt {
    pub(crate) intent: Digest32,
    pub(crate) card: String,
    pub(crate) class: String,
    pub(crate) effective_level: AutonomyLevel,
    pub(crate) payload_digest: Digest32,
    pub(crate) released_by: ReleasedBy,
    pub(crate) loss_cents: i128,
    pub(crate) epochs: EpochBindings,
    pub(crate) evaluated_steps: Vec<StepRecord>,
    pub(crate) no_authority: NoAuthorityFlags,
    pub(crate) digest: Digest32,
}

/// Output of a refusing `check()` or epoch/reservation guard. Always carries `NoAuthorityFlags`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WarrantRefusal {
    pub schema: &'static str,
    pub primary: Refusal,
    pub all_failures: Vec<StepFailure>,
    pub epochs: EpochBindings,
    pub no_authority: NoAuthorityFlags,
    pub alternatives: Vec<String>,
}

impl WarrantRefusal {
    pub const SCHEMA: &'static str = "forl.warrant.refusal.v1";

    /// The first failure gives the refusal its code.
    pub(crate) fn of(
        all_failures: Vec<StepFailure>,
        epochs: EpochBindings,
        alternatives: Vec<String>,
    ) -> Self {
        Self {
            schema: Self::SCHEMA,
            primary: all_failures[0].refusal(),
            all_failures,
            epochs,
            no_authority: NoAuthorityFlags::new(),
            alternatives,
        }
    }

    pub fn code(&self) -> u16 {
        self.primary.code().value()
    }

    pub fn subcase(&self) -> Option<&'static str> {
        self.primary.subcase()
    }

    pub fn exit_code(&self) -> u8 {
        self.primary.exit().value()
    }
}

impl WarrantCheckReceipt {
    pub const SCHEMA: &'static str = "forl.warrant.check_receipt.v1";

    /// [`EffectIntent::digest`] of what was checked, with its loss.
    pub fn intent(&self) -> Digest32 {
        self.intent
    }

    pub fn card(&self) -> &str {
        &self.card
    }

    pub fn class(&self) -> &str {
        &self.class
    }

    pub fn effective_level(&self) -> AutonomyLevel {
        self.effective_level
    }

    pub fn payload_digest(&self) -> Digest32 {
        self.payload_digest
    }

    pub fn released_by(&self) -> &ReleasedBy {
        &self.released_by
    }

    /// The loss of this one action that the envelopes were checked with.
    pub fn loss_cents(&self) -> i128 {
        self.loss_cents
    }

    pub fn epochs(&self) -> &EpochBindings {
        &self.epochs
    }

    pub fn evaluated_steps(&self) -> &[StepRecord] {
        &self.evaluated_steps
    }

    pub fn no_authority(&self) -> &NoAuthorityFlags {
        &self.no_authority
    }

    /// Names the decision in a log. It is no signature.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}
