//! Does the flue gas law hold at heaters whose fuel nobody analyzed? It does not.
//!
//! Outside laboratories measured flow, water and carbon dioxide in the stacks of four heaters of a refinery in Detroit in August 2020, and of
//! one of them again in November 2022. The forecast stood on RC-33.33 before these answers were read. It knows the heat input and the oxygen of
//! each run, in 2020 the fuel's volume, and the weather at the airport. Heat over volume says how much hydrogen stands in the fuel, and the rest
//! of it keeps the proportions of the gas that was analyzed there in June 2022.
//!
//! The law misses the fifteen means by 12.4%, where 10% was allowed, and EPA's method 19 misses them by 13.0%. Carbon dioxide fits. Every
//! measured flow is higher than its heat input allows, by the law and by method 19 alike. So the flue gas of a fired heater stands at level 2.
//! `scripts/plant/detroit_five_reference.py` does the sums a second time. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_detroit_five.sh`.
#[allow(dead_code)]
mod fires;
mod plant;

use fires::{
    BTU, SHEET, condensing, damp_on, flue, formation, method_19, per_foot3, sample,
    water_by_dry_gas,
};
use forl_unitops::heater::flue::AIR_OXYGEN;
use plant::{figures, plant};
use std::sync::LazyLock;

const JUDGED: [&str; 3] = ["dry_flow", "water", "carbon_dioxide"];
/// Each test, and how many runs its report lists.
const TESTS: [(&str, usize); 5] = [
    ("coker-2020", 4),
    ("gas-oil-2020", 4),
    ("charge-2020", 4),
    ("inter-2020", 4),
    ("coker-2022", 3),
];
/// The means of the runs as posted on the bead at 18:09:26 UTC on 2026-12-23: cubic feet a minute, percent, percent.
const POSTED: [[f64; 3]; 5] = [
    [43953.0, 14.159, 8.5031],
    [9524.0, 17.731, 6.8148],
    [21398.0, 15.568, 8.5472],
    [17884.0, 16.714, 8.1794],
    [47667.0, 14.688, 9.3076],
];
/// Percent, the largest root mean square miss for level 3.
const ALLOWED: f64 = 10.0;
/// Percent of hydrogen in the fuel by the rule, the mean of the runs of 2020.
const HYDROGEN: [f64; 4] = [4.3, 62.0, 29.9, 44.4];

/// A mole of fuel.
#[derive(Clone, Copy)]
struct Fuel {
    /// Of carbon, hydrogen, oxygen and nitrogen.
    atoms: [f64; 4],
    /// J of gross heat.
    gross: f64,
}

impl Fuel {
    /// The gas of June 2022, with the heat that its sheet prints.
    fn analyzed() -> Self {
        Self {
            atoms: sample([6.0, 14.0, 0.0, 0.0]),
            gross: plant(SHEET, "gross_heat") * BTU / per_foot3(60.0),
        }
    }

    fn methane() -> Self {
        let gross = formation("CH4") - formation("CO2") - 2.0 * (formation("H2O") - condensing());
        Self {
            atoms: [1.0, 4.0, 0.0, 0.0],
            gross,
        }
    }

    /// Hydrogen burns to water, which has no carbon and whose elements count as nothing.
    fn hydrogen() -> Self {
        Self {
            atoms: [0.0, 2.0, 0.0, 0.0],
            gross: condensing() - formation("H2O"),
        }
    }

    fn mix(self, share: f64, other: Self) -> Self {
        let part = |a: f64, b: f64| share * a + (1.0 - share) * b;
        Self {
            atoms: std::array::from_fn(|i| part(self.atoms[i], other.atoms[i])),
            gross: part(self.gross, other.gross),
        }
    }

    /// The gas of June 2022 with another share of hydrogen.
    fn enriched(share: f64) -> Self {
        let [hydrogen, rest] = *ENDS;
        hydrogen.mix(share, rest)
    }

    fn net(self) -> f64 {
        self.gross - self.atoms[1] / 2.0 * *CONDENSING
    }

    /// Btu in a cubic foot at 60 °F.
    fn by_volume(joules: f64) -> f64 {
        joules * per_foot3(60.0) / BTU
    }

    /// Dry flue gas without spare air, cubic feet at 68 °F for a million Btu of gross heat.
    fn factor(self) -> f64 {
        flue(self.atoms, 0.0).dry() / per_foot3(68.0) / (self.gross / BTU) * 1e6
    }
}

/// Hydrogen, and the gas of June 2022 without its hydrogen.
static ENDS: LazyLock<[Fuel; 2]> = LazyLock::new(|| {
    let sheet = figures().into_iter().filter(|f| f.case == SHEET);
    let gases = sheet.filter(|f| f.quantity.starts_with("gas_"));
    let whole: f64 = gases.map(|f| f.value()).sum();
    let own = plant(SHEET, "gas_hydrogen") / whole;
    let hydrogen = Fuel::hydrogen();
    let rest = hydrogen.mix(-own / (1.0 - own), Fuel::analyzed());
    [hydrogen, rest]
});
/// J that a mole of water gives off when it condenses.
static CONDENSING: LazyLock<f64> = LazyLock::new(condensing);

/// The share of hydrogen that gives a cubic foot this heat.
fn share_for(heat: f64, of: fn(Fuel) -> f64) -> f64 {
    let [hydrogen, rest] = [1.0, 0.0].map(|s| Fuel::by_volume(of(Fuel::enriched(s))));
    (rest - heat) / (rest - hydrogen)
}

struct Run {
    test: &'static str,
    run: usize,
    /// Share of the dry flue gas.
    oxygen: f64,
    /// Million Btu an hour.
    heat: f64,
    /// Cubic feet a minute at 60 °F, and the flue gas factor that the report prints beside them.
    metered: Option<[f64; 2]>,
    damp: f64,
    /// What the laboratory measured, in the order of `JUDGED`.
    printed: [f64; 3],
    cases: Vec<(&'static str, [f64; 3])>,
}

static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let each =
        |&(test, runs): &(&'static str, usize)| (1..=runs).map(move |run| Run::new(test, run));
    TESTS.iter().flat_map(each).collect()
});

impl Run {
    fn new(test: &'static str, run: usize) -> Self {
        let case = format!("stack/{test}");
        let of = |what: &str| plant(&case, &format!("{what}_{run}"));
        let unit = |f: &&plant::Figure| f.case == case && f.quantity == format!("dry_flow_{run}");
        let by_hour = figures().iter().find(unit).expect("a flow").unit == "scf/h";
        let mut printed = JUDGED.map(of);
        printed[0] /= if by_hour { 60.0 } else { 1.0 };
        let without_volume = test == "coker-2022";
        let mut run = Self {
            test,
            run,
            oxygen: of("oxygen") / 100.0,
            heat: if without_volume {
                plant(&case, "heat_input")
            } else {
                of("heat_input")
            },
            metered: (!without_volume).then(|| [of("fuel") * 1e3 / 1440.0, of("flue_gas_factor")]),
            damp: damp_on(&case),
            printed,
            cases: Vec::new(),
        };
        run.cases = run.calculate();
        run
    }

    /// Btu in a cubic foot of the fuel.
    fn by_volume(&self) -> Option<f64> {
        self.metered.map(|[scf, _]| self.heat * 1e6 / 60.0 / scf)
    }

    fn law(&self, fuel: Fuel, scf: f64, damp: f64) -> [f64; 3] {
        let gas = flue(fuel.atoms, self.oxygen);
        let (dry, water) = (gas.dry(), gas.water + gas.air * damp);
        [
            scf * per_foot3(60.0) * dry / per_foot3(68.0),
            100.0 * water / (dry + water),
            100.0 * gas.carbon_dioxide / dry,
        ]
    }

    /// Cubic feet a minute of a fuel that bring the heat input.
    fn for_heat(&self, joules: f64) -> f64 {
        self.heat * 1e6 / 60.0 / Fuel::by_volume(joules)
    }

    /// The fuel by the rule, and its cubic feet a minute.
    fn fuel(&self, of: fn(Fuel) -> f64) -> (Fuel, f64) {
        let share = self.by_volume().map(|heat| share_for(heat, of));
        match (share, self.metered) {
            (Some(share), Some([scf, _])) if (0.0..=1.0).contains(&share) => {
                (Fuel::enriched(share), scf)
            }
            _ => (Fuel::analyzed(), self.for_heat(of(Fuel::analyzed()))),
        }
    }

    /// EPA's method 19, which knows as much: the printed factor for the flow, and the shares of natural gas.
    fn rival(&self) -> [f64; 3] {
        let [flow, water, dioxide] = method_19(self.heat / 60.0, self.oxygen, self.damp);
        let natural = plant("fuel/method-19", "gas_dry_flue_gas");
        let factor = self.metered.map_or(natural, |[_, printed]| printed);
        [flow * factor / natural, water, dioxide]
    }

    /// The charge heater as measured in June 2022, for this heat input and brought to this oxygen.
    fn copy(&self) -> [f64; 3] {
        let mut mean = [0.0; 3];
        for run in 1..=3 {
            let case = format!("stack/detroit-charge-{run}");
            let of = |what: &str| plant(&case, what);
            let metered: f64 = (1..=3).map(|k| of(&format!("fuel_{k}"))).sum::<f64>() / 3.0;
            let gross = metered * 1e3 / 24.0 * plant(SHEET, "gross_heat") / 1e6;
            let left = (AIR_OXYGEN - self.oxygen) / (AIR_OXYGEN - of("oxygen") / 100.0);
            let flow = of("dry_flow") / 60.0 / gross * self.heat / left;
            let found = [flow, of("water") * left, of("carbon_dioxide") * left];
            for (sum, one) in mean.iter_mut().zip(found) {
                *sum += one / 3.0;
            }
        }
        mean
    }

    /// The fuel whose flue gas factor is the printed one, by halving: the factor falls as hydrogen rises.
    fn by_factor(&self) -> Fuel {
        let Some([_, printed]) = self.metered else {
            return Fuel::analyzed();
        };
        let [mut low, mut high] = [0.0, 1.0];
        let inside = Fuel::enriched(high).factor()..=Fuel::enriched(low).factor();
        if !inside.contains(&printed) {
            return Fuel::analyzed();
        }
        for _ in 0..60 {
            let middle = (low + high) / 2.0;
            if Fuel::enriched(middle).factor() > printed {
                low = middle;
            } else {
                high = middle;
            }
        }
        Fuel::enriched(low)
    }

    fn calculate(&self) -> Vec<(&'static str, [f64; 3])> {
        let (fuel, scf) = self.fuel(|f| f.gross);
        let (taken_as_net, as_net) = self.fuel(Fuel::net);
        let by_heat = |fuel: Fuel| self.law(fuel, self.for_heat(fuel.gross), self.damp);
        vec![
            ("law", self.law(fuel, scf, self.damp)),
            ("rival", self.rival()),
            ("copy", self.copy()),
            ("net", self.law(taken_as_net, as_net, self.damp)),
            ("as_analyzed", by_heat(Fuel::analyzed())),
            ("methane", by_heat(Fuel::methane())),
            ("dry_air", self.law(fuel, scf, 0.0)),
            ("by_factor", by_heat(self.by_factor())),
        ]
    }

    fn case(&self, name: &str) -> [f64; 3] {
        let found = self.cases.iter().find(|c| c.0 == name);
        found.expect("a case").1
    }

    fn water_by_dry_gas(&self) -> f64 {
        water_by_dry_gas(self.oxygen, self.printed[2] / 100.0, self.damp)
    }
}

/// The mean over the runs of a test.
fn mean(test: &str, of: impl Fn(&Run) -> f64) -> f64 {
    let found: Vec<f64> = RUNS.iter().filter(|r| r.test == test).map(of).collect();
    found.iter().sum::<f64>() / found.len() as f64
}

/// Root mean square miss of the means, in percent, for some of the three quantities.
fn rms(case: &str, which: &[usize]) -> f64 {
    let mut squares = Vec::new();
    for (test, _) in TESTS {
        for &i in which {
            let miss = mean(test, |r| r.case(case)[i]) / mean(test, |r| r.printed[i]) - 1.0;
            squares.push(miss * miss);
        }
    }
    100.0 * (squares.iter().sum::<f64>() / squares.len() as f64).sqrt()
}

/// Every number, named and ordered as in `detroit_five_reference.tsv`.
fn rows() -> Vec<(String, String, f64)> {
    let mut out = Vec::new();
    let mut add = |case: &str, quantity: String, value: f64| {
        out.push((case.to_owned(), quantity, value));
    };
    let name = |run: &Run| format!("{}:{}", run.test, run.run);
    for run in RUNS.iter() {
        for (case, found) in &run.cases {
            for (quantity, value) in JUDGED.iter().zip(found) {
                add(case, format!("{}:{quantity}", name(run)), *value);
            }
        }
    }
    for run in RUNS.iter() {
        add("damp", name(run), 100.0 * run.damp);
        add("water_by_dry_gas", name(run), run.water_by_dry_gas());
        let Some(heat) = run.by_volume() else {
            // The report prints a rate for each run. The forecast had the first one's for all.
            let rate = plant("stack/coker-2022", &format!("firing_rate_{}", run.run));
            let flow = run.case("law")[0] * rate / run.heat;
            add("own_rate", format!("{}:dry_flow", name(run)), flow);
            continue;
        };
        add("heat_by_volume", name(run), heat);
        add("hydrogen", name(run), 100.0 * share_for(heat, |f| f.gross));
        add("factor", name(run), run.fuel(|f| f.gross).0.factor());
    }
    let gross: fn(Fuel) -> f64 = |f| f.gross;
    let ends = [
        ("hydrogen", gross, 1.0),
        ("rest", gross, 0.0),
        ("net:hydrogen", Fuel::net, 1.0),
        ("net:rest", Fuel::net, 0.0),
    ];
    for (what, of, share) in ends {
        let heat = Fuel::by_volume(of(Fuel::enriched(share)));
        add("heat", what.to_owned(), heat);
    }
    out
}

#[test]
fn a_second_calculation_gives_the_same_numbers() {
    let table = include_str!("../../../tests/fixtures/plant/detroit_five_reference.tsv");
    let ours = rows();
    assert_eq!(ours.len(), table.lines().count() - 1);
    // The fuel's heat is the laboratory's here and NASA's there. It decides the hydrogen and so everything but these.
    let exact = [
        "rival",
        "copy",
        "damp",
        "water_by_dry_gas",
        "heat_by_volume",
    ];
    let mut worst = [0.0_f64; 2];
    let mut points = 0.0_f64;
    for ((case, quantity, value), line) in ours.iter().zip(table.lines().skip(1)) {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!([case, quantity], [cells[0], cells[1]]);
        let theirs: f64 = cells[2].parse().expect("a number");
        if case == "hydrogen" {
            points = points.max((value - theirs).abs());
            continue;
        }
        let worst = &mut worst[usize::from(!exact.contains(&case.as_str()))];
        *worst = worst.max((value / theirs - 1.0).abs());
    }
    println!(
        "largest difference {:.1e}, {:.1e} where the fuel's heat enters, {points:.2} points of hydrogen",
        worst[0], worst[1]
    );
    assert!(
        worst[0] < 1e-9 && worst[1] < 5e-3 && points < 0.2,
        "{worst:?} {points}"
    );
}

#[test]
fn the_share_of_hydrogen_gives_the_fuel_its_heat() {
    for run in RUNS.iter() {
        let Some(heat) = run.by_volume() else {
            continue;
        };
        let (fuel, scf) = run.fuel(|f| f.gross);
        assert!((Fuel::by_volume(fuel.gross) / heat - 1.0).abs() < 1e-12);
        // The metered volume of that fuel brings the heat input.
        assert!((scf / run.for_heat(fuel.gross) - 1.0).abs() < 1e-12);
    }
    for ((test, _), share) in TESTS.iter().zip(HYDROGEN) {
        let found = 100.0
            * mean(test, |r| {
                share_for(r.by_volume().expect("a volume"), |f| f.gross)
            });
        println!("verdict hydrogen:{test} {found:.1}");
        assert!((found - share).abs() < 0.2, "{test} {found}");
    }
    // At the gas oil heater that fuel has the flue gas factor that the report prints. The two reformer heaters contradict themselves.
    for (test, low, high) in [
        ("coker-2020", 0.0, 0.01),
        ("gas-oil-2020", 0.0, 0.01),
        ("charge-2020", -0.03, -0.025),
        ("inter-2020", -0.055, -0.045),
    ] {
        let ratio = |r: &Run| r.fuel(|f| f.gross).0.factor() / r.metered.expect("a factor")[1];
        let gap = mean(test, ratio) - 1.0;
        println!("verdict factor:{test} {:.2}", 100.0 * gap);
        assert!((low..=high).contains(&gap), "{test} {gap}");
    }
}

#[test]
fn the_forecast_fails_and_the_flow_is_why() {
    let table = include_str!("../../../tests/fixtures/plant/detroit_five_reference.tsv");
    for run in RUNS.iter() {
        for (i, quantity) in JUDGED.iter().enumerate() {
            let start = format!("law\t{}:{}:{quantity}\t", run.test, run.run);
            let second = table.lines().find_map(|l| l.strip_prefix(&start));
            println!(
                "number {} {} {quantity} {:.5} {:.5} {:.5} {}",
                run.test,
                run.run,
                run.printed[i],
                run.case("law")[i],
                run.case("rival")[i],
                second.expect("a row"),
            );
        }
    }
    for ((test, _), posted) in TESTS.iter().zip(POSTED) {
        for (i, posted) in posted.iter().enumerate() {
            let law = mean(test, |r| r.case("law")[i]);
            assert!((law / posted - 1.0).abs() < 0.01, "{test} {i} {law}");
        }
    }
    let all = [0, 1, 2];
    for (case, _) in &RUNS[0].cases {
        println!("verdict {case} {:.2}", rms(case, &all));
        for (i, quantity) in JUDGED.iter().enumerate() {
            println!("verdict {case}:{quantity} {:.2}", rms(case, &[i]));
        }
    }
    let [law, rival] = ["law", "rival"].map(|case| rms(case, &all));
    assert!(law > ALLOWED && (law - 12.36).abs() < 0.01, "{law}");
    // It is nearer than method 19 and still not good enough. Carbon dioxide makes that difference.
    assert!(law < rival && rival > ALLOWED, "{law} {rival}");
    assert!(rms("law", &[2]) < 5.0 && rms("rival", &[2]) > 9.0);
    assert!(rms("law", &[0]) > rms("rival", &[0]) && rms("rival", &[0]) > ALLOWED);
    for (test, _) in TESTS {
        for case in ["law", "rival"] {
            let short = mean(test, |r| r.case(case)[0]) / mean(test, |r| r.printed[0]) - 1.0;
            println!("verdict short_flow:{case}:{test} {:.1}", 100.0 * short);
            assert!((-0.28..-0.03).contains(&short), "{test} {case} {short}");
        }
        // Only in November 2022 does the laboratory's own dry gas ask for much more water than it found.
        let [asked, found] = [
            mean(test, Run::water_by_dry_gas),
            mean(test, |r| r.printed[1]),
        ];
        println!("verdict short_of_water:{test} {:.2}", asked - found);
        assert_eq!(asked - found > 1.0, test == "coker-2022", "{asked} {found}");
    }
}
