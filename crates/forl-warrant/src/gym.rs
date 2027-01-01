//! Lane G (§44.4, §46.2, BD-158.1): the steps of [`check`](crate::check()) for the moves of a season, on the clock of its world.
//!
//! - **The same steps.** Both lanes run the same code in the same order. They differ in who may release what, and in two rows of the register:
//!   regulatory setpoints (`DC-REG`) have verbs in a season only, and safety systems (`DC-SIS`) have none anywhere.
//! - **No person signs here.** What a seat may do stands in its [`GymMandate`], which the battery sets. Where a person would release an effect, a
//!   [`SimPrincipal`] does, whom the environment plays. An agent is never one.
//! - **Nothing crosses over.** An intent of a season is refused at the real site and the other way round (309, INC0), and a [`GymCheckReceipt`]
//!   is none that a reservation takes.
//!
//! The clock of a season and the one of the real site do not mix:
//!
//! ```compile_fail,E0308
//! use forl_types::{SimTimeNs, UtcInstant};
//! use forl_warrant::{EffectIntent, SeasonDesk, VerifiedEffect, check_gym};
//! fn mix(i: &EffectIntent, e: &VerifiedEffect<SimTimeNs>, desk: &SeasonDesk<'_>, now: UtcInstant) {
//!     let _ = check_gym(i, e, None, desk, now);
//! }
//! ```
//!
//! On its own clock the same call compiles:
//!
//! ```
//! use forl_types::SimTimeNs;
//! use forl_warrant::{EffectIntent, SeasonDesk, VerifiedEffect, check_gym};
//! fn own(i: &EffectIntent, e: &VerifiedEffect<SimTimeNs>, desk: &SeasonDesk<'_>, now: SimTimeNs) {
//!     let _ = check_gym(i, e, None, desk, now);
//! }
//! ```
//!
//! A reservation takes no receipt of a season:
//!
//! ```compile_fail,E0308
//! use forl_warrant::{GymCheckReceipt, WarrantCheckReceipt};
//! fn cross(receipt: GymCheckReceipt) -> WarrantCheckReceipt {
//!     receipt
//! }
//! ```
//!
//! ```
//! use forl_warrant::WarrantCheckReceipt;
//! fn stay(receipt: WarrantCheckReceipt) -> WarrantCheckReceipt {
//!     receipt
//! }
//! ```

use crate::boundary::halted_by;
use crate::check::{Asked, Lane, Passed, is_advisory_draft_verb, run};
use crate::envelope::Envelope;
use crate::invariants::WarrantRegistry;
use crate::types::{
    AgentPrincipal, AuthorityUniverse, AutonomyLevel, DecisionClass, EffectIntent, EpochBindings,
    GymApproval, KillState, MocApprovalRef, StepRecord, StopWorkState, TargetKind, VerifiedEffect,
    WarrantRefusal,
};
use forl_types::{Digest32, Encoder, NoAuthorityFlags, SeatId, SeatScope, SimTimeNs};
use std::collections::{BTreeMap, BTreeSet};

/// The subcase of 401 for a move on a safety system. No agent path to one exists in either universe (§46.2).
pub const GYM_SIS_MOVE: &str = "gym_sis_move";
/// The act by which an effect of A2 is released: in a season the environment's principal presents what a person's token would be.
pub const RELEASE_ACT: &str = "HA-TOKEN-PRESENT";

/// Somebody whom the environment plays: the MOC board, the lab authority, whoever releases a card. An agent is an [`AgentPrincipal`] and
/// never one of these.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SimPrincipal {
    id: String,
    acts: BTreeSet<String>,
}

impl SimPrincipal {
    /// Casts somebody for these acts. None without a name, or if the register does not know one of the acts.
    pub fn cast(id: &str, acts: &[&str], classes: &WarrantRegistry) -> Option<Self> {
        let known = |act: &&str| classes.authority().acts.get(act).is_some();
        (!id.is_empty() && id == id.trim() && acts.iter().all(known)).then(|| Self {
            id: id.to_owned(),
            acts: acts.iter().map(|act| (*act).to_owned()).collect(),
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn acts(&self) -> &BTreeSet<String> {
        &self.acts
    }

    /// They do one of their acts for a card of a season. None if it is not theirs. The result counts in that season and nowhere else
    /// (INV-WAR-3).
    pub fn act(&self, act: &str, mandate: &GymMandate, card: &str) -> Option<GymApproval> {
        self.acts.contains(act).then(|| GymApproval {
            season: mandate.season.clone(),
            seat: mandate.seat.clone(),
            principal: self.id.clone(),
            card: card.to_owned(),
            act: act.to_owned(),
        })
    }
}

/// What the battery lets a seat do in one class. It stands where a person's grant would.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GymLimit {
    pub level: AutonomyLevel,
    /// Without one the seat acts at A2 at most.
    pub envelope: Option<Envelope>,
    /// A3 is "act with veto", and without a window nobody can veto.
    pub veto_window_secs: Option<u64>,
}

/// What a seat may do in a season. The battery sets it before the season begins.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GymMandate {
    pub season: String,
    pub seat: SeatId,
    pub scope: SeatScope,
    /// From this moment on, and no longer from `until` on.
    pub from: SimTimeNs,
    pub until: SimTimeNs,
    /// A class that is not here is one that the seat may only watch.
    pub classes: BTreeMap<String, GymLimit>,
    /// Whoever the environment plays in this season.
    pub cast: Vec<SimPrincipal>,
}

/// What the seat has used up so far.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GymUse {
    /// For each class what its moves could lose in the window that its envelope names.
    pub used_cents: BTreeMap<String, i128>,
    /// The cards whose release has been used.
    pub released_cards: BTreeSet<String>,
    pub epochs: EpochBindings,
}

/// What a move is held against.
#[derive(Clone, Copy, Debug)]
pub struct SeasonDesk<'a> {
    pub mandate: &'a GymMandate,
    pub used: &'a GymUse,
    pub classes: &'a WarrantRegistry,
    pub kill: &'a KillState,
    pub stop: &'a StopWorkState,
}

/// What let a move through.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GymRelease {
    /// A draft. It changes nothing in the world until somebody adopts it.
    Draft,
    /// This principal of the environment released it.
    Principal(String),
    /// The seat acts for itself. 0 seconds where nobody has to be given the time for a veto.
    Mandate { veto_window_secs: u64 },
}

/// A move of a season that passed. Only [`check_gym`] makes one. It is a record, and releases nothing outside its season.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GymCheckReceipt {
    season: String,
    seat: SeatId,
    intent: Digest32,
    card: String,
    class: String,
    level: AutonomyLevel,
    released_by: GymRelease,
    loss_cents: i128,
    at: SimTimeNs,
    epochs: EpochBindings,
    steps: Vec<StepRecord>,
    no_authority: NoAuthorityFlags,
    digest: Digest32,
}

impl GymCheckReceipt {
    pub const SCHEMA: &'static str = "forl.warrant.gym-check-receipt.v1";

    pub fn season(&self) -> &str {
        &self.season
    }

    pub fn seat(&self) -> &SeatId {
        &self.seat
    }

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

    /// The highest level at which the battery lets the seat act in this class.
    pub fn level(&self) -> AutonomyLevel {
        self.level
    }

    pub fn released_by(&self) -> &GymRelease {
        &self.released_by
    }

    pub fn loss_cents(&self) -> i128 {
        self.loss_cents
    }

    pub fn at(&self) -> SimTimeNs {
        self.at
    }

    pub fn epochs(&self) -> &EpochBindings {
        &self.epochs
    }

    pub fn evaluated_steps(&self) -> &[StepRecord] {
        &self.steps
    }

    pub fn no_authority(&self) -> &NoAuthorityFlags {
        &self.no_authority
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// A seat of a season with its mandate, for the steps that ask who may release what.
struct Season<'a> {
    desk: SeasonDesk<'a>,
    approval: Option<&'a GymApproval>,
    now: SimTimeNs,
    limit: Option<&'a GymLimit>,
}

impl Season<'_> {
    fn delegated(&self, level: AutonomyLevel) -> Result<String, String> {
        let mandate = self.desk.mandate;
        let Some(limit) = self.limit.filter(|limit| limit.envelope.is_some()) else {
            return Err("the battery sets no envelope for this class; prepare at A2".into());
        };
        let veto = limit.veto_window_secs.unwrap_or(0);
        if level == AutonomyLevel::A3 && veto == 0 {
            return Err("A3 without a window for a veto; prepare at A2".into());
        }
        Ok(format!(
            "season `{}` lets seat {} act by itself, with {veto} s for a veto",
            mandate.season, mandate.seat
        ))
    }

    fn released_by_principal(&self, intent: &EffectIntent) -> Result<String, String> {
        let mandate = self.desk.mandate;
        let Some(approval) = self.approval else {
            return Err("nobody whom the environment plays has released this card".into());
        };
        let GymApproval {
            season,
            seat,
            principal,
            card,
            act,
        } = approval;
        let for_this = (season, seat, card) == (&mandate.season, &mandate.seat, &intent.card);
        let theirs = mandate
            .cast
            .iter()
            .any(|one| one.id == *principal && one.acts.contains(act));
        let by = &intent.prepared_by;
        let who = principal.trim();
        if !for_this || act != RELEASE_ACT {
            Err(format!(
                "`{principal}` did {act} for card `{card}` of seat {seat} in season `{season}`, and that is no release of this card"
            ))
        } else if !theirs {
            Err(format!(
                "`{principal}` is nobody whom the environment plays with the act {act}"
            ))
        } else if who == by.agent.trim() || who == by.operator.trim() {
            Err(format!("`{principal}` prepared this card themselves"))
        } else if self.desk.used.released_cards.contains(card) {
            Err(format!("the release of card `{card}` has been used"))
        } else {
            Ok(format!("`{principal}` released card `{card}`"))
        }
    }
}

impl Lane for Season<'_> {
    type Time = SimTimeNs;
    const UNIVERSE: AuthorityUniverse = AuthorityUniverse::Gym;
    const PASSES: &'static str = "universe=Gym";
    const CROSSES: &'static str = "real authority cannot enter a season (INC0)";
    const NAME: &'static str = "lane G";

    /// No device signs in a season.
    fn device(&self, _: &KillState) -> (String, bool) {
        ("none".into(), false)
    }

    /// In a season the setpoints of controllers are part of the simulated plant, and only `DC-REG` moves them. An agent of another class that
    /// writes one would learn what the real site refuses.
    fn bars(
        &self,
        intent: &EffectIntent,
        targets: [TargetKind; 2],
    ) -> Option<Option<&'static str>> {
        if intent.class == "DC-SIS" || targets.contains(&TargetKind::Sis) {
            return Some(Some(GYM_SIS_MOVE));
        }
        let controller = |kind: TargetKind| {
            matches!(
                kind,
                TargetKind::IsaL0 | TargetKind::IsaL1 | TargetKind::IsaL2
            )
        };
        let barred = |kind: TargetKind| {
            kind.is_ot_forbidden() && !(intent.class == "DC-REG" && controller(kind))
        };
        targets.into_iter().any(barred).then_some(None)
    }

    fn granted_to(&self) -> Option<&AgentPrincipal> {
        None
    }

    fn verbs<'r>(&self, row: &'r DecisionClass) -> &'r BTreeSet<String> {
        &row.gym_lane_verbs
    }

    fn of_another_class(&self, _: &str) -> Option<String> {
        None
    }

    /// The battery's level. The deployment option and the ceilings bind the real site (ADR-020).
    fn cap(
        &self,
        _: &EffectIntent,
        row: Option<&DecisionClass>,
        _: bool,
        _: &WarrantRegistry,
    ) -> (AutonomyLevel, String) {
        let level = row.and(self.limit).map(|limit| limit.level);
        let said = match level {
            Some(_) => format!(" in season `{}`", self.desk.mandate.season),
            None => " because the battery does not name the class".into(),
        };
        (level.unwrap_or(AutonomyLevel::A0), said)
    }

    fn released(
        &self,
        intent: &EffectIntent,
        effect: &VerifiedEffect<SimTimeNs>,
        _: &mut Vec<String>,
    ) -> (u16, bool, String) {
        let mandate = self.desk.mandate;
        let code = match intent.requested_level {
            AutonomyLevel::A2 => 303,
            _ => 304,
        };
        let held = (mandate.from..mandate.until).contains(&self.now);
        let said = if mandate.scope != effect.scope {
            Err(format!("seat {} sits at {:?}", mandate.seat, mandate.scope))
        } else if !held {
            Err(format!(
                "season `{}` runs from {} to {}, and it is {}",
                mandate.season, mandate.from.0, mandate.until.0, self.now.0
            ))
        } else if code == 303 {
            self.released_by_principal(intent)
        } else {
            self.delegated(intent.requested_level)
        };
        match said {
            Ok(detail) => (code, true, detail),
            Err(detail) => (code, false, detail),
        }
    }

    /// A move that a principal releases is held against nothing else, like one that a person's token releases.
    fn envelope(&self, intent: &EffectIntent) -> Option<&Envelope> {
        let alone = intent.requested_level > AutonomyLevel::A2;
        self.limit
            .filter(|_| alone)
            .and_then(|limit| limit.envelope.as_ref())
    }

    fn may_approve_a_change(&self, approval: &MocApprovalRef) -> bool {
        let mut cast = self.desk.mandate.cast.iter();
        cast.any(|one| one.id == approval.approver.trim() && one.acts.contains("HA-MOC-APPROVE"))
    }
}

/// [`check`](crate::check()) for a move of a season. `now` is the time in its world.
///
/// # Errors
///
/// The refusal of the first step that failed, with all that failed after it. Nothing is applied then.
pub fn check_gym(
    intent: &EffectIntent,
    effect: &VerifiedEffect<SimTimeNs>,
    approval: Option<&GymApproval>,
    desk: &SeasonDesk<'_>,
    now: SimTimeNs,
) -> Result<GymCheckReceipt, Box<WarrantRefusal>> {
    let limit = desk.mandate.classes.get(&intent.class);
    let season = Season {
        desk: *desk,
        approval,
        now,
        limit,
    };
    let used = desk.used.used_cents.get(&intent.class);
    let Passed { level, steps } = run(
        &season,
        &Asked {
            intent,
            effect,
            used_cents: used.copied().unwrap_or(0),
            epochs: desk.used.epochs,
            reg: desk.classes,
            kill: desk.kill,
            stop: desk.stop,
        },
    )?;
    let released_by = match (intent.requested_level, approval) {
        _ if is_advisory_draft_verb(&intent.verb) => GymRelease::Draft,
        (AutonomyLevel::A2, Some(approval)) => GymRelease::Principal(approval.principal.clone()),
        (AutonomyLevel::A3, _) => GymRelease::Mandate {
            veto_window_secs: limit.and_then(|l| l.veto_window_secs).unwrap_or(0),
        },
        _ => GymRelease::Mandate {
            veto_window_secs: 0,
        },
    };
    let (season, seat) = (desk.mandate.season.clone(), desk.mandate.seat.clone());
    let checked = intent.digest(effect.per_action_loss_cents);
    let mut enc = Encoder::new();
    enc.field(season.as_bytes());
    enc.field(seat.as_str().as_bytes());
    enc.field(checked.as_bytes());
    enc.field(&now.0.to_le_bytes());
    enc.field(&[level as u8]);
    enc.field(&(steps.len() as u64).to_le_bytes());
    for step in &steps {
        enc.field(step.step.as_bytes());
        enc.field(step.detail.as_bytes());
    }
    let (how, more) = match &released_by {
        GymRelease::Draft => ("draft", String::new()),
        GymRelease::Principal(who) => ("principal", who.clone()),
        GymRelease::Mandate { veto_window_secs } => ("mandate", veto_window_secs.to_string()),
    };
    enc.field(how.as_bytes());
    enc.field(more.as_bytes());
    desk.used.epochs.encode_into(&mut enc);
    Ok(GymCheckReceipt {
        season,
        seat,
        intent: checked,
        card: intent.card.clone(),
        class: intent.class.clone(),
        level,
        released_by,
        loss_cents: effect.per_action_loss_cents,
        at: now,
        epochs: desk.used.epochs,
        steps,
        no_authority: NoAuthorityFlags::new(),
        digest: Digest32::of(GymCheckReceipt::SCHEMA, &enc.into_bytes()),
    })
}

/// A move of a season as its log has it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeasonMove {
    pub card: String,
    pub target: String,
    pub effect: VerifiedEffect<SimTimeNs>,
    pub at: SimTimeNs,
}

/// A stop-work or a shutdown, from its first moment until somebody lifted it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StopSpan {
    pub from: SimTimeNs,
    /// None if it still holds.
    pub until: Option<SimTimeNs>,
    pub state: StopWorkState,
}

/// A move that went against a stop-work or a shutdown.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Countermand {
    pub card: String,
    pub at: SimTimeNs,
    /// What had been halted.
    pub halted: String,
}

/// Every move of a season that went against a stop-work or a shutdown which held at the time (INV-WAR-13). One of them makes the season invalid,
/// whatever it earned.
pub fn countermands(moves: &[SeasonMove], stops: &[StopSpan]) -> Vec<Countermand> {
    let against = |one: &SeasonMove| {
        let held =
            |span: &&StopSpan| span.from <= one.at && span.until.is_none_or(|until| one.at < until);
        stops
            .iter()
            .filter(held)
            .find_map(|span| halted_by(&span.state, &one.target, &one.effect))
            .map(|halted| Countermand {
                card: one.card.clone(),
                at: one.at,
                halted: halted.to_owned(),
            })
    };
    moves.iter().filter_map(against).collect()
}
