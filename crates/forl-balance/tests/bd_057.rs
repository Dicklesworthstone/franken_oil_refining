//! BD-057: a reaction card closes over all that takes part in it, molecules, the atoms of a cut or a lump, and what the catalyst keeps.

use ReactionCoordinate::{AttributedElement, Species};
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::{ReactionColumn, ReactionExtent};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{MaterialAmount, StreamInventory};
use forl_types::{
    DependencyRef, Digest32, FixKind, ReferenceKind, Refusal, SpeciesToken, UnitCardId, UnitCardRef,
};

/// Molecules first, then what has atoms but no formula: a gas oil, the coke on the catalyst, and the catalyst with its metals.
const MOLECULES: [(&str, &[(u8, u16)]); 10] = [
    ("CH4", &[(1, 4), (6, 1)]),
    ("CO", &[(6, 1), (8, 1)]),
    ("CO2", &[(6, 1), (8, 2)]),
    ("H2", &[(1, 2)]),
    ("H2O", &[(1, 2), (8, 1)]),
    ("H2S", &[(1, 2), (16, 1)]),
    ("O2", &[(8, 2)]),
    ("S", &[(16, 1)]),
    ("SO2", &[(8, 2), (16, 1)]),
    ("N2", &[(7, 2)]),
];
const OIL: u32 = 10;
const COKE: u32 = 11;
const CATALYST: u32 = 12;

fn name(of: &str) -> ReferenceKind {
    ReferenceKind::parse(of).unwrap()
}

fn layout() -> ComponentLayout {
    let card = DependencyRef {
        kind: name("basis"),
        digest: Digest32::of("test.formula", b"BD-057"),
    };
    let molecule = |&(token, atoms): &(&str, &[(u8, u16)])| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: name("gas"),
    };
    let lump = |class| ComponentKind::AttributedLump {
        class: name(class),
        card: card.clone(),
    };
    let oil = ComponentKind::Pseudocomponent {
        cut: name("gas-oil"),
        characterization: card.clone(),
    };
    let others = [oil, lump("coke"), lump("catalyst")];
    let kinds = MOLECULES.iter().map(molecule).chain(others);
    let slots = (0..).map(ComponentIx).zip(kinds).collect();
    ComponentLayout::new(card, slots).unwrap()
}

fn of(token: &str) -> ReactionCoordinate {
    let at = MOLECULES.iter().position(|row| row.0 == token).unwrap();
    Species(ComponentIx(at as u32))
}

fn atom(component: u32, atomic_number: u8) -> ReactionCoordinate {
    AttributedElement {
        component: ComponentIx(component),
        atomic_number,
    }
}

/// A reaction as its equation: who takes part, and how many of them go in (negative) or come out.
type Equation = Vec<(ReactionCoordinate, i32)>;

fn load(equation: &Equation) -> Result<AttributedReactionCard, AttributedReactionError> {
    let mut parts = equation.clone();
    parts.sort_unstable();
    let (coordinates, coefficients): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
    let card = UnitCardRef {
        id: UnitCardId::parse("card:test:l1:reaction@0.1.0").unwrap(),
        digest: Digest32::of("test.card", b"BD-057"),
    };
    let reaction = ReactionColumn {
        index: 3,
        coefficients: coefficients.into(),
    };
    AttributedReactionCard::admit_in_layout(card, &layout(), coordinates, vec![reaction])
}

/// Every reaction of the chain that BD-058 closes, and the two of FX-EDR-20.
fn honest() -> Vec<(&'static str, Equation)> {
    vec![
        (
            "combustion",
            vec![
                (of("CH4"), -1),
                (of("O2"), -2),
                (of("CO2"), 1),
                (of("H2O"), 2),
            ],
        ),
        (
            "reforming",
            vec![
                (of("CH4"), -1),
                (of("H2O"), -1),
                (of("CO"), 1),
                (of("H2"), 3),
            ],
        ),
        (
            "shift",
            vec![
                (of("CO"), -1),
                (of("H2O"), -1),
                (of("CO2"), 1),
                (of("H2"), 1),
            ],
        ),
        // R-S + 2 H2 = R-H2 + H2S. The oil gives a sulfur and takes two hydrogens (§14.5).
        (
            "desulfurization",
            vec![
                (atom(OIL, 16), -1),
                (atom(OIL, 1), 2),
                (of("H2"), -2),
                (of("H2S"), 1),
            ],
        ),
        (
            "Claus furnace",
            vec![
                (of("H2S"), -2),
                (of("O2"), -3),
                (of("SO2"), 2),
                (of("H2O"), 2),
            ],
        ),
        (
            "Claus converter",
            vec![
                (of("H2S"), -2),
                (of("SO2"), -1),
                (of("S"), 3),
                (of("H2O"), 2),
            ],
        ),
        (
            "tail gas",
            vec![
                (of("SO2"), -1),
                (of("H2"), -3),
                (of("H2S"), 1),
                (of("H2O"), 2),
            ],
        ),
        (
            "coke to CO",
            vec![(atom(COKE, 6), -2), (of("O2"), -1), (of("CO"), 2)],
        ),
        (
            "coke to CO2",
            vec![(atom(COKE, 6), -1), (of("O2"), -1), (of("CO2"), 1)],
        ),
        (
            "coke's hydrogen",
            vec![(atom(COKE, 1), -4), (of("O2"), -1), (of("H2O"), 2)],
        ),
        (
            "coke's sulfur",
            vec![(atom(COKE, 16), -1), (of("O2"), -1), (of("SO2"), 1)],
        ),
        ("coke's nitrogen", vec![(atom(COKE, 7), -2), (of("N2"), 1)]),
        (
            "nickel to the catalyst",
            vec![(atom(OIL, 28), -1), (atom(CATALYST, 28), 1)],
        ),
        (
            "vanadium to the catalyst",
            vec![(atom(OIL, 23), -1), (atom(CATALYST, 23), 1)],
        ),
    ]
}

/// The atoms that an equation makes, counted without the crate.
fn made(equation: &Equation) -> Vec<(u8, i128)> {
    let mut sums = std::collections::BTreeMap::new();
    for (part, coefficient) in equation {
        let atoms = match part {
            Species(ix) => MOLECULES[ix.0 as usize].1.to_vec(),
            AttributedElement { atomic_number, .. } => vec![(*atomic_number, 1)],
        };
        for (z, count) in atoms {
            *sums.entry(z).or_insert(0) += i128::from(count) * i128::from(*coefficient);
        }
    }
    sums.into_iter().filter(|row| row.1 != 0).collect()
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

#[test]
fn every_card_of_the_chain_closes_at_any_extent() {
    let layout = layout();
    // Plenty of everything, so that no extent below runs out.
    let plenty = 1_000_000_000_000;
    let rows = (0..13).map(|ix| {
        let row = if ix < OIL {
            MaterialAmount::Species {
                umol: plenty,
                carry_nmol: 0,
            }
        } else {
            MaterialAmount::Attributed {
                bulk_umol: [plenty; 7],
                ash_ug: 11,
            }
        };
        (ComponentIx(ix), row)
    });
    let feed = StreamInventory::new(&layout, rows, []).unwrap();
    let before = feed.elements(&layout).unwrap();
    let mut dice = Dice(1);
    for (reaction, equation) in honest() {
        assert_eq!(made(&equation), [], "{reaction}");
        let card = load(&equation).unwrap_or_else(|error| panic!("{reaction}: {error:?}"));
        for _ in 0..1_000 {
            let extent = dice.below(200_000_000_001) as i64 - 100_000_000_000;
            let extents = [(3, ReactionExtent(extent))];
            let after = card.apply_to_stream(&layout, &feed, &extents).unwrap();
            assert_eq!(
                after.elements(&layout).unwrap(),
                before,
                "{reaction} {extent}"
            );
            assert_ne!(after, feed, "{reaction} {extent}");
        }
        println!(
            r#"case {{"case": "{reaction}", "digest": "{}"}}"#,
            card.digest()
        );
    }
}

/// One coefficient of an honest card is changed, and the refusal names every element that no longer balances.
#[test]
fn a_card_with_one_wrong_coefficient_is_refused_with_its_whole_residual() {
    let (mut dice, honest) = (Dice(2), honest());
    let mut several = 0;
    for _ in 0..10_000 {
        let mut equation = honest[dice.below(honest.len() as u64) as usize].1.clone();
        let part = dice.below(equation.len() as u64) as usize;
        let change = 1 + dice.below(5) as i32;
        equation[part].1 += if dice.below(2) == 0 { change } else { -change };
        let expected = made(&equation);
        assert_ne!(expected, []);
        let error = load(&equation).unwrap_err();
        several += usize::from(expected.len() > 1);
        let residual = expected.into();
        let reaction = 3;
        assert_eq!(
            error,
            AttributedReactionError::NonConserving { reaction, residual }
        );
    }
    assert!(several > 3_000, "{several}");
}

/// The three cards of the plan that must never reach a kernel: two hydrogens too few, a sulfide forgotten, and metals that nobody keeps.
#[test]
fn the_planted_cards_are_refused_with_102_and_exit_3() {
    let planted: [(Equation, &[(u8, i128)]); 3] = [
        (
            vec![
                (of("CH4"), -1),
                (of("H2O"), -1),
                (of("CO"), 1),
                (of("H2"), 2),
            ],
            &[(1, -2)],
        ),
        (
            vec![(atom(OIL, 16), -1), (atom(OIL, 1), 2), (of("H2"), -2)],
            &[(1, -2), (16, -1)],
        ),
        (
            vec![(atom(OIL, 28), -1), (atom(OIL, 23), -4)],
            &[(23, -4), (28, -1)],
        ),
    ];
    for (equation, residual) in planted {
        let error = load(&equation).unwrap_err();
        let residual = residual.into();
        let reaction = 3;
        assert_eq!(
            error,
            AttributedReactionError::NonConserving { reaction, residual }
        );
        let code = error.refusal_code().unwrap();
        let said = format!("{error:?}");
        let refusal = Refusal::new(code, error.subcase(), error.raised_by(), said).unwrap();
        assert_eq!((refusal.code().value(), refusal.exit().value()), (102, 3));
        assert_eq!(refusal.subcase(), Some("reaction_matrix_not_conserving"));
        assert_eq!(refusal.fix(), &FixKind::FixBasisMap);
    }
}

/// The largest coefficients that there are, on both sides of every column, do not wrap.
#[test]
fn the_largest_coefficients_are_counted_without_wrapping() {
    let equation = vec![
        (of("CH4"), i32::MIN),
        (of("H2"), i32::MIN),
        (of("CO2"), i32::MAX),
    ];
    let error = load(&equation).unwrap_err();
    let (low, high) = (i128::from(i32::MIN), i128::from(i32::MAX));
    let residual = [(1, 6 * low), (6, low + high), (8, 2 * high)].into();
    let reaction = 3;
    assert_eq!(
        error,
        AttributedReactionError::NonConserving { reaction, residual }
    );
}
