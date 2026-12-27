//! One rule for the viscosity of a mixture, not two (RC-33.85): `forl_assay::viscosity::mixed` and the card with which stocks are blended.
//!
//! Neither crate may know the other, so they are held against each other here. So are the molecules in the refinery's oils and what counts as their thinnest.

use forl_assay::viscosity::{THINNEST_PART, mixed};
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use forl_stream::blend::{BlendInput, CharacterizedStock, RefutasCard};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
};
use forl_thermo_bridge::records::GAS_CONSTANT;
use forl_types::{DependencyRef, Digest32, ReferenceKind};

const AT_MK: u32 = 333_150;
/// The liquids of FORL's records from butane on.
const MOLECULES: [&str; 35] = [
    "n-butane",
    "isopentane",
    "n-pentane",
    "cyclopentane",
    "2,2-dimethylbutane",
    "2,3-dimethylbutane",
    "2-methylpentane",
    "3-methylpentane",
    "n-hexane",
    "methylcyclopentane",
    "benzene",
    "cyclohexane",
    "2-methylhexane",
    "trans-1,2-dimethylcyclopentane",
    "trans-1,3-dimethylcyclopentane",
    "3-methylhexane",
    "n-heptane",
    "methylcyclohexane",
    "toluene",
    "2-methylheptane",
    "3-methylheptane",
    "n-octane",
    "n-propylcyclopentane",
    "ethylbenzene",
    "p-xylene",
    "m-xylene",
    "o-xylene",
    "1,2,4-trimethylbenzene",
    "1,2,4,5-tetramethylbenzene",
    "n-nonane",
    "n-decane",
    "n-undecane",
    "ethylcyclohexane",
    "n-propylcyclohexane",
    "n-butylcyclohexane",
];

fn made_up(tag: &str) -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("synthetic-viscosity").unwrap(),
        digest: Digest32::of("oil-viscosity.fixture", tag.as_bytes()),
    }
}

/// An oil of carbon alone, so its micromoles are its weight.
fn stock(
    (layout, weights): (&ComponentLayout, &AtomicWeights),
    umol: i64,
    cst: f64,
) -> CharacterizedStock {
    let oil = MaterialAmount::Attributed {
        bulk_umol: [umol, 0, 0, 0, 0, 0, 0],
        ash_ug: 0,
    };
    let inventory = StreamInventory::new(layout, [(ComponentIx(0), oil)], []).unwrap();
    CharacterizedStock::new(layout, weights, inventory, made_up("stock"), AT_MK, cst).unwrap()
}

#[test]
fn the_library_mixes_oils_as_the_card_for_stocks_does() {
    let kind = ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse("oil").unwrap(),
        characterization: made_up("oil"),
    };
    let layout = ComponentLayout::new(made_up("oil"), vec![(ComponentIx(0), kind)]).unwrap();
    let weights = AtomicWeights::new(made_up("weights").digest, &[(6, 12_011_000)]).unwrap();
    let card = RefutasCard::new(made_up("refutas"), AT_MK, [0.4, 1e6]).unwrap();
    let mut worst = 0.0_f64;
    let mut compared = 0;
    for oils in [
        [1.23, 2.04, 3.85],
        [0.57, 2.0, 10.6],
        [4.0, 16.0, 370_000.0],
        [2.7, 350.0, 7_000.0],
    ] {
        for parts in [[1_000, 0, 1], [300, 500, 200], [7, 11, 990_000], [1, 1, 1]] {
            let stocks = [0, 1, 2].map(|i| stock((&layout, &weights), parts[i], oils[i]));
            let named = ["a", "b", "c"].map(|id| ReferenceKind::parse(id).unwrap());
            let inputs: Vec<_> = named
                .into_iter()
                .zip(&stocks)
                .map(|(id, stock)| BlendInput { id, stock })
                .collect();
            let blend = card.blend(&layout, &weights, &inputs).unwrap();
            let there = blend.quality.viscosity_cst();
            let here = mixed(&[0, 1, 2].map(|i| [parts[i] as f64, oils[i]])).unwrap();
            worst = worst.max((here / there - 1.0).abs());
            compared += 1;
        }
    }
    println!("{compared} mixtures, at most {worst:.1e} apart");
    // An error of the index grows by the logarithm of the viscosity: 13 times for the thickest oil here.
    assert!(worst < 1e-12, "{worst:e}");
}

/// The refinery's code counts a molecule with nine carbon atoms or more as thin as normal decane if it were as dense as water, and a smaller one as thin as
/// the mixing rule allows. Each of them has to be thicker than that by FORL's own records and densities. Pentane is thinner, and in the warmer oil some
/// hexanes are: `examples/crude_refinery.rs` says nothing of an oil that holds more than a trace of those.
#[test]
fn no_molecule_is_thinner_than_what_the_refinery_takes_for_it() {
    let of = |name: &str, kelvin: f64| {
        let alone = Hydrocarbons::new(&[name]).unwrap();
        let liquid = alone.phase(kelvin, 2.5e6, &[1.0], Side::Liquid).unwrap();
        let m3_mol = liquid.compressibility * GAS_CONSTANT * kelvin / 2.5e6;
        let [pascal_s, water] = [alone.viscosity(kelvin, &[1.0]).unwrap(), 999.019];
        let carbon = alone.atoms().next().unwrap().unwrap()[0];
        let as_water = 1e6 * pascal_s / water;
        (
            carbon,
            1e6 * pascal_s * m3_mol / alone.kg_mol()[0],
            as_water,
        )
    };
    for (celsius, thinner) in [(60.0, 5), (178.0 / 1.8, 6)] {
        let kelvin = celsius + 273.15;
        let (_, _, floor) = of("n-decane", kelvin);
        let mut held = 0;
        for name in MOLECULES {
            let (carbon, cst, _) = of(name, kelvin);
            let least = if carbon > 8 { floor } else { THINNEST_PART };
            println!("{name} at {kelvin:.2} K: {cst:.3} mm²/s, at least {least:.3}");
            if carbon > thinner {
                assert!(cst > least, "{name}: {cst} at {kelvin} K");
                held += 1;
            }
        }
        assert!(held > 20, "{held}");
    }
}
