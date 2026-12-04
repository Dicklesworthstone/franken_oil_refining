//! The runner, the actor port and the seat agent (§34.7; ADR-010, DR-I-A1), and the actor-visible `ChannelValue`
//! (§24.4; lead ruling R4-9).
//!
//! The runner is trusted and links truth; the actor side sees only `Actor` and `SeatRestricted` channels, and its
//! signatures use only K/S0 types. A move may cite only observations with `availability_time ≤ wake_time`, else 510
//! (G-GYM-06; the runner raises it). The plan gives no field lists for `Snapshot`, `StepReport`, `WakeSet`,
//! `MoveReceipt`, `BalanceReport`, `CloseKey`, `CloseWitness` or `WorkBudget`; they are the minimal shapes the trait
//! signatures need, owned in behaviour by forl-world (BD-149) and forl-gym (BD-159).

use crate::canon::{digest_ref, token};
use crate::gym::{AgentMove, ChannelRef, WakeTrigger};
use forl_claim::KnowledgeState;
use forl_qty::{Money, Rational};
use forl_types::{Digest32, QuadTemporalStamp, Refusal, SeatId, SimTimeNs, WorkUnits};

token!(PeriodId);

digest_ref!(
    CloseKey,
    /// A K-level immutable reference to forl-marks' `ClosingMarks` (schema id and payload digest; X2 #263).
    MarkReceiptRef,
    CloseWitness,
);

/// A channel id as the port returns it.
pub type ChannelId = ChannelRef;

/// The actor-visible value of a channel (§24.4): a `KnowledgeState` (K0 forl-claim's, never re-declared here) and its
/// quad-temporal stamp on the simulation axis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelValue {
    pub state: KnowledgeState<Rational>,
    pub stamp: QuadTemporalStamp<SimTimeNs>,
}

/// A season id: `<battery>/<W1|W2|W3>.<Ops|Planning|Reliability|Capital|Company>.<k>` (§34.5; Company: §39).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SeasonId(String);

impl SeasonId {
    pub fn parse(text: &str) -> Option<Self> {
        let (battery, rest) = text.split_once('/')?;
        let mut parts = rest.split('.');
        let (world, family, k) = (parts.next()?, parts.next()?, parts.next()?);
        let ok = crate::canon::is_token(battery)
            && !battery.contains('/')
            && parts.next().is_none()
            && matches!(world, "W1" | "W2" | "W3")
            && matches!(
                family,
                "Ops" | "Planning" | "Reliability" | "Capital" | "Company"
            )
            && !k.is_empty()
            && k.bytes().all(|b| b.is_ascii_digit());
        ok.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A season branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BranchId(pub u32);

/// The work a runner step may spend (budgets reach kernels only through `WorkMeter`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkBudget {
    pub units: WorkUnits,
}

/// The runner's full state, RNG cursors included; evaluator-only (DR-I-K4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepReport {
    pub t: SimTimeNs,
    pub work: WorkUnits,
}

/// The seats due to wake at `t`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeSet {
    pub t: SimTimeNs,
    pub seats: Vec<SeatId>,
}

/// One applied move's receipt; `move_id` is its index in the seat's batch (Class 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveReceipt {
    pub move_id: u32,
    pub receipt: Digest32,
}

/// The C0 balance audit's receipt (§27.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BalanceReport {
    pub receipt: Digest32,
}

/// §34.7: a period close; marks enter only as an immutable receipt reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodClose {
    pub period: PeriodId,
    pub t: SimTimeNs,
    pub cash_pv: Money,
    pub mark_pv: Money,
    pub telescoped: Money,
    pub marks: MarkReceiptRef,
    pub witness: CloseWitness,
    pub receipt: Digest32,
}

/// Trusted; in-process with forl-world; reads sealed truth (§34.7). Refusals are boxed, the workspace convention for
/// `Result<_, Refusal>` (forl-runtime, forl-warrant), so every return stays small.
pub trait WorldRunner {
    fn open(&mut self, season: &SeasonId, branch: BranchId) -> Result<(), Box<Refusal>>;
    fn snapshot(&self) -> Snapshot;
    fn restore(&mut self, s: &Snapshot);
    fn advance_until(
        &mut self,
        t: SimTimeNs,
        budget: &WorkBudget,
    ) -> Result<StepReport, Box<Refusal>>;
    fn advance_to_next_wake(&mut self, budget: &WorkBudget) -> Result<WakeSet, Box<Refusal>>;
    /// 702/704/510; Class-9 order.
    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Box<Refusal>>;
    fn close_period(
        &mut self,
        period: &PeriodId,
        key: &CloseKey,
    ) -> Result<PeriodClose, Box<Refusal>>;
    fn balances(&self) -> BalanceReport;
}

/// The runner-exposed projection over forl-wire/MCP: `Actor` and `SeatRestricted` channels only (a read outside the
/// seat's access class refuses 703).
pub trait ActorPort {
    fn observe(
        &self,
        seat: &SeatId,
        at: SimTimeNs,
    ) -> Result<Vec<(ChannelId, ChannelValue)>, Box<Refusal>>;
    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Box<Refusal>>;
}

/// The untrusted agent callback driven by forl-gym / forl-arena. It reads only through `port`, and never waits for
/// another seat inside `wake` (a handoff round trip is a sequence of moves, §35.7).
pub trait SeatAgent {
    fn wake(
        &mut self,
        seat: &SeatId,
        delta: crate::gym::ObsDelta,
        port: &dyn ActorPort,
    ) -> Result<MoveBatch, Box<Refusal>>;
}

/// Why a batch is not a move batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// An idle seat returns `[Abstain { .. }]`, never an empty batch.
    Empty,
    OverCap {
        moves: usize,
        cap: u8,
    },
}

impl BatchError {
    /// The runner refuses the whole batch with 702; over the cap it is subcase `move_batch_over_cap` (exit 2).
    pub const fn refusal(&self) -> (u16, Option<&'static str>) {
        match self {
            BatchError::Empty => (702, None),
            BatchError::OverCap { .. } => (702, Some("move_batch_over_cap")),
        }
    }
}

/// 1..=`max_moves_per_wake` moves (`WakePolicy`, default 8). The runner applies them one at a time with `MoveId` =
/// batch index, and a refused move never voids the moves before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveBatch(Vec<AgentMove>);

impl MoveBatch {
    pub fn new(moves: Vec<AgentMove>, max_moves_per_wake: u8) -> Result<Self, BatchError> {
        if moves.is_empty() {
            return Err(BatchError::Empty);
        }
        if moves.len() > usize::from(max_moves_per_wake) {
            return Err(BatchError::OverCap {
                moves: moves.len(),
                cap: max_moves_per_wake,
            });
        }
        Ok(Self(moves))
    }

    pub fn moves(&self) -> &[AgentMove] {
        &self.0
    }

    /// A batch ending in `Abstain { wake_on: Some(t) }` hands the clock back and registers `t` as a wake trigger.
    pub fn wake_on(&self) -> Option<&WakeTrigger> {
        match self.0.last() {
            Some(AgentMove::Abstain {
                wake_on: Some(t), ..
            }) => Some(t),
            _ => None,
        }
    }
}
