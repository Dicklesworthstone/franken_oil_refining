//! A condenser that finds the temperature of its steam, and two real ones foretold with nothing fitted to them (RC-33.80).
//!
//! The first is Humboldt Bay's unit 2 in California (Rabas and Elliott, Argonne National Laboratory 1993), where single new tubes carried thermometers.
//! The laboratory's law misses them by 11.4 in 100 with distilled water and by 27.7 with sea water, where 10 were allowed. The second is the condenser
//! of a Polish 200 MW unit at five loads (Laskowski and others, Archives of Thermodynamics 2021). The factor of condensers in service misses its
//! coefficient by 14.6 in 100, where 15 were allowed, and the steam's pressure by 0.16 kPa, where 0.2 were.
//!
//! `scripts/plant/condenser_service_reference.py` does the sums a second time. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_condenser_service.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::condenser::{
    Condenser, CondenserError, CondenserInlet, CondenserOutlet, DESIGNS, IN_SERVICE,
};
use forl_flowsheet::network::det;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::tube::{LiquidWater, Tube, bundle};
use forl_flowsheet::network::water::Saturation;
use plant::plant;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
const INCH_M: f64 = 0.0254;
const FOOT_M: f64 = 12.0 * INCH_M;
const GALLON_M3: f64 = 231.0 * INCH_M * INCH_M * INCH_M;
const POUND_KG: f64 = 0.453_592_37;
/// J/(kg·K) in a Btu/(lb·°F), and W/(m·K) in a Btu/(ft·h·°F).
const BTU_LB_F: f64 = 4_186.8;
const BTU_FT_H_F: f64 = BTU_LB_F * POUND_KG / FOOT_M / 3_600.0;
const GROUPS: [&str; 4] = ["a", "b", "c", "d"];

fn fahrenheit(degrees: f64) -> f64 {
    (degrees - 32.0) / 1.8 + ZERO_C
}

fn brass() -> f64 {
    plant("condenser/admiralty", "conductivity") * BTU_FT_H_F
}

/// What one pass tells: W/(m²·K) of outer surface, from what the water carries for each kelvin and three temperatures.
fn coefficient(carries_w_k: f64, steam_k: f64, [in_k, out_k]: [f64; 2], surface_m2: f64) -> f64 {
    carries_w_k * det::ln((steam_k - in_k) / (steam_k - out_k)) / surface_m2
}

/// One of the instrumented tubes at Humboldt Bay. Its water passes twice, at two places of the bundle.
struct Instrumented {
    steam_k: f64,
    tube: Tube,
    length_m: f64,
    inlet_k: f64,
    /// The flow of pure water that takes as much heat for each kelvin.
    kg_s: f64,
    /// W/K of what really flows. Pure water has none printed.
    salt_w_k: Option<f64>,
}

/// Tubes above one another over a group's middle in one pass.
fn rows_above(place: &str) -> f64 {
    let own = |quantity: &str| plant("condenser/humboldt", quantity);
    let one_m2 = own("outer_diameter") / 1e3 * PI * own("length") * FOOT_M;
    let half = own("surface") * FOOT_M * FOOT_M / 2.0 / one_m2;
    // The drawing is as high as so many tubes on a square pitch.
    let high = (half / (own("drawing_width") / 100.0)).sqrt();
    own(&format!("depth_{place}")) / 100.0 * high
}

impl Instrumented {
    fn new(group: &str, number: u32) -> Self {
        let own = |quantity: &str| plant("condenser/humboldt", quantity);
        let case = format!("condenser/humboldt-{group}{number}");
        let outer_m = own("outer_diameter") / 1e3;
        let printed_m2 = own("tube_area") * FOOT_M * FOOT_M;
        let whole_m2 = PI * outer_m * own("length") * FOOT_M;
        assert!((0.95..=1.0).contains(&(printed_m2 / whole_m2)));
        let inlet_k = fahrenheit(plant(&case, "inlet"));
        let m3_s = plant(&case, "water_flow") * GALLON_M3 / 60.0;
        let salt_w_k = (number > 1).then(|| {
            let kg_m3 = own("salt_water_density") * POUND_KG / FOOT_M.powi(3);
            m3_s * kg_m3 * own("salt_water_heat") * BTU_LB_F
        });
        Self {
            steam_k: fahrenheit(own("steam_temperature")),
            tube: Tube {
                outer_m,
                inner_m: outer_m - 2.0 * own("wall") / 1e3,
                metal_w_m_k: brass(),
                fouling_m2_k_w: 0.0,
            },
            length_m: printed_m2 / PI / outer_m,
            inlet_k,
            kg_s: salt_w_k.map_or_else(
                || m3_s * LiquidWater::at(inlet_k, 2e5).unwrap().kg_m3,
                |carries| carries / (own("fresh_water_heat") * BTU_LB_F),
            ),
            salt_w_k,
        }
    }

    /// The coefficient of a pass between these two temperatures.
    fn told(&self, ends_k: [f64; 2]) -> f64 {
        let carries = self.salt_w_k.unwrap_or_else(|| {
            let middle_k = f64::midpoint(ends_k[0], ends_k[1]);
            self.kg_s * LiquidWater::at(middle_k, 2e5).unwrap().j_kg_k
        });
        let surface_m2 = PI * self.tube.outer_m * self.length_m;
        coefficient(carries, self.steam_k, ends_k, surface_m2)
    }

    /// The water behind each pass, K.
    fn run(&self, factors: [f64; 2]) -> [f64; 2] {
        let mut cold_k = self.inlet_k;
        factors.map(|factor| {
            let one = Condenser {
                tube: self.tube,
                tubes_a_pass: 1,
                passes: 1,
                length_m: self.length_m,
                factor,
            };
            let inlet = CondenserInlet {
                steam_k: self.steam_k,
                cold_k,
                water_kg_s: self.kg_s,
                water_pa: 2e5,
            };
            cold_k = one.run(&inlet).unwrap().warm_k;
            cold_k
        })
    }

    fn coefficients(&self, [turning_k, outlet_k]: [f64; 2]) -> [f64; 2] {
        [
            self.told([self.inlet_k, turning_k]),
            self.told([turning_k, outlet_k]),
        ]
    }
}

/// The condenser of the Polish unit.
fn polish(factor: f64, metal_w_m_k: f64, fouling_m2_k_w: f64) -> Condenser {
    let own = |quantity: &str| plant("condenser/poland-200", quantity);
    let passes = own("passes") as u32;
    Condenser {
        tube: Tube {
            outer_m: own("outer_diameter") / 1e3,
            inner_m: own("inner_diameter") / 1e3,
            metal_w_m_k,
            fouling_m2_k_w,
        },
        tubes_a_pass: own("tubes") as u32 / passes,
        passes,
        length_m: own("length") / 1e3,
        factor,
    }
}

/// What each kilogram of steam brings, J: the rated heat of the water over the rated flow of steam.
fn rated_j_kg() -> f64 {
    let own = |quantity: &str| plant("condenser/poland-200", quantity);
    let water_pa = own("water_pressure") * 1e5;
    let j_kg = |quantity| {
        let water = LiquidWater::at(own(quantity) + ZERO_C, water_pa).unwrap();
        water.j_kg
    };
    own("rated_water_flow") * (j_kg("rated_outlet") - j_kg("rated_inlet")) / own("rated_steam_flow")
}

/// The law's own state of the Polish condenser at one of the five loads, its coefficient, and how far its book is open.
fn load(condenser: &Condenser, number: u32) -> (CondenserOutlet, f64, f64) {
    let own = |quantity: &str| plant(&format!("condenser/poland-200-{number}"), quantity);
    let water_pa = plant("condenser/poland-200", "water_pressure") * 1e5;
    let (cold_k, water_kg_s) = (own("inlet") + ZERO_C, own("water_flow"));
    let brings_w = own("steam_flow") * rated_j_kg();
    let leaves = condenser
        .under(cold_k, water_kg_s, water_pa, |_| brings_w)
        .unwrap();
    let book = (leaves.heat_w / brings_w - 1.0).abs();
    let told = whole(
        condenser,
        leaves.steam_k,
        [cold_k, leaves.warm_k],
        water_kg_s,
    );
    (leaves, told, book)
}

/// The coefficient of the whole condenser between these temperatures.
fn whole(condenser: &Condenser, steam_k: f64, ends_k: [f64; 2], water_kg_s: f64) -> f64 {
    let water_pa = plant("condenser/poland-200", "water_pressure") * 1e5;
    let middle_k = f64::midpoint(ends_k[0], ends_k[1]);
    let carries = water_kg_s * LiquidWater::at(middle_k, water_pa).unwrap().j_kg_k;
    let tubes = f64::from(condenser.tubes_a_pass * condenser.passes);
    let surface_m2 = tubes * PI * condenser.tube.outer_m * condenser.length_m;
    coefficient(carries, steam_k, ends_k, surface_m2)
}

/// One bundle of the Polish condenser has half of its tubes. The mean of a round one on a square pitch, as RC-33.36 counted Almería's.
fn round_rows() -> f64 {
    let tubes = plant("condenser/poland-200", "tubes") / 2.0;
    tubes / (4.0 * tubes / PI).sqrt()
}

#[test]
fn the_factor_in_service_is_the_mean_of_the_four_designs() {
    let designs = [
        ("gallatin-1-2", vec!["unit_1", "unit_2"]),
        (
            "gallatin-3-4",
            vec![
                "unit_3",
                "unit_4",
                "unit_3_copper_nickel",
                "unit_4_copper_nickel",
            ],
        ),
        (
            "shawnee",
            vec!["unit_5", "unit_6", "unit_7", "unit_8", "unit_9", "unit_10"],
        ),
        ("kingston", vec!["unit_1", "unit_2"]),
    ];
    let mut sum = 0.0;
    for ((case, units), &(name, own)) in designs.iter().zip(DESIGNS) {
        let case = format!("condenser/{case}");
        let all = units
            .iter()
            .map(|unit| plant(&case, &format!("factor_{unit}")));
        let mean = all.sum::<f64>() / units.len() as f64;
        assert!((mean - own).abs() < 1e-15, "{name}: {mean} and {own}");
        sum += mean;
    }
    assert!((sum / 4.0 - IN_SERVICE).abs() < 1e-15);
    // The report says it: lower than Kern's correction for so many rows, let alone than the laboratory's law.
    assert!(IN_SERVICE < bundle(round_rows()));
}

/// A number of the forecast: the case, the law and the quantity.
type Key = (String, String, String);

/// Every number that was foretold and stamped at 07:08:07 UTC on 26 December 2026, before a measured temperature or pressure was read.
static POSTED: LazyLock<BTreeMap<Key, f64>> = LazyLock::new(|| {
    include_str!("../../../tests/fixtures/plant/condenser_service_forecast.tsv")
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let key = (cells[0].into(), cells[1].into(), cells[2].into());
            (key, cells[3].parse().unwrap())
        })
        .collect()
});

fn posted(case: &str, law: &str, quantity: &str) -> f64 {
    POSTED[&(case.into(), law.into(), quantity.into())]
}

/// Does FORL still give this number? The table keeps four decimals of a kelvin and two of the rest.
fn again(seen: &mut usize, case: &str, law: &str, quantity: &str, value: f64) {
    let told = posted(case, law, quantity);
    let hair = if matches!(quantity, "turning" | "outlet" | "steam") {
        2e-4
    } else {
        2e-2
    };
    assert!(
        (value - told).abs() <= hair,
        "{case} {law} {quantity}: {value} and {told}"
    );
    *seen += 1;
}

fn instrumented() -> impl Iterator<Item = (&'static str, u32)> {
    let all = GROUPS
        .iter()
        .flat_map(|&group| (1..=4).map(move |n| (group, n)));
    // The third tube at C had no thermometers in the first run.
    all.filter(|&place| place != ("c", 3))
}

#[test]
fn forl_gives_the_stamped_forecast() {
    let mut seen = 0;
    for (group, number) in instrumented() {
        let tube = Instrumented::new(group, number);
        let rows = [1, 2].map(|pass| rows_above(&format!("{pass}{group}")));
        let case = format!("humboldt-{group}{number}");
        for (law, factors) in [
            ("laboratory", rows.map(bundle)),
            ("in_service", [IN_SERVICE; 2]),
            ("single", [1.0; 2]),
        ] {
            let ends_k = tube.run(factors);
            let told = tube.coefficients(ends_k);
            again(&mut seen, &case, law, "turning", ends_k[0]);
            again(&mut seen, &case, law, "outlet", ends_k[1]);
            again(&mut seen, &case, law, "first_pass", told[0]);
            again(&mut seen, &case, law, "second_pass", told[1]);
        }
    }
    let thin = plant("condenser/almeria", "fouling") * 1e-5;
    let mut laws = vec![
        ("in_service", polish(IN_SERVICE, brass(), 0.0)),
        ("laboratory", polish(bundle(round_rows()), brass(), 0.0)),
        ("metal_45", polish(IN_SERVICE, 45.0, 0.0)),
        ("little_dirt", polish(IN_SERVICE, brass(), thin)),
    ];
    let designs = DESIGNS.iter();
    laws.extend(designs.map(|&(name, factor)| (name, polish(factor, brass(), 0.0))));
    let mut open = 0.0_f64;
    for (law, condenser) in &laws {
        for number in 1..=5 {
            let (leaves, told, book) = load(condenser, number);
            let steam = Saturation::at_temperature(leaves.steam_k).unwrap();
            let case = format!("poland-200-{number}");
            again(&mut seen, &case, law, "steam", leaves.steam_k);
            again(&mut seen, &case, law, "outlet", leaves.warm_k);
            again(&mut seen, &case, law, "pressure", steam.pressure_pa);
            again(&mut seen, &case, law, "coefficient", told);
            open = open.max(book);
        }
    }
    assert_eq!((seen, POSTED.len()), (340, 340));
    assert!(open < 1e-9);
    println!("verdict books holds {open:.1e} 1e-9");
}

fn rms(of: &[f64]) -> f64 {
    (of.iter().map(|x| x * x).sum::<f64>() / of.len() as f64).sqrt()
}

fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len() as f64
}

/// Both measured coefficients of a tube. In the paper the turning temperatures of D2 and D3 stand in each other's row: as printed the old tube D3
/// would leave colder than it turned, in steam that is hotter than both. `mended` puts them back.
fn measured(group: &str, number: u32, mended: bool) -> [f64; 2] {
    let own = |number: u32, quantity| {
        fahrenheit(plant(
            &format!("condenser/humboldt-{group}{number}"),
            quantity,
        ))
    };
    let from = match (group, number) {
        ("d", 2) if mended => 3,
        ("d", 3) if mended => 2,
        _ => number,
    };
    Instrumented::new(group, number).coefficients([own(from, "turning"), own(number, "outlet")])
}

fn foretold(group: &str, number: u32, law: &str) -> [f64; 2] {
    let case = format!("humboldt-{group}{number}");
    ["first_pass", "second_pass"].map(|pass| posted(&case, law, pass))
}

/// By how much the forecast misses these tubes, both passes, in parts of the measured coefficient.
fn misses(tubes: &[(&str, u32)], law: &str, mended: bool) -> Vec<f64> {
    let both = |&(group, number): &(&str, u32)| {
        let (own, real) = (
            foretold(group, number, law),
            measured(group, number, mended),
        );
        [own[0] / real[0] - 1.0, own[1] / real[1] - 1.0]
    };
    tubes.iter().flat_map(both).collect()
}

fn verdict(good: bool) -> &'static str {
    if good { "holds" } else { "fails" }
}

/// Judgments 1 to 3. Two fail, and the third fails on the table as it is printed.
#[test]
fn new_tubes_at_humboldt_bay_as_the_documents_say() {
    let distilled = GROUPS.map(|group| (group, 1));
    let sea = GROUPS.map(|group| (group, 2));
    let one = misses(&distilled, "laboratory", false);
    println!(
        "verdict distilled_water {} {:.2} 10 in 100, mean {:+.2}, without D {:.2}",
        verdict(rms(&one) <= 0.10),
        100.0 * rms(&one),
        100.0 * mean(&one),
        100.0 * rms(&one[..6])
    );
    assert!((rms(&one) - 0.1139).abs() < 1e-4);
    for (mended, limit) in [(false, 1.1073), (true, 0.2770)] {
        let two = misses(&sea, "laboratory", mended);
        println!(
            "verdict sea_water {} {:.2} 10 in 100, {}",
            verdict(rms(&two) <= 0.10),
            100.0 * rms(&two),
            if mended { "mended" } else { "as printed" }
        );
        assert!((rms(&two) - limit).abs() < 1e-4);
    }
    // The standard of the Heat Exchange Institute as the authors worked it out.
    let both = distilled.map(|(group, number)| mean(&measured(group, number, false)));
    let own = distilled.map(|(group, number)| mean(&foretold(group, number, "laboratory")));
    let institute = distilled.map(|(group, _)| {
        let better = plant(&format!("condenser/humboldt-{group}"), "cleanliness");
        1.0 / better - 1.0
    });
    let first: Vec<f64> = own.iter().zip(both).map(|(a, b)| a / b - 1.0).collect();
    println!(
        "number institute: FORL {:.2}, the standard {:.2} in 100",
        100.0 * rms(&first),
        100.0 * rms(&institute)
    );
    assert!(rms(&first) < rms(&institute));
    let sixteen = [distilled, sea].concat();
    for mended in [false, true] {
        let own = rms(&misses(&sixteen, "laboratory", mended));
        let flat: Vec<f64> = sixteen
            .iter()
            .flat_map(|&(group, number)| measured(group, number, mended))
            .map(|real| 2_750.0 / real - 1.0)
            .collect();
        println!(
            "verdict two_rivals {} {:.2} against the handbook's {:.2} in 100, {}",
            verdict(own < rms(&flat)),
            100.0 * own,
            100.0 * rms(&flat),
            if mended { "mended" } else { "as printed" }
        );
        assert_eq!(own < rms(&flat), mended);
    }
    for law in ["in_service", "single"] {
        for (words, tubes) in [("distilled", distilled), ("sea water, mended", sea)] {
            let told = misses(&tubes, law, true);
            println!(
                "number new tubes, {law}, {words}: {:.2} in 100, mean {:+.2}",
                100.0 * rms(&told),
                100.0 * mean(&told)
            );
        }
    }
    // What the old tubes would need on them to pass as little heat as they do.
    let mut dirt: Vec<f64> = instrumented()
        .filter(|&(_, number)| number > 2)
        .flat_map(|(group, number)| {
            let (own, real) = (
                foretold(group, number, "laboratory"),
                measured(group, number, true),
            );
            [1.0 / real[0] - 1.0 / own[0], 1.0 / real[1] - 1.0 / own[1]]
        })
        .collect();
    dirt.sort_by(f64::total_cmp);
    println!(
        "number dirt on the old tubes: {:.1} to {:.1} e-5 m2 K/W, the middle {:.1}",
        1e5 * dirt[0],
        1e5 * dirt[dirt.len() - 1],
        1e5 * f64::midpoint(dirt[dirt.len() / 2 - 1], dirt[dirt.len() / 2])
    );
}

/// Judgments 4 to 7. All but the last hold.
#[test]
fn five_loads_of_the_polish_unit_as_the_documents_say() {
    let loads = [1, 2, 3, 4, 5];
    let own =
        |number: u32, quantity: &str| plant(&format!("condenser/poland-200-{number}"), quantity);
    let condenser = polish(IN_SERVICE, brass(), 0.0);
    let real = |by_kpa: f64| {
        loads.map(|number| {
            let steam = Saturation::at_pressure((own(number, "pressure") + by_kpa) * 1e3).unwrap();
            let ends_k = ["inlet", "outlet"].map(|end| own(number, end) + ZERO_C);
            whole(
                &condenser,
                steam.temperature_k,
                ends_k,
                own(number, "water_flow"),
            )
        })
    };
    let true_ones = real(0.0);
    let told = |law: &str, quantity: &str| {
        loads.map(|number| posted(&format!("poland-200-{number}"), law, quantity))
    };
    let parts = |law: &str| {
        let own = told(law, "coefficient");
        [0, 1, 2, 3, 4].map(|i| own[i] / true_ones[i] - 1.0)
    };
    let kpa = |law: &str| {
        let own_pa = told(law, "pressure");
        [0, 1, 2, 3, 4].map(|i| own_pa[i] / 1e3 - own(loads[i], "pressure"))
    };
    let (four, old) = (parts("in_service"), parts("laboratory"));
    println!(
        "verdict whole_condenser {} {:.2} 15 in 100, mean {:+.2}",
        verdict(rms(&four) <= 0.15),
        100.0 * rms(&four),
        100.0 * mean(&four)
    );
    assert!((rms(&four) - 0.1461).abs() < 1e-4);
    let off = kpa("in_service");
    println!(
        "verdict steam_pressure {} {:.3} 0.2 kPa, mean {:+.3}",
        verdict(rms(&off) <= 0.2),
        rms(&off),
        mean(&off)
    );
    assert!((rms(&off) - 0.163).abs() < 1e-3);
    println!(
        "verdict service_beats_laboratory {} {:.2} against {:.2} in 100",
        verdict(rms(&four) < rms(&old)),
        100.0 * rms(&four),
        100.0 * rms(&old)
    );
    assert!((rms(&old) - 0.4912).abs() < 5e-4);
    let authors = loads.map(|number| own(number, "pressure_authors") - own(number, "pressure"));
    println!(
        "verdict authors_formula {} {:.3} against {:.3} kPa",
        verdict(rms(&off) < rms(&authors)),
        rms(&off),
        rms(&authors)
    );
    assert!((rms(&authors) - 0.049).abs() < 1e-3);
    // Too good at every load: the real condenser always passes less heat for each kelvin.
    assert!(four.iter().all(|&miss| miss > 0.0) && off.iter().all(|&miss| miss < 0.0));
    let names = DESIGNS.iter().map(|&(name, _)| name);
    for law in ["laboratory", "metal_45", "little_dirt"]
        .into_iter()
        .chain(names)
    {
        println!(
            "number {law}: coefficient {:.2} in 100, mean {:+.2}; pressure {:.3} kPa",
            100.0 * rms(&parts(law)),
            100.0 * mean(&parts(law)),
            rms(&kpa(law))
        );
    }
    let outlet = told("in_service", "outlet");
    let water = [0, 1, 2, 3, 4].map(|i| outlet[i] - ZERO_C - own(loads[i], "outlet"));
    println!(
        "number outlet: {:.2} K, mean {:+.2}",
        rms(&water),
        mean(&water)
    );
    for by_kpa in [-0.05, 0.05] {
        let moved = real(by_kpa);
        let most = [0, 1, 2, 3, 4].map(|i| 100.0 * (moved[i] / true_ones[i] - 1.0));
        println!(
            "number {by_kpa:+.2} kPa on the gauge: {:+.1} to {:+.1} in 100 on the measured coefficient",
            most[0], most[4]
        );
    }
}

/// Invented sizes: two passes of 12,000 tubes.
fn invented(factor: f64) -> Condenser {
    Condenser {
        tube: Tube {
            outer_m: 0.030,
            inner_m: 0.028,
            metal_w_m_k: 110.0,
            fouling_m2_k_w: 0.0,
        },
        tubes_a_pass: 12_000,
        passes: 2,
        length_m: 9.0,
        factor,
    }
}

/// So much steam, a tenth of it already water, and this cooling water at 2 bar.
fn under(
    factor: f64,
    steam_kg_s: f64,
    cold_c: f64,
    water_kg_s: f64,
) -> Result<CondenserOutlet, CondenserError> {
    let brings = |steam: &Saturation| 0.9 * steam_kg_s * steam.latent_j_kg();
    invented(factor).under(cold_c + ZERO_C, water_kg_s, 2e5, brings)
}

#[test]
fn the_steam_settles_where_the_water_takes_its_heat() {
    for factor in [0.4, bundle(30.0), 1.0] {
        for cold_c in [4.0, 20.0, 33.0] {
            for steam_kg_s in [20.0, 60.0, 120.0] {
                let leaves = under(factor, steam_kg_s, cold_c, 8_000.0).unwrap();
                let steam = Saturation::at_temperature(leaves.steam_k).unwrap();
                let brings_w = 0.9 * steam_kg_s * steam.latent_j_kg();
                assert!((leaves.heat_w / brings_w - 1.0).abs() < 1e-9);
                assert!(leaves.warm_k > cold_c + ZERO_C && leaves.warm_k < leaves.steam_k);
            }
        }
    }
}

#[test]
fn more_steam_warmer_water_and_worse_tubes_need_hotter_steam() {
    let steam_k = |factor, steam_kg_s, cold_c, water_kg_s| {
        under(factor, steam_kg_s, cold_c, water_kg_s)
            .unwrap()
            .steam_k
    };
    let usual = steam_k(0.5, 80.0, 15.0, 8_000.0);
    assert!(steam_k(0.5, 90.0, 15.0, 8_000.0) > usual);
    assert!(steam_k(0.5, 80.0, 16.0, 8_000.0) > usual);
    assert!(steam_k(0.5, 80.0, 15.0, 7_000.0) > usual);
    assert!(steam_k(0.4, 80.0, 15.0, 8_000.0) > usual);
}

#[test]
fn refusals_say_why() {
    let refused = |error: CondenserError| (error.refusal_code(), error);
    let (code, error) = refused(under(0.5, 0.0, 15.0, 8_000.0).unwrap_err());
    assert!(matches!(error, CondenserError::NoSteam { .. }), "{error}");
    assert_eq!(code, Some(106));
    let (code, error) = refused(under(0.5, 3_000.0, 15.0, 8_000.0).unwrap_err());
    assert!(
        matches!(error, CondenserError::TooMuchSteam { .. }),
        "{error}"
    );
    assert_eq!(code, Some(106));
    for (factor, water_kg_s) in [(0.0, 8_000.0), (f64::NAN, 8_000.0), (0.5, 0.0)] {
        let (code, error) = refused(under(factor, 80.0, 15.0, water_kg_s).unwrap_err());
        assert_eq!((code, error), (Some(110), CondenserError::InvalidOperation));
    }
    // So slow that the law for the water inside the tubes ends.
    let (code, error) = refused(under(0.5, 5.0, 15.0, 300.0).unwrap_err());
    assert!(
        matches!(
            error,
            CondenserError::Gas(GasError::OutsideDomain {
                variable: "reynolds",
                ..
            })
        ),
        "{error}"
    );
    assert_eq!(code, Some(106));
}
