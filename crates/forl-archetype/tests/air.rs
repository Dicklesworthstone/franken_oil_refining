//! What goes up the refinery's chimneys in its usual hour, held against the hour's own books (RC-58).

use forl_archetype::air::{chimneys, source, up};
use forl_archetype::site::refinery::{CO2, H2S, O2, SO2, kmol};
use forl_archetype::site::{self, own_gas};
use forl_emissions::Pollutant;

const CARBON: usize = 6;
const SULFUR: usize = 16;

/// Only what burned with too much air holds oxygen. So a chimney that somebody forgets would show itself here.
#[test]
fn everything_that_burned_goes_up_a_chimney_and_every_atom_is_counted() {
    let basis = site::basis();
    let whole = site::run(&basis).expect("the usual hour settles");
    let own = own_gas::run(&basis, &whole, &site::parted(&basis, &whole)).expect("it burns");
    let gone = up(&basis, &whole, &own).expect("every chimney has its gas");
    let mut leaves = whole.leaves();
    leaves.extend(own.leaves());

    let burned = leaves.iter().filter(|gas| kmol(gas.1, O2) > 0.0);
    let mut burned: Vec<_> = burned.map(|gas| gas.0).collect();
    burned.sort_unstable();
    let chimneys = chimneys();
    let mut named: Vec<_> = chimneys.iter().map(|chimney| chimney.0).collect();
    named.sort_unstable();
    assert_eq!(burned, named);

    let mut atoms = [0_i128; 119];
    for chimney in &chimneys {
        let gas = leaves
            .iter()
            .find(|gas| gas.0 == chimney.0)
            .expect("it leaves")
            .1;
        let elements = gas.inventory.elements(&basis.layout).expect("known atoms");
        for (sum, found) in atoms.iter_mut().zip(elements.atoms_nmol) {
            *sum += found;
        }
        let counted = &gone.sources()[&source(chimney)];
        for (pollutant, ix) in [
            (Pollutant::Co2, CO2),
            (Pollutant::So2, SO2),
            (Pollutant::H2s, H2S),
        ] {
            let found = counted.pollutant(pollutant).expect("a row for each");
            let there = kmol(gas, ix);
            let here = found.amount_nmol() as f64 / 1e12;
            assert!(
                (here - there).abs() <= 1e-12 * there,
                "{} {pollutant:?}",
                chimney.0
            );
        }
        println!(
            "told {}: {:.3} t/h CO2, {:.3} kg/h SO2",
            chimney.0,
            counted.pollutant(Pollutant::Co2).expect("a row").mass_fg() as f64 / 1e21,
            counted.pollutant(Pollutant::So2).expect("a row").mass_fg() as f64 / 1e18
        );
    }
    assert_eq!(gone.total().elements().atoms_nmol[..], atoms[..]);
    assert!(atoms[CARBON] > 0 && atoms[SULFUR] > 0);
}
