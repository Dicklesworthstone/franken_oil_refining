//! A feed pressure off the adsorber's curve and a purity off its envelope are two different refusals.

use forl_stream::{ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::psa::{PsaCard, PsaConditions, PsaError, PsaPurity, PsaRecoveryCurve};

const H2: ComponentIx = ComponentIx(0);
const LOWEST_PA: f64 = 1_000_000.0;
const HIGHEST_PA: f64 = 2_500_000.0;

fn purity(numerator: u64, denominator: u64) -> PsaPurity {
    PsaPurity::new(numerator, denominator).unwrap()
}

#[test]
fn pressure_outside_the_curve_refuses_with_106_and_purity_with_110() {
    let layout = ComponentLayout::new(
        DependencyRef {
            kind: ReferenceKind::parse("fixture").unwrap(),
            digest: Digest32::of("psa-pressure-fixture", b"layout"),
        },
        vec![(
            H2,
            ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse("H2").unwrap(),
                atoms: vec![(1, 2)].into(),
                standard_state: ReferenceKind::parse("fixture").unwrap(),
            },
        )],
    )
    .unwrap();
    let curve = PsaRecoveryCurve::new(
        vec![LOWEST_PA, HIGHEST_PA],
        vec![purity(9, 10), purity(99, 100)],
        vec![800, 650, 900, 750],
        1000,
    )
    .unwrap();
    let card = PsaCard::new(&layout, H2, curve, [], None).unwrap();
    let hydrogen = MaterialAmount::Species {
        umol: 1_000,
        carry_nmol: 0,
    };
    let feed = StreamInventory::new(&layout, [(H2, hydrogen)], []).unwrap();
    let run = |feed_pressure_pa, requested_purity| {
        let conditions = PsaConditions {
            feed_pressure_pa,
            requested_purity,
        };
        // The table alone and the material step refuse alike.
        let table = card.recoveries(conditions).map(drop);
        let step = card.run(&layout, &feed, conditions);
        assert_eq!(table.as_ref().err(), step.as_ref().err());
        step
    };

    // Both ends of the curve belong to it: 800 and 900 of 1000 are recovered.
    for (pressure, recovered_nmol) in [(LOWEST_PA, 800_000), (HIGHEST_PA, 900_000)] {
        let result = run(pressure, purity(9, 10)).unwrap();
        assert_eq!(result.product_hydrogen_nmol, recovered_nmol);
    }
    for pressure in [
        LOWEST_PA - 1.0,
        HIGHEST_PA + 1.0,
        0.0,
        -LOWEST_PA,
        f64::INFINITY,
        f64::NAN,
    ] {
        let error = run(pressure, purity(9, 10)).unwrap_err();
        assert_eq!(error, PsaError::PressureOutsideDomain, "{pressure} Pa");
        assert_eq!(error.refusal_code(), Some(106));
        assert_eq!(error.raised_by(), "forl-unitops");
    }
    for requested in [purity(89, 100), purity(999, 1000)] {
        let error = run(HIGHEST_PA, requested).unwrap_err();
        assert_eq!(error, PsaError::PurityOutsideEnvelope);
        assert_eq!(error.refusal_code(), Some(110));
        assert_eq!(error.raised_by(), "forl-unitops");
    }
}
