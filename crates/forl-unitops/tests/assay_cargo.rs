//! Scale measured material independently of its lab sample size.
#[allow(dead_code)]
#[path = "../examples/assay_distillation.rs"]
mod example;

use forl_assay::{
    AsOf, AssayAmounts, AssayCut, AssayKnot, AssayRevision, Digest32, ReferenceKind, SimTimeNs,
};
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_basis::{ComponentIx, ComponentKind, TbpBasisPair};
use forl_stream::{AtomicWeights, InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::SpeciesToken;
use forl_unitops::cdu::assay::{AssaySlate, AssayedCharge, CargoError};

fn key(s: &str) -> Digest32 {
    Digest32::of("test.assay-cargo", s.as_bytes())
}

fn fixture() -> (TbpBasisPair, AssayCut<ApportionmentReceipt>, ComponentIx) {
    let (book, batch, _, axis) = example::fixture();
    let cutoff = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let template = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff)
        .unwrap();
    let basis = TbpBasisPair::new(
        &template.evidence().method,
        &[ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(),
            atoms: vec![(1, 2), (8, 1)].into(),
            standard_state: ReferenceKind::parse("liquid").unwrap(),
        }],
    )
    .unwrap();
    let water = basis.coarse().slots().last().unwrap().0;
    let residue = AssayAmounts {
        bulk_umol: [2, 0, 0, 0, 0, 0, 0],
        ash_ug: 2,
        organic_chlorine_nmol: 1,
    };
    let revision = AssayRevision::new(
        template.evidence().clone(),
        vec![
            AssayKnot {
                temperature_c: 100,
                cumulative: AssayAmounts::default(),
            },
            AssayKnot {
                temperature_c: 105,
                cumulative: AssayAmounts {
                    bulk_umol: [2, 4, 0, 0, 0, 0, 0],
                    ..Default::default()
                },
            },
        ],
        Some(residue),
    )
    .unwrap();
    let cut = revision
        .cut_as_of(&cutoff, &basis, &IntegerApportioner)
        .unwrap();
    (basis, cut, water)
}

fn source(cut: &AssayCut<ApportionmentReceipt>, water: ComponentIx) -> AssayedCharge<'_> {
    let companion = StreamInventory::new(
        cut.layout(),
        [(
            water,
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: -885,
            },
        )],
        [(TraceAccount::Sodium, 3)],
    )
    .unwrap();
    AssayedCharge::from_cut(cut, &companion).unwrap()
}

fn weights() -> AtomicWeights {
    AtomicWeights::new(
        key("weights"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (17, 35_000_000),
        ],
    )
    .unwrap()
}

const SAMPLE_FG: i128 = 56_174_000_000;

#[test]
fn tanker_sized_multiple_preserves_every_measured_and_companion_atom_and_enters_a_slate() {
    let (basis, cut, water) = fixture();
    let charge = source(&cut, water);
    let weights = weights();
    let copies: i128 = 2_000_000_000_000_000;
    let request = SAMPLE_FG * copies;
    let cargo = charge
        .scale_to_cargo(key("tanker-manifest"), &weights, request, 0)
        .unwrap();
    assert_eq!(cargo.sample_mass_fg(), SAMPLE_FG);
    assert_eq!(cargo.requested_mass_fg(), request);
    assert_eq!(cargo.realized_mass_fg(), request);
    assert_eq!(cargo.charge().revision_digest(), cut.revision_digest());
    assert_ne!(cargo.digest(), charge.projection_digest());
    let original = charge.inventory().elements(cut.layout()).unwrap();
    let scaled = cargo.charge().inventory().elements(cut.layout()).unwrap();
    assert_eq!(scaled.atoms_nmol, original.atoms_nmol.map(|v| v * copies));
    assert_eq!(scaled.ash_ug, original.ash_ug * copies);
    for (&trace, &amount) in charge.inventory().traces() {
        assert_eq!(
            i128::from(cargo.charge().inventory().traces()[&trace]),
            i128::from(amount) * copies
        );
    }
    let slate = AssaySlate::new(&basis, cut.as_of(), &[cargo.charge(), &charge]).unwrap();
    assert_eq!(
        weights
            .mass_fg(&slate.inventory().elements(slate.layout()).unwrap())
            .unwrap(),
        request + SAMPLE_FG
    );
    let lot = slate
        .lots()
        .iter()
        .find(|lot| lot.projection == cargo.digest())
        .unwrap();
    assert_eq!(&lot.inventory, cargo.charge().inventory());
    assert_eq!(lot.revision, cut.revision_digest());
}

#[test]
fn fractional_projection_sets_a_mass_tolerance_and_preserves_native_grains() {
    let (_, cut, water) = fixture();
    let charge = source(&cut, water);
    let weights = weights();
    let lot = key("fractional");
    let request = SAMPLE_FG * 5 / 2;
    // Half a chlorine atom-count grain, half a sodium grain and half a water
    // nanomole round into the cargo, adding (35 + 23 + 18)/2 million fg.
    let excess = 38_000_000_u128;
    let realized = request + excess as i128;
    assert_eq!(
        charge
            .scale_to_cargo(lot, &weights, request, excess - 1)
            .unwrap_err(),
        CargoError::OutsideTolerance {
            requested_fg: request,
            realized_fg: realized,
            tolerance_fg: excess - 1
        }
    );
    let cargo = charge
        .scale_to_cargo(lot, &weights, request, excess)
        .unwrap();
    assert_eq!(cargo.realized_mass_fg(), realized);
    assert_eq!(cargo.tolerance_fg(), excess);
    let inv = cargo.charge().inventory();
    let residue = cut.residue_slot().unwrap();
    assert_eq!(inv.traces()[&TraceAccount::OrganicChlorine(residue)], 3);
    assert_eq!(inv.traces()[&TraceAccount::Sodium], 8);
    assert_eq!(
        inv.rows()[&residue],
        MaterialAmount::Attributed {
            bulk_umol: [5, 0, 0, 0, 0, 0, 0],
            ash_ug: 5
        }
    );
    assert_eq!(
        inv.rows()[&water],
        MaterialAmount::Species {
            umol: 1,
            carry_nmol: -712
        }
    );
    assert_eq!(
        charge.inventory().rows()[&water],
        MaterialAmount::Species {
            umol: 1,
            carry_nmol: -885
        }
    );
    let half = charge
        .scale_to_cargo(lot, &weights, SAMPLE_FG / 2, excess)
        .unwrap();
    assert_eq!(half.realized_mass_fg(), SAMPLE_FG / 2 + excess as i128);
    let reconstructed = StreamInventory::mix(
        cut.layout(),
        &[
            charge.inventory().clone(),
            charge.inventory().clone(),
            half.into_charge().inventory().clone(),
        ],
    )
    .unwrap();
    assert_eq!(&reconstructed, inv);
    assert_eq!(
        cargo.digest(),
        charge
            .scale_to_cargo(lot, &weights, request, excess)
            .unwrap()
            .digest()
    );
    assert_ne!(
        cargo.digest(),
        charge
            .scale_to_cargo(key("other-lot"), &weights, request, excess)
            .unwrap()
            .digest()
    );
    assert_ne!(
        cargo.digest(),
        charge
            .scale_to_cargo(lot, &weights, request, excess + 1)
            .unwrap()
            .digest()
    );
    let other_weights = AtomicWeights::new(
        weights.revision(),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (17, 35_000_000),
            (80, 201_000_000),
        ],
    )
    .unwrap();
    assert_ne!(
        cargo.digest(),
        charge
            .scale_to_cargo(lot, &other_weights, request, excess)
            .unwrap()
            .digest()
    );
}

#[test]
fn unsupported_amounts_missing_weights_and_unrepresentable_cargo_refuse() {
    let (_, cut, water) = fixture();
    let charge = source(&cut, water);
    let weights = weights();
    for target in [0, -1] {
        assert_eq!(
            charge
                .scale_to_cargo(key("lot"), &weights, target, 0)
                .unwrap_err(),
            CargoError::NonpositiveTarget(target)
        );
    }
    assert_eq!(
        charge
            .scale_to_cargo(key("lot"), &weights, 1, u128::MAX)
            .unwrap_err(),
        CargoError::EmptyRealization
    );
    let missing = AtomicWeights::new(key("missing"), &[]).unwrap();
    assert_eq!(
        charge
            .scale_to_cargo(key("lot"), &missing, SAMPLE_FG, 0)
            .unwrap_err(),
        CargoError::Inventory(InventoryError::MissingWeight(1))
    );
    let heavy = AtomicWeights::new(
        key("outside-native-ratio"),
        &[(1, i64::MAX), (6, 1), (8, 1), (11, 1), (17, 1)],
    )
    .unwrap();
    let mass = heavy
        .mass_fg(&charge.inventory().elements(cut.layout()).unwrap())
        .unwrap();
    assert_eq!(
        charge
            .scale_to_cargo(key("lot"), &heavy, mass + 1, u128::MAX)
            .unwrap_err(),
        CargoError::FractionOutOfRange
    );
    let too_many_copies = SAMPLE_FG * i128::from(i64::MAX);
    assert_eq!(
        charge
            .scale_to_cargo(key("lot"), &weights, too_many_copies, 0)
            .unwrap_err(),
        CargoError::Inventory(InventoryError::Overflow)
    );
}
