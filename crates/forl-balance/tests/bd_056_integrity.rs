//! BD-056: what an audit finds broken is a defect with a name and a code, and no answer that anybody could be scored by.

use forl_balance::closure::{AuditError, MaterialClosure, StepMaterials, audit_material_step};
use forl_balance::energy::{EnergyCard, EnergyStep};
use forl_balance::guard::{ClosureRun, RunEnd, RunFault, ScheduledStep, verify_closure_run};
use forl_balance::integrity::IntegrityFault;
use forl_balance::molecular_balance::MolecularModel;
use forl_balance::unit_step::{UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::energy::{EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort};
use forl_stream::{AtomicWeights, InventoryError, MaterialAmount, StreamInventory};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, RefusalClass, Rung, SimTimeNs, SpeciesToken,
    UnitCardId, UnitCardRef, UnitId,
};
use std::cell::Cell;

const BUTANE: ComponentIx = ComponentIx(0);
const HYDROGEN: ComponentIx = ComponentIx(1);
const SULFUR: ComponentIx = ComponentIx(2);
const CRUDE: ComponentIx = ComponentIx(3);
const PRODUCTS: ComponentIx = ComponentIx(4);
const COKE: ComponentIx = ComponentIx(5);

/// Grams per mole of hydrogen, carbon and sulfur.
const GRAMS: [f64; 3] = [1.007_94, 12.0107, 32.06];
/// A million pounds in grams.
const MLB_G: f64 = 453_592_370.0;

fn name(of: &str) -> ReferenceKind {
    ReferenceKind::parse(of).unwrap()
}

fn layout() -> ComponentLayout {
    let basis = DependencyRef {
        kind: name("basis"),
        digest: Digest32::of("test", b"heavy sour"),
    };
    let species = |token: &str, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: name("gas"),
    };
    let oil = |of| ComponentKind::Pseudocomponent {
        cut: name(of),
        characterization: basis.clone(),
    };
    let slots = vec![
        (BUTANE, species("C4H10", &[(1, 10), (6, 4)])),
        (HYDROGEN, species("H2", &[(1, 2)])),
        (SULFUR, species("S", &[(16, 1)])),
        (CRUDE, oil("crude")),
        (PRODUCTS, oil("products")),
        (COKE, oil("coke")),
    ];
    ComponentLayout::new(basis.clone(), slots).unwrap()
}

fn weights() -> AtomicWeights {
    let row = |z, grams: f64| (z, (grams * 1e6).round() as i64);
    let rows = [row(1, GRAMS[0]), row(6, GRAMS[1]), row(16, GRAMS[2])];
    AtomicWeights::new(Digest32::of("test", b"weights"), &rows).unwrap()
}

fn unit_card() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l0:refinery@0.1.0").unwrap(),
        digest: Digest32::of("test.card", b"refinery"),
    }
}

fn step(at: i64) -> ScheduledStep {
    ScheduledStep {
        unit: UnitId::parse("test/COKER-1").unwrap(),
        step: SimTimeNs(at),
    }
}

/// µmol of what weighs so many million pounds.
fn umol(mlb: f64, grams: f64) -> i64 {
    (mlb * MLB_G / grams * 1e6).round() as i64
}

fn stream(rows: &[(ComponentIx, MaterialAmount)]) -> StreamInventory {
    StreamInventory::new(&layout(), rows.iter().cloned(), []).unwrap()
}

fn species(ix: ComponentIx, umol: i64) -> StreamInventory {
    let row = MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    };
    stream(&[(ix, row)])
}

fn oil(ix: ComponentIx, [hydrogen, carbon, sulfur]: [i64; 3]) -> StreamInventory {
    let row = MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, sulfur, 0, 0, 0, 0],
        ash_ug: 0,
    };
    stream(&[(ix, row)])
}

fn audit(
    weights: &AtomicWeights,
    inflows: &[StreamInventory],
    outflows: &[StreamInventory],
) -> Result<MaterialClosure, AuditError> {
    let ScheduledStep { unit, step } = step(1);
    let materials = StepMaterials {
        inflows,
        outflows,
        ..Default::default()
    };
    audit_material_step(&unit, step, &unit_card(), &layout(), weights, &materials)
}

fn fault(error: &AuditError) -> IntegrityFault {
    IntegrityFault::new(error.refusal_code(), None, error).expect("a broken law")
}

/// The plan's refinery (§13.2, DR-G F-01), in million pounds a day: 250,000 barrels of crude with 2.80% of sulfur, 9,000 barrels of
/// bought butanes and 140 million cubic feet of hydrogen make 285,000 barrels of products, sulfur and coke. How much hydrogen the oils
/// hold is assumed. The atoms decide the rest.
#[test]
fn a_refinery_that_gains_volume_gains_no_mass() {
    let near = |found: f64, printed: f64| assert!((found - printed).abs() < 1e-4, "{found}");
    let weights = weights();
    let mass = |stream: &StreamInventory| {
        let elements = stream.elements(&layout()).unwrap();
        weights.mass_fg(&elements).unwrap() as f64 / 1e15 / MLB_G
    };
    let [h, c, s] = GRAMS;
    let crude = [
        umol(79.6572 * 0.115, h),
        umol(79.6572 * 0.857, c),
        umol(79.6572 * 0.028, s),
    ];
    let butane = umol(1.8110, 4.0 * c + 10.0 * h);
    let hydrogen = umol(0.7437, 2.0 * h);
    let feeds = [
        oil(CRUDE, crude),
        species(BUTANE, butane),
        species(HYDROGEN, hydrogen),
    ];
    // Of the sulfur 92.0% are recovered and 6.8% stay in the coke, where they are 1.76% of the weight.
    let recovered = crude[2] / 1000 * 920;
    let of_coke = crude[2] / 1000 * 68;
    let coke_mlb = of_coke as f64 * s / 1e6 / MLB_G / 0.0176;
    let coke = [
        umol(coke_mlb * 0.04, h),
        umol(coke_mlb * 0.9424, c),
        of_coke,
    ];
    let products = [
        crude[0] + 10 * butane + 2 * hydrogen - coke[0],
        crude[1] + 4 * butane - coke[1],
        crude[2] - recovered - coke[2],
    ];
    let made = [
        oil(PRODUCTS, products),
        species(SULFUR, recovered),
        oil(COKE, coke),
    ];
    let closed = audit(&weights, &feeds, &made).unwrap();
    near(closed.feed_mass_fg as f64 / 1e15 / MLB_G, 82.2119);
    near(made.iter().map(mass).sum(), 82.2119);
    near(crude[2] as f64 * s / 1e6 / MLB_G, 2.2304);
    near(mass(&made[1]), 2.0520);

    // The barrels grow by a tenth of the crude, because the products are lighter. Whoever books that as mass has made matter.
    let (barrels_in, barrels_out) = (250_000 + 9_000, 285_000);
    assert_eq!((barrels_out - barrels_in) * 1000 / 250_000, 104);
    let grown = products.map(|n| n / barrels_in * barrels_out);
    let gained = [oil(PRODUCTS, grown), made[1].clone(), made[2].clone()];
    let gained = audit(&weights, &feeds, &gained).unwrap_err();
    // And without the butanes 1.81 million pounds a day come from nowhere.
    let forgotten = [feeds[0].clone(), feeds[2].clone()];
    let forgotten = audit(&weights, &forgotten, &made).unwrap_err();
    let from_nowhere = AuditError::ElementResidual {
        atomic_number: 1,
        nmol: -10_000 * i128::from(butane),
    };
    assert_eq!(forgotten, from_nowhere);
    for error in [gained, forgotten] {
        let refusal = fault(&error).to_refusal().unwrap();
        assert_eq!((refusal.code().value(), refusal.exit().value()), (102, 3));
        assert_eq!(refusal.class(), RefusalClass::Law);
        assert_eq!(refusal.key(), "element_closure");
    }
}

/// Mass follows from the atoms, so it can only be wrong if the table of weights or the ash is.
#[test]
fn a_table_without_a_weight_is_a_101() {
    let feed = [oil(CRUDE, [20, 10, 1])];
    audit(&weights(), &feed, &feed).unwrap();
    let rows = [(1, 1_007_940), (6, 12_010_700)];
    let defective = AtomicWeights::new(Digest32::of("test", b"no sulfur"), &rows).unwrap();
    let error = audit(&defective, &feed, &feed).unwrap_err();
    assert_eq!(
        error,
        AuditError::Inventory(InventoryError::MissingWeight(16))
    );
    let refusal = fault(&error).to_refusal().unwrap();
    assert_eq!((refusal.code().value(), refusal.exit().value()), (101, 3));
    assert_eq!(refusal.key(), "mass_closure");
}

/// An energy reading that counts how often somebody asks for it.
struct Reading {
    joules: i64,
    asked: Cell<u32>,
}

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("test.ref", b"formation"))
}

impl FlowEnthalpyPort for Reading {
    fn flow_enthalpy_on(&self, _: EnthalpyReferenceId) -> Result<i64, EnergyReferenceMismatch> {
        self.asked.set(self.asked.get() + 1);
        Ok(self.joules)
    }
}

/// A made-up coker with one oil in and one out. It loses so many µmol of sulfur and so many joules on the way.
fn coker(
    key: &ScheduledStep,
    sulfur: i64,
    joules: i64,
    asked: &Cell<u32>,
) -> Result<UnitStepReceipt, UnitStepError> {
    let read = |joules| Reading {
        joules,
        asked: Cell::new(0),
    };
    let (enters, leaves) = (read(900), read(900 - joules));
    let receipt = audit_unit_step(UnitStep {
        key,
        rung: Rung::L0,
        card: &EnergyCard::new(unit_card(), reference(), 5).unwrap(),
        layout: &layout(),
        weights: &weights(),
        materials: StepMaterials {
            inflows: &[oil(CRUDE, [2_000_000, 1_000_000, 9_000])],
            outflows: &[oil(CRUDE, [2_000_000, 1_000_000, 9_000 - sulfur])],
            ..Default::default()
        },
        model: MolecularModel::Transfer,
        energy: EnergyStep {
            inlets: &[&enters],
            outlets: &[&leaves],
            ..Default::default()
        },
    });
    asked.set(asked.get() + enters.asked.get() + leaves.asked.get());
    receipt
}

#[test]
fn one_lost_micromole_ends_the_run_and_names_the_step() {
    let steps = [step(1), step(2), step(3)];
    let asked = Cell::new(0);
    let mut run = ClosureRun::start(&steps).unwrap();
    for key in &steps {
        run = run.record(&coker(key, 0, 5, &asked).unwrap()).unwrap();
    }
    let end = run.close().unwrap();
    // The audit was there: it read both energies of each of the three steps.
    assert_eq!(asked.replace(0), 6);

    let check = |lost: [(i64, i64); 3]| {
        let audits = steps.iter().zip(lost);
        let audits = audits.map(|(key, (sulfur, joules))| coker(key, sulfur, joules, &asked));
        verify_closure_run(&steps, end, audits)
    };
    assert_eq!(check([(0, 5); 3]), Ok(()));
    assert_eq!(asked.replace(0), 6);
    for (lost, code, said) in [
        ((1, 5), 102, "atomic_number: 16, nmol: 1000"),
        // Within the card's band of 5 J a step passes, and beyond it none does.
        ((0, 6), 103, "residual_j: 6"),
    ] {
        let Err(RunFault::Integrity { expected, fault }) = check([(0, 5), lost, (0, 5)]) else {
            panic!("{lost:?} went unnoticed");
        };
        assert_eq!(expected.as_ref(), Some(&steps[1]));
        assert_eq!((fault.code(), fault.unit()), (code, Some(&steps[1].unit)));
        let text = fault.to_string();
        assert!(
            text.contains(said) && text.contains("test/COKER-1"),
            "{text}"
        );
        assert_eq!(fault.to_refusal().unwrap().exit().value(), 3);
    }
}

/// A step without the energy of one of its streams was not audited. That is no broken law, and no pass.
#[test]
fn an_audit_that_could_not_be_made_is_neither_a_fault_nor_a_pass() {
    let steps = [step(1)];
    let end = RunEnd {
        sequence: 1,
        digest: Digest32::of("test", b"never reached"),
    };
    let feed = [oil(CRUDE, [2, 1, 0])];
    let unread = audit_unit_step(UnitStep {
        key: &steps[0],
        rung: Rung::L0,
        card: &EnergyCard::new(unit_card(), reference(), 0).unwrap(),
        layout: &layout(),
        weights: &weights(),
        materials: StepMaterials {
            inflows: &feed,
            outflows: &feed,
            ..Default::default()
        },
        model: MolecularModel::Transfer,
        energy: EnergyStep::default(),
    });
    let code = unread.as_ref().unwrap_err().refusal_code();
    assert_eq!(IntegrityFault::new(code, None, &unread), None);
    // Amounts beyond the counters are one, because nobody knows what became of them.
    assert_eq!(fault(&AuditError::Overflow).code(), 102);
    // A decision that was refused (110) or a kernel that did not converge (107) is none.
    for code in [100, 104, 107, 110] {
        assert_eq!(IntegrityFault::new(Some(code), None, &()), None);
    }
    assert!(matches!(
        verify_closure_run(&steps, end, [unread]),
        Err(RunFault::FailedAudit { .. })
    ));
}
