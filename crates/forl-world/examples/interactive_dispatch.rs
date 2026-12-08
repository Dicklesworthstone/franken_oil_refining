//! An external host responds to accepted native wakes and resumes Class 9.
//!
//! Run with `order`, `manual` or `exceptions`. The exception scenario spends its
//! one ordinary credit installing an order, then receives renewal and failed
//! fallback notices without further clock wakes or economic credit. Every mode
//! uses real native receiving checks and explicitly declares zero simulated latency.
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
    Exceptions,
}

/// The actor decision reads only its delivered immutable wake. Resource claims,
/// live tank stock, native receipts and evaluator commitments are absent.
pub fn response(wake: &WakeContext, mode: Mode) -> Submission {
    if mode == Mode::Exceptions && wake.at() == fixture::ANNOUNCED_RELEASE {
        return Submission {
            seat: wake.seat().clone(), wake: wake.id(),
            requests: vec![
                DecisionRequest {
                    action: NativeCommand::Direct(Command::SetReceiving(true)), citations: Vec::new(),
                },
                DecisionRequest {
                    action: NativeCommand::Order(StandingOrderOp::Revoke {
                        id: fixture::order_id(), reason: "exception response demonstration".into(),
                    }), citations: Vec::new(),
                },
                DecisionRequest { action: NativeCommand::Abstain, citations: Vec::new() },
            ],
            acknowledgements: Vec::new(),
        };
    }
    let mut citations = Vec::new();
    let action = if matches!(mode, Mode::Order | Mode::Exceptions) && wake.at() == SimTimeNs(0) {
        let scenario = if mode == Mode::Exceptions { Scenario::FallbackInfeasible } else { Scenario::External };
        NativeCommand::Order(StandingOrderOp::Install(fixture::order(scenario)))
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
        NativeCommand::Abstain
    };
    Submission {
        seat: wake.seat().clone(), wake: wake.id(),
        requests: vec![DecisionRequest { action, citations }],
        acknowledgements: Vec::new(),
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 { return Err("expected [order|manual|exceptions]".into()); }
    let mode = match args.first().map(String::as_str).unwrap_or("order") {
        "order" => Mode::Order,
        "manual" => Mode::Manual,
        "exceptions" => Mode::Exceptions,
        _ => return Err("expected order, manual or exceptions".into()),
    };
    let materials = Materials::new();
    let mut world = if mode == Mode::Exceptions {
        fixture::simulation_with_wake_budget(
            &materials, Scenario::FallbackInfeasible, false, 1, vec![SimTimeNs(0)], true,
        )
    } else {
        fixture::simulation(&materials, Scenario::External, false)
    };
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
                // An ordinary-only request beyond the season allowance has a
                // sanitized710 delivery but grants no new command context.
                let Some(wake) = world.driver().pending_wake().cloned() else {
                    let delivery = world.driver().wake_deliveries().last()
                        .ok_or("accepted wake delivery is missing")?;
                    if let Some(code) = delivery.refusal_code() {
                        println!("lane=synthetic gate_eligible=false at_ns={} refusal_code={code}", at.0);
                    }
                    // An explicitly scheduled mandatory followup can also be
                    // empty if its notice was acknowledged before delivery.
                    if at == horizon { break; }
                    continue;
                };
                for notice in world.driver().mandatory_notices() {
                    println!(
                        "lane=synthetic gate_eligible=false at_ns={} owner_notice={:?}",
                        notice.at().0, notice.kind(),
                    );
                }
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
                let mut submitted = response(&wake, mode);
                submitted.acknowledgements = world.driver().mandatory_notices().iter()
                    .map(|notice| notice.id()).collect();
                world.admit_input(submitted, &mut meter)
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
                let immediate = world.driver().mandatory_notices();
                if !immediate.is_empty() {
                    for notice in &immediate {
                        println!(
                            "lane=synthetic gate_eligible=false at_ns={} owner_notice={:?}",
                            notice.at().0, notice.kind(),
                        );
                    }
                    // Notices emitted by accepted Class-9 work are delivered
                    // and acknowledged now, without another physical interval.
                    world.admit_input(Submission {
                        seat: wake.seat().clone(), wake: wake.id(), requests: Vec::new(),
                        acknowledgements: immediate.iter().map(|notice| notice.id()).collect(),
                    }, &mut meter).map_err(|_| "immediate notice acknowledgement was not admitted")?;
                }
                if at == horizon { break; }
            }
            Some(WakeAdvanceStop::Horizon) => break,
            None => return Err("native advancement returned no completion reason".into()),
        }
    }
    println!(
        "lane=synthetic gate_eligible=false external_wakes={} command_outcomes={} ordinary_credits_used={} scope_blocked={}",
        world.driver().wakes().len(), world.driver().command_outcomes().len(),
        world.driver().wake_budget_used(), world.driver().is_blocked(),
    );
    Ok(())
}
