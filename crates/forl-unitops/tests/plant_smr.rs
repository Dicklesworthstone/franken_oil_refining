//! The steam methane reformer against a working one: Petrokemija's top-fired reformer at Kutina (Zečević and Bolf 2020).
//!
//! Nothing here is fitted. FrankenSim supplies the thermochemistry, the paper supplies the plant's feed, temperatures and
//! pressures, and both FrankenSim's Gibbs solver and FORL's own two-reaction card say what should leave the tubes.
mod plant;

use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_thermo_bridge::gas::GasData;
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken, UnitCardId, UnitCardRef};
use forl_unitops::smr::*;

const DRY: [&str; 5] = ["CH4", "H2", "CO", "CO2", "N2"];
const MEASURED: [(&str, &str); 4] = [
    ("CH4", "outlet_methane"),
    ("H2", "outlet_hydrogen"),
    ("CO", "outlet_carbon_monoxide"),
    ("CO2", "outlet_carbon_dioxide"),
];
const DOMAIN_K: [f64; 2] = [1000.0, 1150.0];

fn at(quantity: &str) -> f64 {
    plant::plant("smr/petrokemija", quantity)
}

/// Outlet temperature (K) and pressure (Pa).
fn outlet() -> [f64; 2] {
    [
        at("outlet_temperature") + 273.15,
        at("outlet_pressure") * 1e5,
    ]
}

/// kmol/h into the tubes. Methane is what the other printed components leave; the paper's argon and helium, 0.01%, are
/// counted as nitrogen. The steam ratio is per methane.
fn feed() -> [(&'static str, f64); 5] {
    let share = |quantity: &str| at(quantity) / 100.0 * at("feed_flow");
    let (h2, co2) = (share("feed_hydrogen"), share("feed_carbon_dioxide"));
    let n2 = share("feed_nitrogen") + share("feed_argon_helium");
    let ch4 = at("feed_flow") - h2 - co2 - n2;
    [
        ("CH4", ch4),
        ("H2O", ch4 * at("steam_to_carbon")),
        ("H2", h2),
        ("CO2", co2),
        ("N2", n2),
    ]
}

fn dry_percent(mol: impl Fn(&str) -> f64) -> [f64; 5] {
    let total: f64 = DRY.iter().map(|s| mol(s)).sum();
    DRY.map(|s| 100.0 * mol(s) / total)
}

/// Dry outlet from FORL's own reformer card, `approach_k` short of equilibrium.
fn card_outlet(gas: &GasData, approach_k: f64) -> [f64; 5] {
    let species: [(&str, &[(u8, u16)]); 6] = [
        ("CH4", &[(1, 4), (6, 1)]),
        ("H2O", &[(1, 2), (8, 1)]),
        ("CO", &[(6, 1), (8, 1)]),
        ("CO2", &[(6, 1), (8, 2)]),
        ("H2", &[(1, 2)]),
        ("N2", &[(7, 2)]),
    ];
    let ix = |name: &str| ComponentIx(species.iter().position(|(s, _)| *s == name).unwrap() as u32);
    let kind = ReferenceKind::parse("plant-test").unwrap();
    let layout = ComponentLayout::new(
        DependencyRef {
            kind: kind.clone(),
            digest: Digest32::of("plant-smr", b"layout"),
        },
        species
            .map(|(name, atoms)| {
                let molecule = ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse(name).unwrap(),
                    atoms: atoms.into(),
                    standard_state: kind.clone(),
                };
                (ix(name), molecule)
            })
            .to_vec(),
    )
    .unwrap();
    let card = SmrCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:smr:l1:gri30-equilibrium@1.0.0").unwrap(),
            digest: Digest32::of("plant-smr", b"card"),
        },
        &layout,
        SmrSpecies {
            methane: ix("CH4"),
            water: ix("H2O"),
            carbon_monoxide: ix("CO"),
            carbon_dioxide: ix("CO2"),
            hydrogen: ix("H2"),
        },
        [ix("N2")],
        LogEquilibriumConstant::from_gas_data(gas, DOMAIN_K).unwrap(),
        REFERENCE_PRESSURE_PA,
        SmrDomain {
            temperature_k: DOMAIN_K,
            pressure_pa: [2.0e6, 4.0e6],
            approach_temperature_k: [0.0, 50.0],
            steam_to_carbon: [2.5, 4.5],
        },
        SmrSolve {
            max_evaluations: 8192,
            log_equilibrium_tolerance: 1e-10,
            max_quantized_log_residual: 1e-4,
        },
    )
    .unwrap();
    let inlet = StreamInventory::new(
        &layout,
        feed().map(|(name, kmol)| {
            let amount = MaterialAmount::Species {
                umol: (kmol * 1e6).round() as i64,
                carry_nmol: 0,
            };
            (ix(name), amount)
        }),
        [],
    )
    .unwrap();
    let [temperature_k, pressure_pa] = outlet();
    let made = card
        .run(
            &layout,
            &inlet,
            SmrConditions {
                temperature_k,
                pressure_pa,
                approach_temperature_k: approach_k,
            },
        )
        .unwrap();
    dry_percent(|name| match made.effluent.rows().get(&ix(name)) {
        Some(MaterialAmount::Species { umol, .. }) => *umol as f64,
        _ => 0.0,
    })
}

#[test]
fn two_solvers_agree_on_the_equilibrium_outlet() {
    let gas = GasData::gri30().unwrap();
    let [kelvin, pascal] = outlet();
    let gibbs = gas.equilibrium(kelvin, pascal, &feed()).unwrap();
    let gibbs = dry_percent(|s| gibbs.mol(s));
    let card = card_outlet(&gas, 0.0);
    println!(
        "dry mol%          {DRY:?}\n  FrankenSim Gibbs {gibbs:.3?}\n  FORL card        {card:.3?}"
    );
    for i in 0..DRY.len() {
        assert!((gibbs[i] - card[i]).abs() < 0.02, "{}", DRY[i]);
    }
}

#[test]
fn the_plant_leaves_a_little_short_of_equilibrium() {
    let gas = GasData::gri30().unwrap();
    let measured = MEASURED.map(|(_, quantity)| at(quantity));
    // The four printed percentages alone add to 102.35, so at least one is wrong by up to 2.35.
    let excess = measured.iter().sum::<f64>() - 100.0;
    assert!((excess - 2.35).abs() < 0.01, "{excess}");
    let approach = |k: f64| card_outlet(&gas, k);
    let equilibrium = approach(0.0);
    for (i, (species, _)) in MEASURED.iter().enumerate() {
        let miss = equilibrium[i] - measured[i];
        println!(
            "{species}: equilibrium {:.2}, plant {:.2}",
            equilibrium[i], measured[i]
        );
        assert!(miss.abs() < excess, "{species} {miss:+.2}");
    }
    // Methane still to be reformed, read as degrees short of equilibrium.
    let (mut low, mut high) = (0.0, 50.0);
    for _ in 0..30 {
        let middle = 0.5 * (low + high);
        if approach(middle)[0] < measured[0] {
            low = middle;
        } else {
            high = middle;
        }
    }
    println!("approach to equilibrium that gives the plant's methane: {low:.1} K");
    assert!((10.0..30.0).contains(&low), "{low}");
}

#[test]
fn the_burners_release_more_heat_than_the_gas_takes_up() {
    let gas = GasData::gri30().unwrap();
    let [kelvin, pascal] = outlet();
    let feed = feed();
    // kmol/h times J/mol, over 3600 s: kW.
    let megawatt = |joule_per_mol_times_kmol_h: f64| joule_per_mol_times_kmol_h / 3600.0 / 1000.0;
    let into = gas.enthalpy_j(at("inlet_temperature"), &feed).unwrap();
    let out = gas.equilibrium(kelvin, pascal, &feed).unwrap().enthalpy_j;
    let absorbed = megawatt(out - into);

    // Burn the printed fuel completely at 300 K, water left as steam: its lower heating value.
    let part = |quantity: &str| at(quantity) / 100.0 * at("fuel_flow");
    let (c2h6, h2) = (part("fuel_ethane"), part("fuel_hydrogen"));
    let idle = part("fuel_carbon_dioxide") + part("fuel_nitrogen") + part("fuel_argon_helium");
    let ch4 = at("fuel_flow") - c2h6 - h2 - idle;
    let o2 = 2.0 * ch4 + 3.5 * c2h6 + 0.5 * h2;
    let fuel = [("CH4", ch4), ("C2H6", c2h6), ("H2", h2), ("O2", o2)];
    let smoke = [
        ("CO2", ch4 + 2.0 * c2h6),
        ("H2O", 2.0 * ch4 + 3.0 * c2h6 + h2),
    ];
    let fired =
        megawatt(gas.enthalpy_j(300.0, &fuel).unwrap() - gas.enthalpy_j(300.0, &smoke).unwrap());
    println!(
        "gas takes up {absorbed:.1} MW, fuel releases {fired:.1} MW: {:.0}%",
        100.0 * absorbed / fired
    );
    assert!(absorbed > 0.0 && absorbed < fired);
}

#[test]
fn the_card_s_straight_line_follows_the_data() {
    let gas = GasData::gri30().unwrap();
    let laws = LogEquilibriumConstant::from_gas_data(&gas, [1000.0, 1200.0]).unwrap();
    for (law, reaction) in laws.iter().zip(REACTIONS) {
        for kelvin in [1050.0, 1100.0, 1150.0] {
            let line = law.log_k_at_reference
                + law.inverse_temperature_coefficient_k
                    * (1.0 / law.reference_temperature_k - 1.0 / kelvin);
            let data = gas.log_k(kelvin, &reaction).unwrap();
            assert!((line - data).abs() < 0.02, "{kelvin}: {line} {data}");
        }
    }
}
