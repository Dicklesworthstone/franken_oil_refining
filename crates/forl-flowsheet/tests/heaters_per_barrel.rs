//! What a refinery's heaters burn for each barrel, held against stack tests in Detroit (RC-33.66). **Both forecasts fail.**
//!
//! - The crude unit: what FORL's crude tower and vacuum tower ask of their heaters behind the preheat train, for each barrel of Leona crude.
//! - The reformer: what its four heaters give behind an exchanger that brings the feed within 80 K of the last bed's outlet.
//!
//! Each heat is taken times the barrels of a test, and burned with the oxygen and the stack temperature that the same test prints. The rule was stamped by
//! two outside authorities at 00:38:57 UTC on 2026-12-25 and the forecast at 00:41:47, before a heat input of a judged test was opened (00:42:29). The
//! reformer's pair of August 2020 was known before and judges nothing.
//!
//! Lines that begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_heaters.sh`.

#[path = "../../forl-unitops/tests/crude_heater/mod.rs"]
mod crude_heater;
#[allow(dead_code)]
#[path = "../examples/crude_state.rs"]
mod crude_state;
#[allow(dead_code)]
#[path = "../../forl-unitops/tests/fires/mod.rs"]
mod fires;

use crude_state::refinery::BOILED_K;
use crude_state::site::refinery::{joints::COOLED_K, plant};
use crude_state::site::{self, crude};
use crude_state::{COLUMNS, state};
use forl_flowsheet::heaters::{
    AIR_K, APPROACH_K, CHARGE_STACK, CRUDE_STACK, FUEL, Fired, HeaterError, INTERHEATERS_STACK,
    Stack, WALLS, exchange, exchange_boiling, fire,
};
use forl_flowsheet::network::FlowEnthalpyPort;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::{GasData, GasError};
use forl_flowsheet::train::Carrier;
use forl_thermo_bridge::naphtha::{LUMPS, Lump, NaphthaGas};
use forl_unitops::heater::flue::{FlueError, FlueGas, Fuel};
use plant::plant;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/heaters_reference.tsv");
const PURE: &str = include_str!("../../../tests/fixtures/plant/naphtha_hydrocarbons.tsv");
const HOURS: usize = 24;
/// The rule's limits, in 100.
const ALLOWED: f64 = 15.0;
const BTU: f64 = 1_055.055_852_62;
const BARREL_M3: f64 = 0.158_987_294_928;
/// Water at 60 °F, kg/m³, as the rule has it.
const WATER: f64 = 999.016;
/// Oxygen in dry air, in 100, as EPA's method 19 has it.
const METHOD_19: f64 = 20.9;
/// The six tests of the crude unit's stack, and what was foretold and stamped, million Btu an hour.
const CRUDE: [(&str, f64); 6] = [
    ("crude-2017-08", 525.2),
    ("crude-2018-06", 505.5),
    ("crude-2019-01", 451.5),
    ("crude-2019-06", 522.9),
    ("crude-2019-08", 522.3),
    ("crude-2019-10", 507.0),
];
/// What the crude tower's heater and the vacuum tower's gave in the mean hour when this was stamped, J. The crude was not washed then. Since BD-112.1 a
/// desalter takes heat away and leaves water in the crude, so both give more. The forecast stays as it was, and `Given::washed` has today's heat.
const WHEN_STAMPED: [f64; 2] = [2.527_451_29e11, 6.718_202_06e10];
/// The years in which both of the reformer's stacks were tested, and what was foretold for each. The last one was known and is only told.
const REFORMER: [(&str, [f64; 2]); 3] = [
    ("2015", [45.65, 100.20]),
    ("2018", [54.85, 112.32]),
    ("2020", [50.03, 103.59]),
];

/// The calculation without FORL, by `place/quantity`.
static SECOND: LazyLock<BTreeMap<String, f64>> = LazyLock::new(|| {
    let rows = REFERENCE.lines().skip(1).map(|line| {
        let cells: Vec<_> = line.split('\t').collect();
        let value = cells[2].parse().unwrap();
        (format!("{}/{}", cells[0], cells[1]), value)
    });
    rows.collect()
});
static GAS: LazyLock<GasData> = LazyLock::new(|| GasData::gri30().unwrap());

fn kelvin(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) / 1.8 + 273.15
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn rms(misses: &[f64]) -> f64 {
    let squares: Vec<_> = misses.iter().map(|m| m * m).collect();
    mean(&squares).sqrt()
}

fn miss(found: f64, real: f64) -> f64 {
    100.0 * (found / real - 1.0)
}

/// A whole day of FORL's refinery from crude, as its file says it.
struct Day {
    /// Each hour's value of the places that burn, or that the exchanger joins.
    rows: BTreeMap<(String, String), Vec<f64>>,
    /// Atoms of carbon and hydrogen of each component.
    atoms: BTreeMap<String, [u32; 2]>,
    /// kg/m³ at 60 °F.
    density: BTreeMap<String, f64>,
}

static DAY: LazyLock<Day> = LazyLock::new(|| {
    let hours: Vec<_> = (0..HOURS).collect();
    let text = state(&hours).unwrap();
    let (header, below) = text.split_once(COLUMNS).unwrap();
    let mut day = Day {
        rows: BTreeMap::new(),
        atoms: BTreeMap::new(),
        density: BTreeMap::new(),
    };
    for line in header.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        if cells[0] == "# component" {
            let of = |atom: &str| {
                let held = cells[2].split(' ').find_map(|a| a.strip_prefix(atom));
                held.map_or(0, |n| n.parse().unwrap())
            };
            day.atoms.insert(cells[1].into(), [of("C:"), of("H:")]);
        } else if cells[0] == "# oil" && !cells[2].is_empty() {
            day.density
                .insert(cells[1].into(), cells[2].parse().unwrap());
        }
    }
    for line in below.trim().lines() {
        let [_, place, quantity, value, ..] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("a row: {line}")
        };
        let units = ["REFORMER", "REFSEP", "COKER", "HYDROTREATER"];
        let streams = ["DEHEXANIZER.0", "NAPHTHA.0", "VACUUM.4", "DIESELS.0"];
        let fire = place.ends_with("/heater") || place == "TOWER/steam-coil";
        let wanted = fire || units.contains(&place);
        if (wanted || streams.contains(&place) || place.starts_with("REF")) && !value.is_empty() {
            let key = (place.to_owned(), quantity.to_owned());
            day.rows
                .entry(key)
                .or_default()
                .push(value.parse().unwrap());
        }
    }
    day
});

impl Day {
    fn hourly(&self, place: &str, quantity: &str) -> &[f64] {
        let found = &self.rows[&(place.to_owned(), quantity.to_owned())];
        assert_eq!(found.len(), HOURS, "{place} {quantity}");
        found
    }

    fn mean(&self, place: &str, quantity: &str) -> f64 {
        mean(self.hourly(place, quantity))
    }

    /// The mean hour's moles of each component in a stream, or kg of each oil.
    fn parts(&self, stream: &str, of: &str) -> Vec<(&str, f64)> {
        let rows = self.rows.keys().filter(|(place, _)| place == stream);
        rows.filter_map(|(_, quantity)| {
            let name = quantity.strip_prefix(of)?;
            Some((name, self.mean(stream, quantity)))
        })
        .collect()
    }

    fn lump(&self, name: &str) -> Lump {
        let [carbon, hydrogen] = self.atoms[name];
        let c = u8::try_from(carbon).unwrap();
        match i64::from(hydrogen) - 2 * i64::from(carbon) {
            2 if c == 0 => Lump::Hydrogen,
            2 => Lump::Paraffin(c),
            0 => Lump::Naphthene(c),
            -6 => Lump::Aromatic(c),
            _ => panic!("no lump: {name}"),
        }
    }

    /// Barrels an hour of the naphtha that the reformer gets, without its recycle gas. A lump is as dense as the mean of the pure substances of its family
    /// and carbon number.
    fn naphtha(&self) -> f64 {
        let mut pure: BTreeMap<(char, u32), Vec<f64>> = BTreeMap::new();
        for line in PURE.lines().skip(1) {
            let cells: Vec<_> = line.split('\t').collect();
            let family = cells[0].chars().next().unwrap();
            let more = match family {
                'p' => -2.016,
                'n' => 0.0,
                _ => 6.048,
            };
            let kg_kmol: f64 = cells[5].parse().unwrap();
            let carbon = ((kg_kmol + more) / 14.027).round() as u32;
            let gravity = cells[4].parse().unwrap();
            pure.entry((family, carbon)).or_default().push(gravity);
        }
        let oils = self.parts("DEHEXANIZER.0", "amount.").into_iter();
        let volume = oils.filter(|&(name, mol)| mol > 0.0 && self.atoms[name][0] >= 5);
        let volume = volume.map(|(name, mol)| {
            let [carbon, hydrogen] = self.atoms[name];
            let family = match self.lump(name) {
                Lump::Paraffin(_) => 'p',
                Lump::Naphthene(_) => 'n',
                _ => 'a',
            };
            let kg = mol * (f64::from(carbon) * 12.011 + f64::from(hydrogen) * 1.008) / 1e3;
            kg / (mean(&pure[&(family, carbon)]) * WATER)
        });
        volume.sum::<f64>() / BARREL_M3
    }

    /// J in the mean hour's gas of the reformer's feed, which has boiled.
    fn gas_j(&self, kelvin: f64) -> f64 {
        let each = NaphthaGas::new(&GAS).unwrap().enthalpies(kelvin).unwrap();
        let feed = self.parts("NAPHTHA.0", "amount.").into_iter();
        let feed = feed.filter(|&(_, mol)| mol > 0.0);
        feed.map(|(name, mol)| {
            let lump = self.lump(name);
            mol * each[LUMPS.iter().position(|l| *l == lump).unwrap()]
        })
        .sum()
    }
}

/// What FORL's tubes take for each barrel, J.
struct Given {
    /// Both as they were stamped.
    crude: f64,
    vacuum: f64,
    /// Both together, behind the desalter.
    washed: f64,
    charge: f64,
    /// The first heater behind an exchanger that comes within 48 K, as Litvínov's plates were made for.
    charge_48: f64,
    inter: f64,
    barrels: [f64; 2],
}

static GIVEN: LazyLock<Given> = LazyLock::new(|| {
    let kg_h = site::crudes::kg_h();
    let crude = kg_h / (plant("crude/leona", "specific_gravity") * WATER) / BARREL_M3;
    let naphtha = DAY.naphtha();
    let heat = |place: &str| DAY.mean(place, "heat");
    let charge = heat("REFORMER/heater.1");
    let hot = DAY.mean("REFORMER/exchanger", "outlet_in_temperature");
    let closer = hot - plant("reformer-exchanger/litvinov", "approach");
    let spared = DAY.gas_j(closer) - DAY.gas_j(hot - APPROACH_K);
    let inter = [2, 3, 4].map(|i| heat(&format!("REFORMER/heater.{i}")));
    Given {
        crude: WHEN_STAMPED[0] / crude,
        vacuum: WHEN_STAMPED[1] / crude,
        washed: (heat("TOWER/heater") + heat("VACUUM/heater")) / crude,
        charge: charge / naphtha,
        charge_48: (charge - spared) / naphtha,
        inter: inter.iter().sum::<f64>() / naphtha,
        barrels: [crude, naphtha],
    }
});

/// What a report prints of one test.
#[derive(Clone, Copy, Debug)]
struct Test {
    barrels_h: f64,
    stack: Stack,
    /// J/h.
    heat: f64,
}

fn printed(case: &str, quantity: &str) -> f64 {
    plant(&format!("stack/{case}"), quantity)
}

/// A test's printed averages. The interheaters' of 2015 has three runs and none.
fn averages(case: &str, quantity: &str) -> f64 {
    if case == "inter-2015" {
        return mean(&[1, 2, 3].map(|run| printed(case, &format!("{quantity}_{run}"))));
    }
    printed(case, quantity)
}

impl Test {
    fn of(case: &str) -> Self {
        // The two reports of June 2018 print no temperature. The same stack's other two tests stand in.
        let stack_f = match case.strip_suffix("-2018") {
            Some(heater) => {
                let of = |year: &str| averages(&format!("{heater}-{year}"), "stack_temperature");
                mean(&["2015", "2020"].map(of))
            }
            None => averages(case, "stack_temperature"),
        };
        Self {
            barrels_h: averages(case, "charge_rate") / 24.0,
            stack: Stack {
                oxygen: averages(case, "oxygen") / 100.0,
                kelvin: kelvin(stack_f),
            },
            heat: averages(case, "heat_input") * 1e6 * BTU,
        }
    }

    fn fired(&self, given: f64, walls: f64, air_k: f64) -> Fired {
        let given = given * self.barrels_h;
        fire(&GAS, &FUEL, self.stack, walls, air_k, given).unwrap()
    }

    /// Gross heat that FORL's heat for each barrel asks for here, J/h, as the rule has it.
    fn foretold(&self, given: f64) -> f64 {
        self.fired(given, WALLS, AIR_K).gross_j
    }
}

fn mmbtu(joule: f64) -> f64 {
    joule / BTU / 1e6
}

/// Is this the heat that was stamped, in million Btu an hour? The forecast was calculated without FORL and took the heat of the light gases and of the flue
/// gas from NASA's records, where FORL has GRI-Mech 3.0's. The rule allows two such calculations a tenth of a percent.
fn stamped_too(found: f64, stamped: f64) -> bool {
    miss(mmbtu(found), stamped).abs() < 0.1
}

fn thousand_btu(joule: f64) -> f64 {
    joule / BTU / 1e3
}

fn crude_unit() -> f64 {
    GIVEN.crude + GIVEN.vacuum
}

/// Both of the reformer's stacks in one year.
fn pair(year: &str) -> [Test; 2] {
    ["charge", "inter"].map(|heater| Test::of(&format!("{heater}-{year}")))
}

/// Tosco's crude heater in 1981, mean of its two days, J of gross heat a barrel. No vacuum heater is in it.
fn tosco() -> f64 {
    let days = crude_heater::DAYS.map(|number| {
        let day = crude_heater::Day::new(number, false);
        let rows: BTreeMap<_, _> = day.rows(&GAS).unwrap().into_iter().collect();
        let gravity = 141.5 / (131.5 + day.of("crude_api"));
        let kg = gravity * forl_unitops::crude::cuts::WATER_KG_M3 * BARREL_M3;
        rows["measured"] / (rows["crude"] / kg)
    });
    mean(&days)
}

fn trecate(quantity: &str) -> f64 {
    plant("refinery/trecate-heaters", quantity)
}

/// J in what the refinery of Trecate declares for each tonne of crude, for both crude units and the vacuum unit.
fn trecate_crude() -> f64 {
    // The table prints two of the three with one dot. In GWh they are numbers with three decimals.
    let kwh = [
        1e6 * trecate("crude_2_yearly"),
        1e3 * trecate("crude_3_yearly"),
        1e6 * trecate("vacuum_yearly"),
    ];
    let tonnes = kwh[0] / trecate("crude_2_per_tonne") + kwh[1] / trecate("crude_3_per_tonne");
    kwh.iter().sum::<f64>() / tonnes * 3.6e6
}

/// kg in a barrel of FORL's naphtha.
fn naphtha_kg() -> f64 {
    3_600.0 * DAY.mean("DEHEXANIZER.0", "mass_flow") / GIVEN.barrels[1]
}

/// Judgments 1 and 3.
#[test]
fn the_crude_unit_burns_far_more_for_each_barrel_than_detroits() {
    let kg = plant("crude/leona", "specific_gravity") * WATER * BARREL_M3;
    let (copy, declared) = (tosco(), trecate_crude() * kg / 1e3);
    let mut misses = [const { Vec::new() }; 3];
    let mut washed = Vec::new();
    for (case, stamped) in CRUDE {
        let test = Test::of(case);
        let found = test.foretold(crude_unit());
        let now = test.foretold(GIVEN.washed);
        washed.push(miss(now, test.heat));
        println!(
            "number {case}:heat now {:.1} foretold {:.1} printed {:.0} million Btu an hour, miss {:+.1}",
            mmbtu(now),
            mmbtu(found),
            mmbtu(test.heat),
            miss(found, test.heat)
        );
        assert!(stamped_too(found, stamped), "{case}: {found}");
        for (all, fired) in misses
            .iter_mut()
            .zip([found / test.barrels_h, copy, declared])
        {
            all.push(miss(fired * test.barrels_h, test.heat));
        }
    }
    let [ours, tosco, trecate] = misses.map(|all| rms(&all));
    println!("verdict crude-unit miss {ours:.1} allowed {ALLOWED}");
    let washed = rms(&washed);
    println!(
        "number washed:crude-unit {:.1} thousand Btu burned a barrel where {:.1} were foretold, and it would miss by {washed:.1}",
        thousand_btu(Test::of(CRUDE[1].0).foretold(GIVEN.washed) / Test::of(CRUDE[1].0).barrels_h),
        thousand_btu(Test::of(CRUDE[1].0).foretold(crude_unit()) / Test::of(CRUDE[1].0).barrels_h)
    );
    println!("verdict crude-unit-rivals forl {ours:.1} tosco {tosco:.1} trecate {trecate:.1}");
    println!(
        "number rivals:crude tosco {:.1} trecate {:.1} thousand Btu fired a barrel",
        thousand_btu(copy),
        thousand_btu(declared)
    );
    assert!(ours > 6.0 * ALLOWED && ours > tosco && trecate > ours);
    // Washing the crude costs heat, and takes FORL no nearer to Detroit.
    assert!(washed > ours, "{washed} {ours}");
}

/// Judgments 2 and 3.
#[test]
fn the_reformer_burns_too_little_and_another_refinery_s_number_does_better() {
    let given = [GIVEN.charge, GIVEN.inter];
    let mut misses = [const { Vec::new() }; 3];
    let declared = ["reformer_per_tonne", "cyclic_reformer_per_tonne"]
        .map(|quantity| trecate(quantity) * 3.6e3 * naphtha_kg());
    for (year, stamped) in REFORMER {
        let tests = pair(year);
        let found = [0, 1].map(|i| tests[i].foretold(given[i]));
        let real: f64 = tests.iter().map(|t| t.heat).sum();
        let missed = miss(found.iter().sum(), real);
        println!(
            "number reformer-{year}:heat foretold {:.2} and {:.2} printed {:.1} and {:.1} million Btu an hour, miss {missed:+.1}, each {:+.1} {:+.1}",
            mmbtu(found[0]),
            mmbtu(found[1]),
            mmbtu(tests[0].heat),
            mmbtu(tests[1].heat),
            miss(found[0], tests[0].heat),
            miss(found[1], tests[1].heat)
        );
        for (found, stamped) in found.into_iter().zip(stamped) {
            assert!(stamped_too(found, stamped), "{year}: {found}");
        }
        // Known before the forecast.
        if year == "2020" {
            continue;
        }
        misses[0].push(missed);
        let barrels = mean(&tests.map(|t| t.barrels_h));
        for (all, fired) in misses[1..].iter_mut().zip(declared) {
            all.push(miss(fired * barrels, real));
        }
    }
    let [ours, semi, cyclic] = misses.map(|all| rms(&all));
    println!("verdict reformer miss {ours:.1} allowed {ALLOWED}");
    println!("verdict reformer-rivals forl {ours:.1} semi {semi:.1} cyclic {cyclic:.1}");
    println!(
        "number rivals:reformer semi {:.1} cyclic {:.1} thousand Btu fired a barrel",
        thousand_btu(declared[0]),
        thousand_btu(declared[1])
    );
    assert!(ours > 1.9 * ALLOWED && semi < ALLOWED && cyclic < semi);
}

/// Told, not judged. No choice that the rule left open closes either gap.
#[test]
fn no_choice_that_the_rule_left_open_closes_the_gaps() {
    println!(
        "number tubes:heat crude {:.1} vacuum {:.1} charge {:.1} inter {:.1} thousand Btu a barrel",
        thousand_btu(GIVEN.crude),
        thousand_btu(GIVEN.vacuum),
        thousand_btu(GIVEN.charge),
        thousand_btu(GIVEN.inter)
    );
    let crude: Vec<_> = CRUDE.map(|(case, _)| (case, Test::of(case))).into();
    let judged = ["2015", "2018"].map(pair);
    // One heat for each barrel of the crude unit and two of the reformer's, with these walls and this air.
    let with = |given: [f64; 3], walls: f64, air_k: f64| {
        let unit = crude.iter().map(|(_, test)| {
            let found = test.fired(given[0], walls, air_k).gross_j;
            miss(found, test.heat)
        });
        let pairs = judged.iter().map(|tests| {
            let found = [0, 1].map(|i| tests[i].fired(given[i + 1], walls, air_k).gross_j);
            miss(found.iter().sum(), tests[0].heat + tests[1].heat)
        });
        [
            rms(&unit.collect::<Vec<_>>()),
            rms(&pairs.collect::<Vec<_>>()),
        ]
    };
    let ruled = [crude_unit(), GIVEN.charge, GIVEN.inter];
    let own = {
        let (cuts, tower) = (crude::crude(crude::CUT_K), crude::tower(crude::stripping()));
        let found = tower.fractionate(&cuts).unwrap();
        let cold = plant("crude-column/radu", "furnace_inlet_temperature") + 273.15;
        let taken = found.feed_j_h - Carrier::oil(&cuts.kg_h, &cuts.gravity).joule_h(cold);
        let barrels = plant("crude-column/radu", "crude_volume") / BARREL_M3;
        // The refinery of Radu and others is not said to have a second heater here, so Leona's vacuum heater stands in.
        taken / barrels + GIVEN.vacuum
    };
    let told = [
        ("as_the_rule_says", with(ruled, WALLS, AIR_K)),
        ("walls_that_lose_nothing", with(ruled, 0.0, AIR_K)),
        ("walls_that_lose_4", with(ruled, 0.04, AIR_K)),
        ("air_at_freezing", with(ruled, WALLS, 273.15)),
        (
            "approach_of_48_K",
            with([ruled[0], GIVEN.charge_48, ruled[2]], WALLS, AIR_K),
        ),
        (
            "crude_heater_alone",
            with([GIVEN.crude, ruled[1], ruled[2]], WALLS, AIR_K),
        ),
        (
            "first_crude_tower",
            with([own, ruled[1], ruled[2]], WALLS, AIR_K),
        ),
    ];
    for (choice, [unit, reformer]) in told {
        println!("number {choice}:misses crude unit {unit:.1} reformer {reformer:.1}");
        assert!(unit > 2.0 * ALLOWED && reformer > ALLOWED, "{choice}");
    }

    // Read as net heat: what the fuel gives when the water of its flue gas stays vapor.
    let net = 1.0 - FUEL.hydrogen / 2.0 * fires::condensing();
    let read: Vec<_> = crude
        .iter()
        .map(|(_, test)| miss(net * test.foretold(crude_unit()), test.heat))
        .collect();
    println!("number read_as_net:misses crude unit {:.1}", rms(&read));
    assert!(rms(&read) > 4.0 * ALLOWED);

    // The heat that a stack's own flow and oxygen ask for, by the fuel factor of the same table.
    let mut flows = Vec::new();
    for &(case, test) in &crude {
        let left = 1.0 - test.stack.oxygen * 100.0 / METHOD_19;
        let asked = printed(case, "dry_flow") * 60.0 / printed(case, "flue_gas_factor") * left;
        let printed = mmbtu(test.heat);
        println!(
            "number {case}:flow asks for {asked:.1} million Btu an hour, {:+.1} beside the printed heat",
            miss(asked, printed)
        );
        // One test contradicts itself, and the others do not.
        assert_eq!(miss(asked, printed) > 20.0, case == "crude-2017-08");
        flows.push(miss(mmbtu(test.foretold(crude_unit())), asked));
    }
    println!(
        "number by_the_stacks_flow:misses crude unit {:.1}",
        rms(&flows)
    );
    assert!(rms(&flows) > 4.0 * ALLOWED);
    let rest: Vec<_> = crude[1..]
        .iter()
        .map(|(_, test)| miss(test.foretold(crude_unit()), test.heat))
        .collect();
    println!(
        "number without_august_2017:misses crude unit {:.1}",
        rms(&rest)
    );
    assert!(rms(&rest) > 4.0 * ALLOWED);

    // What the printed heats leave for the reformer's tubes.
    for (year, _) in REFORMER {
        let tubes = pair(year).map(|test| {
            let left = 1.0 / test.fired(1.0, WALLS, AIR_K).gross_j * test.barrels_h;
            thousand_btu(test.heat * left / test.barrels_h)
        });
        println!(
            "number reformer-{year}:tubes charge {:.1} inter {:.1} thousand Btu a barrel by the printed heat",
            tubes[0], tubes[1]
        );
        assert!(tubes[0] > 2.0 * thousand_btu(GIVEN.charge));
    }

    // Does a heater's heat follow its charge? In 2015 the interheaters' did, run by run.
    let run =
        |quantity: &str| [1, 3].map(|run| printed("inter-2015", &format!("{quantity}_{run}")));
    let ([few, many], [less, more]) = (run("charge_rate"), run("heat_input"));
    println!(
        "number inter-2015:follows charge {:+.1} heat {:+.1} in 100 from the first run to the third",
        miss(many, few),
        miss(more, less)
    );
    assert!((miss(more, less) - miss(many, few)).abs() < 2.0);
}

/// Told, not judged: the coker's and the hydrotreater's heat. Their feeds come cold in FORL, and no exchanger spares their heaters anything.
#[test]
fn the_coker_and_the_hydrotreater_stand_beside_their_heaters_and_are_not_judged() {
    let oil = |stream: &str| -> f64 {
        let parts = DAY.parts(stream, "oil_mass.").into_iter();
        let parts = parts.filter(|part| part.1 > 0.0);
        parts.map(|(name, kg)| kg / DAY.density[name]).sum::<f64>() / BARREL_M3
    };
    for (unit, stream, case) in [
        ("COKER", "VACUUM.4", "coker-2020"),
        ("HYDROTREATER", "DIESELS.0", "gas-oil-2020"),
    ] {
        let of = |quantity: &str| {
            mean(&[1, 2, 3, 4].map(|run| printed(case, &format!("{quantity}_{run}"))))
        };
        let test = Test {
            barrels_h: printed(case, "charge_rate") / 24.0,
            stack: Stack {
                oxygen: of("oxygen") / 100.0,
                kelvin: kelvin(of("stack_temperature")),
            },
            heat: printed(case, "heat_input") * 1e6 * BTU,
        };
        let taken = DAY.mean(unit, "heat") / oil(stream);
        println!(
            "number {case}:beside {unit} takes {:.1} thousand Btu a barrel and would burn {:.1}, printed {:.1}",
            thousand_btu(taken),
            thousand_btu(test.foretold(taken) / test.barrels_h),
            thousand_btu(test.heat / test.barrels_h)
        );
    }
}

/// Judgment 4: the calculation without FORL gives every heat fired within a tenth of a percent, and each number of the exchanger.
#[test]
fn the_second_calculation_gives_every_heat_within_a_tenth_of_a_percent() {
    let mut ours: BTreeMap<String, f64> = BTreeMap::new();
    let mut add = |name: &str, value: f64| {
        assert!(ours.insert(name.to_owned(), value).is_none(), "{name}");
    };
    for (case, _) in CRUDE {
        add(
            &format!("{case}/fired"),
            Test::of(case).foretold(GIVEN.washed),
        );
    }
    for (year, _) in REFORMER {
        for (i, given) in [GIVEN.charge, GIVEN.inter].into_iter().enumerate() {
            let heater = ["charge", "inter"][i];
            add(
                &format!("{heater}-{year}/fired"),
                pair(year)[i].foretold(given),
            );
        }
        let closer = pair(year)[0].foretold(GIVEN.charge_48);
        add(&format!("charge-{year}/fired_at_48_K"), closer);
    }
    add("rivals/tosco", tosco());
    add("rivals/trecate_crude", trecate_crude());
    for (name, quantity) in [
        ("semi", "reformer_per_tonne"),
        ("cyclic", "cyclic_reformer_per_tonne"),
    ] {
        add(
            &format!("rivals/{name}"),
            trecate(quantity) * 3.6e3 * naphtha_kg(),
        );
    }
    add("day/crude_barrels", GIVEN.barrels[0]);
    add("day/naphtha_barrels", GIVEN.barrels[1]);
    add("day/naphtha_kg", naphtha_kg());
    let closer = GIVEN.charge_48 * GIVEN.barrels[1];
    add("REFORMER/exchanger/heater_at_48_K", closer);
    // On Detroit's gas, as in the stamped forecast. The refinery itself burns its own gas since RC-33.70: `tests/own_gas.rs`.
    for (place, stack) in [
        ("TOWER/heater", CRUDE_STACK),
        ("VACUUM/heater", CRUDE_STACK),
        ("REFORMER/heater.1", CHARGE_STACK),
        ("REFORMER/heater.2", INTERHEATERS_STACK),
        ("REFORMER/heater.3", INTERHEATERS_STACK),
        ("REFORMER/heater.4", INTERHEATERS_STACK),
    ] {
        let fired = fire(&GAS, &FUEL, stack, WALLS, AIR_K, DAY.mean(place, "heat")).unwrap();
        for (quantity, value) in [
            ("heat", fired.given_j),
            ("gross_heat", fired.gross_j),
            ("stack_loss", fired.stack_j),
            ("air", fired.flue.air),
            ("flue_gas.CO2", fired.flue.carbon_dioxide),
        ] {
            add(&format!("{place}/{quantity}"), value);
        }
    }
    for quantity in [
        "heat_passed",
        "feed_in_temperature",
        "outlet_out_temperature",
    ] {
        let place = "REFORMER/exchanger";
        add(&format!("{place}/{quantity}"), DAY.mean(place, quantity));
    }

    // What a mole of the fuel holds.
    let [carbon, ..] = fires::sample([6.0, 14.0, 0.0, 0.0]);
    add("fuel/gross_heat", carbon / FUEL.carbon);
    assert!(ours.keys().eq(SECOND.keys()), "{:?}", SECOND.keys());
    let gap = |name: &&String| 100.0 * (ours[*name] / SECOND[*name] - 1.0).abs();
    let worst = ours
        .keys()
        .max_by(|a, b| gap(a).total_cmp(&gap(b)))
        .unwrap();
    println!(
        "verdict second-calculation gap {:.4} in 100 at {worst} numbers {} allowed 0.1",
        gap(&worst),
        ours.len()
    );
    assert!(gap(&worst) < 0.1, "{worst}");
}

/// Judgment 5, hour by hour: what the exchanger takes from the outlet stands in the feed to the joule, and a fire's heat goes to the tubes, the stack and
/// the walls. Both layers of the file say the same.
#[test]
fn the_books_of_the_exchanger_and_the_fires_close_every_hour() {
    let of = |place: &str, quantity: &str, hour: usize| DAY.hourly(place, quantity)[hour];
    let heaters = [1, 2, 3, 4].map(|i| format!("REFORMER/heater.{i}"));
    let mut largest = 0.0_f64;
    for hour in 0..HOURS {
        let passed = of("REFORMER/exchanger", "heat_passed", hour);
        assert!(passed > 0.0 && passed.fract() == 0.0);
        // The drum's coolers find that much less in the outlet.
        let cooled = of("REFSEP/cooler", "heat", hour);
        assert_eq!(cooled - passed, of("REFSEP", "heat", hour));
        assert!(cooled < 0.0, "a cooler that warms");
        // The four heaters and the exchanger give all that the reactors take. A bed's outlet is priced from flows that are not whole micromoles.
        let given: f64 = heaters.iter().map(|h| of(h, "heat", hour)).sum();
        let gap = (given + passed) / of("REFORMER", "heat", hour) - 1.0;
        assert!(gap.abs() < 1e-9, "{gap:e}");
        let at = |quantity: &str| of("REFORMER/exchanger", quantity, hour);
        assert_eq!(
            at("outlet_in_temperature") - at("feed_out_temperature"),
            APPROACH_K
        );
        assert!(at("closest_approach") <= APPROACH_K && at("closest_approach") > 0.0);
        assert!(at("outlet_out_temperature") > at("feed_in_temperature"));

        for place in heaters
            .iter()
            .map(String::as_str)
            .chain(["TOWER/heater", "VACUUM/heater"])
        {
            let at = |quantity: &str| of(place, quantity, hour);
            // The crude's heater warms steam as well (RC-33.89).
            let steam = match place {
                "TOWER/heater" => of("TOWER/steam-coil", "heat_passed", hour),
                _ => 0.0,
            };
            let spent = at("heat") + steam + at("stack_loss") + at("wall_loss");
            largest = largest.max((spent / at("gross_heat") - 1.0).abs());
        }
    }
    println!("verdict books gap {largest:.1e} allowed 1e-9 hours {HOURS}");
    assert!(largest < 1e-9);
    println!(
        "number exchanger:first feed from {:.1} to {:.1} K, outlet from {:.1} to {:.1} K, closest {:.1} K, {:.1} GJ an hour",
        of("REFORMER/exchanger", "feed_in_temperature", 0),
        of("REFORMER/exchanger", "feed_out_temperature", 0),
        of("REFORMER/exchanger", "outlet_in_temperature", 0),
        of("REFORMER/exchanger", "outlet_out_temperature", 0),
        of("REFORMER/exchanger", "closest_approach", 0),
        of("REFORMER/exchanger", "heat_passed", 0) / 1e9
    );
}

/// The library's stacks are the means of the tests, its fuel is the laboratory's, and its approach is Reichstett's.
#[test]
fn the_library_takes_its_numbers_from_the_reports() {
    let same = |a: f64, b: f64| assert!((a / b - 1.0).abs() < 1e-12, "{a} {b}");
    let stacks: Vec<_> = CRUDE.map(|(case, _)| Test::of(case).stack).into();
    same(
        CRUDE_STACK.oxygen,
        mean(&stacks.iter().map(|s| s.oxygen).collect::<Vec<_>>()),
    );
    same(
        CRUDE_STACK.kelvin,
        mean(&stacks.iter().map(|s| s.kelvin).collect::<Vec<_>>()),
    );
    for (i, stack) in [CHARGE_STACK, INTERHEATERS_STACK].into_iter().enumerate() {
        let tests = REFORMER.map(|(year, _)| pair(year)[i].stack);
        same(stack.oxygen, mean(&tests.map(|s| s.oxygen)));
        same(stack.kelvin, mean(&tests.map(|s| s.kelvin)));
    }
    assert_eq!(
        APPROACH_K,
        plant("reformer-exchanger/reichstett", "approach")
    );

    // The laboratory's gas, whose heaviest part counts as hexane. Its atoms stand to one another as in the library.
    let [carbon, hydrogen, oxygen, nitrogen] = fires::sample([6.0, 14.0, 0.0, 0.0]);
    same(FUEL.hydrogen / FUEL.carbon, hydrogen / carbon);
    same(FUEL.oxygen / FUEL.carbon, oxygen / carbon);
    same(FUEL.nitrogen / FUEL.carbon, nitrogen / carbon);
    // And its heat is the second calculation's.
    assert_eq!(FUEL.sulfur, 0.0);
    assert!((SECOND["fuel/gross_heat"] * FUEL.carbon / carbon - 1.0).abs() < 1e-6);
}

/// Edge cases of the fire: no heat, no walls, a stack colder than the air, and twice the feed.
#[test]
fn a_fire_burns_in_proportion_and_refuses_what_cannot_be() {
    let burn = |stack: Stack, walls: f64, air_k: f64, given: f64| {
        fire(&GAS, &FUEL, stack, walls, air_k, given)
    };
    let one = burn(CRUDE_STACK, WALLS, AIR_K, 1e9).unwrap();
    let two = burn(CRUDE_STACK, WALLS, AIR_K, 2e9).unwrap();
    for (once, twice) in [
        (one.gross_j, two.gross_j),
        (one.stack_j, two.stack_j),
        (one.flue.air, two.flue.air),
        (one.flue.carbon_dioxide, two.flue.carbon_dioxide),
    ] {
        assert!((twice / once - 2.0).abs() < 1e-12);
    }
    assert!((one.given_j + one.stack_j + one.walls_j - one.gross_j).abs() < 1e-3);
    // All carbon leaves as carbon dioxide, and the oxygen left over is the stack's.
    assert!((one.flue.carbon_dioxide / one.gross_j / FUEL.carbon - 1.0).abs() < 1e-12);
    assert!((one.flue.oxygen / one.flue.dry() / CRUDE_STACK.oxygen - 1.0).abs() < 1e-9);

    let none = burn(CRUDE_STACK, WALLS, AIR_K, 0.0).unwrap();
    assert_eq!([none.gross_j, none.stack_j, none.flue.air], [0.0; 3]);
    for (given, walls) in [
        (-1.0, WALLS),
        (f64::NAN, WALLS),
        (1.0, 1.0),
        (1.0, -0.1),
        (1.0, 0.95),
    ] {
        let refused = burn(CRUDE_STACK, walls, AIR_K, given).unwrap_err();
        assert_eq!(refused, HeaterError::InvalidHeater);
        assert_eq!(refused.refusal_code(), Some(110));
    }
    let cold = Stack {
        kelvin: AIR_K - 1.0,
        ..CRUDE_STACK
    };
    let air = Stack {
        oxygen: 0.21,
        ..CRUDE_STACK
    };
    for stack in [cold, air] {
        let refused = burn(stack, WALLS, AIR_K, 1.0).unwrap_err();
        let outside = matches!(
            refused,
            HeaterError::Flue(FlueError::Gas(GasError::OutsideDomain { .. }))
        );
        assert!(outside, "{refused}");
        assert_eq!(refused.refusal_code(), Some(106));
    }
    let empty = Fuel {
        carbon: 0.0,
        hydrogen: 0.0,
        ..FUEL
    };
    let refused = fire(&GAS, &empty, CRUDE_STACK, WALLS, AIR_K, 1.0).unwrap_err();
    assert_eq!(refused, HeaterError::Flue(FlueError::InvalidFuel));
    assert_eq!(FlueGas::new(&empty, 0.05), Err(FlueError::InvalidFuel));
}

/// Edge cases of the exchanger: streams that cross only inside, that do not warm, and a feed that needs nothing.
#[test]
fn an_exchanger_whose_streams_cross_anywhere_is_refused() {
    // 1 kJ/K each: the gap stays as it is at the hot end.
    let even = |kelvin: f64| Ok(1e3 * kelvin);
    let found = exchange(&even, even(COOLED_K).unwrap(), &even, 700.0, 80.0).unwrap();
    assert_eq!(found.joule, (1e3 * (620.0 - COOLED_K)).round());
    assert!((found.closest_k - 80.0).abs() < 1e-9 && (found.feed_in_k - COOLED_K).abs() < 1e-3);
    assert!((found.outlet_out_k - COOLED_K - 80.0).abs() < 1e-3);

    // A feed that boils at 550 K takes so much there that the outlet comes down to it.
    let boiling =
        |heat: f64| move |kelvin: f64| Ok(1e3 * kelvin + heat * f64::from(kelvin > 550.0));
    let near = exchange(&boiling(140e3), 1e3 * 400.0, &even, 700.0, 80.0);
    let refused = near.unwrap_err();
    let HeaterError::Crosses { kelvin } = refused else {
        panic!("{refused}")
    };
    assert!((545.0..=550.0).contains(&kelvin), "{kelvin}");
    assert_eq!(refused.refusal_code(), Some(110));
    // With less to boil it passes, and the closest place is where the feed begins to boil.
    let passed = exchange(&boiling(40e3), 1e3 * 400.0, &even, 700.0, 80.0).unwrap();
    assert!(
        (passed.closest_k - 40.0).abs() < 1e-6 && (545.0..=550.0).contains(&passed.closest_at_k)
    );

    // Where a stream boils the steps are halved, so the place is found and not only the step in which it lies.
    let closely = exchange_boiling(&boiling(40e3), 1e3 * 400.0, &even, 700.0, 80.0).unwrap();
    assert_eq!(closely.joule, passed.joule);
    assert!((closely.closest_at_k - 550.0).abs() < 3e-3, "{closely:?}");
    let refused = exchange_boiling(&boiling(140e3), 1e3 * 400.0, &even, 700.0, 80.0);
    assert!(matches!(refused, Err(HeaterError::Crosses { .. })));
    // An outlet whose heat grows with the square of its temperature, so its end is known.
    let square = |kelvin: f64| Ok(kelvin * kelvin);
    let curved = exchange_boiling(&even, 1e3 * 400.0, &square, 700.0, 80.0).unwrap();
    let end = (700.0_f64.powi(2) - curved.joule).sqrt();
    assert!(
        (curved.outlet_out_k - end).abs() < 1e-3,
        "{curved:?} and {end}"
    );

    let falling = |kelvin: f64| Ok(-1e3 * kelvin);
    for (feed_j, outlet_k, approach) in [
        (1e3 * 650.0, 700.0, 80.0),
        (f64::NAN, 700.0, 80.0),
        (4e5, 700.0, 0.0),
        (4e5, f64::INFINITY, 80.0),
    ] {
        let refused = exchange(&even, feed_j, &even, outlet_k, approach).unwrap_err();
        assert_eq!(refused, HeaterError::InvalidHeater);
    }
    let refused = exchange(&even, 4e5, &falling, 700.0, 80.0).unwrap_err();
    assert_eq!(refused, HeaterError::InvalidHeater);
}

/// The feed's and the outlet's heat comes from two laws, below and above one temperature. All has boiled there, and the step between them is small.
#[test]
fn the_two_laws_of_the_exchanger_meet() {
    let basis = site::basis();
    let whole = site::run(&basis).unwrap();
    let books = whole.units.drums[0].inner().books();
    let reference = basis.caloric.reference();
    for (name, stream, pascal) in [
        ("feed", whole.rest.inlets("REFORMER")[0].clone(), 1.24e6),
        ("outlet", whole.rest.outlet("REFORMER", 0).clone(), 1.037e6),
    ] {
        let inventory = stream.inventory;
        let moles = books.oils().moles(&inventory).unwrap();
        let split = books
            .oils()
            .substances()
            .split(BOILED_K, pascal, &moles)
            .unwrap();
        assert_eq!(split.vapor, 1.0, "{name}");
        let below = books
            .at_rest(&basis.layout, &inventory, BOILED_K, pascal)
            .unwrap();
        let heat = |kelvin: f64| {
            let gas = basis.stream(inventory.clone(), kelvin, 1e6, CaloricPhase::Vapor);
            gas.enthalpy.flow_enthalpy_on(reference).unwrap() as f64
        };
        let step = (heat(BOILED_K) - below) / (heat(BOILED_K + 1.0) - heat(BOILED_K));
        println!("number laws:{name} the step is worth {step:.2} K");
        assert!(step > 0.0 && step < 3.0, "{name} {step}");
    }
}
