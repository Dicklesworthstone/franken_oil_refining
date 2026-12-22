//! A week at the coke drums, and three agents answering at once. Both run on
//! the library's own operating world, through its own example programs.

use crate::json::{Json, Out};
use crate::{Reply, coker, crew, need_i64};
use forl_flowsheet::network::SimTimeNs;
use forl_flowsheet::network::StreamInventory;
use forl_unitops::coker::DrumPhase;
use forl_world::commands::{WakeRecoveryEffect, WakeRecoveryInput};
use forl_world::scheduling::WakeAdvanceStop;

/// Four drums fill, cool and are cut in turn. A crane empties the pit when the
/// visitor says. If a cut would overfill the pit, that whole step is undone.
pub fn coke(req: &Json, out: &mut Out) -> Reply {
    let hours = need_i64(req, "hours")?.clamp(8, 240);
    let pit = u64::try_from(need_i64(req, "pit_g")?).map_err(|_| "`pit_g` is out of range")?;
    let every = need_i64(req, "crane_every_h")?.max(1);
    let first = need_i64(req, "crane_first_h")?.max(1);
    let events = (0..)
        .map(|i| first + i * every)
        .take_while(|&h| h <= hours)
        .map(|h| {
            coker::event(
                h * coker::HOUR_NS,
                &format!("crane-{h}"),
                coker::Action::LiftCoke,
            )
        })
        .collect();
    let materials = coker::Materials::new();
    let mut run = coker::simulation(&materials, pit, 300, events);
    let report = run.advance_until(
        SimTimeNs(hours * coker::HOUR_NS),
        coker::budget(),
        &mut coker::Meter(1_000_000),
    );
    let grams = |stock: &StreamInventory| -> Result<i64, String> {
        let atoms = stock
            .elements(&materials.layout)
            .map_err(|e| format!("{e:?}"))?;
        Ok((materials
            .weights
            .mass_fg(&atoms)
            .map_err(|e| format!("{e:?}"))?
            / coker::FG_PER_GRAM) as i64)
    };
    let cycle = coker::cycle();
    // What each drum is doing, as runs of hours.
    out.arr_at("drums");
    for drum in 0..cycle.drum_count() {
        out.arr();
        let mut last = None;
        for hour in 0..hours {
            let phase = cycle
                .position_at(drum, SimTimeNs(hour * coker::HOUR_NS))
                .map_err(|e| format!("{e:?}"))?
                .phase;
            if last != Some(phase) {
                out.arr()
                    .item_n(hour)
                    .item_s(match phase {
                        DrumPhase::Fill => "fill",
                        DrumPhase::Cut => "cut",
                        _ => "turn",
                    })
                    .end_arr();
                last = Some(phase);
            }
        }
        out.end_arr();
    }
    out.end_arr().arr_at("steps");
    let mut pit_g = 0;
    for boundary in &report.boundaries {
        let mut at = None;
        let mut cut = 0;
        let mut held = Vec::new();
        if let Some(interval) = &boundary.interval {
            at = Some(interval.receipt.end().0);
            cut = grams(&interval.flowsheet.products[&coker::port("DRUMS", 2)].inventory)?;
            for stock in &interval.flowsheet.state.holdups[&coker::id("DRUMS")] {
                held.push(grams(&stock.inventory)?);
            }
        }
        pit_g += cut;
        let lifted = boundary.events.iter().any(|e| {
            matches!(
                e.effect,
                forl_world::scheduling::OperationalEffect::Logistics(_)
            )
        });
        let Some(at) = at else {
            if lifted {
                pit_g = 0;
            }
            continue;
        };
        out.obj()
            .n("hour_tenths", at * 10 / coker::HOUR_NS)
            .n("cut", cut)
            .n("pit", pit_g)
            .b("crane", lifted)
            .arr_at("held");
        for g in held {
            out.item_n(g);
        }
        out.end_arr().end_obj();
        if lifted {
            pit_g = 0;
        }
    }
    out.end_arr()
        .n("reached_tenths", report.reached.0 * 10 / coker::HOUR_NS)
        .n("hours", hours)
        .b("complete", report.is_complete())
        .opt_s(
            "why",
            report.halt.as_ref().map(|e| format!("{e:?}")).as_deref(),
        )
        .s("head", &run.head().to_string());
    if let Some(tank) = run.state().farm().tank(&coker::tank(3)) {
        out.n(
            "pit_now",
            (tank.mass_fg() / coker::FG_PER_GRAM as u128) as i64,
        );
    }
    Ok(())
}

/// Three seats get their own view of one plant and answer in any order, late
/// or not at all. The page picks the order and each seat's luck.
pub fn agents(req: &Json, out: &mut Out) -> Reply {
    let order: Vec<String> = req
        .arr("order")
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let luck = |seat: &str| {
        match seat {
            "seat-hse-1" => req.str("safety"),
            "seat-planner-1" => req.str("planner"),
            _ => req.str("second"),
        }
        .unwrap_or("answers")
    };
    let materials = crew::Materials::new();
    let mut world =
        crew::simulation_with_recovery(&materials, false, false, crew::recovery_policy());
    let mut meter = crew::Meter(100_000);
    let said = |what: &str| format!("the round stopped: {what}");
    out.arr_at("moves");
    loop {
        let stopped = world.advance_to_wake_boundary(
            crew::ANNOUNCED_RELEASE,
            crew::generous_budget(),
            &mut meter,
        );
        if stopped.advance.halt.is_some() {
            return Err(said("the plant did not advance"));
        }
        let at = match stopped.reason {
            Some(WakeAdvanceStop::Wake { at }) => at,
            Some(WakeAdvanceStop::Horizon) => break,
            None => return Err(said("no reason given")),
        };
        let mut round = world
            .driver()
            .collect_round(&mut meter)
            .map_err(|_| said("wakes"))?;
        let mut wakes = world.driver().pending_wakes();
        wakes.sort_by_key(|w| {
            order
                .iter()
                .position(|id| id == w.seat().as_str())
                .unwrap_or(usize::MAX)
        });
        for wake in wakes {
            let fate = if at == crew::ANNOUNCED_RELEASE {
                luck(wake.seat().as_str())
            } else {
                "answers"
            };
            if fate == "silent" {
                let effect = round
                    .record(
                        WakeRecoveryInput::WallCapReached {
                            seat: wake.seat().clone(),
                            wake: wake.id(),
                            elapsed_ms: crew::WAKE_WALL_CAP_MS,
                        },
                        &mut meter,
                    )
                    .map_err(|_| said("a timeout was refused"))?;
                if !matches!(effect, WakeRecoveryEffect::TimedOut(_)) {
                    return Err(said("a silent seat stayed open"));
                }
                continue;
            }
            let mut elapsed_ms = 1;
            if fate == "drops" {
                // The connection fails twice. Each retry hands back the very same view.
                for elapsed in [crew::WAKE_WALL_CAP_MS - 3, crew::WAKE_WALL_CAP_MS - 2] {
                    match round
                        .record(
                            WakeRecoveryInput::TransportFailure {
                                seat: wake.seat().clone(),
                                wake: wake.id(),
                                elapsed_ms: elapsed,
                            },
                            &mut meter,
                        )
                        .map_err(|_| said("a retry was refused"))?
                    {
                        WakeRecoveryEffect::Redeliver(again) if again == wake => {}
                        _ => return Err(said("a retry changed the view")),
                    }
                }
                elapsed_ms = crew::WAKE_WALL_CAP_MS - 1;
            }
            let mut pages = vec![wake.first_page().clone()];
            while let Some(cursor) = pages.last().and_then(|page| page.next_cursor()) {
                pages.push(
                    world
                        .driver()
                        .read_wake_page(wake.seat(), wake.id(), cursor, &mut meter)
                        .map_err(|_| said("a page"))?,
                );
            }
            let requests = crew::response(&wake, &pages);
            round
                .record(
                    WakeRecoveryInput::Batch {
                        seat: wake.seat().clone(),
                        wake: wake.id(),
                        elapsed_ms,
                        requests,
                    },
                    &mut meter,
                )
                .map_err(|_| said("an answer was refused"))?;
        }
        let complete = round
            .finish(&mut meter)
            .map_err(|_| said("the round is not complete"))?;
        let seen = world.driver().outcomes().len();
        world
            .admit_input(complete, &mut meter)
            .map_err(|_| said("the round was not admitted"))?;
        if !world
            .advance_until(at, crew::generous_budget(), &mut meter)
            .is_complete()
        {
            return Err(said("the round did not apply"));
        }
        for outcome in &world.driver().outcomes()[seen..] {
            out.obj()
                .big("at_ns", outcome.at().0.into())
                .s("seat", outcome.identity().seat.as_str())
                .b("applied", outcome.is_applied())
                .opt_n("code", outcome.refusal().map(|r| r.code().into()))
                .opt_s("subcase", outcome.refusal().and_then(|r| r.subcase()))
                .end_obj();
        }
        if at == crew::ANNOUNCED_RELEASE {
            break;
        }
    }
    out.end_arr()
        .s("head", &world.head().to_string())
        .s("plant", &world.state().digest().to_string())
        .n("changes", world.driver().applied_changes() as i64)
        .big("silent", world.driver().total_wake_timeouts().into());
    Ok(())
}
