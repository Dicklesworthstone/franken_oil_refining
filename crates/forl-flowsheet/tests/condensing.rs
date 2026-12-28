//! The condenser behind the refinery's own turbine (`crates/forl-archetype/src/site/condensing.rs`, RC-33.82).
//!
//! `scripts/plant/condensing_reference.py` is the second calculation for every hour of a day. Lines that begin with `number`, `verdict` or `told` go into the
//! log of `scripts/e2e/rc_33_condensing.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::condensing::{self, Condensed, TUBES, condenser, water_pa};
use crude_state::site::own_gas::{self, FULL_KG_S, OwnGas};
use crude_state::site::pumps::{condensate_j_kg, tower_k};
use crude_state::site::refinery::Basis;
use crude_state::site::{self, ZERO_K};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::tube::LiquidWater;
use forl_flowsheet::network::water::Steam;
use forl_flowsheet::steam_turbine::BEHIND_PA;
use std::sync::OnceLock;

/// The usual hour.
fn settled() -> &'static OwnGas {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static OWN: OnceLock<OwnGas> = OnceLock::new();
    OWN.get_or_init(|| {
        let basis = BASIS.get_or_init(site::basis);
        let whole = site::run(basis).expect("the refinery settles");
        let dry = site::parted(basis, &whole);
        own_gas::run(basis, &whole, &dry).expect("it burns")
    })
}

/// The steam that comes to the last part of the turbine.
fn before() -> Steam {
    settled().steam.mains.parts[1].behind
}

fn behind(kg_s: f64, cold_k: f64) -> Condensed {
    condensing::run(&before(), kg_s, cold_k).unwrap()
}

/// The size: one tube fewer in each pass, and the pressure of Taranto's design is passed when the turbine is full.
#[test]
fn the_tubes_are_the_fewest_that_keep_the_design_pressure() {
    let cold_k = tower_k()[0];
    let full = |tubes| condensing::with(tubes, &before(), FULL_KG_S[2], cold_k).unwrap();
    let [fewer, built] = [TUBES - 1, TUBES].map(|tubes| full(tubes).fall.behind.pascal);
    println!(
        "\ntold {TUBES} tubes in each pass, {:.0} m2, keep {built:.2} Pa with {} kg/s of steam, and one fewer {fewer:.2}. The water runs at {:.2} m/s",
        condenser(TUBES).surface_m2(),
        FULL_KG_S[2],
        full(TUBES).water_m_s
    );
    assert!(
        built <= BEHIND_PA[2] && fewer > BEHIND_PA[2],
        "{built} {fewer}"
    );
}

/// What the steam brings is the turbine's power, what the water takes and what the condensate keeps. The refinery's books hold this condenser and no other.
#[test]
fn every_joule_of_the_usual_hour_goes_somewhere() {
    let steam = &settled().steam;
    let (shell, last) = (&steam.shell, &steam.mains.parts[2]);
    assert_eq!(&shell.fall, last);
    let kg_s = last.through_kg_s + last.around_kg_s;
    assert_eq!(shell, &behind(kg_s, tower_k()[0]));
    let j_kg = |kelvin| LiquidWater::at(kelvin, water_pa()).unwrap().j_kg;
    let water_w = shell.water_kg_s * (j_kg(shell.leaves.warm_k) - j_kg(shell.cold_k));
    let keeps_w = kg_s * condensate_j_kg(last.behind.pascal).unwrap();
    let gap = (last.watt + water_w + keeps_w) / (kg_s * before().j_kg) - 1.0;
    println!(
        "\nnumber books {gap:.1e}\ntold the usual hour: {:.2} t/h condense at {:.2} °C and {:.0} Pa, {:.3} MW go to {:.0} kg/s of water, {:.3} MW to the shaft",
        3.6 * kg_s,
        shell.leaves.steam_k - ZERO_K,
        last.behind.pascal,
        water_w / 1e6,
        shell.water_kg_s,
        last.watt / 1e6
    );
    assert!(gap.abs() < 1e-9, "{gap:e}");
    // Water that takes the same joules in every kilogram leaves as warm as the tower wants it, but for the pressure in the tubes.
    assert!(
        (shell.leaves.warm_k - tower_k()[1]).abs() < 0.01,
        "{shell:?}"
    );
}

/// More steam, or warmer water, and the pressure rises. Warmer water costs power. The water takes hardly more for it, because the hotter condensate keeps
/// about as much as the shaft loses.
#[test]
fn steam_and_warm_water_raise_the_pressure() {
    let (cold_k, full) = (tower_k()[0], FULL_KG_S[2]);
    let by_flow = [0.4, 0.7, 1.0, 1.3, 1.6].map(|share| behind(share * full, cold_k));
    let by_cold = [0.0, 4.0, 8.0, 12.0].map(|warmer| behind(full, cold_k + warmer));
    for (name, runs) in [("steam", &by_flow[..]), ("water", &by_cold[..])] {
        let told: Vec<_> = runs
            .iter()
            .map(|run| {
                let steam = run.fall.through_kg_s + run.fall.around_kg_s;
                format!(
                    "{:.0} Pa and {:.1} kJ/kg",
                    run.fall.behind.pascal,
                    run.fall.watt / steam / 1e3
                )
            })
            .collect();
        println!("\ntold with more or warmer {name}: {}", told.join(", "));
        for pair in runs.windows(2) {
            assert!(pair[0].fall.behind.pascal < pair[1].fall.behind.pascal);
        }
    }
    for pair in by_cold.windows(2) {
        assert!(pair[0].fall.watt > pair[1].fall.watt);
    }
}

#[test]
fn what_no_condenser_takes_is_refused_by_name() {
    let cold_k = tower_k()[0];
    let dry = Steam {
        dry: 0.98,
        ..before()
    };
    for (steam, kg_s, tubes) in [
        (before(), 0.0, TUBES),
        (before(), -1.0, TUBES),
        (before(), f64::NAN, TUBES),
        // Steam too wet for the turbine's law, and far too few tubes.
        (dry, 20.0, TUBES),
        (before(), 20.0, 12),
    ] {
        let refused = condensing::with(tubes, &steam, kg_s, cold_k).unwrap_err();
        assert!(
            matches!(refused, GasError::OutsideDomain { .. }),
            "{refused:?}"
        );
        assert_eq!(refused.refusal_code(), Some(106));
    }
}
