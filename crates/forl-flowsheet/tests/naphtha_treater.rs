//! FORL treats its naphtha before the reformer (`src/naphtha_treater.rs`, `crates/forl-archetype/src/site/naphtha_treater.rs`, RC-33.72).
//!
//! The rule was stamped by two outside authorities at 18:07:56 UTC on 2026-12-25, before the unit was built. The heats of the design in Kaduna and of
//! Detroit's two heaters were opened after FORL's own numbers had been stamped too. `scripts/plant/naphtha_treater_reference.py` is the second calculation.
//!
//! Lines that begin with `number`, `forecast`, `verdict` or `told` go into the log of `scripts/e2e/rc_33_naphtha_treater.sh`.

#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;

use crude_state::site::naphtha_treater::{self as treater, STRIPPER_PA, kaduna};
use crude_state::site::refinery::plant::plant;
use crude_state::site::refinery::{Basis, H2};
use crude_state::site::{self, Whole, tonnes};
use crude_state::{COLUMNS, state};
use forl_flowsheet::heaters::{AIR_K, FUEL, WALLS, fire};
use forl_flowsheet::naphtha_treater::{Duty, TreaterRun};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::GasData;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, RANGE_K, Side};
use forl_flowsheet::own_gas::{NAPHTHA_STACK, STRIPPER_STACK};
use forl_thermo_bridge::naphtha::{self, LUMPS};
use forl_thermo_bridge::records::{STANDARD_K, liquid_water, pentene};
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

const SECOND: &str = include_str!("../../../tests/fixtures/plant/naphtha_treater_reference.tsv");
/// As the rule has it: of a number, and K.
const CLOSE: f64 = 1e-4;
const CLOSE_K: f64 = 0.01;
/// As the rule has it, in 100 of the printed number: each of Kaduna's two heats, and the root mean square over Detroit's four tests.
const DESIGN: f64 = 15.0;
const NEAR: f64 = 25.0;
/// Oxygen in dry air by EPA method 19, in 100.
const METHOD_19: f64 = 20.9;
const BTU: f64 = 1_055.055_852_62;
const BARREL_M3: f64 = 0.158_987_294_928;

static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());

/// All tests look at one run of the usual hour.
fn usual() -> (&'static Basis, &'static Whole<'static>) {
    static BASIS: OnceLock<Basis> = OnceLock::new();
    static WHOLE: OnceLock<Whole<'static>> = OnceLock::new();
    let basis = BASIS.get_or_init(site::basis);
    let whole = WHOLE.get_or_init(|| site::run(basis).expect("the refinery settles"));
    (basis, whole)
}

fn asked() -> Duty {
    let (basis, whole) = usual();
    treater::duty(treater::kg_m3(basis, whole))
}

fn with(duty: Duty) -> Result<TreaterRun, forl_flowsheet::network::published::ModelError> {
    let (basis, whole) = usual();
    let kernel = treater::kernel(basis, duty)?;
    kernel.evaluate_with_report(&basis.layout, &treater::feeds(whole), &[])
}

fn settled() -> &'static TreaterRun {
    static RUN: OnceLock<TreaterRun> = OnceLock::new();
    RUN.get_or_init(|| with(asked()).expect("the treater settles"))
}

fn at(pascal: f64) -> Duty {
    let mut duty = asked();
    (duty.trays.top_pa, duty.trays.bottom_pa) = (pascal, pascal);
    duty
}

fn bottoms_k(run: &TreaterRun) -> f64 {
    run.settled.kelvin[run.settled.kelvin.len() - 1]
}

#[test]
fn the_stripper_stands_under_the_pressure_that_makes_its_bottoms_as_hot_as_in_kaduna() {
    let wanted = kaduna("bottoms_supply") + 273.15;
    // Two pressures and the line between them, again and again.
    let mut before = [STRIPPER_PA, bottoms_k(settled())];
    let mut pascal = 1.03 * STRIPPER_PA;
    for turn in 0..12 {
        let found = bottoms_k(&with(at(pascal)).unwrap());
        println!("told turn {turn} {pascal:.3} Pa {found:.6} K");
        if (found - wanted).abs() < 1e-6 {
            break;
        }
        let slope = (found - before[1]) / (pascal - before[0]);
        before = [pascal, found];
        pascal += (wanted - found) / slope;
    }
    println!("number stripper:pressure {pascal:.1} Pa");
    assert!((pascal - STRIPPER_PA).abs() < 100.0);
    assert!((bottoms_k(settled()) - wanted).abs() < 0.01);
}

/// What the tubes of the charge heater and of the stripper's reboiler get for a tonne of naphtha, J.
fn each_tonne(run: &TreaterRun) -> [f64; 2] {
    let (basis, whole) = usual();
    let tonnes = tonnes(basis, &treater::feeds(whole)[0]);
    [run.charge_j, run.settled.reboiler_w].map(|joule| joule / tonnes)
}

/// Tonnes in a barrel of FORL's naphtha.
fn barrel_t() -> f64 {
    let (basis, whole) = usual();
    treater::kg_m3(basis, whole) * BARREL_M3 / 1e3
}

/// Thousand Btu of gross heat for a barrel, from J for a tonne in the tubes.
fn fired_a_barrel(each_tonne: [f64; 2]) -> [f64; 2] {
    let fires = [NAPHTHA_STACK, STRIPPER_STACK].into_iter().zip(each_tonne);
    let fires = fires.map(|(stack, given)| fire(&GAS, &FUEL, stack, WALLS, AIR_K, given).unwrap());
    let each: Vec<f64> = fires
        .map(|fired| fired.gross_j * barrel_t() / BTU / 1e3)
        .collect();
    [each[0], each[1]]
}

const HEATERS: [&str; 2] = ["charge heater", "stripper's reboiler heater"];

/// The numbers that were stamped before the printed ones were opened.
#[test]
fn what_is_foretold() {
    let (basis, whole) = usual();
    let run = settled();
    let naphtha = &treater::feeds(whole)[0];
    println!(
        "told naphtha {:.4} t/h, {:.3} bbl/h, {:.3} kg/m3",
        tonnes(basis, naphtha),
        treater::volume_m3(naphtha) / BARREL_M3,
        treater::kg_m3(basis, whole)
    );
    let ours = each_tonne(run);
    // The paper gives its flow in 10^5 kg/h.
    let there_t = kaduna("mass_flow") * 100.0;
    let fired = fired_a_barrel(ours);
    for i in 0..2 {
        println!(
            "forecast Kaduna {}: {:.4} million kcal/h, {:.5} Gcal for a tonne",
            HEATERS[i],
            ours[i] * there_t / 4.1868e9,
            ours[i] / 4.1868e9
        );
        println!(
            "forecast Detroit {}: {:.3} thousand Btu fired for a barrel, {:.3} into the tubes",
            HEATERS[i],
            fired[i],
            ours[i] * barrel_t() / BTU / 1e3
        );
    }
    println!(
        "forecast Detroit both: {:.3} thousand Btu fired for a barrel",
        fired[0] + fired[1]
    );
    let settled = &run.settled;
    println!(
        "told dissolved {:.2} mol, hydrogen in the drum's gas {:.5}, boiled before the heater {:.5}",
        run.dissolved_mol,
        run.round_mol[0] / run.round_mol.iter().sum::<f64>(),
        run.boiled
    );
    for (name, passed) in [("feed", &run.exchanged), ("bottoms", &run.warmed)] {
        println!("told {name} exchanger {passed:?}");
    }
    println!(
        "told cooler {:.4} MW, came with {:.3} K, stripper's top {:.3} K, bottoms {:.3} K, condenser {:.3} K and {:.4} MW",
        run.cooled_j / 3.6e9,
        run.came_k,
        settled.kelvin[0],
        bottoms_k(run),
        settled.overhead.kelvin,
        settled.condenser_w / 3.6e9
    );
}

fn miss(found: f64, real: f64) -> f64 {
    100.0 * (found / real - 1.0)
}

fn rms(misses: &[f64]) -> f64 {
    let squares: f64 = misses.iter().map(|miss| miss * miss).sum();
    (squares / misses.len() as f64).sqrt()
}

/// What Kaduna's flow diagram prints for the same two heaters, J for a tonne of feed.
fn kaduna_a_tonne() -> [f64; 2] {
    let tonnes = kaduna("mass_flow") * 100.0;
    ["charge_heat", "reboiler_heat"].map(|heat| kaduna(heat) * 4_186.8 / tonnes)
}

/// Judgment 1: a design's temperatures and flow, and FORL's heats beside the printed ones.
#[test]
fn the_design_in_kaduna_beside_the_forecast() {
    let ours = each_tonne(settled());
    let misses = [0, 1].map(|i| {
        let printed = kaduna_a_tonne()[i];
        let miss = miss(ours[i], printed);
        println!(
            "number kaduna:{}: {:.5} Gcal for a tonne, printed {:.5}, miss {miss:+.1}",
            HEATERS[i],
            ours[i] / 4.1868e9,
            printed / 4.1868e9
        );
        miss
    });
    let holds = misses.iter().all(|miss| miss.abs() <= DESIGN);
    println!(
        "verdict design {} {:+.1} {:+.1} allowed {DESIGN}",
        if holds { "holds" } else { "fails" },
        misses[0],
        misses[1]
    );
}

/// Told after the judgment: where Kaduna's stripper takes its additional heat. Its condensers were foretold for the case that more reflux is all of it.
#[test]
fn what_kadunas_stripper_does_otherwise() {
    let run = settled();
    let (basis, whole) = usual();
    let tonnes = tonnes(basis, &treater::feeds(whole)[0]);
    let size = kaduna("mass_flow") * 100.0 / tonnes;
    let million = |joule: f64| joule * size / 4_186.8 / 1e6;
    let printed = |quantity: &str| kaduna(quantity) / 1e6;
    let [ours, cooled] = [run.settled.reboiler_w, run.settled.condenser_w].map(million);
    let there = printed("reboiler_heat");
    let condensers = printed("condenser_heat") + printed("trim_condenser_heat");
    println!(
        "told Kaduna's stripper, million kcal/h: heater {there:.2}, FORL {ours:.2}; both condensers {condensers:.2}, FORL {cooled:.2}, with reflux alone {:.2}",
        there - (ours - cooled)
    );
    let warmed = |joule: f64, from: f64, to: f64| joule / (to - from);
    let theirs = warmed(
        printed("stripper_feed_heat"),
        kaduna("stripper_feed_supply"),
        kaduna("stripper_feed_target"),
    );
    let exchanged = &run.warmed;
    let own = warmed(
        million(exchanged.joule),
        exchanged.feed_in_k,
        exchanged.feed_out_k,
    );
    let more = theirs / own - 1.0;
    let [by_reflux, by_heat] = [condensers - cooled, more * (ours - cooled)];
    println!(
        "told of the {:.2} that FORL misses, more reflux gives {by_reflux:.2} and a naphtha with {:.1} in 100 more heat for each kelvin {by_heat:.2}; {:.2} stay open",
        there - ours,
        100.0 * more,
        there - ours - by_reflux - by_heat
    );
    println!(
        "told the vapor comes to Kaduna's condenser with {} degC, FORL's leaves the stripper with {:.1}",
        kaduna("overhead_supply"),
        run.settled.kelvin[0] - 273.15
    );
    // The same heat warms the feed and cools the bottoms.
    let bottoms = warmed(
        printed("stripper_feed_heat"),
        kaduna("bottoms_target"),
        kaduna("bottoms_supply"),
    );
    println!(
        "told the bottoms there lose {:.2} of the heat for each kelvin that the feed gains",
        bottoms / theirs
    );
}

/// The tests of Detroit's two heaters, and which of [`HEATERS`] stood under the stack.
const TESTS: [(&str, usize); 4] = [
    ("naphtha-charge-2017", 0),
    ("naphtha-charge-2022", 0),
    ("naphtha-stripper-2017", 1),
    ("naphtha-stripper-2018", 1),
];

/// Gross heat that Detroit fired for a barrel of its charge, thousand Btu.
fn detroit() -> [f64; 4] {
    let printed = |case: &str, quantity: &str| plant(&format!("stack/{case}"), quantity);
    TESTS.map(|(case, _)| {
        let million_btu = match case {
            // This report prints the heat and no flow.
            "naphtha-stripper-2018" => printed(case, "heat_input"),
            _ => {
                // The flow is printed for a minute in 2017 and for an hour in 2022. That year's report has no fuel factor, so the heater's own of 2017
                // stands in.
                let (minutes, factor) = match case {
                    "naphtha-charge-2022" => (1.0, "naphtha-charge-2017"),
                    _ => (60.0, case),
                };
                let left = 1.0 - printed(case, "oxygen") / METHOD_19;
                printed(case, "dry_flow") * minutes / printed(factor, "flue_gas_factor") * left
            }
        };
        million_btu * 1e3 / (printed(case, "charge_rate") / 24.0)
    })
}

/// Judgments 2 and 3: one number for each heater, against its two tests, and the same for two copies.
#[test]
fn detroits_heaters_beside_the_forecast_and_two_copies() {
    let there = detroit();
    let ours = fired_a_barrel(each_tonne(settled()));
    let copied = fired_a_barrel(kaduna_a_tonne());
    let misses = |foretold: [f64; 2]| [0, 1, 2, 3].map(|i| miss(foretold[TESTS[i].1], there[i]));
    let (near, far) = (misses(ours), misses(copied));
    for (i, (case, heater)) in TESTS.into_iter().enumerate() {
        println!(
            "number {case}: {:.1} thousand Btu for a barrel, FORL {:.1}, miss {:+.1}, a copy of Kaduna {:.1}, miss {:+.1}",
            there[i], ours[heater], near[i], copied[heater], far[i]
        );
    }
    let holds = |yes: bool| if yes { "holds" } else { "fails" };
    println!(
        "verdict detroit {} {:.1} allowed {NEAR}",
        holds(rms(&near) <= NEAR),
        rms(&near)
    );
    // Both heaters in May 2017.
    let both = there[0] + there[2];
    let apart = [ours[0] + ours[1], taranto_a_barrel()].map(|sum| miss(sum, both));
    println!(
        "verdict copies {} {:.1} and Kaduna's {:.1}; the sum {both:.1}, FORL {:+.1}, Taranto {:+.1}",
        holds(rms(&near) < rms(&far) && apart[0].abs() < apart[1].abs()),
        rms(&near),
        rms(&far),
        apart[0],
        apart[1]
    );
}

/// Told: the same fires by the meter of their fuel, with the heat of the gas that a laboratory found there in June 2022.
#[test]
fn the_meters_beside_the_chimneys() {
    let printed = |case: &str, quantity: &str| plant(&format!("stack/{case}"), quantity);
    for ((case, _), chimney) in TESTS.into_iter().zip(detroit()) {
        let [gross, net] = ["gross_heat", "net_heat"].map(|heat| {
            printed(case, "fuel") * 1e3 / 24.0 * plant("stack/detroit-fuel", heat) / 1e6
        });
        let chimney = chimney * printed(case, "charge_rate") / 24.0 / 1e3;
        println!(
            "told {case}: {chimney:.1} million Btu an hour by the chimney or as printed, {gross:.1} gross and {net:.1} net by the meter, {:+.1} in 100",
            miss(gross, chimney)
        );
    }
    // The text of 2022 calls it the vacuum heater's. It is what this heater's own fuel gives as net heat.
    let told = printed("naphtha-charge-2022", "heat_input_told");
    println!("told naphtha-charge-2022: the text says {told} million Btu an hour");
}

/// One other setting.
type Change<'a> = dyn Fn(&mut Duty) + 'a;

type Numbers = BTreeMap<(String, String), f64>;

/// `role` is `came` for what the second calculation read in the day's file, `found` for what it worked out.
fn second(role: &str) -> Numbers {
    let rows = SECOND.lines().skip(1).map(|line| line.split('\t'));
    let rows = rows.map(|cells| cells.collect::<Vec<_>>());
    let rows = rows.filter(|cells| cells[0] == role);
    rows.map(|cells| {
        let value = cells[3].parse().unwrap();
        ((cells[1].to_owned(), cells[2].to_owned()), value)
    })
    .collect()
}

/// Judgment 5, for the day's first hour. The script itself reads all of them.
#[test]
fn a_second_calculation_finds_the_days_first_hour() {
    let text = state(&[0]).unwrap();
    let below = text.split_once(COLUMNS).unwrap().1.trim();
    let mut there = Numbers::new();
    for line in below.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        if let Ok(value) = cells[3].parse() {
            there.insert((cells[1].to_owned(), cells[2].to_owned()), value);
        }
    }
    for (name, value) in second("came") {
        let same = (there[&name] - value).abs() <= 1e-9 * value.abs();
        let again = "run naphtha_treater_reference.py --write on a new day";
        assert!(
            same,
            "{name:?} is {} and was {value}: {again}",
            there[&name]
        );
    }
    let found = second("found");
    assert!(found.len() > 100, "{}", found.len());
    let mut worst = [0.0_f64; 2];
    for ((place, quantity), second) in &found {
        let forl = there[&(place.clone(), quantity.clone())];
        let apart = (forl - second).abs();
        let kelvin = quantity.contains("temperature") || quantity == "closest_approach";
        // The file has moles to the micromole. What is there in traces only is as good as that.
        let trace = quantity.starts_with("amount.") && apart <= 2e-6;
        let gap = match (kelvin, trace) {
            (true, _) => apart,
            (_, true) => 0.0,
            _ => apart / forl.abs().max(f64::MIN_POSITIVE),
        };
        let kind = usize::from(!kelvin);
        worst[kind] = worst[kind].max(gap);
        println!("number {place} {quantity} - {forl:.9e} {second:.9e}");
        assert!(
            gap <= [CLOSE_K, CLOSE][kind],
            "{place} {quantity}: {forl} and {second}, {gap:.1e} apart"
        );
    }
    println!(
        "verdict second {} numbers, at most {:.1e} K ({CLOSE_K}) and {:.1e} of a number ({CLOSE:.0e})",
        found.len(),
        worst[0],
        worst[1]
    );
}

/// Taranto's fuel of 2005 for each tonne of the same service, J of net heat.
fn taranto() -> f64 {
    let of = |quantity: &str| plant("refinery/taranto-2005", quantity);
    let heat = |fuel: &str| plant("fuel/eu-defaults", fuel) * 1e9;
    let oil = of("naphtha_hydrotreater_fuel_oil") * heat("residual_fuel_oil_heat");
    let gas = of("naphtha_hydrotreater_fuel_gas") * heat("refinery_gas_heat");
    (oil + gas) / of("hydrotreated_naphtha_feed")
}

/// Its gross heat for a barrel of FORL's naphtha, thousand Btu, as if all of it had been Detroit's gas.
fn taranto_a_barrel() -> f64 {
    let vapor = GAS.record("H2O").unwrap().enthalpy(STANDARD_K).unwrap();
    let condensed = vapor - liquid_water().enthalpy(STANDARD_K).unwrap();
    let net = 1.0 - FUEL.hydrogen / 2.0 * condensed;
    taranto() / net * barrel_t() / BTU / 1e3
}

/// J that a bed gives to each kilogram of a feed of which this part by weight has a double bond where FORL's naphtha has none, by 1-pentene's heat.
fn double_bonds(run: &TreaterRun, share: f64) -> f64 {
    let (basis, whole) = usual();
    let kelvin = kaduna("charge_target") + 273.15;
    let at = LUMPS.iter().position(|one| one.atoms() == [5, 12]);
    let pentane = naphtha::vapor(&GAS, LUMPS[at.unwrap()]).unwrap();
    let hydrogen = GAS.record("H2").unwrap();
    let [before, more, behind] =
        [pentene(), hydrogen, pentane].map(|record| record.enthalpy(kelvin).unwrap());
    let all = |of: &[f64]| of.iter().sum::<f64>();
    let feed_mol = all(&run.charge_mol) - all(&run.round_mol) - run.dissolved_mol;
    let kg = 1e3 * tonnes(basis, &treater::feeds(whole)[0]);
    share * (before + more - behind) * feed_mol / kg
}

/// The network counts molecules by their formulas. So the unit spreads the isomers of each anew, where the dehexanizer had parted them.
#[test]
fn the_same_heat_is_a_little_colder_with_the_isomers_spread_anew() {
    let (basis, whole) = usual();
    let column = whole.front.dehexanizer.inner();
    let run = column.evaluate_with_report(&basis.layout, &whole.inlets("DEHEXANIZER"), &[]);
    let run = run.unwrap();
    let names: Vec<_> = run.names.iter().map(String::as_str).collect();
    let oils = Hydrocarbons::new(&names).unwrap();
    let parted = &run.settled.bottoms_mol_s;
    let last = run.settled.kelvin.len() - 1;
    let (kelvin, pascal) = (run.settled.kelvin[last], run.settled.pascal[last]);
    // As many molecules of each formula, in the shares that a straight-run naphtha has.
    let mut spread = vec![0.0; names.len()];
    for lump in LUMPS.iter().filter(|lump| lump.atoms()[0] >= 4) {
        let of = site::straight_run(*lump);
        let place = |name: &str| names.iter().position(|one| *one == name);
        let here: Vec<_> = of
            .iter()
            .filter_map(|(name, share)| Some((place(name)?, *share)))
            .collect();
        let all: f64 = here.iter().map(|(i, _)| parted[*i]).sum();
        let shares: f64 = here.iter().map(|(_, share)| share).sum();
        for (i, share) in here {
            spread[i] += all * share / shares;
        }
    }
    let mol: f64 = parted.iter().sum();
    assert!((spread.iter().sum::<f64>() / mol - 1.0).abs() < 1e-9);
    let joules = oils
        .phase(kelvin, pascal, parted, Side::Liquid)
        .unwrap()
        .j_mol;
    let colder = oils.with_heat(joules, pascal, &spread).unwrap().kelvin;
    let came = settled().came_k;
    println!(
        "told the dehexanizer's bottoms have {kelvin:.4} K, with their isomers spread anew {colder:.4} K, and the treater finds {came:.4} K"
    );
    assert!((colder - came).abs() < 0.01, "{colder} and {came}");
}

#[test]
fn what_else_the_settings_would_give() {
    let run = settled();
    let ours = each_tonne(run);
    println!(
        "told Taranto's fuel of 2005 {:.3} thousand Btu for a barrel, {:.5} Gcal net for a tonne",
        taranto_a_barrel(),
        taranto() / 4.1868e9
    );
    let changed = |change: &Change<'_>| {
        let mut duty = asked();
        change(&mut duty);
        with(duty).unwrap()
    };
    // Olefins of a coker's naphtha: 30 in 100 of a third of the feed. The far end of the exchanger stays as far apart.
    let (basis, whole) = usual();
    let bonds = double_bonds(run, 0.1);
    let kg = 1e3 * tonnes(basis, &treater::feeds(whole)[0]);
    let shorter = changed(&|duty| duty.inlet_k -= 1.0);
    let kelvin = bonds * kg / (run.charge_j - shorter.charge_j);
    println!(
        "told olefins give {:.1} kJ for a kilogram and warm the bed by {kelvin:.1} K",
        bonds / 1e3
    );
    let variants: [(&str, &Change<'_>); 6] = [
        ("hydrogen 50 m3", &|duty| duty.hydrogen_mol_kg *= 0.5),
        ("hydrogen 200 m3", &|duty| duty.hydrogen_mol_kg *= 2.0),
        ("reflux 0.10", &|duty| duty.reflux = 0.10),
        ("reflux 0.30", &|duty| duty.reflux = 0.30),
        ("Kaduna's own pressure", &|duty| {
            duty.bed_pa = kaduna("pressure") * treater::KG_CM2;
        }),
        ("a third of coker naphtha", &|duty| {
            duty.outlet_k += kelvin;
            duty.warmed_k = (duty.warmed_k + kelvin).min(duty.inlet_k);
        }),
    ];
    for (name, change) in variants {
        let other = each_tonne(&changed(change));
        let fired = fired_a_barrel(other);
        for i in 0..2 {
            println!(
                "told {name}, {}: {:.5} Gcal for a tonne, {:+.1} in 100, {:.3} thousand Btu fired for a barrel",
                HEATERS[i],
                other[i] / 4.1868e9,
                100.0 * (other[i] / ours[i] - 1.0),
                fired[i]
            );
        }
    }
}

/// Near 300 °C and 30 bar the charge is close to its critical point, and beyond the last temperature of the equation of state other records go on.
#[test]
fn heat_runs_on_without_a_jump() {
    let run = settled();
    let names: Vec<_> = run.names.iter().map(String::as_str).collect();
    let oils = Hydrocarbons::new(&names).unwrap();
    let both = run.charge_mol.iter().zip(&run.round_mol);
    let liquid: Vec<f64> = both.map(|(all, round)| all - round).collect();
    for (what, moles) in [("charge", &run.charge_mol), ("naphtha", &liquid)] {
        for pascal in [2.6e6, 3.0e6, 3.27e6] {
            let joules = (0..=80).map(|i| {
                let split = oils.split(540.0 + f64::from(i), pascal, moles);
                split.unwrap().j_mol
            });
            let joules: Vec<f64> = joules.collect();
            let steps: Vec<f64> = joules.windows(2).map(|two| two[1] - two[0]).collect();
            let least = steps.iter().copied().fold(f64::INFINITY, f64::min);
            let most = steps.iter().copied().fold(0.0, f64::max);
            println!(
                "told {what} at {pascal:.2e} Pa takes {least:.1} to {most:.1} J a mole for a kelvin"
            );
            assert!(least > 0.0);
        }
    }

    let at = |kelvin: f64| {
        let mut duty = asked();
        duty.inlet_k = kelvin;
        with(duty).unwrap().charge_j
    };
    let all: f64 = run.charge_mol.iter().sum();
    let [below, end, above] = [-0.5, 0.0, 0.5].map(|more| at(RANGE_K[1] + more));
    let [first, second] = [end - below, above - end].map(|joules| 2.0 * joules / all);
    println!(
        "told a mole of the charge takes {first:.2} J for a kelvin below {} K and {second:.2} above",
        RANGE_K[1]
    );
    assert!((second / first - 1.0).abs() < 0.05);
}

#[test]
fn what_cannot_be_is_refused() {
    let cases: [(&str, &Change<'_>, u16); 8] = [
        (
            "a bed colder than its feed",
            &|duty| duty.outlet_k = duty.warmed_k - 1.0,
            902,
        ),
        (
            "a bed that cools",
            &|duty| duty.outlet_k = duty.inlet_k - 1.0,
            902,
        ),
        (
            "a heater that cools",
            &|duty| duty.inlet_k = duty.warmed_k - 1.0,
            902,
        ),
        ("no hydrogen", &|duty| duty.hydrogen_mol_kg = 0.0, 902),
        (
            "an exchanger that crosses",
            &|duty| (duty.stripped_k, duty.vapor) = (450.0, 0.5),
            106,
        ),
        (
            "bottoms colder than the feed",
            &|duty| duty.stripped_k = 520.0,
            106,
        ),
        (
            "a stripper that boils nothing",
            &|duty| (duty.stripped_k, duty.reflux) = (480.0, 1e-3),
            106,
        ),
        (
            "a drum in which the naphtha boils",
            &|duty| (duty.feed_k, duty.bed_pa) = (400.0, 1.2e5),
            106,
        ),
    ];
    let mut wrong = Vec::new();
    for (name, change, code) in cases {
        let mut duty = asked();
        change(&mut duty);
        let error = with(duty).err();
        println!("told {name}: {error:?}");
        if error.and_then(|error| error.refusal_code()) != Some(code) {
            wrong.push(name);
        }
    }
    assert_eq!(wrong, [""; 0]);

    // A header with less hydrogen than the drum takes.
    let (basis, whole) = usual();
    let kernel = treater::kernel(basis, asked()).unwrap();
    let [naphtha, _] = treater::feeds(whole);
    let little = basis.molecules([(H2, 1.0)]);
    let little = basis.stream(little, 311.0, 1e5, CaloricPhase::Vapor);
    let error = kernel.evaluate_with_report(&basis.layout, &[naphtha, little], &[]);
    let error = error.err().unwrap();
    println!("told little hydrogen: {error:?}");
    assert_eq!(error.refusal_code(), Some(106));
}
