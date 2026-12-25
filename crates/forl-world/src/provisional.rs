//! The first runner behind the gym contract (RC-09.2), for made-up plants only.
//!
//! `ProvisionalRunner` implements `WorldRunner` over the native simulation. `docs/delivery/gym_contract_map.md` gives the
//! reason for each conversion. It has no sealed truth, no prices and no scores, so nothing it returns may enter a score or
//! a gate. BD-149.2 replaces it and inherits its tests.
//!
//! A trusted harness drives the runner itself. An actor gets a `SeatPort` for each of its wakes and nothing else (RC-09.3).

mod host;
mod port;
mod round;

pub use host::{
    Caps, Host, HostError, HostEvent, HostInput, MoveError, Opening, OpeningError, ScopePlan, SeatPlan, Submitted,
    SyntheticPlant,
};
pub use port::{MoveAnswer, SeatPort, Verdict, WakeMessage};
pub use round::{Patience, Round};

use crate::commands::{CommandAccess, NativeCommand};
use crate::decisions::{DecisionAdmissionError, DecisionOutcome, DecisionRefusal, DecisionRequest};
use crate::scheduling::{AdvanceBudget, AdvanceError, InputAdmissionError, OperationalSimulation, OperationalSnapshot};
use forl_flowsheet::RunError;
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{Digest32, Encoder, SeatId, SimTimeNs};
use forl_gym_contract::{
    AbstainReason, AgentMove, BalanceReport, BranchId, CloseKey, DecisionCardLite, MoveReceipt, ObservationCitation, PeriodClose,
    PeriodId, Refusal, SeasonId, Snapshot, StepReport, WakeSet, WakeTrigger, WorkBudget, WorldRunner,
};
use host::{Input, SeatMove};
use port::{check_card, submitted};
use std::cell::RefCell;
use std::collections::BTreeMap;

/// Every season of this runner is made up. A score or a gate must refuse it.
pub const LANE: &str = "synthetic";
pub const GATE_ELIGIBLE: bool = false;

/// The work one move may take. The contract gives a budget for time steps and none for moves.
pub const MOVE_WORK: WorkUnits = WorkUnits(100_000);

const NO_LIMIT: AdvanceBudget = AdvanceBudget { max_boundaries: u64::MAX, max_events: u64::MAX };

type Simulation<'world, P> = OperationalSimulation<'world, Host<'world, P>>;
type Saved<'world, P> = (SeasonId, BranchId, OperationalSnapshot<'world, Host<'world, P>>);
type Refused = Box<Refusal>;

type Seasons<'world, P> = Box<dyn Fn(&SeasonId) -> Option<Opening<'world, P>> + 'world>;
/// What a move asks for, and when its seat wants to wake again.
type Asked<A> = (DecisionRequest<NativeCommand<A>>, Option<WakeTrigger>);

/// Seasons by id, and one simulation for each open branch.
pub struct ProvisionalRunner<'world, P: SyntheticPlant<'world>> {
    seasons: Seasons<'world, P>,
    season: Option<SeasonId>,
    branch: BranchId,
    branches: BTreeMap<BranchId, Simulation<'world, P>>,
    /// The contract's snapshot is a handle to one of these. Real bytes need a durable format, which the owner holds back
    /// (OPEN-OWN-18).
    saved: RefCell<BTreeMap<Digest32, Saved<'world, P>>>,
    /// `restore` cannot report a failure, so the next call does.
    failed_restore: Option<&'static str>,
}

/// Why a move has no outcome.
enum Unplayed {
    /// It does not fit the wake. The text is made from the move and from what its seat was told.
    Unfit(Refused),
    /// The world broke off. The text is for the trusted side: it may name a stock or a rate.
    World(Refused),
}
impl Unplayed {
    fn into_refusal(self) -> Refused {
        match self {
            Self::Unfit(refusal) | Self::World(refusal) => refusal,
        }
    }
}

/// Counts what a step takes, up to its budget.
struct Meter {
    left: u64,
}
impl WorkMeter for Meter {
    fn charge(&mut self, units: WorkUnits) -> Result<(), Stop> {
        self.left = self.left.checked_sub(units.0).ok_or(Stop::Budget)?;
        Ok(())
    }
    fn remaining(&self) -> WorkUnits {
        WorkUnits(self.left)
    }
}

/// A registered refusal. Codes that this crate may not raise come with the crate that does.
fn refuse(code: u16, subcase: Option<&str>, raiser: &str, what: String) -> Refused {
    match Refusal::new(code, subcase, raiser, what) {
        Ok(refusal) => Box::new(refusal),
        Err(error) => panic!("{raiser} may not raise {code}: {error}"),
    }
}
fn precheck(what: String) -> Refused {
    refuse(702, None, "forl-world", what)
}
/// The world has nothing for this part of the contract. It says so and drops nothing.
fn unsupported(what: String) -> Refused {
    refuse(902, None, "forl-world", what)
}
/// The work ran out. `forl-flowsheet` owns that refusal for every meter below the runner.
fn out_of_work(stop: Stop, what: &str) -> Refused {
    match RunError::<()>::Stopped(stop).refusal_code() {
        Some(code) => refuse(code, None, "forl-flowsheet", what.to_owned()),
        None => unsupported(format!("{what}: {stop:?}")),
    }
}

fn host_refusal<'world, P: SyntheticPlant<'world>>(error: &HostError<P::Error>, reached: SimTimeNs) -> Refused {
    let at = reached.0;
    if let Some(stop) = error.stop() {
        return out_of_work(stop, &format!("the work ran out; time stands at {at} ns"));
    }
    if let HostError::AwaitingAnswer { seat } = error {
        return precheck(format!("{} is awake at {at} ns and has not answered", seat.as_str()));
    }
    let what = format!("the season stopped at {at} ns: {error:?}");
    match error.plant().and_then(P::refusal) {
        Some((code, raiser)) => refuse(code, None, raiser, what),
        None => unsupported(what),
    }
}

fn halt<'world, P: SyntheticPlant<'world>>(error: &AdvanceError<HostError<P::Error>>, reached: SimTimeNs) -> Refused {
    match error {
        AdvanceError::Driver { source, .. } => host_refusal::<P>(source, reached),
        AdvanceError::WorkStopped { source, .. } => {
            out_of_work(*source, &format!("the work ran out; time stands at {} ns", reached.0))
        }
        AdvanceError::StopBeforeNow { now, stop } => {
            precheck(format!("{} ns has passed; time stands at {} ns", stop.0, now.0))
        }
        other => unsupported(format!("the season stopped at {} ns: {other:?}", reached.0)),
    }
}

fn admission(error: &DecisionAdmissionError) -> Refused {
    refuse(error.code(), error.subcase(), "forl-world", error.to_string())
}

impl<'world, P: SyntheticPlant<'world>> ProvisionalRunner<'world, P> {
    /// `seasons` builds the opening of a season it knows, and must build the same one every time.
    pub fn new(seasons: impl Fn(&SeasonId) -> Option<Opening<'world, P>> + 'world) -> Self {
        Self {
            seasons: Box::new(seasons),
            season: None,
            branch: BranchId(0),
            branches: BTreeMap::new(),
            saved: RefCell::new(BTreeMap::new()),
            failed_restore: None,
        }
    }

    /// The open branch, for a trusted reader. It holds everything that an actor must not see.
    pub fn world(&self) -> Option<&Simulation<'world, P>> {
        self.branches.get(&self.branch)
    }

    fn ready(&mut self) -> Result<&mut Simulation<'world, P>, Refused> {
        if let Some(why) = self.failed_restore {
            return Err(unsupported(format!("the last restore failed: {why}")));
        }
        self.branches.get_mut(&self.branch).ok_or_else(|| precheck("no season is open".into()))
    }

    /// The native command that a contract move means, and the clock it asks to be woken by.
    fn command(
        simulation: &Simulation<'world, P>,
        seat: &SeatId,
        mv: &AgentMove,
    ) -> Result<Asked<P::Action>, Refused> {
        let plain = |action| DecisionRequest { action, citations: Vec::new() };
        let missing = |kind: &str| Err(unsupported(format!("this world has nothing for the move {kind}")));
        match mv {
            AgentMove::Decide(card) => {
                let (action, citations) = Self::card(simulation, seat, card)?;
                Ok((DecisionRequest { action: NativeCommand::Direct(action), citations }, None))
            }
            AgentMove::Order(operation) => Ok((plain(NativeCommand::Order(operation.clone())), None)),
            AgentMove::Abstain { wake_on, .. } => Ok((plain(NativeCommand::Abstain), wake_on.clone())),
            AgentMove::Purchase(_) => missing("Purchase"),
            AgentMove::Handoff(_) => missing("Handoff"),
            AgentMove::HandoffReply(_) => missing("HandoffReply"),
            AgentMove::ModelUpdate(_) => missing("ModelUpdate"),
        }
    }

    fn card(
        simulation: &Simulation<'world, P>,
        seat: &SeatId,
        card: &DecisionCardLite,
    ) -> Result<(P::Action, Vec<ObservationCitation>), Refused> {
        let host = simulation.driver();
        let asleep = || precheck(format!("{} is not awake", seat.as_str()));
        let wake = host.context(seat).ok_or_else(asleep)?;
        let cited = check_card(seat, wake.at(), wake.snapshot().citations(), card)?;
        let action = host.plant().action(&card.verb, &card.args);
        let action = action.ok_or_else(|| {
            unsupported(format!("this plant has no verb {} with these arguments", card.verb.as_str()))
        })?;
        Ok((action, cited))
    }

    fn apply(
        simulation: &mut Simulation<'world, P>,
        seat: &SeatId,
        mv: AgentMove,
    ) -> Result<(Digest32, DecisionOutcome), Unplayed> {
        let digest = submitted(seat, &mv);
        let (request, wake_on) = Self::command(simulation, seat, &mv).map_err(Unplayed::Unfit)?;
        let wake_on = match wake_on {
            None => None,
            Some(WakeTrigger::Clock(name)) => Some(name),
            Some(other) => {
                return Err(Unplayed::Unfit(unsupported(format!("this world cannot wake a seat on {other:?}"))));
            }
        };
        let mut meter = Meter { left: MOVE_WORK.0 };
        let whole = Submitted { seat: seat.clone(), at: simulation.now(), mv };
        let input = HostInput(Input::Move(SeatMove { seat: seat.clone(), request, wake_on, digest, whole }));
        simulation.admit_input(input, &mut meter).map_err(|error| match error {
            InputAdmissionError::WorkStopped(stop) | InputAdmissionError::Driver(MoveError::WorkStopped(stop)) => {
                Unplayed::World(out_of_work(stop, "the move took more work than one move may"))
            }
            InputAdmissionError::Driver(MoveError::Admission(error)) => Unplayed::Unfit(admission(&error)),
            InputAdmissionError::Driver(MoveError::Asleep) => {
                Unplayed::Unfit(precheck(format!("{} is not awake", seat.as_str())))
            }
            InputAdmissionError::Driver(MoveError::UnknownClock) => {
                Unplayed::Unfit(unsupported(format!("{} has no such clock", seat.as_str())))
            }
            InputAdmissionError::Driver(MoveError::NoWakesLeft) => {
                Unplayed::Unfit(refuse(710, None, "forl-world", format!("{} has used up its wakes", seat.as_str())))
            }
            InputAdmissionError::Driver(MoveError::PastEnd) => {
                Unplayed::Unfit(precheck("that clock does not tick again before the season ends".into()))
            }
            other => Unplayed::World(unsupported(format!("the move cannot be queued: {other:?}"))),
        })?;
        let now = simulation.now();
        let report = simulation.advance_until(now, NO_LIMIT, &mut meter);
        if let Some(error) = &report.halt {
            return Err(Unplayed::World(halt::<P>(error, now)));
        }
        let outcome = simulation.driver().last().expect("a queued move has an outcome once Class 9 has run");
        Ok((digest, outcome.clone()))
    }

    /// Run one move. If it is queued and cannot run, take it out again, so that the plant is as it was.
    fn play(&mut self, seat: &SeatId, mv: AgentMove) -> Result<(Digest32, DecisionOutcome), Unplayed> {
        let simulation = self.ready().map_err(Unplayed::World)?;
        let before = simulation.snapshot();
        let result = Self::apply(simulation, seat, mv);
        if result.is_err() && simulation.queue().next_time() == Some(simulation.now()) {
            simulation.restore(&before).expect("a snapshot of this simulation restores");
        }
        result
    }

    /// One port for each seat that still owes an answer, in the order in which their moves apply. Hand each to its actor, and
    /// return them all with `answer`. A `Round` in between ends the wait for a seat that stays silent.
    pub fn ports(&mut self) -> Result<Vec<SeatPort>, Refused> {
        let messages = self.ready()?.driver().messages();
        let messages = messages.map_err(|error| unsupported(format!("the wake cannot be told: {error:?}")))?;
        Ok(messages.into_iter().map(SeatPort::new).collect())
    }

    /// End the round: run every port's moves, by role, seat and place, whatever the order of `ports`. No seat has learned
    /// anything from the world since it woke, so none can react to another's move of the same instant. What became of the
    /// moves comes with each seat's next wake. A seat without a move that the world admits abstains.
    pub fn answer(&mut self, mut ports: Vec<SeatPort>) -> Result<(), Refused> {
        let mut round = Vec::new();
        for waiting in self.ports()? {
            let message = waiting.message();
            let found = ports.iter().position(|port| port.message() == message);
            let missing = || precheck(format!("{} is awake and its port has not come back", message.wake.seat().as_str()));
            round.push(ports.swap_remove(found.ok_or_else(missing)?));
        }
        if let Some(stranger) = ports.first() {
            return Err(precheck(format!("{} does not hold a port of this round", stranger.message().wake.seat().as_str())));
        }
        for port in round {
            let (seat, at) = (port.message().wake.seat().clone(), port.message().wake.at());
            let access = port.message().access.clone();
            let late = port.is_silent();
            let mut answers = Vec::new();
            for (index, mv) in (0..).zip(port.into_moves()) {
                answers.push(MoveAnswer { index, at, verdict: self.verdict(&seat, &access, mv) });
            }
            if self.ready()?.driver().unanswered() == Some(&seat) {
                let reason = if late { "no-answer-in-time" } else { "no-move-was-admitted" };
                let reason = AbstainReason::parse(reason).expect("a valid reason");
                self.apply_checked(&seat, AgentMove::Abstain { reason, wake_on: None })?;
            }
            if late {
                answers.push(MoveAnswer { index: 0, at, verdict: Verdict::TooLate });
            }
            let told = HostInput(Input::Answers(seat, answers));
            let kept = self.ready()?.admit_input(told, &mut Meter { left: MOVE_WORK.0 });
            kept.map_err(|error| unsupported(format!("the answers cannot be kept: {error:?}")))?;
        }
        Ok(())
    }

    /// Run one move and say what its seat may know of the result.
    fn verdict(&mut self, seat: &SeatId, access: &CommandAccess, mv: AgentMove) -> Verdict {
        let plant = |runner: &mut Self| runner.ready().ok().map(|simulation| simulation.driver().plant().clone());
        let action = match &mv {
            AgentMove::Decide(card) => plant(self).and_then(|plant| plant.action(&card.verb, &card.args)),
            _ => None,
        };
        let told = |refusal: &Refusal, reason: String| Verdict::Refused {
            code: refusal.code().value(),
            subcase: refusal.subcase().map(|subcase| subcase.to_string()),
            reason,
        };
        match self.play(seat, mv) {
            Err(Unplayed::Unfit(refusal)) => told(&refusal, refusal.what().to_owned()),
            // Not even its code: that would tell one kind of breakdown from another.
            Err(Unplayed::World(_)) => {
                let refusal = unsupported("the world could not run this move".into());
                told(&refusal, refusal.what().to_owned())
            }
            Ok((digest, outcome)) => match outcome.refusal() {
                None => Verdict::Applied(applied(digest, &outcome).receipt),
                Some(DecisionRefusal::SameTickConflict { winner, .. }) => Verdict::LostTo(winner.clone()),
                Some(refusal) => {
                    let reason = match (refusal, action, plant(self)) {
                        // The first two never reach the plant, so it has nothing to say about them.
                        (DecisionRefusal::InvalidCitation, ..) => "it cites a reading that this wake did not bring".into(),
                        _ if !access.economic_allowed() => "this wake brings a notice and takes only an abstention".into(),
                        (_, Some(action), Some(plant)) => plant.reason(&action, refusal),
                        _ => "the world's own rules refuse this move".into(),
                    };
                    Verdict::Refused { code: refusal.code(), subcase: refusal.subcase().map(str::to_owned), reason }
                }
            },
        }
    }
}

fn applied(digest: Digest32, outcome: &DecisionOutcome) -> MoveReceipt {
    let mut receipt = Encoder::new();
    receipt.field(digest.as_bytes());
    receipt.field(outcome.digest().as_bytes());
    MoveReceipt {
        move_id: outcome.identity().index,
        receipt: Digest32::of("forl.provisional-runner.move.v1", &receipt.into_bytes()),
    }
}

/// How a card names a delivered observation: `<channel>:<sample>:<revision>`.
pub fn observation_token(citation: &ObservationCitation) -> String {
    format!("{}:{}:{}", citation.channel.as_str(), citation.key.sample, citation.key.revision)
}

/// The world's own digest of a season's state, without its history of refused moves.
pub fn physical_state<'world, P: SyntheticPlant<'world>>(simulation: &Simulation<'world, P>) -> Digest32 {
    simulation.state().digest()
}

impl<'world, P: SyntheticPlant<'world>> WorldRunner for ProvisionalRunner<'world, P> {
    /// Select a branch of a season. Branch 0 is the season itself; another branch starts as a copy of branch 0 as it
    /// stands. Opening another season drops every branch of this one, but not the snapshots.
    fn open(&mut self, season: &SeasonId, branch: BranchId) -> Result<(), Refused> {
        if self.season.as_ref() != Some(season) {
            let opening = (self.seasons)(season)
                .ok_or_else(|| unsupported(format!("this runner has no season {}", season.as_str())))?;
            let simulation =
                opening.start().map_err(|error| unsupported(format!("{}: {error:?}", season.as_str())))?;
            self.branches = BTreeMap::from([(BranchId(0), simulation)]);
            self.season = Some(season.clone());
        }
        if !self.branches.contains_key(&branch) {
            let copy = self.branches[&BranchId(0)].fork();
            let copy = copy.map_err(|error| unsupported(format!("branch 0 cannot be copied: {error}")))?;
            self.branches.insert(branch, copy);
        }
        self.branch = branch;
        self.failed_restore = None;
        Ok(())
    }

    /// A handle that only this runner can open. It is empty, and opens nothing, when no season is open or the last restore
    /// failed.
    fn snapshot(&self) -> Snapshot {
        let (None, Some(season), Some(simulation)) = (self.failed_restore, &self.season, self.world()) else {
            return Snapshot { bytes: Vec::new() };
        };
        let saved = simulation.snapshot();
        let mut out = Encoder::new();
        out.field(season.as_str().as_bytes());
        out.field(&self.branch.0.to_le_bytes());
        out.field(saved.digest().as_bytes());
        let handle = Digest32::of("forl.provisional-runner.snapshot.v1", &out.into_bytes());
        self.saved.borrow_mut().entry(handle).or_insert_with(|| (season.clone(), self.branch, saved));
        Snapshot { bytes: handle.as_bytes().to_vec() }
    }

    /// Return to a snapshot of this runner. The contract gives no way to fail here, so after a failure the world stays as it
    /// was and every call refuses 902 until a season is opened or a restore succeeds.
    fn restore(&mut self, s: &Snapshot) {
        let saved = self.saved.borrow();
        let found = saved.iter().find(|(handle, _)| handle.as_bytes()[..] == s.bytes[..]);
        self.failed_restore = match found {
            None => Some("the snapshot is not from this runner"),
            Some((_, (season, branch, snapshot))) => match snapshot.fork() {
                Err(_) => Some("the saved world has changed"),
                Ok(simulation) => {
                    if self.season.as_ref() != Some(season) {
                        self.branches.clear();
                    }
                    self.branches.insert(*branch, simulation);
                    self.season = Some(season.clone());
                    self.branch = *branch;
                    None
                }
            },
        };
    }

    fn advance_until(&mut self, t: SimTimeNs, budget: &WorkBudget) -> Result<StepReport, Refused> {
        let simulation = self.ready()?;
        let end = simulation.driver().end();
        if t > end {
            return Err(precheck(format!("the season ends at {} ns", end.0)));
        }
        let mut meter = Meter { left: budget.units.0 };
        let report = simulation.advance_until(t, NO_LIMIT, &mut meter);
        match &report.halt {
            Some(error) => Err(halt::<P>(error, report.reached)),
            None => Ok(StepReport { t: report.reached, work: WorkUnits(budget.units.0 - meter.left) }),
        }
    }

    /// The seats that owe an answer now, or else those of the next wake. The set is empty at the end of the season.
    fn advance_to_next_wake(&mut self, budget: &WorkBudget) -> Result<WakeSet, Refused> {
        let simulation = self.ready()?;
        if simulation.driver().unanswered().is_some() {
            return Ok(simulation.driver().wake_set(simulation.now()));
        }
        let end = simulation.driver().end();
        let mut meter = Meter { left: budget.units.0 };
        // A boundary can hold a wake that reaches nobody, because the seat has used up its wakes. Each round passes one.
        loop {
            let report = simulation.advance_to_wake_boundary(end, NO_LIMIT, &mut meter).advance;
            if let Some(error) = &report.halt {
                return Err(halt::<P>(error, report.reached));
            }
            if simulation.driver().unanswered().is_some() || report.reached == end {
                return Ok(simulation.driver().wake_set(report.reached));
            }
        }
    }

    /// Queue one move, run Class 9 for it at the same instant, and return the applied move's receipt. The harness calls in
    /// canonical order: role, seat, move. After a refusal the plant is as it was.
    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refused> {
        let (digest, outcome) = self.play(seat, mv).map_err(Unplayed::into_refusal)?;
        let Some(refusal) = outcome.refusal() else {
            return Ok(applied(digest, &outcome));
        };
        let what = format!("{} move {}: {refusal:?}", seat.as_str(), outcome.identity().index);
        // The gym contract's own rule for orders names `forl-gym` as the raiser of 711.
        let raiser = if refusal.code() == 711 { "forl-gym" } else { "forl-world" };
        Err(refuse(refusal.code(), refusal.subcase(), raiser, what))
    }

    /// This world has no prices, so it cannot close a period in money and refuses. The physical closes are part of the
    /// season's calendar and are read from `Host::closes`.
    fn close_period(&mut self, period: &PeriodId, _: &CloseKey) -> Result<PeriodClose, Refused> {
        self.ready()?;
        Err(unsupported(format!("period {} has no prices, so it has no cash, marks or telescoped value", period.as_str())))
    }

    /// The accounts of the world, or the same digest of nothing when no season is open or the last restore failed.
    fn balances(&self) -> BalanceReport {
        let mut out = Encoder::new();
        if let (None, Some(simulation)) = (self.failed_restore, self.world()) {
            let state = simulation.state();
            let energy = &state.process_sequence().totals().energy;
            out.field(state.digest().as_bytes());
            out.field(state.physical_accounting_digest().expect("accounting starts with the season").as_bytes());
            out.field(&energy.residual_j.to_le_bytes());
            out.field(&energy.cumulative_abs_residual_j.to_le_bytes());
        }
        BalanceReport { receipt: Digest32::of("forl.provisional-runner.balances.v1", &out.into_bytes()) }
    }
}
