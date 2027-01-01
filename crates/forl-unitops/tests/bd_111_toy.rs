//! BD-111: a reacting unit written against `UnitKernel` alone, and the audit of `forl-balance` that knows nothing of how it works.
//!
//! The numbers of the first test are the plan's (FX-EDR-20): 1,000,000 µmol of methane burn in 2,100,000 of oxygen.

use forl_balance::closure::StepMaterials;
use forl_balance::energy::EnergyStep;
use forl_balance::guard::ScheduledStep;
use forl_balance::unit_step::{UnitStep, audit_unit_step};
use forl_balance::{ReactionColumn, StoichMatrix};
use forl_thermo_bridge::EnthalpyError;
use forl_unitops::network::*;

const BURNING: [i32; 4] = [-1, -2, 1, 2];
/// What burning a micromole gives off, J. Any number does: the heat leaves through the unit's wall.
const HEAT_J: i64 = 1;

/// Burns all that the scarcer of the two allows.
struct Burner {
    spec: KernelSpec,
    matrix: StoichMatrix,
    /// Turnovers that it tells beyond those that it made.
    told_too_many: i64,
}

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("bd-111-layout", b"burner"),
    };
    let species = |index, name: &str, atoms: Vec<(u8, u16)>| {
        let kind = ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse(name).unwrap(),
            atoms: atoms.into(),
            standard_state: ReferenceKind::parse("gas").unwrap(),
        };
        (ComponentIx(index), kind)
    };
    let all = vec![
        species(0, "CH4", vec![(1, 4), (6, 1)]),
        species(1, "O2", vec![(8, 2)]),
        species(2, "CO2", vec![(6, 1), (8, 2)]),
        species(3, "H2O", vec![(1, 2), (8, 1)]),
    ];
    ComponentLayout::new(revision, all).unwrap()
}

fn reference() -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("bd-111-reference", b"elements"))
}

fn stream(layout: &ComponentLayout, umol: [i64; 4], joules: i64) -> ProcessStream {
    let amounts = (0..4).zip(umol).filter(|(_, umol)| *umol != 0);
    let amounts = amounts.map(|(index, umol)| {
        let amount = MaterialAmount::Species {
            umol,
            carry_nmol: 0,
        };
        (ComponentIx(index), amount)
    });
    ProcessStream {
        inventory: StreamInventory::new(layout, amounts, []).unwrap(),
        enthalpy: TotalEnthalpy::compose(
            FormationEnthalpy::on_reference(reference(), joules),
            SensibleEnthalpy::on_reference(reference(), 0),
            ResidualEnthalpy::on_reference(reference(), 0),
            reference(),
        )
        .unwrap(),
    }
}

fn umol(stream: &ProcessStream) -> [i64; 4] {
    let mut all = [0; 4];
    for (component, amount) in stream.inventory.rows() {
        let MaterialAmount::Species { umol, .. } = amount else {
            panic!("only molecules here");
        };
        all[component.0 as usize] = *umol;
    }
    all
}

impl Burner {
    fn new(layout: &ComponentLayout, told_too_many: i64) -> Self {
        let card = UnitCardRef {
            id: UnitCardId::parse("card:tox:l0:toy-burner@1.0.0").unwrap(),
            digest: Digest32::of("bd-111-card", b"burns what it can"),
        };
        let column = ReactionColumn {
            index: 0,
            coefficients: BURNING.into(),
        };
        let all: Vec<_> = (0..4).map(ComponentIx).collect();
        Self {
            matrix: StoichMatrix::admit_in_layout(card.clone(), layout, &all, vec![column])
                .unwrap(),
            spec: KernelSpec {
                card: EnergyCard::new(card, reference(), 0).unwrap(),
                rung: Rung::L0,
                inlet_count: 1,
                outlet_count: 1,
                holdup_count: 0,
                sink_count: 0,
            },
            told_too_many,
        }
    }
}

impl UnitKernel for Burner {
    type Error = NetworkKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        _: &[ProcessHoldup],
    ) -> Result<KernelOutput, NetworkKernelError> {
        let mut gas = umol(&inputs[0]);
        let burnt = gas[0].min(gas[1] / 2);
        for (amount, turnover) in gas.iter_mut().zip(BURNING) {
            *amount += burnt * i64::from(turnover);
        }
        let heat = HEAT_J * burnt;
        let came = inputs[0].enthalpy.flow_enthalpy_on(reference());
        let came =
            came.map_err(|error| NetworkKernelError::Enthalpy(EnthalpyError::Reference(error)))?;
        let left = stream(layout, gas, came - heat);
        Ok(KernelOutput {
            heat_into_unit_j: -heat,
            reaction_extents: vec![(0, ReactionExtent(burnt + self.told_too_many))],
            ..KernelOutput::transfer(vec![left])
        })
    }

    fn molecular_model<'a>(&'a self, output: &'a KernelOutput) -> MolecularModel<'a> {
        MolecularModel::Reactions {
            matrix: &self.matrix,
            extents: &output.reaction_extents,
        }
    }
}

/// The amounts that leave, the heat that leaves through the wall, and what the audit says.
fn burn(
    layout: &ComponentLayout,
    burner: &Burner,
    feed: [i64; 4],
) -> ([i64; 4], i64, Result<i64, String>) {
    let feed = [stream(layout, feed, 5)];
    let output = burner.evaluate(layout, &feed, &[]).unwrap();
    let material = |streams: &[ProcessStream]| -> Vec<_> {
        streams.iter().map(|one| one.inventory.clone()).collect()
    };
    let (came, left) = (material(&feed), material(&output.outlets));
    // Micrograms in a mole.
    let weights = [(1, 1_008_000), (6, 12_011_000), (8, 15_999_000)];
    let weights = AtomicWeights::new(Digest32::of("bd-111-weights", b"test"), &weights).unwrap();
    let audit = audit_unit_step(UnitStep {
        key: &ScheduledStep {
            unit: UnitId::parse("SITE-TEST/TOX-1").unwrap(),
            step: SimTimeNs(0),
        },
        rung: burner.spec.rung,
        card: &burner.spec.card,
        layout,
        weights: &weights,
        materials: StepMaterials {
            inflows: &came,
            outflows: &left,
            ..Default::default()
        },
        model: burner.molecular_model(&output),
        energy: EnergyStep {
            inlets: &[&feed[0]],
            outlets: &[&output.outlets[0]],
            heat_into_unit_j: output.heat_into_unit_j,
            ..Default::default()
        },
    });
    let audit = audit.map(|receipt| receipt.energy().residual_j);
    let audit = audit.map_err(|error| format!("{error:?}"));
    (umol(&output.outlets[0]), -output.heat_into_unit_j, audit)
}

#[test]
fn a_toy_burner_closes_atom_by_atom() {
    let layout = layout();
    let burner = Burner::new(&layout, 0);
    let (left, heat, audit) = burn(&layout, &burner, [1_000_000, 2_100_000, 0, 0]);
    assert_eq!(left, [0, 100_000, 1_000_000, 2_000_000]);
    assert_eq!((heat, audit), (1_000_000, Ok(0)));
    // C, H and O, counted here and not by the audit.
    let atoms = |[methane, oxygen, dioxide, water]: [i64; 4]| {
        let (c, h) = (methane + dioxide, 4 * methane + 2 * water);
        [c, h, 2 * oxygen + 2 * dioxide + water]
    };
    assert_eq!(atoms(left), [1_000_000, 4_000_000, 4_200_000]);
}

/// A unit that tells one turnover more than it made is found out, although every atom is there.
#[test]
fn one_turnover_too_many_is_found() {
    let layout = layout();
    let feed = [1_000_000, 2_100_000, 0, 0];
    for told in [-1, 1] {
        let (_, _, audit) = burn(&layout, &Burner::new(&layout, told), feed);
        assert!(
            audit
                .as_ref()
                .is_err_and(|error| error.contains("Residual")),
            "{audit:?}"
        );
    }
}

#[test]
fn ten_thousand_mixtures_leave_nothing_over() {
    let layout = layout();
    let burner = Burner::new(&layout, 0);
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    // Up to 2^50 µmol, so that no rounding of a double could hide a lost one.
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> (14 + state % 50)) as i64
    };
    for _ in 0..10_000 {
        let feed = [next(), next(), next(), next()];
        let (left, heat, audit) = burn(&layout, &burner, feed);
        assert_eq!(audit, Ok(0), "{feed:?}");
        assert!(left[0] == 0 || left[1] < 2, "{feed:?} leaves {left:?}");
        assert_eq!(left[2] - feed[2], heat, "{feed:?}");
    }
}
