//! Polymerization of the cracker's olefins, and what the same olefins give in an alkylation (BD-119).
//!
//! numbers: published (US 4,334,118, Jechura's slides of the Phillips process, NASA CEA), from `tests/fixtures/plant/figures.tsv`. What the unit converts is
//! assumed.

use forl_archetype::site::alkylation;
use forl_archetype::site::polymerization::{CARD, POLYMER, basis, component, feed, kelvin, kernel};
use forl_archetype::site::refinery::plant::plant;
use forl_archetype::site::refinery::{Basis, cards, kmol};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{FlowEnthalpyPort, ProcessStream, Rung, UnitKernel};
use forl_thermo_bridge::records::{hexene, octene, propylene};
use forl_unitops::kind::UnitKind;
use forl_unitops::l0::L0Credit;

const BUTENES: [&str; 3] = ["isobutene", "cis-2-butene", "trans-2-butene"];
/// numbers: published (IUPAC 2021), for one CH2 group
const GROUP: f64 = 12.011 + 2.0 * 1.008;

fn run(basis: &Basis) -> (ProcessStream, ProcessStream, f64) {
    let inlet = feed(basis);
    let unit = kernel(basis).unwrap();
    let run = unit.evaluate_with_report(&basis.layout, std::slice::from_ref(&inlet), &[]);
    let run = run.unwrap();
    assert_eq!(run.products.credit, L0Credit::DecisionOnly);
    assert_eq!(run.products.rung, Rung::L0);
    let heat = run.output.heat_into_unit_j;
    let [out] = <[ProcessStream; 1]>::try_from(run.output.outlets).unwrap();
    (inlet, out, heat as f64)
}

/// Tons of an olefin with so many carbons.
fn tons(stream: &ProcessStream, name: &str, carbon: f64) -> f64 {
    kmol(stream, component(name)) * carbon * GROUP / 1e3
}

fn olefins(stream: &ProcessStream) -> f64 {
    let butenes = BUTENES.map(|name| tons(stream, name, 4.0));
    tons(stream, "propylene", 3.0) + butenes.iter().sum::<f64>()
}

fn polymer(stream: &ProcessStream) -> f64 {
    tons(stream, POLYMER[0], 6.0) + tons(stream, POLYMER[1], 8.0)
}

/// Whatever the chains' length, polymer weighs what the olefins weighed that it was made of.
#[test]
fn what_reacts_is_what_is_made() {
    let basis = basis();
    let (inlet, out, _) = run(&basis);
    let fed = olefins(&inlet);
    let printed = ["propylene", "butenes"].map(|name| {
        let quantity = format!("olefins_{name}");
        plant("alkylation/phillips", &quantity)
    });
    assert!((fed - printed.iter().sum::<f64>()).abs() < 1e-6, "{fed}");
    let share = plant("polymerization/manning", "conversion_with_alcohol") / 100.0;
    assert!((polymer(&out) - share * fed).abs() < 1e-6);
    assert!((fed - olefins(&out) - polymer(&out)).abs() < 1e-6);
    for (name, carbon) in [
        ("propylene", 3.0),
        ("isobutene", 4.0),
        ("trans-2-butene", 4.0),
    ] {
        let left = tons(&out, name, carbon) / tons(&inlet, name, carbon);
        assert!((left - 1.0 + share).abs() < 1e-9, "{name}");
    }
    // What a pilot plant sent round again was 37.1 g in 0.313 mol. This polymer is a little lighter.
    let of = |quantity: &str| plant("polymerization/manning", quantity);
    let pilot = of("light_polymer") / of("light_polymer_moles") / GROUP;
    let moles = POLYMER.map(|name| kmol(&out, component(name)));
    let carbon = polymer(&out) * 1e3 / moles.iter().sum::<f64>() / GROUP;
    println!("verdict carbon: {carbon:.2} in a molecule, {pilot:.2} in the pilot's light polymer");
    assert!((7.0..pilot).contains(&carbon), "{carbon}");
}

/// The reason why alkylation took its place. Isobutane makes more than half of the alkylate.
#[test]
fn the_same_olefins_make_less_than_half_as_much_as_in_an_alkylation() {
    let basis = basis();
    let (inlet, out, _) = run(&basis);
    let other = alkylation::basis();
    let inlets = alkylation::feed(&other, alkylation::RECYCLE_T);
    let acid = alkylation::kernel(&other).unwrap();
    let run = acid.evaluate_with_report(&other.layout, &inlets, &[]);
    let [alkylate] = <[ProcessStream; 1]>::try_from(run.unwrap().output.outlets).unwrap();
    let alkylate: f64 = (alkylation::ALKYLATE.iter().zip([7.0, 8.0]))
        .map(|(name, carbon)| {
            let weight = alkylation::molar(carbon, 2.0 * carbon + 2.0);
            kmol(&alkylate, alkylation::component(name)) * weight / 1e3
        })
        .sum();
    let [poly, alky] = [polymer(&out), alkylate].map(|tons| tons / olefins(&inlet) * 100.0);
    println!("verdict gasoline: {poly:.1} kg from 100 kg of olefins, {alky:.1} by alkylation");
    assert!((poly - 89.0).abs() < 1e-6 && poly < alky / 2.0);
}

#[test]
fn no_atom_and_no_joule_is_lost() {
    let basis = basis();
    let (inlet, out, heat) = run(&basis);
    let atoms = |stream: &ProcessStream| {
        let held = stream.inventory.elements(&basis.layout).unwrap();
        [held.atoms_nmol[1], held.atoms_nmol[6]]
    };
    assert_eq!(atoms(&inlet), atoms(&out));
    let reference = basis.caloric.reference();
    let joules = |stream: &ProcessStream| stream.flow_enthalpy_on(reference).unwrap() as f64;
    assert_eq!(joules(&inlet) + heat, joules(&out));
    // The heats of formation of NASA's records, by hand: twice 20.00 and 41.95 for a hexene, and for an octene 83.59 and two of the butene's -17.10, -7.40 or -11.00.
    let cold = |stream: &ProcessStream| {
        let inventory = stream.inventory.clone();
        let phase = CaloricPhase::Vapor;
        joules(&basis.stream(inventory, 300.0, 101_325.0, phase))
    };
    let pairs = |name: &str| (kmol(&inlet, component(name)) - kmol(&out, component(name))) / 2.0;
    let butenes = BUTENES.iter().zip([-17.10, -7.40, -11.00]);
    let by_hand = pairs("propylene") * (40.00 + 41.95)
        + (butenes.map(|(name, each)| pairs(name) * (83.59 + 2.0 * each))).sum::<f64>();
    let found = (cold(&inlet) - cold(&out)) / 1e6;
    assert!((found / by_hand - 1.0).abs() < 2e-3, "{found} {by_hand}");
    let each = -heat / 1e6 / (2.0 * (pairs("propylene") + BUTENES.map(pairs).iter().sum::<f64>()));
    println!(
        "verdict heat: {each:.1} kJ for a mole of olefin at {:.0} K, {:.0} kJ for a kilogram of polymer",
        kelvin(),
        -heat / 1e6 / polymer(&out)
    );
}

/// Three propylenes in a chain give off a third more than two do: the step from hexene to octene carried on to nonene.
#[test]
fn longer_chains_give_off_more_heat() {
    let [propylene, hexene, octene] =
        [propylene(), hexene(), octene()].map(|gas| gas.formation() / 1e3);
    let nonene = octene + (octene - hexene) / 2.0;
    let pair = (2.0 * propylene - hexene) / 2.0;
    let three = (3.0 * propylene - nonene) / 3.0;
    println!("verdict chain: {pair:.1} kJ for a mole of propylene in pairs, {three:.1} in threes");
    assert!((three / pair - 1.34).abs() < 0.01);
}

#[test]
fn the_card_says_what_it_rests_on() {
    let card = cards().get(CARD).unwrap();
    assert_eq!(card.kind(), UnitKind::Poly);
    let matrix = card.reactions().unwrap();
    for reaction in matrix.reactions() {
        let mut taken: Vec<_> = (reaction.coefficients.iter())
            .filter(|&&n| n != 0)
            .collect();
        taken.sort();
        assert_eq!(taken, [&-2, &1]);
    }
    assert_eq!(matrix.reactions().len(), 4);
    let basis = basis();
    let unit = kernel(&basis).unwrap();
    assert_eq!(unit.spec().card.unit_card().id.as_str(), CARD);
}
