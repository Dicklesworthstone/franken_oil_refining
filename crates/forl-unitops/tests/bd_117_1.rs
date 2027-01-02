//! What a reforming tube bears (BD-117.1): the heat of its wall and the carbon in its gas. The reactions, the purifier and the header have their own tests.
//!
//! The steels' stresses are read from a printed table, the tubes from Petrokemija's furnace at Kutina (Zečević and Bolf 2020).
mod plant;

use forl_thermo_bridge::gas::{GasData, GasError};
use forl_thermo_bridge::records::graphite_free_energy;
use forl_thermo_bridge::reforming::ReformingGas;
use forl_unitops::network::limits::Origin;
use forl_unitops::network::published::ModelError;
use forl_unitops::network::published::reactors::{ReactorModel, ReformingTubes};
use forl_unitops::smr::limits::{Rupture, carbon_activity};
use forl_unitops::smr::pellet::Pellet;
use forl_unitops::smr::tube::{Packing, Stream, Tubes};

fn at(quantity: &str) -> f64 {
    plant::plant("smr/petrokemija", quantity)
}

fn steel(name: &str) -> Rupture {
    Rupture {
        after_100_000_h: [800, 900].map(|celsius| {
            let stress = plant::plant(name, &format!("rupture_stress_{celsius}_degc"));
            [f64::from(celsius) + 273.15, stress * 1e6]
        }),
    }
}

/// Methane with so much steam for each carbon atom that can be reformed.
fn feed(steam_to_carbon: f64) -> [f64; 6] {
    let share = |quantity: &str| at(quantity) / 100.0 * at("feed_flow");
    let (h2, co2) = (share("feed_hydrogen"), share("feed_carbon_dioxide"));
    let n2 = share("feed_nitrogen") + share("feed_argon_helium");
    let ch4 = at("feed_flow") - h2 - co2 - n2;
    [ch4, 0.0, co2, h2, ch4 * steam_to_carbon, n2]
}

fn tubes() -> ReformingTubes {
    let porosity = at("catalyst_porosity");
    ReformingTubes {
        gas: ReformingGas::new(&GasData::gri30().unwrap()).unwrap(),
        tubes: Tubes {
            count: at("tubes"),
            length_m: at("tube_heated_length"),
            inner_m: at("tube_inside_diameter"),
            outer_m: at("tube_outside_diameter"),
            metal: plant::plant("furnace/aguirre", "tube_metal_conductivity"),
        },
        packing: Packing {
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
        },
        inlet_k: at("inlet_temperature"),
        inlet_pa: at("inlet_pressure") * 1e5,
        wall_k: at("skin_temperature") + 273.15,
        steel: steel("steel/hp40"),
        steps: 100,
    }
}

#[test]
fn a_tube_wall_may_be_as_hot_as_its_steel_lasts_100_000_hours() {
    let furnace = tubes();
    let stress = furnace.tubes.hoop_pa(furnace.inlet_pa);
    // 30.5 bar in 85 mm between walls of 12.5 mm.
    assert!((stress / 1e6 - 3.05 * 97.5 / 25.0).abs() < 1e-9, "{stress}");
    let [plain, older] =
        ["steel/hp40", "steel/hk40"].map(|name| steel(name).hottest_k(stress).unwrap() - 273.15);
    println!(
        "told {:.2} MPa: HP40 lasts up to {plain:.1} degC, HK40 up to {older:.1}",
        stress / 1e6
    );
    // By hand: 800 + 100 ln(16/11.895) / ln(16/10), and the same with 23.4 and 10.9.
    assert!(
        (plain - 863.1).abs() < 0.1 && (older - 888.6).abs() < 0.1,
        "{plain} {older}"
    );
    // The plant ran at 840 to 860 and calls that severe. It was told to stay at 820 to 840.
    assert!(at("wall_high_after") < at("wall_high_before") && at("wall_high_before") < plain);

    let run = furnace.run(&feed(at("steam_to_carbon"))).unwrap();
    let wall = run
        .limits
        .iter()
        .find(|one| one.name == "tube-wall")
        .unwrap();
    assert_eq!(wall.origin, Origin::Physical);
    assert_eq!(wall.value(), furnace.wall_k);
    // Of all that holds the tubes back this is the nearest.
    assert!(run.limits.iter().all(|one| wall.room() <= one.room()));

    let most = wall.supported()[1];
    let with = |wall_k: f64| ReformingTubes { wall_k, ..tubes() }.run(&feed(at("steam_to_carbon")));
    assert!(with(most).is_ok());
    let refused = with(most + 1e-6).unwrap_err();
    assert!(
        matches!(refused, ModelError::BeyondEnvelope { variable, .. } if variable == wall.variable),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), Some(110));
}

#[test]
fn a_steel_is_not_asked_beyond_what_is_printed_of_it() {
    let hp40 = steel("steel/hp40");
    let [[cool, strong], [hot, weak]] = hp40.after_100_000_h;
    assert_eq!(hp40.hottest_k(strong).unwrap(), cool);
    assert!((hp40.hottest_k(weak).unwrap() - hot).abs() < 1e-9);
    // Hardly any stress: still not hotter than the table goes.
    assert_eq!(hp40.hottest_k(1.0).unwrap(), hot);
    for stress in [strong * (1.0 + 1e-9), 0.0, -1.0, f64::NAN] {
        let refused = hp40.hottest_k(stress).unwrap_err();
        assert_eq!(refused.refusal_code(), Some(106), "{stress}");
    }
    // The steel belongs to the unit's card: other steel, other card.
    let older = ReformingTubes {
        steel: steel("steel/hk40"),
        ..tubes()
    };
    assert_ne!(older.identity_bytes(), tubes().identity_bytes());
    // Thinner walls and more pressure both bring the limit down.
    let thick = tubes().tubes;
    let thin = Tubes {
        outer_m: 0.105,
        ..thick
    };
    let hottest = |tubes: Tubes, bar: f64| hp40.hottest_k(tubes.hoop_pa(bar * 1e5)).unwrap();
    assert!(hottest(thin, 30.5) < hottest(thick, 30.5));
    assert!(hottest(thick, 35.0) < hottest(thick, 30.5));
}

/// Graphite's own free energy, and the two temperatures at which its reactions turn: both are textbook numbers.
#[test]
fn graphite_stands_on_the_scale_of_the_gases() {
    // NASA's printed record, worked out apart from this crate, gives -1720.239 J/mol at 300 K, of which 15.835 are heat.
    let free = graphite_free_energy(300.0).unwrap();
    assert!((free + 1_720.239).abs() < 0.01, "{free}");
    // CODATA's entropy at 298.15 K is 5.74 +- 0.10 J/(mol K), and 1.85 K more add 0.053.
    let entropy = (15.835 - free) / 300.0;
    assert!((entropy - 5.74 - 0.053).abs() < 0.10, "{entropy}");
    let gas = ReformingGas::new(&GasData::gri30().unwrap()).unwrap();
    let turns = |change: [f64; 6], solid: f64| {
        let free = |kelvin: f64| {
            let gibbs = gas.caloric(kelvin).unwrap().gibbs_j;
            let gases: f64 = change.iter().zip(&gibbs).map(|(n, g)| n * g).sum();
            gases + solid * graphite_free_energy(kelvin).unwrap()
        };
        let sign = free(600.0).signum();
        (600_i32..1400)
            .find(|kelvin| free(f64::from(*kelvin)).signum() != sign)
            .unwrap()
    };
    let cracking = turns([-1.0, 0.0, 0.0, 2.0, 0.0, 0.0], 1.0);
    let boudouard = turns([0.0, -2.0, 1.0, 0.0, 0.0, 0.0], 1.0);
    println!("told CH4 = C + 2 H2 turns at {cracking} K, 2 CO = C + CO2 at {boudouard} K");
    // NASA's own records for the gases as well give 819 and 974 K.
    assert!((cracking - 819).abs() <= 3 && (boudouard - 974).abs() <= 3);
}

/// Carbon activities at rest for 30 bar, solved apart from this crate with NASA's nine-term records of all gases.
const APART: [(f64, f64, f64); 8] = [
    (3.6, 500.0, 0.2188),
    (3.6, 700.0, 0.2637),
    (3.6, 840.0, 0.1773),
    (2.5, 700.0, 0.3727),
    (1.5, 700.0, 0.5859),
    (1.0, 600.0, 0.7180),
    (1.0, 800.0, 0.8457),
    (1.0, 900.0, 0.7731),
];

#[test]
fn a_second_calculation_finds_the_same_carbon() {
    let gas = ReformingGas::new(&GasData::gri30().unwrap()).unwrap();
    for (steam, celsius, apart) in APART {
        let stream = Stream {
            kelvin: celsius + 273.0,
            pascal: 30.0e5,
            kmol_h: feed(steam),
        };
        let found = carbon_activity(&gas, &stream).unwrap();
        println!("told {steam} steam at {celsius} degC: {found:.4}, apart {apart}");
        assert!((found / apart - 1.0).abs() < 0.02, "{found} {apart}");
    }
}

#[test]
fn too_little_steam_lays_carbon_down() {
    let furnace = tubes();
    let carbon = |steam: f64| {
        let run = furnace.run(&feed(steam))?;
        let one = run
            .limits
            .into_iter()
            .find(|one| one.name == "carbon-activity");
        Ok::<_, ModelError>(one.expect("the tubes tell of it"))
    };
    let usual = carbon(at("steam_to_carbon")).unwrap();
    assert_eq!(usual.origin, Origin::Physical);
    assert!(usual.holds() && usual.room() > 0.7, "{usual:?}");
    // What counts is the worst place, near 700 degC, and not the outlet, where the second calculation has less than 0.2.
    assert!((usual.value() - 0.264).abs() < 0.005, "{usual:?}");
    let values: Vec<_> = [3.6, 2.5, 1.5, 1.0]
        .map(|steam| carbon(steam).unwrap().value())
        .into();
    assert!(values.is_sorted(), "{values:?}");
    let (mut low, mut high) = (0.5, 1.0);
    while high - low > 1e-4 {
        let middle = (low + high) / 2.0;
        if carbon(middle).is_ok() {
            high = middle;
        } else {
            low = middle;
        }
    }
    println!("told least steam for each carbon: {high:.3}; activities {values:.4?}");
    // The worst place is near 800 degC. The second calculation puts it at 0.838 there.
    assert!((high - 0.84).abs() < 0.02, "{high}");
    let refused = carbon(low).unwrap_err();
    assert!(
        matches!(refused, ModelError::BeyondEnvelope { .. }),
        "{refused:?}"
    );
    assert_eq!(refused.refusal_code(), Some(110));
}

/// The gas at rest is a gas at rest: both ways to carbon ask for the same.
#[test]
fn methane_and_monoxide_agree_on_the_carbon() {
    let gas = ReformingGas::new(&GasData::gri30().unwrap()).unwrap();
    // A gas that has run backward and one that has run forward to the same rest have one activity.
    let start = feed(2.0);
    for (methane, dioxide) in [(0.3, 0.1), (0.9, 0.5), (0.6, 0.6)] {
        let (x, y) = (methane * start[0], dioxide * start[0]);
        let moved = [
            start[0] - x,
            start[1] + x - y,
            start[2] + y,
            start[3] + 3.0 * x + y,
            start[4] - x - y,
            start[5],
        ];
        let [there, here] = [start, moved].map(|kmol_h| {
            let stream = Stream {
                kelvin: 1050.0,
                pascal: 25.0e5,
                kmol_h,
            };
            carbon_activity(&gas, &stream).unwrap()
        });
        assert!((there / here - 1.0).abs() < 1e-9, "{there} {here}");
    }
    let cold = Stream {
        kelvin: 400.0,
        pascal: 25.0e5,
        kmol_h: start,
    };
    assert!(matches!(
        carbon_activity(&gas, &cold),
        Err(GasError::OutsideDomain { .. })
    ));
}
