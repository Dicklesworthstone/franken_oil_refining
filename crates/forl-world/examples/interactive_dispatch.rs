//! An external host responds to accepted native wakes and resumes Class 9.
//!
//! Run with `order` or `manual`. Both use the same released stock reading and
//! native receiving checks. The response callback receives only a frozen actor
//! projection. This synthetic fixture explicitly declares zero simulated latency.
#[allow(dead_code)]
#[path = "ordered_dispatch.rs"]
mod fixture;

use fixture::{Command, Materials, Meter, Scenario, Submission};
use forl_clock::SimTimeNs;
use forl_gym_contract::observation_types::{KnowledgeState, Rational};
use forl_gym_contract::policy::StandingOrderOp;
use forl_world::commands::NativeCommand;
use forl_world::decisions::{DecisionRefusal, DecisionRequest, WakeContext};
use forl_world::scheduling::WakeAdvanceStop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Order,
    Manual,
}

/// The actor decision reads only its delivered immutable wake. Resource claims,
/// live tank stock, native receipts and evaluator commitments are absent.
pub fn response(wake: &WakeContext, mode: Mode) -> Submission {
    let mut citations = Vec::new();
    let action = if mode == Mode::Order && wake.at() == SimTimeNs(0) {
        NativeCommand::Order(StandingOrderOp::Install(fixture::order(Scenario::External)))
    } else if mode == Mode::Manual && wake.snapshot().channels().iter().any(|(channel, reading)| {
        channel == &fixture::channel() && match &reading.state {
            KnowledgeState::Known { value, .. } => value.checked_sub(
                Rational::from_int(fixture::STOP_THRESHOLD_FG as i128),
            ).ok().is_some_and(|difference| difference.num() >= 0),
            _ => false,
        }
    }) {
        citations = wake.snapshot().citations().to_vec();
        NativeCommand::Direct(Command::SetReceiving(false))
    } else {
        NativeCommand::Direct(Command::Abstain)
    };
    Submission {
        seat: wake.seat().clone(), wake: wake.id(),
        requests: vec![DecisionRequest { action, citations }],
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 { return Err("expected [order|manual]".into()); }
    let mode = match args.first().map(String::as_str).unwrap_or("order") {
        "order" => Mode::Order,
        "manual" => Mode::Manual,
        _ => return Err("expected order or manual".into()),
    };
    let materials = Materials::new();
    let mut world = fixture::simulation(&materials, Scenario::External, false);
    let mut meter = Meter(10_000);
    let horizon = fixture::ANNOUNCED_RELEASE;
    println!("lane=synthetic gate_eligible=false latency_ns=0 mode={mode:?}");
    loop {
        let stopped = world.advance_to_wake_boundary(horizon, fixture::generous_budget(), &mut meter);
        if stopped.advance.halt.is_some() {
            return Err("native advancement stopped before the next accepted wake".into());
        }
        match stopped.reason {
            Some(WakeAdvanceStop::Wake { at }) => {
                let wake = world.driver().pending_wake()
                    .ok_or("accepted external wake is missing")?.clone();
                for (channel, reading) in wake.snapshot().channels() {
                    match &reading.state {
                        KnowledgeState::Known { value, .. } => println!(
                            "lane=synthetic gate_eligible=false at_ns={} channel={} state=Known mass_fg={}/{}",
                            at.0, channel.as_str(), value.num(), value.den().get(),
                        ),
                        KnowledgeState::Pending { .. } => println!(
                            "lane=synthetic gate_eligible=false at_ns={} channel={} state=Pending",
                            at.0, channel.as_str(),
                        ),
                        _ => println!(
                            "lane=synthetic gate_eligible=false at_ns={} channel={} state=NoUsableReading",
                            at.0, channel.as_str(),
                        ),
                    }
                }
                let before = world.driver().command_outcomes().len();
                // Admission only queues the response. Its trusted receipt is
                // not printed or handed to the actor as proof of application.
                world.admit_input(response(&wake, mode), &mut meter)
                    .map_err(|_| "external response was not admitted")?;
                let applied = world.advance_until(at, fixture::generous_budget(), &mut meter);
                if !applied.is_complete() {
                    return Err("Class-9 application did not reach its accepted boundary".into());
                }
                for outcome in &world.driver().command_outcomes()[before..] {
                    println!(
                        "lane=synthetic gate_eligible=false at_ns={} move_index={} applied={} refusal_code={}",
                        outcome.at().0, outcome.identity().index, outcome.is_applied(),
                        outcome.refusal().map_or(0, DecisionRefusal::code),
                    );
                }
                if at == horizon { break; }
            }
            Some(WakeAdvanceStop::Horizon) => break,
            None => return Err("native advancement returned no completion reason".into()),
        }
    }
    println!(
        "lane=synthetic gate_eligible=false external_wakes={} accepted_commands={}",
        world.driver().wakes().len(), world.driver().command_outcomes().len(),
    );
    Ok(())
}
