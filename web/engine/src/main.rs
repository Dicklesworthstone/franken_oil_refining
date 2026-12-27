//! The website's engine: FORL's own example programs, compiled to a WASI command.
//! One JSON request on stdin, one JSON reply on stdout.
//!
//! The example files are included unchanged, by path. `crude` and `refinery`
//! feed public assays and prices to the same library. This crate parses a
//! request, calls FORL and prints what it returns. Integers that can pass 2^53
//! travel as decimal strings, so the page never rounds an atom.
//!
//! Inputs from data/ are real and public. The plants are samples.
#![forbid(unsafe_code)]

mod crude;
mod json;
mod refinery;
mod shift;
mod wash;

/// Cargo offers, and through them the crude slate and the oil-to-sulfur train.
#[allow(dead_code, unused_imports)]
#[path = "../../../crates/forl-flowsheet/examples/crude_bids.rs"]
mod bids;
#[allow(dead_code, unused_imports)]
#[path = "../../../crates/forl-flowsheet/examples/refinery_plan.rs"]
mod campaign;
#[allow(dead_code, unused_imports)]
#[path = "../../../crates/forl-world/examples/coker_campaign.rs"]
mod coker;
#[allow(dead_code, unused_imports)]
#[path = "../../../crates/forl-flowsheet/examples/l0_conversion.rs"]
mod conversion;
#[allow(dead_code, unused_imports)]
#[path = "../../../crates/forl-world/examples/concurrent_dispatch.rs"]
mod crew;
#[allow(dead_code, unused_imports)]
#[path = "../../../crates/forl-world/examples/decided_dispatch.rs"]
mod dispatch;
#[allow(dead_code)]
#[path = "../../../crates/forl-world/examples/wash_day.rs"]
mod wash_day;

use bids::train;
use forl_plan::Q;
use json::{Json, Out};
use std::fmt::Debug;
use std::io::{Read, Write};

type Reply = Result<(), String>;

fn main() {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let mut out = Out::new();
    out.obj();
    let result = json::parse(&input).and_then(|req| match req.str("op").unwrap_or("") {
        "sulfur" => sulfur(&req, &mut out),
        "convert" => convert(&req, &mut out),
        "bids" => cargo(&req, &mut out),
        "plan" => plan(&req, &mut out),
        "port" => port(&req, &mut out),
        "dispatch" => watch(&req, &mut out),
        "barrel" => crude::barrel(&req, &mut out),
        "blend" => crude::blend(&req, &mut out),
        "refinery" => refinery::refinery(&req, &mut out),
        "season" => refinery::season(&req, &mut out),
        "pool" => refinery::pool(&req, &mut out),
        "coke" => shift::coke(&req, &mut out),
        "agents" => shift::agents(&req, &mut out),
        "wash" => wash::wash(&req, &mut out),
        other => Err(format!("unknown op `{other}`")),
    });
    match result {
        Ok(()) => {
            out.b("ok", true);
        }
        Err(e) => {
            // Drop a half-written reply, so the page always receives whole JSON.
            out = Out::new();
            out.obj().b("ok", false).s("error", &e);
        }
    }
    out.end_obj();
    let _ = std::io::stdout().write_all(out.buf.as_bytes());
}

fn need(req: &Json, key: &str) -> Result<i128, String> {
    req.i128(key)
        .ok_or_else(|| format!("`{key}` must be an integer"))
}
fn need_i64(req: &Json, key: &str) -> Result<i64, String> {
    i64::try_from(need(req, key)?).map_err(|_| format!("`{key}` is out of range"))
}

/// A refusal is a result, not a failure of the page: the model declined to run
/// this case, with its own code and its own words.
fn refusal(out: &mut Out, code: Option<u16>, why: &impl Debug) {
    out.obj_at("refused")
        .opt_n("code", code.map(i64::from))
        .s("why", &format!("{why:?}"))
        .end_obj();
}

/* ---------- Oil to sulfur: eleven units, two elements ---------- */

/// Every stream in the train, by unit and outlet, in the order oil meets them.
const STREAMS: [(&str, usize); 22] = [
    ("HDS", 0),
    ("HDN", 0),
    ("SEP", 0),
    ("SEP", 1),
    ("WASH", 0),
    ("WASH", 1),
    ("FLASH", 0),
    ("FLASH", 1),
    ("SWS", 0),
    ("SWS", 1),
    ("AIR", 0),
    ("AIR", 1),
    ("FURNACE", 0),
    ("CLAUS", 0),
    ("CLAUS", 1),
    ("STACKAIR", 0),
    ("INCINERATOR", 0),
    ("HDS", 1),
    ("HDN", 1),
    ("FURNACE", 1),
    ("STACKAIR", 1),
    ("INCINERATOR", 1),
];

fn sulfur(req: &Json, out: &mut Out) -> Reply {
    let settings = train::Settings {
        hydrogen_umol: need_i64(req, "hydrogen_umol")?,
        steam_umol: need_i64(req, "steam_umol")?,
        oxygen_umol: need_i64(req, "oxygen_umol")?,
        ..train::Settings::default()
    };
    out.big("charged_s_nmol", i128::from(train::CHARGE_UMOL[2]) * 1000)
        .big("charged_n_nmol", i128::from(train::CHARGE_UMOL[3]) * 1000);
    let case = match train::run_case(settings) {
        Ok(case) => case,
        Err(train::CaseError::Plant(e)) => {
            refusal(
                out,
                e.refusal_code_with(train::ExampleError::refusal_code),
                &e,
            );
            return Ok(());
        }
        Err(e) => {
            refusal(out, None, &e);
            return Ok(());
        }
    };
    let oil = case.oil_atoms();
    out.big("oil_s_nmol", i128::from(oil[2]) * 1000)
        .big("oil_n_nmol", i128::from(oil[3]) * 1000)
        .arr_at("streams");
    for (unit, outlet) in STREAMS {
        let Some(made) = case.plant.units.get(&train::id(unit)) else {
            continue;
        };
        let Some(stream) = made.outlets.get(outlet) else {
            continue;
        };
        let nmol = |ix| train::species_nmol(stream, ix);
        out.obj()
            .s("unit", unit)
            .n("outlet", outlet as i64)
            .big("h2", nmol(train::H2))
            .big("h2s", nmol(train::H2S))
            .big("nh3", nmol(train::NH3))
            .big("o2", nmol(train::O2))
            .big("so2", nmol(train::SO2))
            .big("s", nmol(train::SULFUR))
            .big("n2", nmol(train::N2))
            .end_obj();
    }
    out.end_arr();
    let so2 = case
        .emissions
        .total()
        .pollutant(forl_emissions::Pollutant::So2)
        .map_or(0, |record| record.mass_fg());
    out.big("stack_so2_fg", so2)
        .big("energy_residual_j", case.plant.receipt.energy.residual_j)
        .n("units", case.plant.units.len() as i64)
        .s("receipt", &format!("{:?}", case.plant.receipt.digest()));
    Ok(())
}

/* ---------- One reactor, one shared heater, exact limits ---------- */

fn convert(req: &Json, out: &mut Out) -> Reply {
    let case = conversion::Case {
        mode: match req.str("mode") {
            Some("distillate") => conversion::Mode::Distillate,
            Some("naphtha") => conversion::Mode::Naphtha,
            _ => return Err("`mode` must be naphtha or distillate".into()),
        },
        severity: need_i64(req, "severity_pct")? as f64 / 100.0,
        hydrogen_umol: need_i64(req, "hydrogen_umol")?,
        available_heat_j: need(req, "heat_j")?,
        ..conversion::Case::default()
    };
    let result = match conversion::run_case(case) {
        Ok(result) => result,
        Err(e) => {
            refusal(
                out,
                e.refusal_code_with(conversion::ExampleError::refusal_code),
                &e,
            );
            return Ok(());
        }
    };
    let sheet = &result.flowsheet;
    out.big("heat_used_j", sheet.receipt.utilities[0].used_j)
        .big("energy_residual_j", sheet.receipt.energy.residual_j)
        .s("receipt", &format!("{:?}", sheet.receipt.digest()));
    Ok(())
}

/* ---------- Two cargoes, two periods, one plant ---------- */

fn cargo(req: &Json, out: &mut Out) -> Reply {
    let result = bids::compare(
        need(req, "hydrogen_nmol")?,
        req.i128("tank_fg").unwrap_or(bids::TANK_FG),
        [need(req, "light_quote")?, need(req, "heavy_quote")?],
    )?;
    let heavy = forl_types::Digest32::of("forl.example.crude-bids.v1", b"heavy");
    let name = |id| if id == heavy { "heavy" } else { "light" };
    out.big("base_micro_usd", result.base_micro_usd)
        .arr_at("excluded");
    for (id, why) in &result.excluded {
        out.obj()
            .s("cargo", name(*id))
            .s("why", &format!("{why:?}"))
            .end_obj();
    }
    out.end_arr();
    match result.ranking.resolved {
        Some(forl_flowsheet::slate::bid::Choice::Cargo(i)) => {
            out.s("buy", name(result.alternatives[i].id));
        }
        Some(forl_flowsheet::slate::bid::Choice::NoPurchase) => {
            out.s("buy", "neither");
        }
        None => {
            out.null("buy");
        }
    }
    out.opt_n("refusal", result.ranking.refusal_code().map(i64::from))
        .arr_at("offers");
    for (i, row) in result.alternatives.iter().enumerate() {
        let floor = |r: [forl_flowsheet::slate::bid::Rate; 2]| r[0].floor();
        out.obj()
            .s("cargo", name(row.id))
            .n("period", row.period as i64)
            .big("displaced_micro_usd", row.change.displaced_micro_usd)
            .big("incremental_micro_usd", row.change.incremental_micro_usd)
            .big("quote", row.bid.terms().quote_micro_usd_per_bbl)
            .big("quantity_micro_bbl", row.bid.terms().quantity_micro_bbl)
            .big("break_even", floor(row.bid.p_star_bounds()))
            .big("headroom", floor(row.bid.headroom_bounds()))
            .big("wins_at", result.ranking.price_to_micro_usd_per_bbl[i])
            .arr_at("binding");
        for resource in &row.change.binding {
            out.item_s(resource.name());
        }
        out.end_arr().end_obj();
    }
    out.end_arr();
    Ok(())
}

/* ---------- Buy, hold or sell across two periods ---------- */

fn setting(req: &Json) -> Result<(Q, Q), String> {
    let hydrogen = Q::new(need(req, "hydrogen_tenths_mol")?, 10).map_err(|e| format!("{e:?}"))?;
    Ok((hydrogen, Q::integer(need(req, "carry_micro_usd")?)))
}

fn plan(req: &Json, out: &mut Out) -> Reply {
    let (hydrogen, carry) = setting(req)?;
    let s = campaign::optimize(&campaign::campaign(hydrogen, carry));
    let x = s.plan.executed().primal();
    let heavy = &s.model.feeds()[1][0];
    let mg = |v: Q| v.mul(Q::integer(1_000_000)).map(Q::round_even).unwrap_or(0);
    out.b("buy_heavy", x[heavy.rate].num() != 0)
        .b("deep", x[heavy.modes[0][1]].num() != 0)
        .big("held_mg", mg(x[s.model.blend().periods[0].stock[0]]))
        .big("late_premium_mg", mg(s.cash.products.sales[1][0].amount))
        .big("late_export_mg", mg(s.cash.products.sales[1][1].amount))
        .big("contribution", s.cash.contribution.round_even())
        .big("fractional_gain", s.plan.loss().round_even())
        .big("quote", s.bid.quote().round_even())
        .big("break_even", s.bid.p_star().round_even())
        .big("headroom", s.bid.headroom().round_even());
    Ok(())
}

fn port(req: &Json, out: &mut Out) -> Reply {
    let (hydrogen, carry) = setting(req)?;
    let log = campaign::port(
        &campaign::campaign(hydrogen, carry),
        req.bool("high_water").unwrap_or(true),
        Q::integer(need(req, "fee_micro_usd")?),
    );
    out.b("landed", log.visits[1].cargo == Some(1))
        .big("invoices", log.invoices.round_even())
        .big("fees", log.fees.round_even())
        .big("contribution", log.contribution.round_even());
    Ok(())
}

/* ---------- What a seat can know, and when ---------- */

fn watch(req: &Json, out: &mut Out) -> Reply {
    use forl_clock::ScheduledEvent;
    use forl_gym_contract::observation_types::{KnowledgeState, SimTimeNs};
    use forl_tankage::TankAvailability;

    let due = dispatch::ANNOUNCED_RELEASE;
    let (available, announce) = match req.str("release") {
        Some("on-time") => (due, true),
        Some("late") => (SimTimeNs(due.0 + 1), true),
        Some("hidden") => (SimTimeNs(due.0 + 1), false),
        _ => return Err("`release` must be on-time, late or hidden".into()),
    };
    let materials = dispatch::Materials::new();
    let events: Vec<ScheduledEvent<dispatch::Event>> = dispatch::events(available, announce);
    let mut world = dispatch::simulation(&materials, dispatch::Scenario::StopThenConflict, events);
    let report = world.advance_until(due, dispatch::generous_budget(), &mut dispatch::Meter(1000));
    if !report.is_complete() {
        return Err("the scenario did not run to its end".into());
    }
    let grams = |fg: i128| fg / dispatch::FG_PER_GRAM as i128;
    out.arr_at("wakes");
    for wake in world.driver().wakes() {
        for (channel, value) in wake.channels() {
            out.obj()
                .big("at_ns", wake.query().available_through().0.into())
                .s("channel", channel.as_str());
            match &value.state {
                KnowledgeState::Known { value, .. } => {
                    out.s("state", "Known")
                        .big("grams", grams(value.num() / value.den().get() as i128));
                }
                KnowledgeState::Pending { .. } => {
                    out.s("state", "Pending");
                }
                _ => {
                    out.s("state", "Unknown");
                }
            }
            out.end_obj();
        }
    }
    out.end_arr().arr_at("moves");
    for (action, outcome) in world.driver().outcomes() {
        out.obj().big("at_ns", outcome.at().0.into()).s(
            "request",
            match action {
                dispatch::ControlAction::Abstain => "abstain",
                dispatch::ControlAction::Receiving {
                    availability: TankAvailability::OutOfService,
                    ..
                } => "stop_receiving",
                dispatch::ControlAction::Receiving {
                    availability: TankAvailability::InService,
                    ..
                } => "recover_receiving",
            },
        );
        match outcome.refusal() {
            None => {
                out.s("outcome", "applied");
            }
            Some(refused) => {
                out.s("outcome", "refused")
                    .n("code", refused.code().into())
                    .opt_s("subcase", refused.subcase());
            }
        }
        out.end_obj();
    }
    out.end_arr();
    let live = world
        .state()
        .farm()
        .tank(&dispatch::tank(3))
        .map(|t| t.mass_fg());
    if let Some(live) = live {
        out.big("tank_grams", grams(live as i128));
    }
    out.big(
        "threshold_grams",
        grams(dispatch::STOP_THRESHOLD_FG as i128),
    );
    Ok(())
}
