//! BD-376: species, reactions, extents and splits together on the refinery's own layout. Every planted defect stands beside its honest twin, and each
//! pair prints a line for the gate G-SP-01.

use TbpSpecies::*;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_balance::closure::{AuditError, StepMaterials, audit_material_step};
use forl_balance::realizability::{MolecularSolution, RealizabilityCheck};
use forl_balance::{
    ApportionmentReceipt, IntegerApportioner, ReactionColumn, ReactionError, ReactionExtent,
    StoichMatrix,
};
use forl_basis::realizability::MolecularTarget;
use forl_basis::{
    ComponentIx, ComponentLayout, RecipientWeight, TbpBasisPair, TbpGrid, TbpLump, TbpSpecies,
    TbpSpeciesBinding,
};
use forl_stream::{AtomicWeights, BULK_ELEMENTS, MaterialAmount, StreamInventory};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, Refusal, SimTimeNs, SpeciesToken, UnitCardId,
    UnitCardRef, UnitId,
};

const GRID: TbpGrid = TbpGrid::FiveDegrees;
const OIL: ComponentIx = ComponentIx(71);

struct Refinery {
    pair: TbpBasisPair,
    weights: AtomicWeights,
}

impl Refinery {
    fn new() -> Self {
        let name = |of: &str| ReferenceKind::parse(of).unwrap();
        let card = |of: String| DependencyRef {
            kind: name("fixture-card"),
            digest: Digest32::of("fixture", of.as_bytes()),
        };
        let binding = |slot: TbpSpecies| {
            Some(TbpSpeciesBinding {
                token: SpeciesToken::parse(&format!("fixture.{slot:?}")).unwrap(),
                standard_state: name("fixture-state"),
            })
        };
        let lump = |slot: TbpLump| Some(card(format!("{slot:?}")));
        let pair = TbpBasisPair::refinery(&card("assay".into()), binding, lump).unwrap();
        let weights = [
            (1, 1_007_940),
            (6, 12_011_000),
            (7, 14_007_000),
            (8, 15_999_000),
            (16, 32_060_000),
            (23, 50_942_000),
            (28, 58_693_000),
        ];
        let weights = AtomicWeights::new(pair.coarse().digest(), &weights).unwrap();
        Self { pair, weights }
    }

    fn layout(&self) -> &ComponentLayout {
        self.pair.coarse()
    }

    fn stream(&self, rows: &[(ComponentIx, MaterialAmount)]) -> StreamInventory {
        StreamInventory::new(self.layout(), rows.iter().copied(), []).unwrap()
    }

    fn molecules(&self, rows: &[(TbpSpecies, i64)]) -> StreamInventory {
        let rows: Vec<_> = rows
            .iter()
            .map(|&(s, umol)| (s.slot(GRID), molecule(umol)))
            .collect();
        self.stream(&rows)
    }

    /// What goes in is what comes out, by the audit of a step. It hands back the digest of its receipt.
    fn audit(
        &self,
        feed: &StreamInventory,
        out: &[StreamInventory],
    ) -> Result<Digest32, AuditError> {
        let materials = StepMaterials {
            inflows: std::slice::from_ref(feed),
            outflows: out,
            ..StepMaterials::default()
        };
        let unit = UnitId::parse("fixture/HT-1").unwrap();
        let step = SimTimeNs(60_000_000_000);
        audit_material_step(
            &unit,
            step,
            &card(),
            self.layout(),
            &self.weights,
            &materials,
        )
        .map(|closed| closed.digest)
    }

    fn reactions(
        &self,
        species: &[TbpSpecies],
        reactions: &[&[i32]],
    ) -> Result<StoichMatrix, ReactionError> {
        let slots: Vec<_> = species.iter().map(|species| species.slot(GRID)).collect();
        let columns = (0..)
            .zip(reactions)
            .map(|(index, coefficients)| ReactionColumn {
                index,
                coefficients: (*coefficients).into(),
            });
        StoichMatrix::admit_in_layout(card(), self.layout(), &slots, columns.collect())
    }
}

fn card() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l1:kernel@0.1.0").unwrap(),
        digest: Digest32::of("test.card", b"BD-376"),
    }
}

fn molecule(umol: i64) -> MaterialAmount {
    let carry_nmol = 0;
    MaterialAmount::Species { umol, carry_nmol }
}

fn recipients(weights: &[u64]) -> Vec<RecipientWeight> {
    let of = |(ix, &weight)| RecipientWeight {
        component: ComponentIx(ix),
        weight,
    };
    (0..).zip(weights).map(of).collect()
}

/// One line for the gate: what the defect came to, and what its honest twin came to.
fn told(case: &str, planted: &str, honest: &str) {
    println!(r#"case {{"case": "{case}", "planted": "{planted}", "honest": "{honest}"}}"#);
}

/// The code and the exit of a refusal by its registered code and subcase.
fn refused(code: Option<u16>, subcase: Option<&str>, raiser: &'static str) -> String {
    let refusal = Refusal::new(code.unwrap(), subcase, raiser, "planted".into()).unwrap();
    let (code, exit) = (refusal.code().value(), refusal.exit().value());
    format!("{code} {} exit {exit}", refusal.subcase().unwrap())
}

/// FX-EDR-20: a methane burns with two oxygens, and reforming with the shift behind it takes 300,000 and 700,000 turnovers.
const FUEL: [TbpSpecies; 4] = [Water, Oxygen, CarbonDioxide, Methane];
const GAS: [TbpSpecies; 5] = [Hydrogen, Water, CarbonMonoxide, CarbonDioxide, Methane];

#[test]
fn the_known_answers_close_through_the_audit_of_a_step() {
    let refinery = Refinery::new();
    let layout = refinery.layout();

    let feed = refinery.molecules(&[(Methane, 1_000_000), (Oxygen, 2_100_000)]);
    let burning = refinery.reactions(&FUEL, &[&[2, -2, 1, -1]]).unwrap();
    let extents = [(0, ReactionExtent(1_000_000))];
    let burnt = burning.apply_to_stream(layout, &feed, &extents).unwrap();
    let known = [
        (Oxygen, 100_000),
        (CarbonDioxide, 1_000_000),
        (Water, 2_000_000),
    ];
    assert_eq!(burnt, refinery.molecules(&known));
    let burnt = refinery.audit(&feed, &[burnt]).unwrap();

    let feed = refinery.molecules(&[(Methane, 1_000_000), (Water, 3_000_000)]);
    let columns: [&[i32]; 2] = [&[1, -1, -1, 1, 0], &[3, -1, 1, 0, -1]];
    let reforming = refinery.reactions(&GAS, &columns).unwrap();
    let extents = [(0, ReactionExtent(300_000)), (1, ReactionExtent(700_000))];
    let gas = reforming.apply_to_stream(layout, &feed, &extents).unwrap();
    let known = [
        (Methane, 300_000),
        (Water, 2_000_000),
        (CarbonMonoxide, 400_000),
        (CarbonDioxide, 300_000),
        (Hydrogen, 2_400_000),
    ];
    assert_eq!(gas, refinery.molecules(&known));
    let gas = refinery.audit(&feed, &[gas]).unwrap();
    println!(r#"case {{"case": "FX-EDR-20", "combustion": "{burnt}", "reforming": "{gas}"}}"#);
}

/// FX-EDR-02 where a refinery meets it: a stream is split in two halves.
#[test]
fn two_to_the_54_less_one_is_split_exactly_in_a_stream() {
    let refinery = Refinery::new();
    let total = (1_i64 << 54) - 1;
    let feed = refinery.molecules(&[(Methane, total)]);
    let split = feed
        .split(&IntegerApportioner, &recipients(&[1, 1]))
        .unwrap();
    let [(_, first), (_, second)] = &split.children[..] else {
        panic!("two children");
    };
    let half = 9_007_199_254_740_992;
    assert_eq!(*first, refinery.molecules(&[(Methane, half)]));
    assert_eq!(*second, refinery.molecules(&[(Methane, half - 1)]));
    refinery
        .audit(&feed, &[first.clone(), second.clone()])
        .unwrap();
    let digest = ApportionmentReceipt::digest_all(&split.receipts);
    println!(r#"case {{"case": "FX-EDR-02", "receipts": "{digest}"}}"#);

    // Halves by binary64 are 2^53 each, one unit more than there is. The audit says so.
    let by_float = (total as f64 * 0.5).floor() as i64;
    let made = refinery.molecules(&[(Methane, by_float)]);
    let error = refinery.audit(&feed, &[made.clone(), made]).unwrap_err();
    // The first element that is off is hydrogen: four atoms of the one methane too many, in nmol.
    let expected = AuditError::ElementResidual {
        atomic_number: 1,
        nmol: -4_000,
    };
    assert_eq!(error, expected);
    assert_eq!(error.refusal_code(), Some(102));
    told("a quota in binary64", "102 one methane too many", "closed");
}

/// The planted defects of G-SP-01's FE-35 arm, each beside the honest case that differs from it in one thing.
#[test]
fn every_planted_defect_is_refused_and_its_honest_twin_passes() {
    let refinery = Refinery::new();
    let layout = refinery.layout();

    let two_hydrogens = refinery.reactions(&GAS, &[&[2, -1, 1, 0, -1]]).unwrap_err();
    let residual = [(1, -2)].into();
    let expected = ReactionError::NonConserving {
        reaction: 0,
        residual,
    };
    assert_eq!(two_hydrogens, expected);
    let (code, subcase) = (two_hydrogens.refusal_code(), two_hydrogens.subcase());
    let planted = refused(code, subcase, "forl-balance");
    assert_eq!(planted, "102 reaction_matrix_not_conserving exit 3");
    assert!(refinery.reactions(&GAS, &[&[3, -1, 1, 0, -1]]).is_ok());
    told("CH4 + H2O = CO + 2 H2", &planted, "admitted with 3 H2");

    let coke = layout.bind_species(TbpLump::Coke.slot(GRID)).unwrap_err();
    let planted = refused(coke.refusal_code(), coke.subcase(), "forl-basis");
    assert_eq!(planted, "917 lump_bound_as_molecule exit 5");
    let formula = layout.bind_species(Methane.slot(GRID)).unwrap();
    assert_eq!(*formula.atoms, *Methane.formula());
    told("coke as a molecule", &planted, "methane has its formula");

    // Ten carbons with twenty hydrogens are no mixture of methane and ethane, and with thirty they are five ethanes.
    let candidates = [Methane, Ethane].map(|gas| gas.slot(GRID));
    let dry_gas = TbpLump::C4Olefins.slot(GRID);
    let write = |hydrogen: i64| {
        let atoms = [(1, hydrogen), (6, 10)];
        let target = MolecularTarget {
            candidates: &candidates,
            atoms: &atoms,
            bounds: &[],
        };
        let bulk_umol = BULK_ELEMENTS.map(|z| match z {
            1 => hydrogen,
            6 => 10,
            _ => 0,
        });
        let ash_ug = 0;
        let held = MaterialAmount::Attributed { bulk_umol, ash_ug };
        let stream = refinery.stream(&[(dry_gas, held)]);
        let solution = RealizabilityCheck.solve(layout, &target, 0).unwrap();
        let witness = match &solution {
            MolecularSolution::Composition(amounts) => {
                forl_basis::realizability::RealizabilityWitness::Composition(amounts)
            }
            MolecularSolution::Impossible(certificate) => certificate.witness(),
            other => panic!("{other:?}"),
        };
        stream.as_molecules(
            layout,
            dry_gas,
            &candidates,
            &[],
            &RealizabilityCheck,
            witness,
        )
    };
    let refusal = write(20).unwrap_err().to_refusal().unwrap().unwrap();
    let planted = format!("{} {}", refusal.code().value(), refusal.subcase().unwrap());
    assert_eq!(planted, "105 molecular_realizability_failed");
    assert_eq!(write(30).unwrap(), refinery.molecules(&[(Ethane, 5)]));
    told("10 C and 20 H as gases", &planted, "with 30 H five ethanes");

    let feed = refinery.molecules(&[(Methane, 3), (Oxygen, 4)]);
    let burning = refinery.reactions(&FUEL, &[&[2, -2, 1, -1]]).unwrap();
    let burn = |extent| burning.apply_to_stream(layout, &feed, &[(0, ReactionExtent(extent))]);
    let forl_balance::closure::StreamReactionError::Reaction(error) = burn(3).unwrap_err() else {
        panic!("the reaction refuses");
    };
    let planted = refused(error.refusal_code(), error.subcase(), "forl-balance");
    assert_eq!(planted, "105 extent_drives_species_negative exit 3");
    let left = [(Methane, 1), (CarbonDioxide, 2), (Water, 4)];
    assert_eq!(burn(2).unwrap(), refinery.molecules(&left));
    told(
        "three methanes with four oxygens",
        &planted,
        "two of them burn",
    );
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, limit: u64) -> u64 {
        // Knuth's numbers (MMIX).
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % limit
    }
}

/// Molecules in any proportion, closed by the atoms of the oil. This is a card for whatever the dice say.
fn any_card(refinery: &Refinery, dice: &mut Dice) -> AttributedReactionCard {
    let mut parts = Vec::new();
    let mut oil = [0_i32; 119];
    let first = dice.below(TbpSpecies::ALL.len() as u64) as usize;
    for step in 0..=dice.below(4) as usize {
        let species = TbpSpecies::ALL[(first + 5 * step) % TbpSpecies::ALL.len()];
        let coefficient = 1 + dice.below(6) as i32;
        let coefficient = if dice.below(2) == 0 {
            coefficient
        } else {
            -coefficient
        };
        parts.push((ReactionCoordinate::Species(species.slot(GRID)), coefficient));
        for &(z, atoms) in species.formula() {
            oil[usize::from(z)] -= coefficient * i32::from(atoms);
        }
    }
    for z in BULK_ELEMENTS {
        let coordinate = ReactionCoordinate::AttributedElement {
            component: OIL,
            atomic_number: z,
        };
        parts.push((coordinate, oil[usize::from(z)]));
    }
    parts.sort_unstable();
    let (coordinates, coefficients): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
    let reaction = ReactionColumn {
        index: 0,
        coefficients: coefficients.into(),
    };
    AttributedReactionCard::admit_in_layout(card(), refinery.layout(), coordinates, vec![reaction])
        .unwrap()
}

/// One unit more or less of one account of one child: a µmol of a molecule or of an atom, or a nmol beside a molecule.
fn perturbed(child: &StreamInventory, refinery: &Refinery, dice: &mut Dice) -> StreamInventory {
    let mut rows: Vec<_> = child.rows().iter().map(|(&ix, &row)| (ix, row)).collect();
    let at = dice.below(rows.len() as u64) as usize;
    let more = dice.below(2) == 0;
    match &mut rows[at].1 {
        MaterialAmount::Species { umol, .. } if more => *umol += 1,
        MaterialAmount::Species { carry_nmol, .. } => *carry_nmol += 1,
        MaterialAmount::Attributed { bulk_umol, .. } => {
            let amount = &mut bulk_umol[dice.below(7) as usize];
            *amount += if more || *amount == 0 { 1 } else { -1 };
        }
    }
    refinery.stream(&rows)
}

#[test]
fn random_cards_extents_and_splits_leave_no_residual_and_one_unit_is_found() {
    let refinery = Refinery::new();
    let layout = refinery.layout();
    let mut dice = Dice(376);
    let mut changed = 0;
    for case in 0..10_000 {
        let card = any_card(&refinery, &mut dice);
        let amount = |dice: &mut Dice| 400_000_000 + dice.below(1 << 30) as i64;
        let mut rows: Vec<_> = TbpSpecies::ALL
            .map(|species| (species.slot(GRID), molecule(amount(&mut dice))))
            .into();
        let bulk_umol = [0; 7].map(|_: i64| 60 * amount(&mut dice));
        let ash_ug = dice.below(1_000) as i64;
        rows.push((OIL, MaterialAmount::Attributed { bulk_umol, ash_ug }));
        let feed = refinery.stream(&rows);

        let extents = [(
            0,
            ReactionExtent(dice.below(100_000_001) as i64 - 50_000_000),
        )];
        let made = card.apply_to_stream(layout, &feed, &extents).unwrap();
        let weights: Vec<_> = (0..=dice.below(4))
            .map(|_| 1 + dice.below(1 << 30))
            .collect();
        let split = made
            .split(&IntegerApportioner, &recipients(&weights))
            .unwrap();
        let mut children: Vec<_> = split.children.into_iter().map(|child| child.1).collect();

        // The elements and the derived mass close, the molecules and the atoms of the oil change by the extent and by nothing else, and the parts
        // are the whole.
        refinery
            .audit(&feed, &children)
            .unwrap_or_else(|error| panic!("{case}: {error:?}"));
        let mass = |stream: &StreamInventory| {
            let elements = stream.elements(layout).unwrap();
            refinery.weights.mass_fg(&elements).unwrap()
        };
        let parts: i128 = children.iter().map(mass).sum();
        assert_eq!(parts, mass(&feed), "{case}");
        let replay = |children: &[StreamInventory]| {
            let materials = StepMaterials {
                inflows: std::slice::from_ref(&feed),
                outflows: children,
                ..StepMaterials::default()
            };
            card.audit_materials(layout, &materials, &extents)
        };
        replay(&children).unwrap_or_else(|error| panic!("{case}: {error:?}"));
        assert_eq!(
            StreamInventory::mix(layout, &children).unwrap(),
            made,
            "{case}"
        );
        changed += usize::from(made != feed);

        let at = dice.below(children.len() as u64) as usize;
        children[at] = perturbed(&children[at], &refinery, &mut dice);
        let error = refinery.audit(&feed, &children).unwrap_err();
        assert_eq!(error.refusal_code(), Some(102), "{case}: {error:?}");
        assert_eq!(
            replay(&children).unwrap_err().refusal_code(),
            Some(102),
            "{case}"
        );
    }
    assert!(changed > 9_900, "{changed}");
}
