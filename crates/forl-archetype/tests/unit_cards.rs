//! What `registries/unit_cards.toml` says of the refinery's models, held against the plants' files and the kernels (BD-111).
//! `limits.rs` has the usual hour and checks there that each unit's card stands in the table.

use forl_archetype::site::refinery::{
    self, Basis, CH4, CO, CO2, H2, HOUR, N2, REFORMING, WATER, cards, plant,
};
use forl_balance::{ReactionColumn, ReactionExtent, StoichMatrix};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::published::reactors::{
    Atoms, ReactorKernel, ReactorModel, ReactorOutlet,
};
use forl_flowsheet::network::{EnergyCard, MaterialAmount, ProcessStream, Rung};
use std::collections::BTreeSet;

const TUBES: &str = "card:smr:l2:xu-froment-tubes@1.0.0";
const SHIFT: &str = "card:smr:l1:shift-beds-at-equilibrium@1.0.0";

#[test]
fn every_case_and_source_of_a_row_stands_in_the_plants_files() {
    let cases = plant::figures().into_iter().map(|one| one.case);
    let known: BTreeSet<_> = cases
        .chain(plant::sources().into_iter().map(|[id, ..]| id))
        .collect();
    for card in cards().all() {
        for name in &card.row().rests_on {
            let id = card.card().id.as_str();
            assert!(known.contains(name.as_str()), "{id} rests on {name}");
        }
    }
}

/// Changes each flow by a fixed amount.
struct Moves(Rung, [f64; 6]);

impl ReactorModel for Moves {
    fn rung(&self) -> Rung {
        self.0
    }

    fn species(&self) -> Vec<Atoms> {
        refinery::shift_beds().species()
    }

    fn identity_bytes(&self) -> Vec<u8> {
        b"test".to_vec()
    }

    fn run(&self, kmol_h: &[f64]) -> Result<ReactorOutlet, ModelError> {
        let moved = kmol_h
            .iter()
            .zip(self.1)
            .map(|(flow, change)| flow + change);
        Ok(ReactorOutlet {
            kmol_h: moved.collect(),
            kelvin: 700.0,
            pascal: 2e6,
            limits: Vec::new(),
        })
    }
}

fn kernel<'a>(
    basis: &'a Basis,
    source: &str,
    reactions: &str,
    change: [f64; 6],
) -> Result<ReactorKernel<'a, Moves>, ModelError> {
    let rung = if source == TUBES { Rung::L2 } else { Rung::L1 };
    ReactorKernel::new(
        &basis.layout,
        basis.unit(source),
        cards().get(reactions).unwrap().reactions(),
        Moves(rung, change),
        REFORMING.into(),
        &basis.weights,
        &basis.caloric,
        HOUR,
    )
}

/// A hundred kilomoles of each, which is an hour's feed.
fn feed(basis: &Basis) -> ProcessStream {
    let gas = basis.molecules(REFORMING.map(|ix| (ix, 100.0)));
    basis.stream(gas, 700.0, 2e6, CaloricPhase::Vapor)
}

#[test]
fn a_reactor_books_the_reactions_of_its_card_and_no_others() {
    let basis = Basis::new();
    let feed = [feed(&basis)];
    let run = |card: &str, change| {
        let kernel = kernel(&basis, card, card, change).unwrap();
        kernel.evaluate_with_report(&basis.layout, &feed, &[])
    };
    // In the order of `REFORMING`: methane, monoxide, dioxide, hydrogen, steam, nitrogen.
    let shifts = [0.0, -7.0, 7.0, 7.0, -7.0, 0.0];
    let reforms = [-3.0, 3.0, 0.0, 9.0, -3.0, 0.0];

    let shifted = run(SHIFT, shifts).unwrap().output;
    let seven = ReactionExtent(7_000_000_000);
    assert_eq!(shifted.reaction_extents, [(0, seven)]);
    let held = shifted.outlets[0].inventory.rows();
    for (ix, kmol) in [
        (CH4, 100),
        (CO, 93),
        (CO2, 107),
        (H2, 107),
        (WATER, 93),
        (N2, 100),
    ] {
        let MaterialAmount::Species { umol, .. } = held[&ix] else {
            panic!("{ix:?}")
        };
        assert_eq!(umol, kmol * 1_000_000_000, "{ix:?}");
    }

    // The tubes' two reactions hold the shift as their difference.
    let both = run(TUBES, shifts).unwrap().output.reaction_extents;
    assert_eq!(both, [(0, ReactionExtent(-7_000_000_000)), (1, seven)]);
    assert!(run(TUBES, reforms).is_ok());

    // Every atom is there, but the shift's card does not say that methane burns up in steam.
    let error = run(SHIFT, reforms).unwrap_err();
    assert!(matches!(error, ModelError::ModelLosesAtoms(_)), "{error:?}");
    assert_eq!(error.refusal_code(), Some(102));

    // Nor may a flow that the reactions settle differ from what the model says of it.
    let error = run(SHIFT, [0.0, -5.0, 7.0, 7.0, -7.0, 0.0]).unwrap_err();
    assert!(matches!(error, ModelError::ModelLosesAtoms(_)), "{error:?}");
}

/// The model gives flows. An extent can be read off them only if its reaction alone makes some molecule.
#[test]
fn reactions_whose_extents_no_flow_gives_are_refused() {
    let basis = Basis::new();
    let source = basis.unit(TUBES);
    let of = |rows: [[i32; 5]; 2]| {
        let species = [H2, CH4, CO, CO2, WATER].map(|ix| basis.layout.bind_species(ix).unwrap());
        let reactions = (0..).zip(rows).map(|(index, row)| ReactionColumn {
            index,
            coefficients: row.into(),
        });
        let card = source.unit_card().clone();
        let matrix = StoichMatrix::admit(card, species.into(), reactions.collect()).unwrap();
        with(&basis, source.clone(), &matrix).err()
    };
    let (reforming, shift) = ([3, -1, 1, 0, -1], [1, 0, -1, 1, -1]);
    let to_dioxide = [4, -1, 0, 1, -2];
    assert_eq!(of([reforming, to_dioxide]), None);
    // The monoxide that the one makes the other takes.
    assert_eq!(of([reforming, shift]), Some(ModelError::InvalidOperation));
}

fn with<'a>(
    basis: &'a Basis,
    source: EnergyCard,
    reactions: &StoichMatrix,
) -> Result<ReactorKernel<'a, Moves>, ModelError> {
    ReactorKernel::new(
        &basis.layout,
        source,
        Some(reactions),
        Moves(Rung::L2, [0.0; 6]),
        REFORMING.into(),
        &basis.weights,
        &basis.caloric,
        HOUR,
    )
}

#[test]
fn a_reactor_takes_no_reactions_of_another_card() {
    let basis = Basis::new();
    let error = kernel(&basis, SHIFT, TUBES, [0.0; 6]).err().unwrap();
    assert_eq!(error, ModelError::InvalidOperation);
}
