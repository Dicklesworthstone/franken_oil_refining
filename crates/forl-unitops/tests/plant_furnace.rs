//! The heat that reforming tubes take up, against Petrokemija's top-fired furnace at Kutina (Zečević and Bolf 2020).
//!
//! Nothing here is fitted. The paper supplies the tubes, the catalyst, the feed and the temperature of the walls; the rate
//! law, the film and the pressure drop are published correlations; FrankenSim supplies the gas. Printed numbers come from
//! `tests/fixtures/plant/figures.tsv`.
mod plant;

use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::reforming::ReformingGas;
use forl_unitops::smr::kinetics::RateLaw;
use forl_unitops::smr::pellet::{Pellet, PelletSolver};
use forl_unitops::smr::tube::{
    DIAMETER_RATIO_RANGE, Packing, REYNOLDS_RANGE, Station, Stream, Tubes, run_tubes,
};

const REFERENCE: &str = include_str!("../../../tests/fixtures/plant/furnace_reference.tsv");
const STEPS: usize = 100;

fn at(quantity: &str) -> f64 {
    plant::plant("smr/petrokemija", quantity)
}

fn gas() -> ReformingGas {
    ReformingGas::new(&GasData::gri30().unwrap()).unwrap()
}

/// Methane is what the other printed components leave. Argon and helium, 0.01%, count as nitrogen.
fn feed() -> Stream {
    let share = |quantity: &str| at(quantity) / 100.0 * at("feed_flow");
    let (h2, co2) = (share("feed_hydrogen"), share("feed_carbon_dioxide"));
    let n2 = share("feed_nitrogen") + share("feed_argon_helium");
    let ch4 = at("feed_flow") - h2 - co2 - n2;
    Stream {
        kelvin: at("inlet_temperature"),
        pascal: at("inlet_pressure") * 1e5,
        kmol_h: [ch4, 0.0, co2, h2, ch4 * at("steam_to_carbon"), n2],
    }
}

fn tubes() -> Tubes {
    Tubes {
        count: at("tubes"),
        length_m: at("tube_heated_length"),
        inner_m: at("tube_inside_diameter"),
        outer_m: at("tube_outside_diameter"),
        // Of another furnace's alloy. The paper names its alloy and not its conductivity.
        metal: plant::plant("furnace/aguirre", "tube_metal_conductivity"),
    }
}

/// The paper prints one porosity. It serves as that of the pellets and as the void between them. It prints 0.001948 cm as
/// the characteristic length, read here in meters: without their holes its rings would have 2.9 mm of volume over surface.
fn packing() -> Packing {
    let porosity = at("catalyst_porosity");
    Packing {
        pellet: Pellet {
            depth_m: at("catalyst_characteristic_length"),
            density_kg_m3: at("catalyst_bulk_density") / (1.0 - porosity),
            porosity,
            tortuosity: at("catalyst_tortuosity"),
            pore_radius_m: at("catalyst_pore_radius") * 1e-10,
            activity: 1.0,
        },
        outer_m: at("ring_outside_diameter") * 1e-3,
        void: porosity,
    }
}

/// The gas that leaves tubes whose wall has one temperature, in °C.
fn outlet(gas: &ReformingGas, tubes: Tubes, packing: Packing, feed: Stream, wall: f64) -> Station {
    let run = run_tubes(gas, tubes, packing, feed, |_| wall + 273.15, STEPS).unwrap();
    *run.last().unwrap()
}

fn usual(gas: &ReformingGas, wall: f64) -> Station {
    outlet(gas, tubes(), packing(), feed(), wall)
}

fn celsius(station: &Station) -> f64 {
    station.stream.kelvin - 273.15
}

/// Dry percent of methane, carbon monoxide, carbon dioxide and hydrogen.
fn dry([ch4, co, co2, h2, _, n2]: [f64; 6]) -> [f64; 4] {
    let total = ch4 + co + co2 + h2 + n2;
    [ch4, co, co2, h2].map(|flow| 100.0 * flow / total)
}

/// The gas that left the plant, kmol/h, from its feed and the ratio of the three carbon gases in its analysis. The four
/// printed percentages add to 102.35 without nitrogen. The atoms allow 69.5% hydrogen and not the printed 72.23%, and with
/// that the analysis adds to 100, so hydrogen is the one left out here.
fn plant_outlet() -> [f64; 6] {
    let [fed_ch4, _, fed_co2, fed_h2, fed_h2o, n2] = feed().kmol_h;
    let printed =
        ["methane", "carbon_monoxide", "carbon_dioxide"].map(|g| at(&format!("outlet_{g}")));
    let carbon = (fed_ch4 + fed_co2) / printed.iter().sum::<f64>();
    let [ch4, co, co2] = printed.map(|share| share * carbon);
    let (reformed, shifted) = (fed_ch4 - ch4, co2 - fed_co2);
    let h2 = fed_h2 + 3.0 * reformed + shifted;
    [ch4, co, co2, h2, fed_h2o - reformed - shifted, n2]
}

/// Megawatts carried by a stream.
fn megawatts(gas: &ReformingGas, stream: &Stream) -> f64 {
    let enthalpy = gas.caloric(stream.kelvin).unwrap().enthalpy_j;
    let kilojoules = stream.kmol_h.iter().zip(enthalpy).map(|(n, h)| n * h);
    kilojoules.sum::<f64>() / 3.6e6
}

fn assert_within(what: &str, value: f64, [low, high]: [f64; 2]) {
    println!("{what}: {value:.3}");
    assert!(
        (low..=high).contains(&value),
        "{what}: {value} outside [{low}, {high}]"
    );
}

/// `scripts/plant/furnace_reference.py`: other methods and NASA's thermochemistry for the same equations.
#[test]
fn scipy_finds_the_same_pellets_and_tubes() {
    let gas = gas();
    let mut worst = [0.0_f64; 2];
    for line in REFERENCE.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        let (case, depth, quantity) = (cells[0], cells[1], cells[2]);
        let mut known: f64 = cells[3].parse().unwrap();
        if quantity == "bar" {
            known = feed().pascal / 1e5 - known;
        }
        let (value, allowed) = if let Some(kelvin) = case.strip_prefix("pellet-") {
            let kelvin: f64 = kelvin.parse().unwrap();
            let law = RateLaw::at(&gas, kelvin).unwrap();
            let found = PelletSolver::new(packing().pellet)
                .rate(
                    &gas,
                    &law,
                    kelvin,
                    29.5e5,
                    &[0.12, 0.04, 0.055, 0.20, 0.58, 0.005],
                )
                .unwrap();
            let value = match quantity {
                "methane_consumed" => found.made[0],
                "dioxide_made" => found.made[1],
                _ => found.effectiveness,
            };
            worst[0] = worst[0].max((value / known - 1.0).abs());
            (value, 0.01)
        } else {
            // The third case has NASA's viscosities and conductivities in it: see the test after this one.
            let Some(wall) = case
                .strip_prefix("tube-")
                .and_then(|w| w.parse::<f64>().ok())
            else {
                continue;
            };
            let depth: f64 = depth.parse().unwrap();
            let run =
                run_tubes(&gas, tubes(), packing(), feed(), |_| wall + 273.15, STEPS).unwrap();
            let after = run.iter().position(|s| s.depth_m >= depth - 1e-9).unwrap();
            let (a, b) = (&run[after - 1], &run[after]);
            let share = (depth - a.depth_m) / (b.depth_m - a.depth_m);
            let of = |s: &Station| match quantity {
                "kelvin" => s.stream.kelvin,
                // The fall, which says more than the pressure.
                "bar" => (feed().pascal - s.stream.pascal) / 1e5,
                "megawatt" => s.heat_w / 1e6,
                gas => {
                    let place = ["CH4", "CO", "CO2", "H2", "H2O"]
                        .iter()
                        .position(|g| *g == gas);
                    s.stream.kmol_h[place.unwrap()]
                }
            };
            let value = of(a) + share * (of(b) - of(a));
            worst[1] = worst[1].max((value / known - 1.0).abs());
            (value, 0.005)
        };
        assert!(
            (value / known - 1.0).abs() < allowed,
            "{case} {depth} {quantity}: {value}, SciPy {known}"
        );
    }
    println!(
        "largest differences: pellet {:.4}, tube {:.4}",
        worst[0], worst[1]
    );
}

/// The constants in the code are those of the tables, digit for digit.
#[test]
fn the_correlations_are_the_printed_ones() {
    let gas = gas();
    let kelvin = 950.0;
    let law = RateLaw::at(&gas, kelvin).unwrap();
    let bar @ [ch4, co, co2, h2, h2o, _] = [3.5, 1.2, 1.6, 5.9, 17.1, 0.2];
    let xu = |quantity: &str| plant::plant("furnace/xu-froment", quantity);
    let constant = |name: &str, scale: f64, energy: &str| {
        let energy = xu(&format!("{name}_{energy}"));
        xu(&format!("{name}_factor")) * scale * (-energy / (8.314_462_618 * kelvin)).exp()
    };
    let covered = 1.0
        + constant("methane", 1e-4, "heat") * ch4
        + constant("monoxide", 1e-5, "heat") * co
        + constant("hydrogen", 1e-9, "heat") * h2
        + constant("steam", 1e5, "heat") * h2o / h2;
    let [k1, k2, k3] = law.equilibrium;
    let reforming =
        constant("reforming", 1e15, "energy") / h2.powf(2.5) * (ch4 * h2o - h2.powi(3) * co / k1);
    let shift = constant("shift", 1e5, "energy") / h2 * (co * h2o - h2 * co2 / k2);
    let total = constant("total_reforming", 1e14, "energy") / h2.powf(3.5)
        * (ch4 * h2o * h2o - h2.powi(4) * co2 / k3);
    let expected = [reforming + total, shift + total].map(|rate| rate / covered.powi(2));
    for (found, expected) in law.made(&bar).into_iter().zip(expected) {
        assert!((found / expected - 1.0).abs() < 1e-11, "{found} {expected}");
    }

    let leva = |quantity: &str| plant::plant("furnace/leva-grummer", quantity);
    assert_eq!(REYNOLDS_RANGE, ["reynolds_low", "reynolds_high"].map(leva));
    assert_eq!(DIAMETER_RATIO_RANGE[1], leva("diameter_ratio_high"));
    let end = usual(&gas, 840.0);
    let Stream {
        kelvin,
        pascal,
        kmol_h,
    } = end.stream;
    let property = gas.transport(kelvin, pascal, &kmol_h).unwrap();
    let (ring, bore) = (packing().outer_m, tubes().inner_m);
    let mass: f64 = kmol_h
        .iter()
        .zip(gas.molar_mass())
        .map(|(n, m)| n * m / 3.6)
        .sum();
    let area = std::f64::consts::PI / 4.0 * bore * bore * tubes().count;
    let reynolds = ring * mass / area / property.viscosity;
    let film = leva("coefficient") * property.conductivity / bore
        * (-leva("diameter_ratio_exponent") * ring / bore).exp()
        * reynolds.powf(leva("reynolds_exponent"));
    assert!((end.film / film - 1.0).abs() < 1e-11, "{} {film}", end.film);
}

/// Kinetic theory makes steam 12 to 17% too viscous and 22 to 35% too conductive. The two errors nearly cancel in the film.
#[test]
fn measured_viscosities_and_conductivities_would_change_little() {
    let nasa = REFERENCE
        .lines()
        .find_map(|line| line.strip_prefix("tube-840-nasa\t10\tkelvin\t"))
        .unwrap();
    let nasa: f64 = nasa.parse().unwrap();
    let theory = usual(&gas(), 840.0).stream.kelvin;
    assert_within(
        "outlet with NASA's fits, K hotter",
        nasa - theory,
        [0.8, 1.4],
    );
}

/// The plant's tubes take up 82 MW between 500 and 800 °C. The computed ones take up 94 MW, a seventh more, and the gas
/// leaves 24 K hotter with a third less methane.
#[test]
fn the_tubes_take_up_a_seventh_more_heat_than_the_plants_did() {
    let gas = gas();
    let found = usual(&gas, at("skin_temperature"));
    let plant = Stream {
        kelvin: at("outlet_temperature") + 273.15,
        kmol_h: plant_outlet(),
        ..feed()
    };
    let analysis = dry(plant.kmol_h);
    for (share, name) in analysis
        .iter()
        .zip(["methane", "carbon_monoxide", "carbon_dioxide"])
    {
        assert!(
            (share - at(&format!("outlet_{name}"))).abs() < 0.04,
            "{name} {share}"
        );
    }
    assert_within("hydrogen by the atoms, % dry", analysis[3], [69.4, 69.6]);
    let needed = megawatts(&gas, &plant) - megawatts(&gas, &feed());
    assert_within("plant, MW", needed, [82.0, 83.0]);
    let over = found.heat_w / 1e6 / needed;
    assert_within("tubes over plant", over, [1.13, 1.15]);
    let hotter = celsius(&found) - at("outlet_temperature");
    assert_within("outlet hotter than the plant's, K", hotter, [22.0, 26.0]);
    let less = analysis[0] - dry(found.stream.kmol_h)[0];
    assert_within("methane less than the plant's, % dry", less, [3.5, 3.9]);
    let short = found.short_of_equilibrium_k(&gas).unwrap();
    assert_within("short of equilibrium, K", short, [3.5, 5.0]);
    let fall = (feed().pascal - found.stream.pascal) / 1e5;
    assert_within("pressure drop, bar", fall, [1.30, 1.36]);
    assert!(fall > at("ergun_pressure_drop") && fall < at("pressure_drop"));
}

/// The rate law is used outside the conditions it was measured at. With a catalyst a thousand times faster it drops out: the
/// gas is in equilibrium all the way down, and what is left is the film, the metal and the gas data, all in range. That is
/// the most these tubes can take up.
#[test]
fn without_the_rate_law_the_tubes_take_up_a_sixth_more() {
    let gas = gas();
    let mut packing = packing();
    packing.pellet.activity = 1000.0;
    let most = outlet(&gas, tubes(), packing, feed(), at("skin_temperature"));
    let short = most.short_of_equilibrium_k(&gas).unwrap();
    assert_within("short of equilibrium, K", short, [0.0, 0.2]);
    assert_within("most, MW", most.heat_w / 1e6, [95.0, 97.0]);
    assert_within("outlet, °C", celsius(&most), [826.0, 829.0]);
    let used = at("skin_temperature") + 273.15;
    let xu = |quantity: &str| plant::plant("furnace/xu-froment", quantity);
    assert!(used > xu("reforming_high") && at("inlet_pressure") > xu("reforming_pressure_high"));
}

/// In 720 hours the plant cooled its walls from 840 to 860 °C down to 820 to 840 °C, and its outlet fell by 19.5 K. It also
/// changed the steam ratio and does not print by how much, but steam hardly moves the outlet temperature.
#[test]
fn a_cooler_wall_cools_the_outlet_as_it_did_in_the_plant() {
    let gas = gas();
    let wall =
        |when: &str| (at(&format!("wall_low_{when}")) + at(&format!("wall_high_{when}"))) / 2.0;
    let [before, after] =
        ["before", "after"].map(|when| (wall(when), at(&format!("outlet_{when}"))));
    let found = [before, after].map(|(wall, _)| celsius(&usual(&gas, wall)));
    let fell = found[0] - found[1];
    assert_within(
        "outlet fell in the plant, K",
        before.1 - after.1,
        [19.4, 19.6],
    );
    assert_within("outlet fell in the model, K", fell, [19.3, 19.9]);
    // The level is as far off as at the design point, both times.
    for (found, (_, plant)) in found.into_iter().zip([before, after]) {
        assert_within(
            "outlet hotter than the plant's, K",
            found - plant,
            [21.0, 23.5],
        );
    }
    let with_steam = |ratio: f64| {
        let mut feed = feed();
        feed.kmol_h[4] = feed.kmol_h[0] * ratio;
        celsius(&outlet(&gas, tubes(), packing(), feed, after.0))
    };
    let moved = (with_steam(3.8) - with_steam(3.4)).abs();
    assert_within("steam from 3.4 to 3.8 moves it, K", moved, [0.0, 0.3]);
}

/// What the paper leaves open, and what each would do to the outlet.
#[test]
fn the_metal_and_the_shape_of_the_heating_matter_more_than_the_catalyst() {
    let gas = gas();
    let base = usual(&gas, 840.0);
    let shift = |station: Station| celsius(&station) - celsius(&base);
    // Published models of reforming furnaces use 12 and 29.58 W/(m K).
    let poorer = Tubes {
        metal: 12.0,
        ..tubes()
    };
    let poorer = shift(outlet(&gas, poorer, packing(), feed(), 840.0));
    assert_within("metal at 12 W/(m K), K", poorer, [-20.0, -18.0]);
    // The burners stand at the top. The same mean with 40 K between top and bottom:
    let length = tubes().length_m;
    let falling = |z: f64| 1113.15 + 40.0 * (0.5 - z / length);
    let run = run_tubes(&gas, tubes(), packing(), feed(), falling, STEPS).unwrap();
    let tilted = shift(*run.last().unwrap());
    assert_within("wall 40 K hotter at the top, K", tilted, [-11.0, -9.0]);
    // The rate law is extrapolated by 230 K and 15 bar. A tenth of the rate, and ten times:
    for (activity, range) in [(0.1, [-7.5, -6.0]), (10.0, [2.0, 3.5])] {
        let mut packing = packing();
        packing.pellet.activity = activity;
        let station = outlet(&gas, tubes(), packing, feed(), 840.0);
        assert_within(&format!("rate times {activity}, K"), shift(station), range);
    }
    // The volume over surface of rings with wide holes, and with none. The pressure drop hangs on it, the outlet does not.
    for (depth_m, range, bar) in [
        (1.2e-3, [0.5, 1.5], [2.1, 2.3]),
        (2.9e-3, [-2.0, -1.0], [0.8, 1.0]),
    ] {
        let mut packing = packing();
        packing.pellet.depth_m = depth_m;
        let station = outlet(&gas, tubes(), packing, feed(), 840.0);
        assert_within(&format!("depth {depth_m} m, K"), shift(station), range);
        let fall = (feed().pascal - station.stream.pascal) / 1e5;
        assert_within("its pressure drop, bar", fall, bar);
    }
}

/// Atoms and heat close, and every correlation with a range stays inside it from top to bottom.
#[test]
fn every_station_balances_and_stays_in_range() {
    let gas = gas();
    let run = run_tubes(&gas, tubes(), packing(), feed(), |_| 1113.15, 400).unwrap();
    let atoms = |[ch4, co, co2, h2, h2o, n2]: [f64; 6]| {
        [
            ch4 + co + co2,
            4.0 * ch4 + 2.0 * (h2 + h2o),
            co + 2.0 * co2 + h2o,
            n2,
        ]
    };
    let fed = atoms(feed().kmol_h);
    let total = run.last().unwrap().heat_w / 1e6;
    let coldest = run.iter().map(|s| s.stream.kelvin).fold(f64::MAX, f64::min);
    assert_within("cooled at the top, K", feed().kelvin - coldest, [1.8, 2.1]);
    let mut through_wall = 0.0;
    let ring = packing().outer_m / tubes().inner_m;
    assert!(ring < DIAMETER_RATIO_RANGE[1]);
    for pair in run.windows(2) {
        let [above, here] = pair else { unreachable!() };
        for (now, fed) in atoms(here.stream.kmol_h).into_iter().zip(fed) {
            assert!((now / fed - 1.0).abs() < 1e-12);
        }
        let taken = megawatts(&gas, &here.stream) - megawatts(&gas, &run[0].stream);
        assert!((taken - here.heat_w / 1e6).abs() < 1e-7 * total);
        let area = std::f64::consts::PI * tubes().inner_m * tubes().count;
        through_wall += (above.flux + here.flux) / 2.0 * area * (here.depth_m - above.depth_m);
        assert!((REYNOLDS_RANGE[0]..=REYNOLDS_RANGE[1]).contains(&here.reynolds));
        // At the top the reaction takes more heat than the wall gives, and the gas cools.
        assert_eq!(
            here.stream.kelvin > above.stream.kelvin,
            here.depth_m > 0.024
        );
        assert!(here.stream.pascal < above.stream.pascal);
    }
    assert_within(
        "heat through the wall over heat taken up",
        through_wall / 1e6 / total,
        [0.9999, 1.0001],
    );
}

/// A dead slow catalyst works through and through. A fast one works at its skin, by the square root of its activity.
#[test]
fn a_pellet_has_the_two_limits_of_diffusion() {
    let gas = gas();
    let law = RateLaw::at(&gas, 1050.0).unwrap();
    let moles = [0.12, 0.04, 0.055, 0.20, 0.58, 0.005];
    let effectiveness = |activity: f64| {
        let pellet = Pellet {
            activity,
            ..packing().pellet
        };
        let found = PelletSolver::new(pellet).rate(&gas, &law, 1050.0, 29.5e5, &moles);
        found.unwrap().effectiveness
    };
    assert_within("slow", effectiveness(1e-7), [0.999, 1.001]);
    let ratio = effectiveness(1.0) / effectiveness(100.0);
    assert_within("a hundred times faster", ratio, [9.8, 10.2]);
}

#[test]
fn a_tube_outside_a_correlation_is_refused() {
    let gas = gas();
    let refused = |tubes: Tubes, packing: Packing, feed: Stream, wall: f64| {
        let error = run_tubes(&gas, tubes, packing, feed, |_| wall, STEPS).unwrap_err();
        assert_eq!(error.refusal_code(), Some(106));
        match error {
            GasError::OutsideDomain { variable, .. } => variable,
            other => panic!("{other}"),
        }
    };
    let mut fast = feed();
    fast.kmol_h = fast.kmol_h.map(|flow| 2.0 * flow);
    let mut without = feed();
    without.kmol_h[3] = 0.0;
    let wide = Packing {
        outer_m: 0.36 * tubes().inner_m,
        ..packing()
    };
    let inside_out = Tubes {
        inner_m: 1.1 * tubes().outer_m,
        ..tubes()
    };
    let found = [
        refused(tubes(), packing(), fast, 1113.15),
        refused(tubes(), wide, feed(), 1113.15),
        refused(tubes(), packing(), without, 1113.15),
        refused(inside_out, packing(), feed(), 1113.15),
        refused(tubes(), packing(), feed(), 2500.0),
    ];
    println!("{found:?}");
    assert_eq!(
        found,
        [
            "Reynolds number",
            "ring over tube diameter",
            "hydrogen fed (kmol/h)",
            "tube inner diameter (m)",
            "temperature_k",
        ]
    );
}
