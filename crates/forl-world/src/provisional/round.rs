//! A round that ends although a seat stays silent (RC-13.4).
//!
//! The host hands the ports out, measures time and says what came back. The round decides which seat has answered, which gets its port
//! once more and which has been silent. It reads no clock: every call brings the milliseconds since the ports were handed out. None of
//! them reaches the world, which learns only that a seat gave no answer in time.

use super::port::{SeatPort, WakeMessage};
use super::{Refused, precheck};

/// How long a seat has for its answer, and how often its port may be handed out again. A repeat does not buy time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patience {
    limit_ms: u64,
    repeats: u8,
}
impl Patience {
    pub const MOST_REPEATS: u8 = 2;

    pub fn new(limit_ms: u64, repeats: u8) -> Result<Self, Refused> {
        if limit_ms == 0 || repeats > Self::MOST_REPEATS {
            let most = Self::MOST_REPEATS;
            return Err(precheck(format!("a round needs a limit above zero and at most {most} repeated deliveries")));
        }
        Ok(Self { limit_ms, repeats })
    }
    pub const fn limit_ms(self) -> u64 {
        self.limit_ms
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Waiting { repeats: u8 },
    Answered,
    Silent,
}

/// The ports of one instant, until each of them has an answer or has run out of time.
#[derive(Clone, Debug)]
pub struct Round {
    patience: Patience,
    seats: Vec<(SeatPort, Standing)>,
}
impl Round {
    /// `ports` are those that `ProvisionalRunner::ports` gave.
    pub fn new(ports: Vec<SeatPort>, patience: Patience) -> Self {
        Self { patience, seats: ports.into_iter().map(|port| (port, Standing::Waiting { repeats: 0 })).collect() }
    }

    /// The seats that still owe an answer, with their ports as they were handed out.
    pub fn waiting(&self) -> impl Iterator<Item = &SeatPort> {
        self.seats.iter().filter(|(_, standing)| matches!(standing, Standing::Waiting { .. })).map(|(port, _)| port)
    }

    /// The place of a seat that still owes its answer, and how often it has got its port again.
    fn owing(&mut self, message: &WakeMessage) -> Result<(&mut (SeatPort, Standing), u8), Refused> {
        let seat = message.wake.seat().as_str();
        let place = self.seats.iter_mut().find(|(port, _)| port.message() == message);
        let place = place.ok_or_else(|| precheck(format!("{seat} does not hold a port of this round")))?;
        match place.1 {
            Standing::Waiting { repeats } => Ok((place, repeats)),
            Standing::Answered => Err(precheck(format!("{seat} has answered already"))),
            Standing::Silent => Err(too_late(seat)),
        }
    }

    /// A seat's answer. The first one stands. One that comes at the limit or after it is refused, and the seat has been silent.
    pub fn receive(&mut self, port: SeatPort, after_ms: u64) -> Result<(), Refused> {
        let limit_ms = self.patience.limit_ms;
        let (place, _) = self.owing(port.message())?;
        if after_ms >= limit_ms {
            place.1 = Standing::Silent;
            return Err(too_late(port.message().wake.seat().as_str()));
        }
        *place = (port, Standing::Answered);
        Ok(())
    }

    /// A port or its answer got lost on the way. Gives the same port once more, without a move in it. Gives nothing if the time or the
    /// repeats are used up: then the seat has been silent.
    pub fn lost(&mut self, message: &WakeMessage, after_ms: u64) -> Result<Option<SeatPort>, Refused> {
        let patience = self.patience;
        let (place, repeats) = self.owing(message)?;
        if after_ms >= patience.limit_ms || repeats == patience.repeats {
            place.1 = Standing::Silent;
            return Ok(None);
        }
        place.1 = Standing::Waiting { repeats: repeats + 1 };
        Ok(Some(place.0.clone()))
    }

    /// So much time has passed. At the limit, whoever still owes an answer has been silent.
    pub fn expire(&mut self, after_ms: u64) {
        if after_ms >= self.patience.limit_ms {
            for (_, standing) in &mut self.seats {
                if matches!(standing, Standing::Waiting { .. }) {
                    *standing = Standing::Silent;
                }
            }
        }
    }

    /// All ports of the round, for `ProvisionalRunner::answer`. It refuses while a seat still has time.
    pub fn close(self) -> Result<Vec<SeatPort>, Refused> {
        if let Some(port) = self.waiting().next() {
            return Err(precheck(format!("{} may still answer", port.message().wake.seat().as_str())));
        }
        let end = |(port, standing)| if standing == Standing::Silent { SeatPort::silent(port) } else { port };
        Ok(self.seats.into_iter().map(end).collect())
    }
}

fn too_late(seat: &str) -> Refused {
    precheck(format!("{seat} comes too late: the round no longer waits for it"))
}
