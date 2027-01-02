//! From salty crude to the furnace, in the order of a plant: water takes the salt, hot streams warm the crude, dirt grows on their exchangers, and the furnace
//! burns what they no longer give (BD-112.1).
//!
//! Each part has tests of its own (`bd_112_desalter.rs`, `desalter_limits.rs`, `bd_112_fouling.rs`, `bd_112_preheat.rs`, `bd_112_heater.rs`). Here they work on
//! the same crude. All numbers are invented. What a real crude and a real desalter's water do stands in `forl-archetype`'s `site::desalter`.

use forl_balance::energy::EnergyCard;
use forl_stream::energy::EnthalpyReferenceId;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::{FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SimDurationNs, SpeciesToken, UnitCardId, UnitCardRef,
};
use forl_unitops::desalter::{
    DesalterCard, DesalterComponent, DesalterConditions, DesalterDomain, DesalterProducts,
};
use forl_unitops::fouling::{FoulingCard, FoulingConditions, FoulingForm, FoulingState};
use forl_unitops::heater::{
    Efficiency, ExchangerCard, FurnaceCard, HeaterError, PreheatStage, SensibleFlow, run_preheat,
};

const WATER: ComponentIx = ComponentIx(0);
const OIL: ComponentIx = ComponentIx(1);
const DAY: SimDurationNs = SimDurationNs(86_400_000_000_000);
/// Atoms of chlorine in each crude of the pair, nmol. That is 280 ppm of the oil.
const CHLORINE: i64 = 1_000;

fn digest(tag: &[u8]) -> Digest32 {
    Digest32::of("bd-112-1", tag)
}

fn crude_with(layout: &ComponentLayout, trace: TraceAccount) -> StreamInventory {
    let oil = MaterialAmount::Attributed {
        bulk_umol: [9_000, 18_000, 0, 0, 0, 0, 0],
        ash_ug: 0,
    };
    StreamInventory::new(layout, [(OIL, oil)], [(trace, CHLORINE)]).unwrap()
}

/// Washes a crude whose only trace is `trace` with a tenth of its weight of water. `coefficient` is the card's.
fn washed(trace: TraceAccount, coefficient: f64) -> DesalterProducts {
    let reference = || DependencyRef {
        kind: ReferenceKind::parse("synthetic-desalter").unwrap(),
        digest: digest(b"basis"),
    };
    let water = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2O").unwrap(),
        atoms: vec![(1, 2), (8, 1)].into(),
        standard_state: ReferenceKind::parse("fixture-phase").unwrap(),
    };
    let oil = ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse("oil-cut").unwrap(),
        characterization: reference(),
    };
    let layout = ComponentLayout::new(reference(), vec![(WATER, water), (OIL, oil)]).unwrap();
    let masses = [1, 6, 8, 11, 17].into_iter().zip([1, 12, 16, 23, 35]);
    let masses: Vec<(u8, i64)> = masses.map(|(z, g)| (z, g * 1_000_000)).collect();
    let weights = AtomicWeights::new(digest(b"basis"), &masses).unwrap();
    let card = DesalterCard::new(
        &layout,
        [
            (WATER, DesalterComponent::Water),
            (OIL, DesalterComponent::Oil),
        ],
        [],
        [],
        0.995,
        coefficient,
        1_000_000_000,
        DesalterDomain {
            wash_mass_ratio: [0.0, 1.0],
            temperature_factor: [1.0; 2],
            mixing_factor: [1.0; 2],
            compatibility_factor: [1.0; 2],
            water_carryover: [0.0, 1.0],
            oil_undercarry: [0.0, 1.0],
        },
    )
    .unwrap();
    let crude = crude_with(&layout, trace);
    let water = MaterialAmount::Species {
        umol: 700,
        carry_nmol: 0,
    };
    let wash = StreamInventory::new(&layout, [(WATER, water)], []).unwrap();
    let conditions = DesalterConditions {
        temperature_factor: 1.0,
        mixing_factor: 1.0,
        compatibility_factor: 1.0,
        water_carryover: 0.04,
        oil_undercarry: 0.0,
    };
    let products = card.run(&layout, &weights, &crude, &wash, conditions);
    let products = products.unwrap();
    let out = [products.desalted_crude.clone(), products.brine.clone()];
    let [came, left] =
        [&[crude, wash], &out].map(|streams| StreamInventory::mix(&layout, streams).unwrap());
    assert_eq!(came, left);
    assert_eq!(came.traces(), left.traces());
    products
}

/// G-PS-01's pair: as much chlorine in both crudes, as salt in one and bound to the oil in the other, and the same desalter.
#[test]
fn the_same_chlorine_leaves_with_the_water_as_salt_and_stays_in_the_oil_otherwise() {
    let organic = TraceAccount::OrganicChlorine(OIL);
    let held = |stream: &StreamInventory, trace| stream.traces().get(&trace).copied().unwrap_or(0);
    let salty = washed(TraceAccount::SodiumChloride, 30.0);
    let bound = washed(organic, 30.0);
    let [salt_point, oil_point] = [&salty, &bound].map(|one| one.point.unwrap());
    // The salt's sodium weighs a little, and so the salty crude gets a little less water for its weight.
    let apart = salt_point.salt_efficiency - oil_point.salt_efficiency;
    assert!(apart < 0.0 && apart > -1e-4, "{apart}");
    assert!(!salt_point.efficiency_clipped && salt_point.salt_efficiency < 0.99);

    let taken = held(&salty.brine, TraceAccount::SodiumChloride);
    let wanted = salt_point.salt_efficiency * CHLORINE as f64;
    assert!((taken as f64 - wanted).abs() <= 1.0, "{taken} {wanted}");
    assert!(taken > CHLORINE * 9 / 10);
    assert_eq!(held(&bound.desalted_crude, organic), CHLORINE);
    assert_eq!(held(&bound.brine, organic), 0);

    // More water than the card's best takes no more than the cap, and the receipt says that it was capped.
    let best = washed(TraceAccount::SodiumChloride, 1e4);
    let point = best.point.unwrap();
    assert!(point.efficiency_clipped && point.raw_salt_efficiency > 0.99);
    assert_eq!(point.salt_efficiency, 0.99);
    let stays = held(&best.desalted_crude, TraceAccount::SodiumChloride);
    assert_eq!(stays, CHLORINE / 100);
}

fn enthalpy(reference: EnthalpyReferenceId, joules: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(reference, 0),
        SensibleEnthalpy::on_reference(reference, joules),
        ResidualEnthalpy::on_reference(reference, 0),
        reference,
    )
    .unwrap()
}

/// A stream that holds a megajoule for each kelvin above 300.
fn flow(reference: EnthalpyReferenceId, kelvin: f64) -> SensibleFlow {
    let joules = ((kelvin - 300.0) * 1e6) as i64;
    SensibleFlow::new(reference, kelvin, 1e6, enthalpy(reference, joules)).unwrap()
}

/// Two exchangers and a furnace. The first runs so cool that no dirt stays on it. The second gets dirty.
struct Plant {
    energy: EnergyCard,
    reference: EnthalpyReferenceId,
    fouling: FoulingCard,
}

/// Of each day: the crude as it comes to the furnace, K, what the exchangers gave, and what the furnace gives and burns, J/s.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Found {
    inlet_k: f64,
    recovered: i64,
    absorbed: i64,
    fuel: i64,
}

const HOT_K: [f64; 2] = [420.0, 640.0];
const OUTLET_K: f64 = 640.0;

impl Plant {
    fn new() -> Self {
        let reference = EnthalpyReferenceId(digest(b"enthalpy"));
        let card = UnitCardRef {
            id: UnitCardId::parse("card:preheat:l1:test@0.1.0").unwrap(),
            digest: digest(b"card"),
        };
        // About a thousandth of a m² K/W in a year at the hot exchanger, and none at the cool one.
        let form = FoulingForm::EbertPanchal1997 { beta: -0.88 };
        Self {
            energy: EnergyCard::new(card, reference, 0).unwrap(),
            reference,
            fouling: FoulingCard::new(form, 42.0, 68_000.0, 1e-13, 1e-5, 4e-5).unwrap(),
        }
    }

    fn conditions(&self, place: usize, crude_k: f64) -> FoulingConditions {
        FoulingConditions {
            reynolds: 20_000.0,
            prandtl: 10.0,
            bulk_temperature_k: crude_k,
            wall_temperature_k: f64::midpoint(crude_k, HOT_K[place]),
            wall_shear_pa: 8.0,
            compatibility_multiplier: 1.0,
        }
    }

    fn stages(&self, dirt: [f64; 2]) -> [PreheatStage; 2] {
        std::array::from_fn(|i| PreheatStage {
            card: ExchangerCard::new(1_000.0, 800.0, 200.0, 700.0).unwrap(),
            hot_inlet: flow(self.reference, HOT_K[i]),
            fouling_resistance_m2_k_per_w: dirt[i],
        })
    }

    fn run(&self, dirt: &[FoulingState; 2]) -> Found {
        let crude = flow(self.reference, 310.0);
        let dirt = dirt.each_ref().map(|one| one.resistance_m2_k_per_w());
        let train = run_preheat(&self.energy, crude, &self.stages(dirt), 1).unwrap();
        assert_eq!(train.energy.residual_j, 0);
        let furnace = FurnaceCard::new(Efficiency::new(4, 5).unwrap(), 400_000_000, 700.0);
        let hot = enthalpy(self.reference, ((OUTLET_K - 300.0) * 1e6) as i64);
        let fired = furnace
            .unwrap()
            .run(&self.energy, train.crude_outlet, hot, OUTLET_K, 1)
            .unwrap();
        assert_eq!(fired.energy.residual_j, 0);
        Found {
            inlet_k: train.crude_outlet.temperature_k(),
            recovered: train.recovered_heat_j,
            absorbed: fired.absorbed_heat_j,
            fuel: fired.fuel_heat_j,
        }
    }
}

#[test]
fn the_furnace_burns_what_dirty_exchangers_no_longer_give() {
    let plant = Plant::new();
    let clean = plant.fouling.state(1e-5).unwrap();
    let mut dirt = [clean, clean];
    let start = plant.run(&dirt);
    let mut before = start;
    for day in 1..=365 {
        // The crude meets the cool exchanger first.
        let crude_k = [310.0, 359.0];
        for (place, state) in dirt.iter_mut().enumerate() {
            let conditions = plant.conditions(place, crude_k[place]);
            plant.fouling.advance(state, &conditions, DAY).unwrap();
        }
        let now = plant.run(&dirt);
        assert!(now.inlet_k < before.inlet_k, "day {day}");
        assert!(now.fuel > before.fuel, "day {day}");
        // Each joule that the train no longer gives comes from the furnace.
        assert_eq!(
            now.absorbed + now.recovered,
            start.absorbed + start.recovered
        );
        before = now;
    }
    let [cool, hot] = dirt.each_ref().map(|one| one.resistance_m2_k_per_w());
    assert_eq!(cool, 1e-5);
    println!(
        "told a year: {hot:.2e} m2 K/W on the hot exchanger, the furnace gets the crude {:.1} K colder and burns {:.1} MW more",
        start.inlet_k - before.inlet_k,
        (before.fuel - start.fuel) as f64 / 1e6
    );
    assert!(hot > 1e-4 && hot < 1e-2, "{hot}");

    // A wash leaves a little, and a new bundle nothing.
    plant.fouling.clean(&mut dirt[1]).unwrap();
    assert_eq!(dirt[1].resistance_m2_k_per_w(), 4e-5);
    let washed = plant.run(&dirt);
    assert!(washed.fuel < before.fuel && washed.fuel > start.fuel);
    plant.fouling.replace(&mut dirt[1]).unwrap();
    assert_eq!(plant.run(&dirt), start);
}

/// Ten years below the threshold. Without the floor the dirt would fall below zero, and no exchanger takes that.
#[test]
fn ten_cool_years_leave_an_exchanger_as_it_was() {
    let plant = Plant::new();
    let mut state = plant.fouling.state(1e-5).unwrap();
    let conditions = plant.conditions(0, 310.0);
    let net = plant.fouling.rates(&conditions).unwrap().net_m2_k_per_w_s;
    assert!(net < 0.0);
    let mut without_floor = 1e-5;
    for _ in 0..3_650 {
        plant.fouling.advance(&mut state, &conditions, DAY).unwrap();
        without_floor += net * 86_400.0;
    }
    assert_eq!(state.resistance_m2_k_per_w(), 1e-5);
    assert!(without_floor < 0.0, "{without_floor}");
    let crude = flow(plant.reference, 310.0);
    let refused = run_preheat(&plant.energy, crude, &plant.stages([without_floor, 0.0]), 1);
    assert_eq!(refused.unwrap_err(), HeaterError::InvalidFoulingResistance);
}
