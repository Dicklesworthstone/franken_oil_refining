//! A visbreaker on one printed run of Cartagena's refinery, and what the run says that the unit was not told (BD-119).
//!
//! numbers: published (González et al. 2010, table 2), from `tests/fixtures/plant/figures.tsv`

use forl_archetype::site::refinery::plant::plant;
use forl_archetype::site::refinery::{Basis, DIESEL};
use forl_archetype::site::vectors::visbreaker::{
    OILS, basis, feed, printed, sulfur, visbreaker, yields,
};
use forl_archetype::site::vectors::{CARDS, hydrogen};
use forl_flowsheet::coker::GASES;
use forl_flowsheet::network::{
    ComponentIx, FlowEnthalpyPort, MaterialAmount, ProcessStream, Rung, UnitKernel,
};
use forl_flowsheet::yields::YieldRun;

/// Grams in a mole of carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium. numbers: published (IUPAC 2021)
const GRAMS: [f64; 7] = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];

fn of(quantity: &str) -> f64 {
    plant("visbreaker/cartagena", quantity)
}

fn run(basis: &Basis) -> (ProcessStream, YieldRun) {
    let inlet = feed(basis);
    let kernel = visbreaker(basis, of("feed_density")).unwrap();
    let run = kernel.evaluate_with_report(&basis.layout, std::slice::from_ref(&inlet), &[]);
    (inlet, run.unwrap())
}

/// Kilograms of each element in the oil of this component, wherever it leaves.
fn elements(streams: &[ProcessStream], component: ComponentIx) -> [f64; 7] {
    let mut rows = streams
        .iter()
        .filter_map(|stream| stream.inventory.rows().get(&component));
    let Some(MaterialAmount::Attributed { bulk_umol, .. }) = rows.next() else {
        panic!("no oil at {component:?}");
    };
    std::array::from_fn(|i| bulk_umol[i] as f64 / 1e9 * GRAMS[i])
}

fn component(oil: &str) -> ComponentIx {
    let at = OILS.iter().position(|one| *one == oil).unwrap();
    ComponentIx(DIESEL.0 + 1 + at as u32)
}

fn in_percent(found: f64, printed: f64) -> f64 {
    (found / printed - 1.0) * 100.0
}

/// A comma stands one place too far to the right, and the sulfur of all products shows it.
#[test]
fn a_tenth_of_the_printed_sulfur_closes_the_balance() {
    let made = printed();
    let all: f64 = made.iter().sum();
    println!("verdict weights: {all:.2} kg of products from 100 kg");
    assert!((all - 101.56).abs() < 0.01, "{all}");
    let held = |heavy: f64| {
        let each = OILS.iter().zip(&made[1..]).map(|(oil, weight)| {
            let sulfur = if *oil == "heavy_gas_oil" {
                heavy
            } else {
                sulfur(oil)
            };
            weight * sulfur
        });
        in_percent(each.sum::<f64>() / all, of("feed_sulfur"))
    };
    let [tenth, whole] = [
        held(sulfur("heavy_gas_oil")),
        held(of("heavy_gas_oil_sulfur")),
    ];
    println!("verdict sulfur: {tenth:+.1} % with a tenth, {whole:+.0} % as printed");
    assert!((tenth - 0.2).abs() < 0.05, "{tenth}");
    assert!((whole - 140.0).abs() < 1.0, "{whole}");
}

/// The residue keeps every metal and all nitrogen. So the yields alone say how much of them a kilogram holds.
#[test]
fn the_residue_gathers_what_cannot_leave() {
    let basis = basis();
    let (_, run) = run(&basis);
    let left = elements(&run.output.outlets, component("residue"));
    let all: f64 = left.iter().sum();
    let mut off = [0.0; 4];
    let lines = [
        ("vanadium", 6, 1e6, of("residue_vanadium")),
        ("nickel", 5, 1e6, of("residue_nickel")),
        ("nitrogen", 3, 1e2, of("residue_nitrogen")),
        ("sulfur", 2, 1e2, of("residue_sulfur")),
    ];
    for (off, (name, element, parts, printed)) in off.iter_mut().zip(lines) {
        let found = left[element] / all * parts;
        *off = in_percent(found, printed);
        println!("verdict {name}: {found:.3} foretold, {printed:.3} printed, {off:+.1} %");
    }
    let [vanadium, nickel, nitrogen, sulfur] = off;
    assert!(vanadium.abs() < 3.5, "{vanadium}");
    assert!(nitrogen.abs() < 2.0, "{nitrogen}");
    assert!(sulfur.abs() < 2.0, "{sulfur}");
    // The nickel misses, and no yield can mend it: by the page 15 % of what came is nowhere.
    assert!((15.0..22.0).contains(&nickel), "{nickel}");
}

/// The gas takes hydrogen along and none goes in. So the oils hold less than others of their gravity.
#[test]
fn cracked_oils_hold_less_hydrogen_than_their_gravity_says() {
    let basis = basis();
    let (_, run) = run(&basis);
    let [mut held, mut weight, mut law] = [0.0; 3];
    for oil in OILS {
        let elements = elements(&run.output.outlets, component(oil));
        let all: f64 = elements.iter().sum();
        held += elements[1];
        weight += all;
        law += all * hydrogen(of(&format!("{oil}_density")), sulfur(oil)) / 100.0;
    }
    let [held, law] = [held, law].map(|hydrogen| hydrogen / weight * 100.0);
    println!("verdict hydrogen: the oils hold {held:.2} wt%, by their gravity {law:.2}");
    assert!(held < law - 0.5 && held > law - 1.5, "{held} {law}");
    for one in &run.made {
        println!(
            "verdict yield {}: {:.2} told, {:+.3}",
            one.name,
            one.told,
            one.off()
        );
        assert!(one.off().abs() < 0.5, "{one:?}");
    }
    assert_eq!(run.hydrogen, 0.0);
}

/// The run prints how much gas there was, and a laboratory's coker what such a gas is made of, in volumes.
#[test]
fn the_gas_is_made_of_what_a_cokers_is() {
    let basis = basis();
    let (_, run) = run(&basis);
    let parts = GASES.iter().zip(&run.made);
    let moles = parts.map(|(gas, one)| {
        let gram = f64::from(gas.carbon) * GRAMS[0] + f64::from(gas.hydrogen) * GRAMS[1];
        one.made / gram
    });
    let moles: Vec<f64> = moles.collect();
    let [all, printed] = [
        moles.iter().sum::<f64>(),
        GASES.iter().map(|gas| gas.percent).sum(),
    ];
    for (gas, moles) in GASES.iter().zip(moles) {
        let [found, table] = [moles / all, gas.percent / printed];
        assert!((found - table).abs() < 1e-6, "{gas:?}: {found} {table}");
    }
}

#[test]
fn no_atom_and_no_joule_of_the_residue_is_lost() {
    let basis = basis();
    let (inlet, run) = run(&basis);
    let atoms = |streams: &[ProcessStream]| {
        let mut all = [0_i128; 119];
        for stream in streams {
            let held = stream.inventory.elements(&basis.layout).unwrap();
            for (all, held) in all.iter_mut().zip(held.atoms_nmol) {
                *all += held;
            }
        }
        all
    };
    let inlets = [inlet];
    assert_eq!(atoms(&inlets), atoms(&run.output.outlets));
    let reference = basis.caloric.reference();
    let joules = |streams: &[ProcessStream]| -> i64 {
        let each = streams.iter().map(|one| one.flow_enthalpy_on(reference));
        each.map(Result::unwrap).sum()
    };
    let heat = run.output.heat_into_unit_j;
    assert_eq!(joules(&inlets) + heat, joules(&run.output.outlets));
}

#[test]
fn another_residue_is_refused() {
    let basis = basis();
    let gravity = of("feed_density");
    let usual = visbreaker(&basis, gravity).unwrap();
    assert_eq!(usual.spec().card.unit_card().id.as_str(), CARDS[3]);
    assert_eq!(usual.spec().rung, Rung::L0);
    assert_eq!(yields().products.len(), 8 + OILS.len());
    for other in [gravity + 0.011, gravity - 0.011, f64::NAN] {
        let refused = visbreaker(&basis, other).err().unwrap();
        assert_eq!(refused.refusal_code(), Some(106), "{refused}");
    }
}
