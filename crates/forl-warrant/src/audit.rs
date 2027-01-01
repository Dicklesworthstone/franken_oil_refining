//! The two outputs of every check (INV-WAR-20, §44.3, §44.11, BD-158.4): the whole record for the checker's log, and what its caller gets to see.
//!
//! A refusal can say more than its reader may know: that a stop-work exists, whose change is still open, which grant is missing. So whoever
//! answers a request asks through a [`Request`]:
//!
//! - **The record comes first.** All steps run, whoever asks. An [`AuditReceipt`] with every step that failed goes to the [`CheckerLog`], and
//!   only when it is durable there is an answer.
//! - **The answer shows what the caller may inspect.** An [`InspectionScope`] says which [`Fact`]s that are, place by place. Every step rests on
//!   some of them or on none. A step that rests on a fact outside the scope is not shown, whether it passed or failed: one 301
//!   `diagnostic_visibility_denied` stands for all of them, always in the same words. So such a caller never learns that a check passed either,
//!   and nothing may go out on the strength of it.
//! - **The answer leaves on the quantum.** How long a check took depends on what it found. The answer waits for the next whole
//!   [`ResponseQuantum`], so the host has to choose one that is longer than any check.
//!
//! Whoever gets the answer gets no record:
//!
//! ```compile_fail,E0277
//! use forl_types::UtcInstant;
//! use forl_warrant::{AuditReceipt, CallerProjection, WarrantCheckReceipt};
//! fn more(answer: CallerProjection<WarrantCheckReceipt>) -> AuditReceipt<UtcInstant> {
//!     answer.into()
//! }
//! ```
//!
//! ```compile_fail,E0277
//! use forl_types::UtcInstant;
//! use forl_warrant::AuditReceipt;
//! fn keep(receipt: &AuditReceipt<UtcInstant>) -> AuditReceipt<UtcInstant> {
//!     AuditReceipt::clone(receipt)
//! }
//! ```
//!
//! What it gets are the refusals it may see:
//!
//! ```
//! use forl_types::Refusal;
//! use forl_warrant::{CallerProjection, WarrantCheckReceipt};
//! fn shown(answer: &CallerProjection<WarrantCheckReceipt>) -> &[Refusal] {
//!     answer.refusals()
//! }
//! ```

use crate::check::check;
use crate::gym::{GYM_SIS_MOVE, GymCheckReceipt, SeasonDesk, check_gym};
use crate::invariants::WarrantRegistry;
use crate::obligation::ObligationAxis;
use crate::types::{
    AuthorityRoot, CumulativeState, EffectIntent, EpochBindings, GymApproval, KillState,
    PublicKeyVerifier, StepFailure, StopWorkState, VerifiedEffect, WarrantCheckReceipt,
    WarrantRefusal,
};
use forl_types::{
    DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder, Refusal, RefusalDecodeError, SeatId,
    SeatScope, SimTimeNs, UtcInstant,
};
use std::collections::BTreeSet;
use std::num::NonZeroU64;

/// The subcase of 301 that stands for whatever its reader may not see.
pub const VISIBILITY_DENIED: &str = "diagnostic_visibility_denied";
const HIDDEN: &str = "this check rests on records outside your inspection scope, and nobody says here whether one of them stands against it";

/// A kind of record about the target of an effect (§44.3). Whoever may act on something may not always look at all of them.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Fact {
    /// Stop-works, shutdowns and the obligations that are open there.
    StopWork,
    /// What the registers say of the target: where it stands, what it belongs to, what depends on it, and which of its limits a change crosses.
    Equipment,
    /// Grants, tokens, suspensions, and what is used up of the limits.
    Grants,
    /// Changes that need a management of change, and their approvals.
    Moc,
}

impl Fact {
    pub const ALL: [Self; 4] = [Self::StopWork, Self::Equipment, Self::Grants, Self::Moc];
}

/// The steps of §44.3 in their order, each with the facts that it reads beside the caller's own words and the public registers. Everything that
/// depends on where the target really stands rests on `Equipment`.
const STEPS: [(&str, &[Fact]); 16] = [
    ("universe", &[]),
    ("kill_and_suspension", &[Fact::Grants]),
    ("stop_work", &[Fact::StopWork, Fact::Equipment]),
    ("ot_target", &[Fact::Equipment]),
    ("attestation", &[]),
    ("principal_digest", &[Fact::Grants]),
    (
        "class_in_scope",
        &[Fact::Equipment, Fact::Grants, Fact::Moc],
    ),
    ("deployment_cap_and_doa", &[Fact::Equipment, Fact::Grants]),
    ("authority_root", &[Fact::Equipment, Fact::Grants]),
    ("per_action_envelope", &[Fact::Grants]),
    ("cumulative_envelope", &[Fact::Grants]),
    ("walls", &[Fact::Grants]),
    ("imported_text", &[]),
    ("moc_window", &[Fact::Equipment, Fact::Moc]),
    ("feasibility_witness", &[]),
    ("irreversible_dry_run", &[]),
];

/// What a step rests on. A name that is no step's rests on everything.
pub fn facts_behind(step: &str) -> &'static [Fact] {
    let row = STEPS.iter().find(|(name, _)| *name == step);
    row.map_or(&Fact::ALL, |(_, facts)| facts)
}

/// Which records somebody may inspect, place by place. The host takes it from its registers. A place that is not named shows nothing, and the
/// whole company is a place of its own that no site is part of.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct InspectionScope {
    places: Vec<(SeatScope, BTreeSet<Fact>)>,
}

impl InspectionScope {
    #[must_use]
    pub fn with(mut self, place: SeatScope, facts: &[Fact]) -> Self {
        self.places.push((place, facts.iter().copied().collect()));
        self
    }

    fn at(&self, place: &SeatScope) -> BTreeSet<Fact> {
        let here = self.places.iter().filter(|(named, _)| named == place);
        here.flat_map(|(_, facts)| facts).copied().collect()
    }

    /// What a caller sees whose intent names one place and whose effect takes place at another.
    fn seen(&self, named: &SeatScope, real: &SeatScope) -> BTreeSet<Fact> {
        let mut seen = self.at(named);
        // Where the target really stands is in the register of the equipment. Whoever may not read that gets the same answer wherever it stands.
        if named != real && seen.contains(&Fact::Equipment) {
            let there = self.at(real);
            seen.retain(|fact| there.contains(fact));
        }
        seen
    }
}

/// Whoever asks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Requester {
    /// The name that the log keeps.
    pub name: String,
    pub scope: InspectionScope,
}

/// A step that failed, as a row of the checker's log: its refusal has the code, the subcase, the exit, the remedy and whoever raised it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckerRow {
    step: &'static str,
    refusal: Refusal,
}

impl CheckerRow {
    pub fn step(&self) -> &'static str {
        self.step
    }

    pub fn refusal(&self) -> &Refusal {
        &self.refusal
    }
}

/// What a check may have read, by the names that the log uses.
const INPUTS: [&str; 6] = [
    "intent",
    "payload",
    "site_register",
    "release",
    "witness",
    "dry_run",
];

/// The whole record of one check, for the restricted log and nobody else. There is no copy of one, and a caller is never given it.
#[derive(Debug, Eq, PartialEq)]
pub struct AuditReceipt<T: ObligationAxis> {
    requester: String,
    at: T,
    /// The season and the seat, in a season.
    season: Option<(String, SeatId)>,
    card: String,
    inputs: Vec<(&'static str, Digest32)>,
    epochs: EpochBindings,
    passed: Option<Digest32>,
    failures: Vec<CheckerRow>,
}

impl<T: ObligationAxis> AuditReceipt<T> {
    pub const SCHEMA: &'static str = "forl.warrant.audit-receipt.v1";

    pub fn requester(&self) -> &str {
        &self.requester
    }

    pub fn at(&self) -> T {
        self.at
    }

    pub fn season(&self) -> Option<(&str, &SeatId)> {
        self.season
            .as_ref()
            .map(|(season, seat)| (season.as_str(), seat))
    }

    pub fn card(&self) -> &str {
        &self.card
    }

    /// What the check read, each by its digest. The states that change, such as grants and stop-works, stand in [`Self::epochs`].
    pub fn inputs(&self) -> &[(&'static str, Digest32)] {
        &self.inputs
    }

    pub fn epochs(&self) -> &EpochBindings {
        &self.epochs
    }

    /// The digest of the receipt if every step passed.
    pub fn passed(&self) -> Option<Digest32> {
        self.passed
    }

    /// Every step that failed, in the order of §44.3.
    pub fn failures(&self) -> &[CheckerRow] {
        &self.failures
    }

    /// Names this receipt (§44.11 `CheckReceiptId`).
    pub fn id(&self) -> Digest32 {
        Digest32::of(Self::SCHEMA, &self.encode())
    }

    /// The bytes that the log keeps.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        out.field(T::AXIS.as_bytes());
        out.field(&self.at.to_record().to_le_bytes());
        out.field(self.requester.as_bytes());
        match &self.season {
            None => out.field(&[0]),
            Some((season, seat)) => {
                out.field(&[1]);
                out.field(season.as_bytes());
                out.field(seat.as_str().as_bytes());
            }
        }
        out.field(self.card.as_bytes());
        out.field(&(self.inputs.len() as u64).to_le_bytes());
        for (name, digest) in &self.inputs {
            out.field(name.as_bytes());
            out.field(digest.as_bytes());
        }
        self.epochs.encode_into(&mut out);
        match &self.passed {
            None => out.field(&[]),
            Some(digest) => out.field(digest.as_bytes()),
        }
        out.field(&(self.failures.len() as u64).to_le_bytes());
        for row in &self.failures {
            out.field(row.step.as_bytes());
            out.field(&row.refusal.encode());
        }
        out.into_bytes()
    }

    /// Reads a record of the log. Whoever has the bytes has the right to them; §63.7 says who that is.
    ///
    /// # Errors
    ///
    /// The bytes are none that [`Self::encode`] writes for this time axis and these registers.
    pub fn decode(bytes: &[u8]) -> Result<Self, RefusalDecodeError> {
        fn known<'n>(
            fields: &mut Decoder<'_>,
            mut names: impl Iterator<Item = &'n str>,
        ) -> Result<&'n str, DecodeError> {
            let name = fields.text()?;
            let one = names.find(|known| *known == name);
            one.ok_or_else(|| fields.error(DecodeErrorKind::InvalidValue))
        }
        fn count(fields: &mut Decoder<'_>) -> Result<u64, DecodeError> {
            Ok(u64::from_le_bytes(fields.fixed()?))
        }
        let mut fields = Decoder::new(Self::SCHEMA, bytes);
        known(&mut fields, [T::AXIS].into_iter())?;
        let at = T::from_record(i64::from_le_bytes(fields.fixed()?));
        let requester = fields.text()?.to_owned();
        let season = match fields.fixed()? {
            [0] => None,
            [1] => {
                let season = fields.text()?.to_owned();
                let seat = SeatId::parse(fields.text()?);
                let seat = seat.map_err(|_| fields.error(DecodeErrorKind::InvalidValue))?;
                Some((season, seat))
            }
            _ => return Err(fields.error(DecodeErrorKind::InvalidValue).into()),
        };
        let card = fields.text()?.to_owned();
        let mut inputs = Vec::new();
        for _ in 0..count(&mut fields)? {
            let name = known(&mut fields, INPUTS.into_iter())?;
            inputs.push((name, Digest32::from_bytes(fields.fixed()?)));
        }
        let epochs = EpochBindings {
            grant_epoch: count(&mut fields)?,
            policy_epoch: count(&mut fields)?,
            deployment_epoch: count(&mut fields)?,
            registry_epoch: count(&mut fields)?,
            kill_epoch: count(&mut fields)?,
            stop_work_epoch: count(&mut fields)?,
            moc_epoch: count(&mut fields)?,
            cumulative_rev: count(&mut fields)?,
        };
        let passed = match fields.field()? {
            [] => None,
            digest => Some(Digest32::from_bytes(
                digest
                    .try_into()
                    .map_err(|_| fields.error(DecodeErrorKind::InvalidValue))?,
            )),
        };
        let mut failures = Vec::new();
        for _ in 0..count(&mut fields)? {
            let step = known(&mut fields, STEPS.iter().map(|(name, _)| *name))?;
            let refusal = Refusal::decode(fields.field()?)?;
            failures.push(CheckerRow { step, refusal });
        }
        fields.finish()?;
        Ok(Self {
            requester,
            at,
            season,
            card,
            inputs,
            epochs,
            passed,
            failures,
        })
    }
}

impl AuditReceipt<SimTimeNs> {
    /// The record of a move on a safety system that forl-gym's own look at it turned away before any check ran (§41.11). It goes to the same log.
    /// None for any other refusal: that look decides nothing else.
    pub fn of_precheck(
        from: &Requester,
        intent: &EffectIntent,
        desk: &SeasonDesk<'_>,
        now: SimTimeNs,
        why: Refusal,
    ) -> Option<Self> {
        let theirs = why.subcase() == Some(GYM_SIS_MOVE) && why.raised_by() == "forl-gym";
        theirs.then(|| Self {
            requester: from.name.clone(),
            at: now,
            season: Some((desk.mandate.season.clone(), desk.mandate.seat.clone())),
            card: intent.card.clone(),
            inputs: vec![("payload", intent.payload_digest)],
            epochs: desk.used.epochs,
            passed: None,
            failures: vec![CheckerRow {
                step: "ot_target",
                refusal: why,
            }],
        })
    }
}

/// The checker's log (§63.7). The host keeps it where no caller can read it; for a season that is the log of lane G, and forl-gym's own look at a
/// move writes there too.
pub trait CheckerLog<T: ObligationAxis> {
    type Error;

    /// Returns when the receipt is durable, and not before.
    ///
    /// # Errors
    ///
    /// The receipt is not in the log. The caller then gets no answer to the question.
    fn append(&self, receipt: &AuditReceipt<T>) -> Result<(), Self::Error>;
}

/// The host's clock for one request.
pub trait ResponseClock {
    /// Nanoseconds since the request came.
    fn elapsed_ns(&self) -> u64;
    /// Returns when so many have gone by, and not before. A host that is asked for more than one quantum has chosen it too short for its
    /// checks, and its callers can tell a slow one from a quick one.
    fn wait_until_ns(&self, elapsed: u64);
}

/// The beat on which answers leave.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResponseQuantum(NonZeroU64);

impl ResponseQuantum {
    pub fn from_ns(ns: u64) -> Option<Self> {
        NonZeroU64::new(ns).map(Self)
    }

    pub fn ns(self) -> u64 {
        self.0.get()
    }

    /// The first beat that is not over yet, and never the moment at which the request came.
    fn after(self, elapsed: u64) -> u64 {
        elapsed.div_ceil(self.ns()).max(1).saturating_mul(self.ns())
    }
}

/// What a caller gets to see of a check, and what a card keeps of it. `R` is the receipt of whoever checked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallerProjection<R> {
    passed: Option<Box<R>>,
    refusals: Vec<Refusal>,
    collapsed: bool,
    quantum: ResponseQuantum,
    alternatives: Vec<String>,
}

impl<R> CallerProjection<R> {
    /// The receipt, if every step passed and the caller may see all that the steps rest on.
    pub fn passed(&self) -> Option<&R> {
        self.passed.as_deref()
    }

    pub fn into_passed(self) -> Option<R> {
        self.passed.map(|receipt| *receipt)
    }

    /// The refusal that gives the answer its code and exit: the first failure that the caller may see, by the order of §44.3.
    pub fn refusal(&self) -> Option<&Refusal> {
        self.refusals.first()
    }

    /// Every failure that the caller may see. If there are steps that it may not see, 301 `diagnostic_visibility_denied` comes last.
    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }

    /// Whether there are steps that the caller may not see. That says nothing of whether one of them failed.
    pub fn collapsed(&self) -> bool {
        self.collapsed
    }

    pub fn quantum(&self) -> ResponseQuantum {
        self.quantum
    }

    /// Commands that may help. None if there are steps that the caller may not see, because they could come from one of those.
    pub fn alternatives(&self) -> &[String] {
        &self.alternatives
    }

    /// The bytes of the answer. `receipt` names what passed.
    pub fn encode(&self, receipt: impl Fn(&R) -> Digest32) -> Vec<u8> {
        let mut out = Encoder::new();
        match &self.passed {
            None => out.field(&[]),
            Some(passed) => out.field(receipt(passed).as_bytes()),
        }
        out.field(&(self.refusals.len() as u64).to_le_bytes());
        for refusal in &self.refusals {
            out.field(&refusal.encode());
        }
        out.field(&[u8::from(self.collapsed)]);
        out.field(&self.quantum.ns().to_le_bytes());
        for text in &self.alternatives {
            out.field(text.as_bytes());
        }
        out.into_bytes()
    }
}

/// What [`check`] is asked at the real site.
#[derive(Clone, Copy)]
pub struct RealCheck<'a> {
    pub intent: &'a EffectIntent,
    pub effect: &'a VerifiedEffect<UtcInstant>,
    pub root: AuthorityRoot<'a>,
    pub cumulative: &'a CumulativeState,
    pub now: UtcInstant,
    pub classes: &'a WarrantRegistry,
    pub kill: &'a KillState,
    pub stop: &'a StopWorkState,
    pub verifier: &'a dyn PublicKeyVerifier,
}

/// One request to the checker: whoever asks, the log that keeps the record, and the beat on which the answer leaves.
pub struct Request<'a, L, C> {
    pub from: &'a Requester,
    pub log: &'a L,
    pub clock: &'a C,
    pub quantum: ResponseQuantum,
}

impl<L, C: ResponseClock> Request<'_, L, C> {
    /// [`check`] at the real site, with its record in the log before there is an answer.
    ///
    /// # Errors
    ///
    /// The log's, if it did not take the record. That answer leaves on the quantum too.
    pub fn check(
        self,
        of: &RealCheck<'_>,
    ) -> Result<CallerProjection<WarrantCheckReceipt>, L::Error>
    where
        L: CheckerLog<UtcInstant>,
    {
        let (intent, effect) = (of.intent, of.effect);
        let (root, cumulative, now) = (of.root, of.cumulative, of.now);
        let outcome = check(
            intent,
            effect,
            root,
            cumulative,
            now,
            of.classes,
            of.kill,
            of.stop,
            of.verifier,
        );
        let release = match root {
            AuthorityRoot::None => None,
            AuthorityRoot::HumanToken(token) => {
                Some(release(&[b"token", token.id.as_bytes(), &token.sig]))
            }
            AuthorityRoot::Grant(grant) => {
                let (id, subject) = (grant.id.as_bytes(), grant.subject());
                Some(release(&[b"grant", id, subject.as_bytes(), &grant.sig]))
            }
        };
        let receipt = AuditReceipt {
            requester: self.from.name.clone(),
            at: now,
            season: None,
            card: intent.card.clone(),
            inputs: inputs(intent, effect, release),
            epochs: cumulative.epochs,
            passed: outcome.as_ref().ok().map(WarrantCheckReceipt::digest),
            failures: rows(&outcome),
        };
        self.answer(intent, effect, &receipt, outcome)
    }

    /// [`check_gym`] for a move of a season, with its record in the log of lane G before there is an answer.
    ///
    /// # Errors
    ///
    /// As [`Self::check`].
    pub fn check_gym(
        self,
        intent: &EffectIntent,
        effect: &VerifiedEffect<SimTimeNs>,
        approval: Option<&GymApproval>,
        desk: &SeasonDesk<'_>,
        now: SimTimeNs,
    ) -> Result<CallerProjection<GymCheckReceipt>, L::Error>
    where
        L: CheckerLog<SimTimeNs>,
    {
        let outcome = check_gym(intent, effect, approval, desk, now);
        let released = approval.map(|by| {
            let (season, seat) = (by.season.as_bytes(), by.seat.as_str().as_bytes());
            let (who, card) = (by.principal.as_bytes(), by.card.as_bytes());
            release(&[b"principal", season, seat, who, card, by.act.as_bytes()])
        });
        let receipt = AuditReceipt {
            requester: self.from.name.clone(),
            at: now,
            season: Some((desk.mandate.season.clone(), desk.mandate.seat.clone())),
            card: intent.card.clone(),
            inputs: inputs(intent, effect, released),
            epochs: desk.used.epochs,
            passed: outcome.as_ref().ok().map(GymCheckReceipt::digest),
            failures: rows(&outcome),
        };
        self.answer(intent, effect, &receipt, outcome)
    }

    fn answer<T: ObligationAxis, R>(
        self,
        intent: &EffectIntent,
        effect: &VerifiedEffect<T>,
        receipt: &AuditReceipt<T>,
        outcome: Result<R, Box<WarrantRefusal>>,
    ) -> Result<CallerProjection<R>, L::Error>
    where
        L: CheckerLog<T>,
    {
        let written = self.log.append(receipt);
        let seen = self.from.scope.seen(&intent.scope, &effect.scope);
        let answer = written.map(|()| project(receipt, &seen, outcome, self.quantum));
        self.clock
            .wait_until_ns(self.quantum.after(self.clock.elapsed_ns()));
        answer
    }
}

fn project<T: ObligationAxis, R>(
    receipt: &AuditReceipt<T>,
    seen: &BTreeSet<Fact>,
    outcome: Result<R, Box<WarrantRefusal>>,
    quantum: ResponseQuantum,
) -> CallerProjection<R> {
    let shown = |row: &&CheckerRow| facts_behind(row.step).iter().all(|f| seen.contains(f));
    let rows = receipt.failures.iter().filter(shown);
    let mut refusals: Vec<_> = rows.map(|row| row.refusal.clone()).collect();
    // Whether something is hidden follows from the scope alone, and never from what the check found.
    let collapsed = Fact::ALL.iter().any(|fact| !seen.contains(fact));
    if collapsed {
        let hidden = Refusal::new(301, Some(VISIBILITY_DENIED), "forl-warrant", HIDDEN.into());
        refusals.push(hidden.expect("the subcase is registered for forl-warrant"));
    }
    let (passed, alternatives) = match outcome {
        _ if collapsed => (None, Vec::new()),
        Ok(receipt) => (Some(Box::new(receipt)), Vec::new()),
        Err(why) => (None, why.alternatives),
    };
    CallerProjection {
        passed,
        refusals,
        collapsed,
        quantum,
        alternatives,
    }
}

fn release(parts: &[&[u8]]) -> Digest32 {
    let mut out = Encoder::new();
    parts.iter().for_each(|part| out.field(part));
    Digest32::of("forl.warrant.audit-release.v1", &out.into_bytes())
}

fn inputs<T: ObligationAxis>(
    intent: &EffectIntent,
    effect: &VerifiedEffect<T>,
    release: Option<Digest32>,
) -> Vec<(&'static str, Digest32)> {
    let read = [
        Some(intent.digest(effect.per_action_loss_cents)),
        Some(effect.payload_digest),
        Some(effect.moc_screen.register_rev()),
        release,
        intent.witness_ref,
        effect.dry_run_digest,
    ];
    let named = INPUTS.into_iter().zip(read);
    named
        .filter_map(|(name, digest)| Some((name, digest?)))
        .collect()
}

fn rows<R>(outcome: &Result<R, Box<WarrantRefusal>>) -> Vec<CheckerRow> {
    let failures = outcome.as_ref().err().map(|why| &why.all_failures);
    let row = |failed: &StepFailure| CheckerRow {
        step: failed.step,
        refusal: failed.refusal(),
    };
    failures.into_iter().flatten().map(row).collect()
}
