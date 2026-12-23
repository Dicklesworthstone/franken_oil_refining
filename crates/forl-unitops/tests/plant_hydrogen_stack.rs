//! What goes up the stack of a hydrogen plant, foretold from its hydrogen alone?
//!
//! An outside laboratory tested the stack of the hydrogen plant at a refinery in Detroit ten times in ten years. The forecast stood on
//! RC-33.31 before its answers were read. It knows the hydrogen that was made, the oxygen in the dry gas and the weather. Everything else comes
//! from other plants: feed and operating point from a design study by NETL, the distance from equilibrium and the furnace's share from the
//! plant at Kutina, the purifier's recovery from IEAGHG, the rest of the fuel from Detroit's own gas (RC-33.30).
//!
//! The chain misses thirty numbers by 7.0%, NETL's stack scaled by the hydrogen by 19.5%, EPA's factors for natural gas by 32.6%. The furnace's
//! share decides that. `scripts/plant/hydrogen_stack_reference.py` does the sums a second time. Lines that begin with `number` or `verdict` go
//! into the log of `scripts/e2e/rc_33_hydrogen_stack.sh`.
#[allow(dead_code)]
mod fires;
mod plant;

use fires::{BTU, R, SHEET, condensing, damp, data, flue, formation, method_19, per_foot3, sample};
use forl_thermo_bridge::gas::GasData;
use forl_unitops::heater::flue::AIR_OXYGEN;
use forl_unitops::smr::REACTIONS;
use plant::plant;
use std::sync::LazyLock;

const JUDGED: [&str; 3] = ["dry_flow", "water", "carbon_dioxide"];
/// As posted on the bead at 13:38:16 UTC on 2026-12-23: cubic feet a minute, percent, percent.
const POSTED: [[f64; 3]; 10] = [
    [100_907.0, 16.41, 18.23],
    [84_985.0, 16.66, 18.97],
    [112_942.0, 16.46, 18.34],
    [110_518.0, 16.06, 18.23],
    [106_408.0, 16.46, 18.44],
    [106_336.0, 16.35, 18.65],
    [113_865.0, 16.18, 18.13],
    [109_805.0, 16.55, 18.13],
    [111_960.0, 16.45, 17.50],
    [110_834.0, 16.94, 18.02],
];
/// Percent, the largest root mean square miss for level 3.
const ALLOWED: f64 = 10.0;
/// K short of equilibrium, as measured at Kutina.
const SHORT: f64 = 20.0;
const ATM: f64 = 101_325.0;

/// Molecules, with their atoms of carbon, hydrogen, oxygen and nitrogen. The tubes make the first six.
const SPECIES: [(&str, [f64; 4]); 9] = [
    ("CH4", [1.0, 4.0, 0.0, 0.0]),
    ("CO", [1.0, 0.0, 1.0, 0.0]),
    ("CO2", [1.0, 0.0, 2.0, 0.0]),
    ("H2", [0.0, 2.0, 0.0, 0.0]),
    ("H2O", [0.0, 2.0, 1.0, 0.0]),
    ("N2", [0.0, 0.0, 0.0, 2.0]),
    ("C2H6", [2.0, 6.0, 0.0, 0.0]),
    ("C3H8", [3.0, 8.0, 0.0, 0.0]),
    ("C5H12", [5.0, 12.0, 0.0, 0.0]),
];
const NAMES: [&str; 6] = [
    "methane",
    "carbon_monoxide",
    "carbon_dioxide",
    "hydrogen",
    "water",
    "nitrogen",
];
const CH4: usize = 0;
const CO: usize = 1;
const CO2: usize = 2;
const H2: usize = 3;
const H2O: usize = 4;
const N2: usize = 5;
const C2H6: usize = 6;
const C3H8: usize = 7;
const C5H12: usize = 8;
/// Moles, in the order of `SPECIES`.
type Gas = [f64; 9];

/// NASA's nine terms for normal pentane, 300 to 1000 K (`nasa-cea` in sources.tsv): FrankenSim's gas data have none.
const PENTANE: [f64; 8] = [
    -2.768_894_625e5,
    5.834_283_470e3,
    -36.175_414_80,
    0.153_333_970_7,
    -1.528_395_882e-4,
    8.191_092_000e-8,
    -1.792_327_902e-11,
    -4.665_375_250e4,
];

static DATA: LazyLock<GasData> = LazyLock::new(data);
/// Pentane's is the one of NASA's record.
static FORMATION: LazyLock<Gas> = LazyLock::new(|| {
    std::array::from_fn(|i| match SPECIES[i].0 {
        "C5H12" => -146_760.0,
        gas => formation(gas),
    })
});

fn netl(what: &str) -> f64 {
    plant("hydrogen-plant/netl", what)
}

fn kutina(what: &str) -> f64 {
    plant("smr/petrokemija", what)
}

fn gas(parts: &[(usize, f64)]) -> Gas {
    let mut out = [0.0; 9];
    for (species, moles) in parts {
        out[*species] += moles;
    }
    out
}

fn sum(a: &Gas, b: &Gas) -> Gas {
    std::array::from_fn(|i| a[i] + b[i])
}

fn whole(gas: &Gas) -> f64 {
    gas.iter().sum()
}

fn atoms(gas: &Gas) -> [f64; 4] {
    std::array::from_fn(|e| gas.iter().zip(SPECIES).map(|(n, s)| n * s.1[e]).sum())
}

/// J of the gas at this temperature, heats of formation included.
fn heat(gas: &Gas, kelvin: f64) -> f64 {
    let known: Vec<_> = SPECIES[..C5H12]
        .iter()
        .zip(gas)
        .filter(|(_, n)| **n > 0.0)
        .map(|(s, n)| (s.0, *n))
        .collect();
    let t = kelvin;
    let powers = [
        -1.0 / t,
        t.ln(),
        t,
        t.powi(2) / 2.0,
        t.powi(3) / 3.0,
        t.powi(4) / 4.0,
        t.powi(5) / 5.0,
        1.0,
    ];
    let pentane: f64 = PENTANE.iter().zip(powers).map(|(a, p)| a * p).sum();
    let known = if known.is_empty() {
        0.0
    } else {
        DATA.enthalpy_j(kelvin, &known).expect("a heat")
    };
    known + gas[C5H12] * R * pentane
}

/// J of net heat at 25 °C.
fn net(gas: &Gas) -> f64 {
    let [carbon, hydrogen, ..] = atoms(gas);
    let own: f64 = gas.iter().zip(*FORMATION).map(|(n, h)| n * h).sum();
    own - carbon * FORMATION[CO2] - hydrogen / 2.0 * FORMATION[H2O]
}

fn gross(gas: &Gas) -> f64 {
    net(gas) + atoms(gas)[1] / 2.0 * condensing()
}

/// The root of something that grows, by halves.
fn root([mut low, mut high]: [f64; 2], grows: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..60 {
        let middle = f64::midpoint(low, high);
        if grows(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    f64::midpoint(low, high)
}

/// NETL's natural gas. Butane counts as propane with the same carbon.
static NATURAL_GAS: LazyLock<Gas> = LazyLock::new(|| {
    gas(&[
        (CH4, netl("feed_methane")),
        (C2H6, netl("feed_ethane")),
        (C3H8, netl("feed_propane") + netl("feed_butane") * 4.0 / 3.0),
        (CO2, netl("feed_carbon_dioxide")),
        (N2, netl("feed_nitrogen")),
    ])
});

fn outlet() -> [f64; 2] {
    [
        netl("reformed_temperature") + 273.15,
        netl("reformed_pressure") * 1e6,
    ]
}

/// What the tubes make of a wet feed: both reactions at rest, `short` below the temperature of the gas. NETL lets no shift happen in the tubes:
/// then the carbon dioxide stays at `frozen`.
fn reformed(feed: &Gas, short: f64, frozen: Option<f64>) -> Gas {
    let [kelvin, pascal] = outlet();
    let [first, second] = [0, 1].map(|i| {
        DATA.log_k(kelvin - short, &REACTIONS[i])
            .expect("a constant")
    });
    let [carbon, hydrogen, oxygen, nitrogen] = atoms(feed);
    let made = |methane: f64, dioxide: f64| {
        let monoxide = carbon - methane - dioxide;
        let water = oxygen - monoxide - 2.0 * dioxide;
        let free = hydrogen / 2.0 - 2.0 * methane - water;
        gas(&[
            (CH4, methane),
            (CO, monoxide),
            (CO2, dioxide),
            (H2, free),
            (H2O, water),
            (N2, nitrogen / 2.0),
        ])
    };
    // Free hydrogen if all carbon became monoxide. No atom may be missing.
    let spare = hydrogen / 2.0 - oxygen + carbon;
    let settled = |methane: f64| {
        let dioxide = frozen.unwrap_or_else(|| {
            let least = (3.0 * methane - spare).max(0.0);
            let most = (carbon - methane).min(oxygen - carbon + methane);
            root([least, most], |dioxide| {
                let g = made(methane, dioxide);
                g[CO2] * g[H2] - second.exp() * g[CO] * g[H2O]
            })
        });
        made(methane, dioxide)
    };
    let most = match frozen {
        None => carbon.min((spare + carbon) / 4.0),
        Some(dioxide) => (carbon - dioxide).min((spare + dioxide) / 3.0),
    };
    let methane = root([0.0, most], |methane| {
        let g = settled(methane);
        let pressure = pascal / ATM / whole(&g);
        first - (g[CO] * g[H2].powi(3) / (methane * g[H2O]) * pressure.powi(2)).ln()
    });
    settled(methane)
}

/// The share of its fuel's net heat that the tubes at Kutina took up, and their megawatts: from the feed, two temperatures, the gas analysis and
/// the fuel meter of the plant.
fn kutina_furnace() -> [f64; 2] {
    let share = |what: &str| kutina(what) / 100.0;
    let inert = share("feed_nitrogen") + share("feed_argon_helium");
    let methane = 1.0 - share("feed_hydrogen") - share("feed_carbon_dioxide") - inert;
    let fed = gas(&[
        (CH4, methane),
        (CO2, share("feed_carbon_dioxide")),
        (H2, share("feed_hydrogen")),
        (H2O, methane * kutina("steam_to_carbon")),
        (N2, inert),
    ]);
    // Hydrogen is the one that does not fit the atoms, so the three carbon gases say how far the reactions went.
    let printed = [CH4, CO, CO2].map(|i| share(&format!("outlet_{}", NAMES[i])));
    let carbon = (fed[CH4] + fed[CO2]) / printed.iter().sum::<f64>();
    let [left, monoxide, dioxide] = printed.map(|p| p * carbon);
    let (gone, turned) = (fed[CH4] - left, dioxide - fed[CO2]);
    let out = gas(&[
        (CH4, left),
        (CO, monoxide),
        (CO2, dioxide),
        (H2, fed[H2] + 3.0 * gone + turned),
        (H2O, fed[H2O] - gone - turned),
        (N2, inert),
    ]);
    let duty =
        heat(&out, kutina("outlet_temperature") + 273.15) - heat(&fed, kutina("inlet_temperature"));
    let mut fuel = gas(&[
        (C2H6, share("fuel_ethane")),
        (H2, share("fuel_hydrogen")),
        (CO2, share("fuel_carbon_dioxide")),
        (N2, share("fuel_nitrogen") + share("fuel_argon_helium")),
    ]);
    fuel[CH4] = 1.0 - whole(&fuel);
    let duty = duty * kutina("feed_flow");
    [
        duty / (net(&fuel) * kutina("fuel_flow")),
        duty * 1e3 / 3.6e9,
    ]
}

/// What burns beside the off-gas.
#[derive(Clone, Copy)]
enum Rest {
    RefineryGas,
    NaturalGas,
    /// So many moles of natural gas for a mole of feed.
    Natural(f64),
}

#[derive(Clone, Copy)]
struct Settings {
    feed: Gas,
    steam: f64,
    /// Share of the hydrogen that the purifier sells.
    recovery: f64,
    /// Share of the fired net heat that the tubes take up.
    furnace: f64,
    short: f64,
    frozen: Option<f64>,
    rest: Rest,
}

/// A mole of dry feed on its way from the desulfurizer to the burners.
struct Chain {
    reformed: Gas,
    duty: f64,
    product: f64,
    off_gas: Gas,
    fired: f64,
    rest: f64,
    /// Atoms of carbon, hydrogen, oxygen and nitrogen in all that burns, and its gross heat.
    fuel: [f64; 4],
    gross: f64,
    settings: Settings,
}

impl Settings {
    fn run(self) -> Chain {
        let steam = gas(&[(H2O, self.steam)]);
        let reformed = reformed(&sum(&self.feed, &steam), self.short, self.frozen);
        let duty = heat(&reformed, outlet()[0])
            - heat(&self.feed, netl("feed_temperature") + 273.15)
            - heat(&steam, netl("steam_temperature") + 273.15);
        let turned = shifted() * reformed[CO];
        let changes = [(CO, -turned), (H2O, -turned), (CO2, turned), (H2, turned)];
        let mut off_gas = sum(&reformed, &gas(&changes));
        // All water is drained but for the share that NETL's cooled gas keeps.
        let kept = netl("shifted_water");
        off_gas[H2O] = kept / (1.0 - kept) * (whole(&off_gas) - off_gas[H2O]);
        let product = self.recovery * off_gas[H2];
        off_gas[H2] -= product;
        let wanted = duty / self.furnace - net(&off_gas);
        let natural = |moles: f64| {
            let burned = sum(&off_gas, &NATURAL_GAS.map(|n| n * moles));
            (moles, atoms(&burned), gross(&burned), net(&burned))
        };
        let (rest, fuel, gross, fired) = match self.rest {
            Rest::RefineryGas => {
                let gas = sample([6.0, 14.0, 0.0, 0.0]);
                let own = plant(SHEET, "gross_heat") * BTU / per_foot3(60.0);
                let moles = wanted / (own - gas[1] / 2.0 * condensing());
                let burned = atoms(&off_gas);
                let fuel = std::array::from_fn(|e| burned[e] + moles * gas[e]);
                (
                    moles,
                    fuel,
                    gross(&off_gas) + moles * own,
                    duty / self.furnace,
                )
            }
            Rest::NaturalGas => natural(wanted / net(&NATURAL_GAS)),
            Rest::Natural(moles) => natural(moles),
        };
        Chain {
            reformed,
            duty,
            product,
            off_gas,
            fired,
            rest,
            fuel,
            gross,
            settings: self,
        }
    }
}

impl Chain {
    /// Moles of dry gas, water and carbon dioxide in the stack.
    fn stack(&self, oxygen: f64, damp: f64) -> [f64; 3] {
        let gas = flue(self.fuel, oxygen);
        [gas.dry(), gas.water + gas.air * damp, gas.carbon_dioxide]
    }

    /// Dry cubic feet at 68 °F without spare air for a million Btu of gross heat.
    fn factor(&self) -> f64 {
        flue(self.fuel, 0.0).dry() / per_foot3(68.0) / (self.gross / BTU) * 1e6
    }

    /// Million Btu an hour, gross and net, for so many cubic feet of hydrogen a minute.
    fn heat_input(&self, scf: f64) -> [f64; 2] {
        let feed = scf * 60.0 * per_foot3(60.0) / self.product;
        [self.gross, self.fired].map(|joules| joules * feed / BTU / 1e6)
    }
}

/// NETL's conversion of carbon monoxide in its shift reactors.
fn shifted() -> f64 {
    let monoxide =
        |stream: &str| netl(&format!("{stream}_flow")) * netl(&format!("{stream}_carbon_monoxide"));
    1.0 - monoxide("shifted") / monoxide("reformed")
}

/// NETL's own streams, for a mole of its natural gas.
struct Netl {
    burned: Gas,
    product: f64,
    recovery: f64,
    furnace: f64,
    /// Moles of water with a mole of its dry air.
    damp: f64,
}

static NETL: LazyLock<Netl> = LazyLock::new(|| {
    let fed = netl("feed_flow");
    let stream = |name: &str| {
        let flow = netl(&format!("{name}_flow")) / fed;
        let mut out = [0.0; 9];
        for (i, what) in NAMES.iter().enumerate() {
            out[i] = flow * netl(&format!("{name}_{what}"));
        }
        out
    };
    let mut burned = stream("burned");
    let flow = netl("burned_flow") / fed;
    burned[C2H6] = flow * netl("burned_ethane");
    burned[C3H8] = flow * (netl("burned_propane") + netl("burned_butane") * 4.0 / 3.0);
    let reformed = stream("reformed");
    let duty = heat(&reformed, outlet()[0])
        - heat(&NATURAL_GAS, netl("feed_temperature") + 273.15)
        - heat(
            &gas(&[(H2O, netl("steam_flow") / fed)]),
            netl("steam_temperature") + 273.15,
        );
    let product = netl("product_flow") * netl("product_hydrogen") / fed;
    let damp = netl("air_water");
    Netl {
        product,
        recovery: product * fed / (netl("shifted_flow") * netl("shifted_hydrogen")),
        furnace: duty / net(&burned),
        burned,
        damp: damp / (1.0 - damp),
    }
});

/// The forecast's chain, the one with all of NETL's assumptions, and the variants.
static CHAINS: LazyLock<Vec<(&'static str, Chain)>> = LazyLock::new(|| {
    let fed = netl("feed_flow");
    let law = Settings {
        feed: *NATURAL_GAS,
        steam: netl("steam_flow") / fed,
        recovery: plant("hydrogen-purifier/ieaghg", "recovery") / 100.0,
        furnace: kutina_furnace()[0],
        short: SHORT,
        frozen: None,
        rest: Rest::RefineryGas,
    };
    let burned: f64 = atoms(&NATURAL_GAS)[0] - NATURAL_GAS[CO2];
    let as_netl = Settings {
        recovery: NETL.recovery,
        short: 0.0,
        // Made in the vessel before the tubes.
        frozen: Some(netl("prereformed_flow") * netl("prereformed_carbon_dioxide") / fed),
        rest: Rest::Natural((netl("burned_flow") - netl("off_gas_flow")) / fed),
        ..law
    };
    let recovery = |recovery: f64| Settings { recovery, ..law };
    let pentane = Settings {
        feed: gas(&[(C5H12, 1.0)]),
        steam: law.steam / burned * 5.0,
        ..law
    };
    let all = [
        ("law", law),
        ("as_netl", as_netl),
        ("equilibrium", Settings { short: 0.0, ..law }),
        ("recovery_85", recovery(0.85)),
        ("recovery_87", recovery(0.87)),
        ("recovery_91.5", recovery(0.915)),
        (
            "netl_share",
            Settings {
                furnace: NETL.furnace,
                ..law
            },
        ),
        (
            "natural_gas",
            Settings {
                rest: Rest::NaturalGas,
                ..law
            },
        ),
        ("pentane", pentane),
    ];
    all.map(|(name, settings)| (name, settings.run()))
        .into_iter()
        .collect()
});

fn law() -> &'static Chain {
    &CHAINS[0].1
}

struct Test {
    case: String,
    oxygen: f64,
    /// Cubic feet of hydrogen a minute, at 60 °F.
    scf: f64,
    damp: f64,
    printed: [f64; 3],
}

/// The dust tests that are judged, then the sulfuric acid tests one to three days later.
static TESTS: LazyLock<[Vec<Test>; 2]> = LazyLock::new(|| {
    let mut cases: Vec<_> = plant::figures()
        .iter()
        .filter(|f| f.quantity == "dry_flow" && f.case.contains("-20"))
        .map(|f| f.case.to_owned())
        .collect();
    cases.sort();
    let of = |start: &str| {
        let mine = cases.iter().filter(|c| c.starts_with(start));
        mine.map(|c| Test::new(c)).collect()
    };
    [of("stack/hydrogen-"), of("stack/acid-")]
});

impl Test {
    fn new(case: &str) -> Self {
        let weather = include_str!("../../../tests/fixtures/plant/detroit_weather.tsv");
        let air: Vec<f64> = weather
            .lines()
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|cells| cells[0] == case)
            .map(|cells| {
                let [dew, pressure] = [2, 3].map(|i| cells[i].parse::<f64>().expect("tenths"));
                damp(dew / 10.0, pressure / 10.0)
            })
            .collect();
        assert!(air.len() >= 9, "{case}");
        Self {
            case: case.to_owned(),
            oxygen: plant(case, "oxygen") / 100.0,
            scf: plant(case, "hydrogen") * 1e6 / 1440.0,
            damp: air.iter().sum::<f64>() / air.len() as f64,
            printed: JUDGED.map(|what| plant(case, what)),
        }
    }

    fn name(&self) -> &str {
        let short = self.case.strip_prefix("stack/").expect("a stack");
        short.strip_prefix("hydrogen-").unwrap_or(short)
    }

    /// The judged numbers from moles of dry gas, water and carbon dioxide that go with so much hydrogen, counted at `base` °F.
    fn of(&self, [dry, water, dioxide]: [f64; 3], product: f64, base: f64) -> [f64; 3] {
        let moles = self.scf * per_foot3(base) / product;
        [
            dry * moles / per_foot3(68.0),
            100.0 * water / (dry + water),
            100.0 * dioxide / dry,
        ]
    }

    fn chain(&self, chain: &Chain, damp: f64, base: f64) -> [f64; 3] {
        self.of(chain.stack(self.oxygen, damp), chain.product, base)
    }

    /// NETL's simulated stack for this hydrogen, with as much air as leaves this oxygen, and this day's water in the air.
    fn netl(&self) -> [f64; 3] {
        let flow = netl("stack_flow") / netl("feed_flow");
        let [water, dioxide, oxygen] =
            ["water", "carbon_dioxide", "oxygen"].map(|w| flow * netl(&format!("stack_{w}")));
        let dry = flow - water;
        // Nitrogen and argon: all but the fuel's own came with the air.
        let own = atoms(&NETL.burned)[3] / 2.0;
        let air = (dry - dioxide - oxygen - own) / (1.0 - AIR_OXYGEN);
        let bare = dry - oxygen / AIR_OXYGEN;
        let spare = bare * self.oxygen / (AIR_OXYGEN - self.oxygen);
        let needed = air - oxygen / AIR_OXYGEN;
        let water = water - air * NETL.damp + (needed + spare) * self.damp;
        self.of([bare + spare, water, dioxide], NETL.product, 60.0)
    }

    /// Method 19 with the gross heat that NETL's furnace fires for this hydrogen.
    fn factors(&self) -> [f64; 3] {
        let fired = gross(&NETL.burned) * self.scf * per_foot3(60.0) / NETL.product;
        method_19(fired / BTU / 1e6, self.oxygen, self.damp)
    }

    /// What another test's answers say about this one, for its hydrogen and its oxygen.
    fn copy(&self, first: &Self) -> [f64; 3] {
        let left = (AIR_OXYGEN - self.oxygen) / (AIR_OXYGEN - first.oxygen);
        let [flow, water, dioxide] = first.printed;
        [
            flow * self.scf / first.scf / left,
            water * left,
            dioxide * left,
        ]
    }

    fn cases(&self) -> Vec<(&'static str, [f64; 3])> {
        let mut out = vec![
            ("law", self.chain(law(), self.damp, 60.0)),
            ("netl", self.netl()),
            ("factors", self.factors()),
        ];
        let variants = CHAINS[2..].iter();
        out.extend(variants.map(|(name, chain)| (*name, self.chain(chain, self.damp, 60.0))));
        out.push(("dry_air", self.chain(law(), 0.0, 60.0)));
        out.push(("foot3_70", self.chain(law(), self.damp, 70.0)));
        out
    }

    fn case(&self, name: &str) -> [f64; 3] {
        let all = self.cases();
        all.iter().find(|c| c.0 == name).expect("a case").1
    }

    fn misses(&self, found: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| found[i] / self.printed[i] - 1.0)
    }
}

/// The two tests of one report, the later one first.
fn pairs() -> Vec<(&'static Test, &'static Test)> {
    let [first, second] = &*TESTS;
    second
        .iter()
        .map(|b| {
            let day = b.name().strip_prefix("acid-");
            let a = first.iter().find(|a| Some(a.name()) == day);
            (b, a.expect("the same report"))
        })
        .collect()
}

/// The chain with all of NETL's assumptions beside NETL's streams: every flow, and every share above 1%.
fn bookkeeping() -> Vec<(String, f64, f64)> {
    let chain = &CHAINS[1].1;
    let fed = netl("feed_flow");
    let mut out = Vec::new();
    for (stream, gas) in [("reformed", &chain.reformed), ("off_gas", &chain.off_gas)] {
        let all = whole(gas);
        let name = format!("{stream}_flow");
        out.push((name.clone(), all * fed, netl(&name)));
        for (i, what) in NAMES.iter().enumerate() {
            let name = format!("{stream}_{what}");
            if netl(&name) > 0.01 {
                out.push((name.clone(), gas[i] / all, netl(&name)));
            }
        }
    }
    let oxygen = netl("stack_oxygen") / (1.0 - netl("stack_water"));
    let [dry, water, dioxide] = chain.stack(oxygen, NETL.damp);
    let all = dry + water;
    let mut add = |name: &str, value: f64, printed: f64| out.push((name.into(), value, printed));
    add("stack_flow", all * fed, netl("stack_flow"));
    let share = netl("stack_carbon_dioxide");
    add("stack_carbon_dioxide", dioxide / all, share);
    add("stack_water", water / all, netl("stack_water"));
    let inert = netl("stack_nitrogen") + netl("stack_argon");
    add("stack_inert", (dry * (1.0 - oxygen) - dioxide) / all, inert);
    add("stack_oxygen", dry * oxygen / all, netl("stack_oxygen"));
    out
}

/// Every number, named and ordered as in `hydrogen_stack_reference.tsv`.
fn rows() -> Vec<(String, String, f64)> {
    let mut out = Vec::new();
    let mut add = |case: &str, quantity: &str, value: f64| {
        out.push((case.to_owned(), quantity.to_owned(), value));
    };
    let [first, second] = &*TESTS;
    let named = |t: &Test, what: &str| format!("{}:{what}", t.name());
    for test in first {
        for (case, found) in test.cases() {
            for (what, value) in JUDGED.iter().zip(found) {
                add(case, &named(test, what), value);
            }
        }
    }
    for (name, value, _) in bookkeeping() {
        add("bookkeeping", &name, value);
    }
    for (name, chain) in CHAINS.iter() {
        let case = format!("chain/{name}");
        add(&case, "product", chain.product);
        add(&case, "duty_kj", chain.duty / 1e3);
        add(&case, "fired_net_kj", chain.fired / 1e3);
        let own = net(&chain.off_gas);
        add(&case, "rest_share", 1.0 - own / chain.fired);
        add(&case, "stack_carbon", chain.fuel[0] / chain.product);
        add(&case, "dry_factor", chain.factor());
        let all = whole(&chain.reformed);
        for (species, moles) in SPECIES[..6].iter().zip(chain.reformed) {
            add(&case, &format!("reformed_{}", species.0), moles / all);
        }
    }
    // Here at one atmosphere, there at one bar.
    let bar = 2.0 * (ATM / 1e5).ln();
    for (name, reaction, bar) in [("reforming", 0, bar), ("shift", 1, 0.0)] {
        let constant = DATA.log_k(outlet()[0] - SHORT, &REACTIONS[reaction]);
        let value = constant.expect("a constant") + bar;
        add("gas_data", &format!("log_k_{name}"), value);
    }
    let [share, megawatts] = kutina_furnace();
    add("furnace", "share", share);
    add("furnace", "duty_mw", megawatts);
    add("furnace", "netl_share", NETL.furnace);
    add("shift", "converted", shifted());
    add("purifier", "netl_recovery", NETL.recovery);
    let both = || first.iter().chain(second);
    for test in both() {
        add("damp", test.name(), 100.0 * test.damp);
    }
    for test in both() {
        for (kind, value) in ["gross", "net"].iter().zip(law().heat_input(test.scf)) {
            add("heat_input", &named(test, kind), value);
        }
    }
    for test in second {
        for (case, found) in &test.cases()[..3] {
            for (what, value) in JUDGED.iter().zip(found) {
                add(case, &named(test, what), *value);
            }
        }
    }
    for test in &first[1..] {
        for (what, value) in JUDGED.iter().zip(test.copy(&first[0])) {
            add("copy", &named(test, what), value);
        }
    }
    for (later, earlier) in pairs() {
        let copied = later.copy(earlier);
        for (i, what) in JUDGED.iter().enumerate() {
            let far = later.printed[i] / copied[i] - 1.0;
            add("repeated", &named(later, what), 100.0 * far);
        }
    }
    out
}

/// Root mean square in percent, over all three quantities or one of them.
fn rms(misses: &[[f64; 3]], which: Option<usize>) -> f64 {
    let all: Vec<f64> = match which {
        None => misses.iter().flatten().copied().collect(),
        Some(i) => misses.iter().map(|m| m[i]).collect(),
    };
    100.0 * (all.iter().map(|m| m * m).sum::<f64>() / all.len() as f64).sqrt()
}

fn missed(tests: &[Test], case: &str) -> Vec<[f64; 3]> {
    tests.iter().map(|t| t.misses(t.case(case))).collect()
}

fn verdict(name: &str, misses: &[[f64; 3]]) -> f64 {
    let all = rms(misses, None);
    println!("verdict {name} {all:.2}");
    for (i, what) in JUDGED.iter().enumerate() {
        println!("verdict {name}:{what} {:.2}", rms(misses, Some(i)));
    }
    all
}

const TABLE: &str = include_str!("../../../tests/fixtures/plant/hydrogen_stack_reference.tsv");

#[test]
fn a_second_calculation_gives_the_same_numbers() {
    let ours = rows();
    assert_eq!(ours.len(), TABLE.lines().count() - 1);
    // FrankenSim's gas data here and NASA's there: their constants of the reforming reaction differ, and so 1.5 to 1.8% less methane is left here.
    // That is 0.1 points of the gas. The fire then needs a point more from the rest of its fuel. Such parts of a whole are compared in points.
    let kinds = [
        ("without heat or equilibrium", 1e-9),
        ("everything else", 0.01),
        ("share of a gas", 0.003),
        ("share of the fire", 0.015),
        ("logarithm of a constant", 0.05),
    ];
    let mut worst = kinds.map(|_| (0.0_f64, String::new()));
    for ((case, quantity, value), line) in ours.iter().zip(TABLE.lines().skip(1)) {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!([case, quantity], [cells[0], cells[1]]);
        let theirs: f64 = cells[2].parse().expect("a number");
        let part = case == "bookkeeping" && !quantity.ends_with("_flow");
        let kind = match case.as_str() {
            "copy" | "repeated" | "damp" | "shift" | "purifier" => 0,
            "gas_data" => 4,
            _ if part || quantity.starts_with("reformed_") && !quantity.ends_with("_flow") => 2,
            _ if quantity == "rest_share" => 3,
            _ => 1,
        };
        let far = if kind < 2 {
            value / theirs - 1.0
        } else {
            value - theirs
        };
        if far.abs() > worst[kind].0 {
            worst[kind] = (far.abs(), format!("{case} {quantity}"));
        }
    }
    for ((kind, allowed), (far, place)) in kinds.iter().zip(&worst) {
        println!("largest difference, {kind}: {far:.1e} at {place}, {allowed:.1e} allowed");
        assert!(far < allowed, "{kind}: {far} at {place}");
    }
}

#[test]
fn with_netls_assumptions_it_gives_netls_streams() {
    let mut worst = 0.0_f64;
    for (name, value, printed) in bookkeeping() {
        let far = 100.0 * (value / printed - 1.0);
        println!("{name}: {value:.5} for {printed} ({far:+.2}%)");
        worst = worst.max(far.abs());
    }
    println!("verdict netls_streams {worst:.2}");
    assert!(worst < 5.0, "{worst}");
}

#[test]
fn the_forecast_holds_and_beats_both_rivals() {
    let tests = &TESTS[0];
    assert_eq!(tests.len(), POSTED.len());
    for (test, posted) in tests.iter().zip(POSTED) {
        let cases = test.cases();
        for (i, quantity) in JUDGED.iter().enumerate() {
            let [law, netl, factors] = [0, 1, 2].map(|k| cases[k].1[i]);
            // The posted numbers came from the second calculation. The bead allows FORL's own 1%.
            assert!((law / posted[i] - 1.0).abs() < 0.01, "{quantity} {law}");
            let start = format!("law\t{}:{quantity}\t", test.name());
            let second = TABLE.lines().find_map(|l| l.strip_prefix(&start));
            println!(
                "number {} {quantity} {} {law:.3} {netl:.3} {factors:.3} {}",
                test.name(),
                test.printed[i],
                second.expect("a row"),
            );
        }
    }
    let [law, netl, factors] = ["law", "netl", "factors"].map(|c| verdict(c, &missed(tests, c)));
    assert!(law < ALLOWED && law < netl && netl < factors, "{law}");
    assert!((law - 6.98).abs() < 0.05, "{law}");
    // One setting decides it: how much of the fire's heat reaches the tubes.
    for (case, ..) in &CHAINS[2..] {
        let miss = rms(&missed(tests, case), None);
        println!("verdict {case} {miss:.2}");
        assert_eq!(miss > ALLOWED, ["netl_share", "pentane"].contains(case));
    }
    for case in ["dry_air", "foot3_70"] {
        println!("verdict {case} {:.2}", rms(&missed(tests, case), None));
    }
}

/// None of this was judged. It was looked at after the answers were known.
#[test]
fn it_misses_by_as_much_as_the_laboratory_repeats_itself() {
    let [first, second] = &*TESTS;
    let again = verdict("acid_tests", &missed(second, "law"));
    assert!(again < ALLOWED, "{again}");
    let itself: Vec<_> = pairs()
        .iter()
        .map(|(later, earlier)| {
            let copied = later.copy(earlier);
            std::array::from_fn(|i| later.printed[i] / copied[i] - 1.0)
        })
        .collect();
    let itself = verdict("laboratory_against_itself", &itself);
    assert!((itself - 6.09).abs() < 0.01, "{itself}");
    // To copy the first test is as good as the chain, but needs a test.
    let copied: Vec<_> = first[1..]
        .iter()
        .map(|t| t.misses(t.copy(&first[0])))
        .collect();
    let copied = verdict("later_tests:copy", &copied);
    let chain = verdict("later_tests:law", &missed(&first[1..], "law"));
    assert!((copied - chain).abs() < 0.5, "{copied} {chain}");
}

/// Million Btu an hour by the plant, and its factor for the dry flue gas. Reported and not judged.
#[test]
fn heat_input_and_factor() {
    let mut heats = 0;
    for test in TESTS.iter().flatten() {
        let printed = |what: &str| {
            let rows = plant::figures();
            let found = rows
                .iter()
                .find(|f| f.case == test.case && f.quantity == what);
            found.map(|f| f.value())
        };
        if let Some(heat) = printed("heat_input") {
            let more = 100.0 * (law().heat_input(test.scf)[0] / heat - 1.0);
            println!("verdict heat_input:{} {more:.2}", test.name());
            // The dust test of 2015 prints 380.9. Its flow, its oxygen and the factor of later years ask for 28% more.
            let doubtful = test.name() == "2015-03-17";
            assert!(more.abs() < if doubtful { 25.0 } else { 9.0 }, "{more}");
            heats += 1;
        }
        if let Some(factor) = printed("flue_gas_factor") {
            let more = 100.0 * (law().factor() / factor - 1.0);
            assert!((2.0..5.0).contains(&more), "{} {more}", test.name());
        }
    }
    assert_eq!(heats, 7);
    println!("verdict flue_gas_factor {:.0}", law().factor());
}

#[test]
fn atoms_close_and_frankensims_solver_finds_the_same_gas() {
    for (name, chain) in CHAINS.iter() {
        let settings = &chain.settings;
        let fed = atoms(&sum(&settings.feed, &gas(&[(H2O, settings.steam)])));
        for (a, b) in fed.iter().zip(atoms(&chain.reformed)) {
            assert!((a - b).abs() < 1e-12 * fed[1], "{name} {a} {b}");
        }
        // All carbon of feed and fuel leaves by the stack.
        let rest = match settings.rest {
            Rest::RefineryGas => sample([6.0, 14.0, 0.0, 0.0])[0],
            _ => atoms(&NATURAL_GAS)[0],
        };
        let carbon = atoms(&settings.feed)[0] + chain.rest * rest;
        let dioxide = chain.stack(0.035, 0.0)[2];
        assert!((dioxide / carbon - 1.0).abs() < 1e-12, "{name} {dioxide}");
        if settings.frozen.is_some() {
            continue;
        }
        // The least Gibbs energy of all species that FrankenSim knows. It also makes a trace of ammonia, which the two reactions leave out.
        let [kelvin, pascal] = outlet();
        let wet = [
            ("CO", fed[0]),
            ("H2O", fed[2] - fed[0]),
            ("H2", fed[1] / 2.0 - fed[2] + fed[0]),
            ("N2", fed[3] / 2.0),
        ];
        assert!(wet.iter().all(|w| w.1 >= 0.0), "{name} {wet:?}");
        let found = DATA
            .equilibrium(kelvin - settings.short, pascal, &wet)
            .expect("a gas");
        for (i, (species, _)) in SPECIES[..5].iter().enumerate() {
            let far = found.mol(species) / chain.reformed[i] - 1.0;
            assert!(far.abs() < 0.005, "{name} {species} {far}");
        }
    }
}
