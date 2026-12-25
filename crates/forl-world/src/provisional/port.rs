//! What a seat holds while it is awake: what its wake told it, and the moves it wants to make.
//!
//! A port owns copies. It has no reference to the world, so whoever holds one cannot reach a stock, an account or a
//! reading that is still on its way:
//!
//! ```compile_fail,E0599
//! use forl_world::provisional::SeatPort;
//! fn peek(port: &SeatPort) {
//!     port.snapshot();
//! }
//! ```
//! ```compile_fail,E0599
//! use forl_world::provisional::SeatPort;
//! fn peek(port: &SeatPort) {
//!     port.balances();
//! }
//! ```
//! ```compile_fail,E0599
//! use forl_world::{observations::ObservationDriver, provisional::SeatPort};
//! fn peek(port: &SeatPort) {
//!     port.observations().pending();
//! }
//! ```
//! ```compile_fail,E0277
//! use forl_world::provisional::SeatPort;
//! fn whole_runner(port: &mut SeatPort) -> &mut dyn forl_gym_contract::WorldRunner {
//!     port
//! }
//! ```
//!
//! What it can do is read what was delivered, and ask:
//!
//! ```
//! use forl_gym_contract::{ActorPort, AgentMove, MoveReceipt, Refusal};
//! use forl_world::provisional::SeatPort;
//! fn answer(port: &mut SeatPort, mv: AgentMove) -> Result<MoveReceipt, Box<Refusal>> {
//!     let seat = port.message().wake.seat().clone();
//!     port.observe(&seat, port.message().wake.at())?;
//!     port.apply_checked(&seat, mv)
//! }
//! ```

use super::{Refused, admission, observation_token, precheck, refuse};
use crate::commands::{ActorWake, CommandAccess};
use crate::decisions::{DecisionAdmissionError, MoveIdentity};
use crate::orders::OrderNotice;
use forl_gym_contract::canon::Canon;
use forl_gym_contract::observation_types::{ActorSnapshot, ChannelId, ChannelValue, Digest32, Encoder, SeatId, SimTimeNs};
use forl_gym_contract::{ActorPort, AgentMove, DecisionCardLite, MoveReceipt, ObservationCitation};

/// Everything that one wake tells its seat. An actor sees nothing else, apart from what its own port says to a move that
/// does not fit the wake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeMessage {
    pub wake: ActorWake,
    /// Every channel that the seat may read, with what had been released by now.
    pub observations: ActorSnapshot,
    /// What the seat's standing orders have told it since it last answered.
    pub notices: Vec<OrderNotice>,
    /// What became of the moves of its last wake.
    pub answers: Vec<MoveAnswer>,
    pub max_moves: u8,
    /// Wakes that the seat has left after this one.
    pub wakes_left: u32,
    /// A wake that came for a notice alone takes nothing but an abstention.
    pub access: CommandAccess,
}

/// What became of one move, as far as its seat may know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveAnswer {
    /// The move's place among the moves of its wake.
    pub index: u32,
    pub at: SimTimeNs,
    pub verdict: Verdict,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Applied(Digest32),
    /// Another move of the same instant took the tank, the unit or the budget first. This is all that the loser learns.
    LostTo(MoveIdentity),
    Refused { code: u16, subcase: Option<String>, reason: String },
    /// No answer came in time, so nothing that the seat may have sent was run, and it abstained.
    TooLate,
}

impl MoveAnswer {
    pub(super) fn encode(&self, out: &mut Encoder) {
        out.field(&self.index.to_le_bytes());
        out.field(&self.at.0.to_le_bytes());
        match &self.verdict {
            Verdict::Applied(receipt) => {
                out.field(&[0]);
                out.field(receipt.as_bytes());
            }
            Verdict::LostTo(winner) => {
                out.field(&[1]);
                out.field(winner.wake.as_bytes());
                out.field(winner.seat.as_str().as_bytes());
                out.field(&winner.index.to_le_bytes());
            }
            Verdict::Refused { code, subcase, reason } => {
                out.field(&[2]);
                out.field(&code.to_le_bytes());
                out.field(subcase.as_deref().unwrap_or("").as_bytes());
                out.field(reason.as_bytes());
            }
            Verdict::TooLate => out.field(&[3]),
        }
    }
}

/// One seat's side of one wake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatPort {
    message: WakeMessage,
    moves: Vec<AgentMove>,
    silent: bool,
}

impl SeatPort {
    pub(super) fn new(message: WakeMessage) -> Self {
        Self { message, moves: Vec::new(), silent: false }
    }
    /// The port of a seat that gave no answer in time.
    pub(super) fn silent(port: Self) -> Self {
        Self { moves: Vec::new(), silent: true, ..port }
    }
    /// Whether a `Round` ended without an answer from this seat.
    pub fn is_silent(&self) -> bool {
        self.silent
    }
    pub fn message(&self) -> &WakeMessage {
        &self.message
    }
    /// The moves that wait for Class 9, in order.
    pub fn moves(&self) -> &[AgentMove] {
        &self.moves
    }
    pub(super) fn into_moves(self) -> Vec<AgentMove> {
        self.moves
    }

    fn own(&self, seat: &SeatId) -> Result<(), Refused> {
        let own = self.message.wake.seat();
        if seat == own {
            return Ok(());
        }
        Err(refuse(703, None, "forl-world", format!("this port belongs to {}", own.as_str())))
    }
}

/// What a card gets wrong about its own wake. The text comes from the card and from what the seat was told.
pub(super) fn check_card(
    seat: &SeatId,
    at: SimTimeNs,
    delivered: &[ObservationCitation],
    card: &DecisionCardLite,
) -> Result<Vec<ObservationCitation>, Refused> {
    if &card.seat != seat {
        return Err(refuse(703, None, "forl-world", format!("{} sent a card of another seat", seat.as_str())));
    }
    if card.as_of != at {
        return Err(precheck(format!("the card is dated {} ns and the wake {} ns", card.as_of.0, at.0)));
    }
    let cited = card.cites.iter().map(|cite| {
        let known = delivered.iter().find(|citation| observation_token(citation) == cite.as_str());
        known.cloned().ok_or_else(|| {
            let what = format!("{} was not delivered with this wake", cite.as_str());
            refuse(510, Some("observation"), "forl-world", what)
        })
    });
    cited.collect()
}

/// The receipt of a move that waits for Class 9. It covers the seat and every field of the move, and nothing else.
pub(super) fn submitted(seat: &SeatId, mv: &AgentMove) -> Digest32 {
    let mut out = Encoder::new();
    out.field(seat.as_str().as_bytes());
    mv.canon(&mut out);
    Digest32::of("forl.provisional-runner.submitted.v1", &out.into_bytes())
}

impl ActorPort for SeatPort {
    /// The channels as this wake delivered them. A port answers for its own instant only.
    fn observe(&self, seat: &SeatId, at: SimTimeNs) -> Result<Vec<(ChannelId, ChannelValue)>, Refused> {
        self.own(seat)?;
        let now = self.message.wake.at();
        if at > now {
            let what = format!("{} ns has not come yet; this wake is at {} ns", at.0, now.0);
            return Err(refuse(510, Some("observation"), "forl-world", what));
        }
        if at < now {
            return Err(precheck(format!("this port holds the wake at {} ns, not {} ns", now.0, at.0)));
        }
        Ok(self.message.observations.channels().to_vec())
    }

    /// Put a move in line for Class 9. A move that does not fit the wake is refused here and leaves no trace. What the world
    /// makes of the others comes with the seat's next wake, so a seat never learns from the world while others still move.
    fn apply_checked(&mut self, seat: &SeatId, mv: AgentMove) -> Result<MoveReceipt, Refused> {
        self.own(seat)?;
        let cap = self.message.max_moves;
        if self.moves.len() >= usize::from(cap) {
            return Err(admission(&DecisionAdmissionError::BatchOverCap { moves: usize::from(cap) + 1, cap }));
        }
        if let AgentMove::Decide(card) = &mv {
            check_card(seat, self.message.wake.at(), self.message.observations.citations(), card)?;
        }
        let receipt = submitted(seat, &mv);
        self.moves.push(mv);
        Ok(MoveReceipt { move_id: self.moves.len() as u32 - 1, receipt })
    }
}
