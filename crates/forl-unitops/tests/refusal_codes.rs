//! A refusal keeps its code on the way up (RC-33.65). An error that wraps another must say the code of what refused below it,
//! and a point outside a card's box must say so with 106 and not pass for a faulty card.

use forl_balance::attributed_reaction::{AttributedReactionError, ReactionCoordinate};
use forl_balance::closure::StreamReactionError;
use forl_balance::energy::EnergyError;
use forl_balance::{ApportionmentError, ReactionError};
use forl_basis::LayoutError;
use forl_stream::energy::EnergyReferenceMismatch;
use forl_stream::{ComponentIx, InventoryError, SplitError};
use forl_thermo_bridge::caloric::{CaloricError, CaloricPhase};
use forl_thermo_bridge::flash::FlashError;
use forl_thermo_bridge::{EnthalpyError, EnthalpyReferenceId};
use forl_types::Digest32;
use forl_unitops::cdu::CutError;
use forl_unitops::fcc::FccError;
use forl_unitops::network::NetworkKernelError;
use forl_unitops::network::published::ModelError;
use forl_unitops::network::thermal::ThermalKernelError;
use forl_unitops::separation::MaterialFlashError;
use forl_unitops::thermal_flash::ThermalFlashError;
use forl_unitops::thermal_flash::ph::PhFlashError;

fn mismatch() -> EnergyReferenceMismatch {
    let named = |name: &[u8]| EnthalpyReferenceId(Digest32::of("forl.test.refusal-codes.v1", name));
    EnergyReferenceMismatch {
        expected: named(b"one"),
        actual: named(b"another"),
    }
}

/// Everything a flash can meet below it, with the code that the lower crate gives.
fn below() -> Vec<(ThermalFlashError, Option<u16>)> {
    use ThermalFlashError::{Caloric, Energy, Enthalpy, HeatOverflow, Material, Reference};
    let route = |error| Material(MaterialFlashError::Route(error));
    vec![
        (
            Material(MaterialFlashError::Equilibrium(FlashError::InvalidRatio(
                ComponentIx(0),
            ))),
            Some(106),
        ),
        (
            Material(MaterialFlashError::Equilibrium(FlashError::IterationBudget)),
            Some(107),
        ),
        (
            Material(MaterialFlashError::Inventory(InventoryError::Overflow)),
            Some(102),
        ),
        (
            route(CutError::Inventory(InventoryError::Overflow)),
            Some(102),
        ),
        (route(CutError::Split(SplitError::Overflow)), Some(102)),
        (
            route(CutError::Split(SplitError::InvalidAllocation)),
            Some(102),
        ),
        (Caloric(CaloricError::OutsideDomain), Some(106)),
        (
            Caloric(CaloricError::MissingPhase(CaloricPhase::Vapor)),
            Some(106),
        ),
        (Caloric(CaloricError::NoConvergence), Some(107)),
        (Caloric(CaloricError::ArithmeticOverflow), Some(102)),
        (Caloric(CaloricError::Reference(mismatch())), Some(924)),
        (Enthalpy(EnthalpyError::Overflow), Some(102)),
        (Enthalpy(EnthalpyError::Reference(mismatch())), Some(924)),
        (Reference(mismatch()), Some(924)),
        (Energy(EnergyError::ArithmeticOverflow), Some(102)),
        (HeatOverflow, Some(102)),
        // The caller's own mistakes have no code below, and none is made up above.
        (Material(MaterialFlashError::ZeroDenominator), None),
        (Caloric(CaloricError::InvalidState), None),
        (Energy(EnergyError::NegativeTolerance), None),
    ]
}

#[test]
fn a_flash_and_all_that_run_one_pass_on_the_code_of_what_refused_below() {
    for (error, code) in below() {
        assert_eq!(error.refusal_code(), code, "{error:?}");
    }
    for (error, code) in below() {
        let search = PhFlashError::Thermal(error);
        assert_eq!(search.refusal_code(), code, "{search:?}");
        let unit = ThermalKernelError::Ph(search);
        assert_eq!(unit.refusal_code(), code, "{unit:?}");
    }
    for (error, code) in below() {
        let unit = ThermalKernelError::Thermal(error);
        assert_eq!(unit.refusal_code(), code, "{unit:?}");
    }
    let codes: std::collections::BTreeSet<_> = below().iter().filter_map(|row| row.1).collect();
    println!(
        "number flash:codes {} errors {} with a code, codes {codes:?}",
        below().len(),
        below().iter().filter(|row| row.1.is_some()).count()
    );
}

#[test]
fn the_cracker_has_a_code_for_every_refusal_and_none_for_a_faulty_card() {
    let detail = String::new;
    let rows = [
        (FccError::OutsideBox { detail: "" }, Some(106)),
        (FccError::GasData { detail: detail() }, Some(106)),
        (FccError::HeatBalanceUnconverged, Some(107)),
        (FccError::RiserUnresolved, Some(107)),
        (FccError::MaterialInfeasible { detail: "" }, Some(108)),
        (FccError::HeatInfeasible { detail: detail() }, Some(108)),
        (
            FccError::OutsideEnvelopeOrIow { detail: detail() },
            Some(110),
        ),
        (FccError::CapacityExceeded { detail: detail() }, Some(111)),
        (FccError::Inventory(InventoryError::Overflow), Some(102)),
        (
            FccError::Apportionment(ApportionmentError::ZeroDenominator),
            Some(102),
        ),
        (FccError::Inventory(InventoryError::LayoutMismatch), None),
        (FccError::InvalidCard { detail: "" }, None),
    ];
    for (error, code) in rows {
        assert_eq!(error.refusal_code(), code, "{error:?}");
        // Where the text prints a code, it is the same one.
        let text = error.to_string();
        if let Some(printed) = text.strip_prefix("FORL-REF-") {
            assert_eq!(printed[..3].parse().ok(), code, "{text}");
        }
    }
}

/// The units that were tested against a plant all refuse with one type, and it adds nothing to what a lower crate said.
#[test]
fn a_plant_s_unit_passes_on_code_and_subcase() {
    use ModelError::{Caloric, Enthalpy, Inventory, Network, Reaction, Reference};
    let slot = ComponentIx(0);
    let reaction = |error| Reaction(StreamReactionError::Reaction(error));
    let bound = |error| reaction(ReactionError::LayoutBinding(error));
    let zero = Some("energy_reference_mismatch");
    let rows = [
        // forl-balance's.
        (
            reaction(ReactionError::NegativeInventory(slot)),
            Some(105),
            Some("extent_drives_species_negative"),
        ),
        (
            Network(NetworkKernelError::Apportionment(
                ApportionmentError::ZeroDenominator,
            )),
            Some(102),
            Some("apportionment_domain_exceeded"),
        ),
        // forl-basis's.
        (
            bound(LayoutError::LumpBoundAsMolecule(slot)),
            Some(917),
            Some("lump_bound_as_molecule"),
        ),
        (
            bound(LayoutError::IsomerClassKindMismatch(slot)),
            Some(917),
            Some("isomer_class_kind_mismatch"),
        ),
        (bound(LayoutError::UnresolvedSpecies(slot)), Some(917), None),
        // forl-stream's: an amount beyond its range.
        (Inventory(InventoryError::Overflow), Some(102), None),
        (
            Reaction(StreamReactionError::Inventory(InventoryError::Overflow)),
            Some(102),
            None,
        ),
        (
            Caloric(CaloricError::Inventory(InventoryError::Overflow)),
            Some(102),
            None,
        ),
        (Inventory(InventoryError::LayoutMismatch), None, None),
        // Heats from two zeros.
        (Reference(mismatch()), Some(924), zero),
        (
            Enthalpy(EnthalpyError::Reference(mismatch())),
            Some(924),
            zero,
        ),
        (
            Caloric(CaloricError::Reference(mismatch())),
            Some(924),
            zero,
        ),
    ];
    for (error, code, subcase) in rows {
        let said = (error.refusal_code(), error.subcase());
        assert_eq!(said, (code, subcase), "{error:?}");
    }
}

#[test]
fn less_than_nothing_has_one_code_for_molecules_and_for_lumps() {
    let molecule = ReactionError::NegativeInventory(ComponentIx(0));
    let lump =
        AttributedReactionError::NegativeInventory(ReactionCoordinate::Species(ComponentIx(0)));
    assert_eq!(molecule.refusal_code(), Some(105));
    assert_eq!(molecule.refusal_code(), lump.refusal_code());
    assert_eq!(molecule.subcase(), Some("extent_drives_species_negative"));
    assert_eq!(molecule.subcase(), lump.subcase());
}
