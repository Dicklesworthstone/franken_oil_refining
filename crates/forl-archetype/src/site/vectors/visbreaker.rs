//! A visbreaker: a furnace coil cracks a vacuum residue a little, so that it flows and needs less good oil to thin it (plan §17; BD-119). Level 0.
//!
//! The yields are those of one run of Cartagena's refinery. No hydrogen goes in, so the oils share what the residue and the gas leave them. All metals and all
//! nitrogen stay in what is left of the residue, and how much of each that is was measured.

use super::super::crudes::{attributed, heat_record};
use super::super::lump;
use super::super::refinery::plant::plant;
use super::super::refinery::{Basis, DIESEL, H2, More, grams};
use super::{BOILS_C, CARDS, hydrogen, kernel, measured};
use forl_flowsheet::coker::GASES;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{ComponentIx, ProcessStream, StreamInventory};
use forl_flowsheet::yields::{Holds, Product, YieldError, YieldKernel, YieldVector};
use forl_thermo_bridge::naphtha::Lump;
use forl_thermo_bridge::records::propylene;

/// The run in `tests/fixtures/plant/figures.tsv`.
const PLANT: &str = "visbreaker/cartagena";

/// What the run made beside its gas, the lightest first. They stand behind the residue that comes, which is [`DIESEL`], and propylene behind them.
pub const OILS: [&str; 6] = [
    "naphtha",
    "kerosene",
    "atmospheric_gas_oil",
    "light_gas_oil",
    "heavy_gas_oil",
    "residue",
];
const PROPYLENE: ComponentIx = ComponentIx(DIESEL.0 + 1 + OILS.len() as u32);

/// The page prints 22,715 wt% of sulfur in the heavy gas oil. A tenth of that closes the sulfur of all products within 0.2 %.
const SLIPPED: f64 = 10.0;

/// Where the middle of the naphtha boils, °C. It moves only the heat. numbers: assumed
const NAPHTHA_BOILS_C: f64 = 110.0;

fn of(oil: &str, quantity: &str) -> f64 {
    plant(PLANT, &format!("{oil}_{quantity}"))
}

/// wt%.
pub fn sulfur(oil: &str) -> f64 {
    let printed = of(oil, "sulfur");
    if oil == "heavy_gas_oil" {
        printed / SLIPPED
    } else {
        printed
    }
}

/// Kilograms from 100 kg of residue as the page has them: the gas, then [`OILS`]. They add up to more than 100.
pub fn printed() -> [f64; 1 + OILS.len()] {
    let mut all = [plant(PLANT, "gas"); 1 + OILS.len()];
    for (weight, oil) in all[1..].iter_mut().zip(OILS) {
        *weight = plant(PLANT, oil) * of(oil, "density") / of("feed", "density");
    }
    all
}

/// The refinery's molecules with the unit's seven oils and propylene.
pub fn basis() -> Basis {
    let boils_c = |oil: &str| match oil {
        "naphtha" => NAPHTHA_BOILS_C,
        "feed" | "residue" => BOILS_C[0],
        _ => (of(oil, "boils_from") + of(oil, "boils_to")) / 2.0,
    };
    let oils = ["feed"].into_iter().chain(OILS).map(|oil| {
        let record = heat_record(of(oil, "density"), boils_c(oil));
        (format!("visbreaker-{}", oil.replace('_', "-")), record)
    });
    let more = More {
        oils: oils.collect(),
        gases: vec![("propylene".into(), vec![(1, 6), (6, 3)], propylene())],
        liquids: Vec::new(),
    };
    Basis::with_more("visbreaker", PLANT.as_bytes(), Vec::new(), more)
}

/// The run's yields, brought to 100. What the gas is made of was not printed: it is the gas of eight residues in a laboratory's coker.
pub fn yields() -> YieldVector {
    let made = printed();
    let all: f64 = made.iter().sum();
    let weights = GASES.map(|gas| {
        let atoms = [(1, gas.hydrogen), (6, gas.carbon)];
        gas.percent * grams(&atoms)
    });
    let together: f64 = weights.iter().sum();
    let mut products = Vec::new();
    let mut lines = Vec::new();
    for (gas, weight) in GASES.iter().zip(weights) {
        let (name, component) = match (gas.carbon, gas.hydrogen) {
            (0, _) => ("hydrogen".to_owned(), H2),
            (3, 6) => ("propylene".to_owned(), PROPYLENE),
            (carbon, hydrogen) => {
                let paraffin = lump(Lump::Paraffin(carbon as u8));
                (format!("C{carbon}H{hydrogen}"), paraffin)
            }
        };
        products.push(Product {
            name,
            component,
            holds: Holds::Molecules,
        });
        lines.push(made[0] / all * 100.0 * weight / together);
    }
    for ((oil, weight), at) in OILS.into_iter().zip(&made[1..]).zip(DIESEL.0 + 1..) {
        let sulfur = sulfur(oil);
        let stays = f64::from(u8::from(oil == "residue"));
        products.push(Product {
            name: oil.replace('_', " "),
            component: ComponentIx(at),
            holds: Holds::Oil {
                hydrogen: hydrogen(of(oil, "density"), sulfur),
                // Oxygen was not measured and goes with the sulfur.
                beside: [sulfur, stays, sulfur, stays, stays],
            },
        });
        lines.push(weight / all * 100.0);
    }
    measured(of("feed", "density"), products, lines, None)
}

/// The unit for a residue of this gravity. Its products leave at 400 K and a bar.
pub fn visbreaker(basis: &Basis, gravity: f64) -> Result<YieldKernel<'_>, YieldError> {
    kernel(basis, CARDS[3], yields(), gravity, 400.0)
}

/// A metric ton of the run's residue, with its metals.
pub fn feed(basis: &Basis) -> ProcessStream {
    let sulfur = sulfur("feed");
    let [nitrogen, nickel, vanadium] = [("nitrogen", 1.0), ("nickel", 1e4), ("vanadium", 1e4)]
        .map(|(one, by)| of("feed", one) / by);
    let hydrogen = hydrogen(of("feed", "density"), sulfur);
    let carbon = 100.0 - hydrogen - sulfur - nitrogen - nickel - vanadium;
    let held = [carbon, hydrogen, sulfur, nitrogen, 0.0, nickel, vanadium];
    let oil = StreamInventory::new(&basis.layout, [(DIESEL, attributed(1e3, held))], []);
    let oil = oil.expect("an oil of this layout");
    basis.stream(oil, 400.0, 1e5, CaloricPhase::Liquid)
}
