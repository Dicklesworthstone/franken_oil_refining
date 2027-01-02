//! The desalter of the refinery from crude: water takes the salt out of the crude, and what leaves warms the water that comes (BD-112.1).
//!
//! ```text
//! crude, its own water and its salt ─┐
//! water at the tank ─────────────────┴─► seven exchangers ─► mixing valve ─► desalter ─► four exchangers ─► the crude's heater
//!                                                                 ▲             │
//! water at the valve ─► exchanger ────────────────────────────────┘             │
//!             brine ◄── exchanger ◄─────────────────────────────────────────────┘
//! ```
//!
//! - **The salt** is that of the crudes themselves: their assay prints 5.3 ppm of sodium for Leona and 25 for Merey, and here all sodium is sodium chloride. The
//!   same page finds three quarters of Leona's and nine tenths of Merey's again in what boils above 650 °F. Salts of calcium and magnesium are not printed.
//! - **The water, and how much of the salt it takes,** are a refinery's in Southeast Asia (`desalter/southeast-asia`): 97.5 %, as its desalter was designed.
//! - **Where it stands:** behind the seventh exchanger. The crude leaves it at 133 °C, between Gothenburg's 126 and Radu's 145. That refinery's own works at
//!   138 to 145 °C. Behind the next exchanger it would be as far above that as it now is below, and there more water stays in the crude.
//! - **Water that stays in the crude** goes through the rest of the train, boils in the crude's heater and comes into the tower as steam. No main pays for it.
//! - **The water at the valve** is warmed by the brine, in an exchanger like all others of the train (`forl_flowsheet::train::UNITS`).
//! - **Left out:** water that the oil dissolves, oil in the brine (that refinery keeps it under 100 ppm), what the vessel loses through its walls and what its
//!   grid takes, caustic, and the acid that salt makes in a heater. All that the laboratory calls water and sediment is water here.
//!
//! numbers: published (tests/fixtures/plant)

use super::deaerator::MAKE_UP_K;
use super::refinery::{Basis, WATER, plant};
use super::{CRUDE_K, WATER_KG, Whole, refinery};
use forl_flowsheet::network::{StreamInventory, det};
use forl_flowsheet::train::{Carrier, UNITS, passes};
use forl_unitops::crude::cuts::WATER_KG_M3;
use forl_unitops::crude::tower::Tower;
use forl_unitops::desalter::{
    DesalterCard, DesalterComponent, DesalterConditions, DesalterDomain, DesalterError,
    DesalterProducts,
};
use forl_unitops::network::TraceAccount;
use std::sync::LazyLock;

pub const CASE: &str = "desalter/southeast-asia";
/// A pound in a thousand barrels, kg/m³.
/// numbers: exact
pub const LB_PER_1000_BBL: f64 = 0.453_592_37 / 158.987_294_928;
/// Kilograms in a kilomole of sodium chloride, and of the sodium in it.
/// numbers: published (IUPAC, abridged standard atomic weights)
pub const SALT_KG: [f64; 2] = [58.44, 22.990];
/// Sodium and chlorine, grams per mole. The refinery's books hold neither.
/// numbers: published (IUPAC, abridged standard atomic weights)
const IN_SALT: [(u8, f64); 2] = [(11, SALT_KG[1]), (17, SALT_KG[0] - SALT_KG[1])];
/// The most of the salt that any desalter takes out (planning/research/R6, §7.2).
/// numbers: published (planning/research/R6)
const MOST: f64 = 0.99;
/// The shares of the card are counted in so many parts.
/// numbers: solver
const PARTS: u64 = 1_000_000_000;
/// Halvings of the range in which the desalter's temperature lies.
/// numbers: solver
const HALVINGS: usize = 60;

/// Both ends of a range that the refinery prints.
pub fn range(quantity: &str) -> [f64; 2] {
    let ends = |row: plant::Figure| {
        let (low, high) = row.printed.split_once('-')?;
        Some([low.parse().ok()?, high.parse().ok()?])
    };
    let found = plant::figures()
        .into_iter()
        .find(|row| row.case == CASE && row.quantity == quantity);
    let found = found.and_then(ends);
    found.unwrap_or_else(|| panic!("no range: {CASE} {quantity}"))
}

/// The water around the desalter, kg/h.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waters {
    /// What the crude brings.
    pub own: f64,
    /// Put into the crude at its tank, and before the mixing valve. The upper ends of both printed ranges add up to the 8 % that the refinery prints.
    pub wash: [f64; 2],
    /// What stays in the crude behind the desalter.
    pub carried: f64,
}

/// For a cubic meter of crude.
static ONE: LazyLock<Waters> = LazyLock::new(|| {
    let kg = |percent: f64| percent / 100.0 * WATER_KG_M3;
    let [_, tank] = range("wash_water_at_battery_limit");
    Waters {
        own: kg(plant::plant(CASE, "water_and_sediment_in_design")),
        wash: [tank, plant::plant(CASE, "wash_water") - tank].map(kg),
        carried: kg(plant::plant(CASE, "water_and_sediment_out")),
    }
});

impl Waters {
    /// For so much crude, m³/h.
    pub fn of(crude_m3_h: f64) -> Self {
        let one = &*ONE;
        Self {
            own: one.own * crude_m3_h,
            wash: one.wash.map(|kg| kg * crude_m3_h),
            carried: one.carried * crude_m3_h,
        }
    }

    /// For the crude of this tower, whose feed brings the water that the desalter left in it.
    pub fn before(tower: &Tower) -> Self {
        Self {
            carried: tower.feed_steam_kg_h,
            ..Self::of(tower.feed_steam_kg_h / ONE.carried)
        }
    }

    /// All that is in the crude on its way to the desalter.
    pub fn arrives(&self) -> f64 {
        self.own + self.wash[0]
    }

    pub fn brine(&self) -> f64 {
        self.arrives() + self.wash[1] - self.carried
    }
}

/// What the desalter did with the heat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Washed {
    pub waters: Waters,
    /// The crude and the brine as they leave the desalter.
    pub kelvin: f64,
    /// The water at the valve, warmed by the brine, and the brine behind it.
    pub wash_k: f64,
    pub brine_k: f64,
    /// The heat that the brine gave back, J/h.
    pub joule_h: f64,
}

impl Washed {
    /// The heat that leaves the refinery with the brine, J/h: what it holds in the end, less what its water held as it came.
    pub fn lost_j_h(&self) -> f64 {
        let waters = &self.waters;
        let held = |kg_h: f64, kelvin: f64| Carrier::water(kg_h).joule_h(kelvin);
        let came =
            held(waters.own - waters.carried, CRUDE_K) + held(waters.wash.iter().sum(), MAKE_UP_K);
        held(waters.brine(), self.brine_k) - came
    }
}

/// `oil` comes with the water of [`Waters::arrives`] and is `arrives_k` warm.
pub fn wash(waters: Waters, oil: Carrier, arrives_k: f64) -> Washed {
    let came_j = oil.with_water(waters.arrives()).joule_h(arrives_k);
    let all = oil.with_water(waters.arrives() + waters.wash[1]);
    let [cold, brine] = [waters.wash[1], waters.brine()].map(Carrier::water);
    let warmed = |kelvin: f64| {
        let given = passes(brine, cold, [kelvin, MAKE_UP_K], UNITS);
        (given, cold.kelvin(cold.joule_h(MAKE_UP_K) + given))
    };
    let (mut low, mut high) = (MAKE_UP_K, arrives_k);
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(low, high);
        if all.joule_h(middle) < came_j + cold.joule_h(warmed(middle).1) {
            low = middle;
        } else {
            high = middle;
        }
    }
    let kelvin = f64::midpoint(low, high);
    let (joule_h, wash_k) = warmed(kelvin);
    Washed {
        waters,
        kelvin,
        wash_k,
        brine_k: brine.kelvin(brine.joule_h(kelvin) - joule_h),
        joule_h,
    }
}

/// The salt of an hour, kg.
#[derive(Debug)]
pub struct Salt {
    pub came: f64,
    pub stays: f64,
    pub leaves: f64,
    /// The crude and the brine, counted to the nanomole.
    pub products: DesalterProducts,
}

/// Washes the salt out of an hour's crude, if somebody measured its sodium. The card's one free number is set so that the other refinery's crude with the salt of
/// its design would keep what that one prints as the most.
pub fn salt(basis: &Basis, whole: &Whole<'_>) -> Result<Option<Salt>, DesalterError> {
    let layout = &basis.layout;
    let Some(sodium_ppm) = super::assay(basis).sodium_ppm() else {
        return Ok(None);
    };
    let waters = Waters::before(&whole.front.tower.inner().operation().tower);
    let crude_kg_h: f64 = whole.tower.slices.kg_h.iter().sum();
    let nmol = sodium_ppm / 1e6 * crude_kg_h / SALT_KG[1] * 1e12;
    let [came, stays] = ["salt_in_design", "salt_out_at_most"].map(|q| plant::plant(CASE, q));

    let water = |kg: f64| basis.molecules([(WATER, kg / WATER_KG)]);
    let oil = whole.inlets("TOWER")[0].inventory.clone();
    let wet = StreamInventory::mix(layout, &[oil, water(waters.own)]);
    let wet = wet.map_err(DesalterError::Inventory)?;
    let rows = wet.rows().iter().map(|(ix, amount)| (*ix, *amount));
    let traces = [(TraceAccount::SodiumChloride, nmol.round() as i64)];
    let crude = StreamInventory::new(layout, rows, traces).map_err(DesalterError::Inventory)?;
    let wash = water(waters.wash.iter().sum());

    let weights = basis.weights_with(&IN_SALT);
    let kg = |of: &StreamInventory| {
        let elements = of.elements(layout).map_err(DesalterError::Inventory)?;
        let found = weights.mass_fg(&elements);
        Ok(found.map_err(DesalterError::Inventory)? as f64)
    };
    let ratio = kg(&wash)? / kg(&crude)?;
    let wanted = 1.0 - stays / came;
    let coefficient = -det::ln(1.0 - wanted / MOST) / ratio;
    let components = layout.slots().iter().map(|(ix, _)| {
        let water = *ix == WATER;
        let route = if water {
            DesalterComponent::Water
        } else {
            DesalterComponent::Oil
        };
        (*ix, route)
    });
    let as_printed = [1.0; 2];
    let carried = waters.carried / (waters.carried + waters.brine());
    let card = DesalterCard::new(
        layout,
        components,
        [],
        [],
        MOST,
        coefficient,
        PARTS,
        DesalterDomain {
            // Nobody printed how much salt another amount of water leaves.
            wash_mass_ratio: [0.99 * ratio, 1.01 * ratio],
            temperature_factor: as_printed,
            mixing_factor: as_printed,
            compatibility_factor: as_printed,
            water_carryover: [0.0, 1.0],
            oil_undercarry: [0.0; 2],
        },
    )?;
    let conditions = DesalterConditions {
        temperature_factor: 1.0,
        mixing_factor: 1.0,
        compatibility_factor: 1.0,
        water_carryover: carried,
        oil_undercarry: 0.0,
    };
    let products = card.run(layout, &weights, &crude, &wash, conditions)?;
    let held = |of: &StreamInventory| {
        let nmol = of.traces().get(&TraceAccount::SodiumChloride);
        nmol.map_or(0.0, |nmol| *nmol as f64 / 1e12 * SALT_KG[0])
    };
    Ok(Some(Salt {
        came: held(&crude),
        stays: held(&products.desalted_crude),
        leaves: held(&products.brine),
        products,
    }))
}

/// The desalter as a line of the refinery's report.
pub fn line(basis: &Basis, whole: &Whole<'_>) -> refinery::Line {
    let found = salt(basis, whole).expect("salt in the crude");
    let train =
        super::preheat::preheat(whole).expect("a train between towers that have been solved");
    let Washed { waters, .. } = train.washed;
    let mut values = vec![
        ("temperature_c", train.washed.kelvin - 273.15),
        (
            "water_washed_with_t_h",
            waters.wash.iter().sum::<f64>() / 1e3,
        ),
        ("water_at_the_valve_c", train.washed.wash_k - 273.15),
        ("brine_t_h", waters.brine() / 1e3),
        ("brine_c", train.washed.brine_k - 273.15),
        ("water_in_the_crude_t_h", waters.carried / 1e3),
    ];
    if let Some(salt) = found {
        let crude_m3_h = whole.tower.slices.m3_h();
        let lb = |kg: f64| kg / crude_m3_h / LB_PER_1000_BBL;
        let residue: f64 = whole.tower.tower.residue.cuts.iter().sum();
        let sodium = salt.stays * SALT_KG[1] / SALT_KG[0] / residue * 1e6;
        values.extend([
            ("salt_in_lb_1000bbl", lb(salt.came)),
            ("salt_left_lb_1000bbl", lb(salt.stays)),
            ("sodium_in_the_residue_ppm", sodium),
        ]);
    }
    refinery::Line {
        unit: "DESALTER",
        model: "the crudes' own sodium as salt, and the water of a refinery in Southeast Asia, which takes 97.5 % of it as that one was designed to",
        level: 1,
        values,
        seconds: 0.0,
    }
}
