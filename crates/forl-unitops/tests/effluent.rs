//! Synthetic gross wet-gas and rich-water limits for the §18.2 screen.
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::hydrotreater::effluent::{EffluentError, EffluentWindow, WindowLimit};
use forl_unitops::sws::SwsSpecies;

const H2: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const NH3: ComponentIx = ComponentIx(2);
const WATER: ComponentIx = ComponentIx(3);
const ALIAS: ComponentIx = ComponentIx(4);
const OIL: ComponentIx = ComponentIx(5);
const SPECIES: SwsSpecies = SwsSpecies {
    water: WATER,
    hydrogen_sulfide: H2S,
    ammonia: NH3,
};

fn layout() -> ComponentLayout {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("effluent-test", b"layout"),
    };
    let gas = |name: &str, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    let ammonia = gas("NH3", &[(1, 3), (7, 1)]);
    ComponentLayout::new(
        revision.clone(),
        vec![
            (H2, gas("H2", &[(1, 2)])),
            (H2S, gas("H2S", &[(1, 2), (16, 1)])),
            (NH3, ammonia.clone()),
            (WATER, gas("H2O", &[(1, 2), (8, 1)])),
            (ALIAS, ammonia),
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("oil").unwrap(),
                    characterization: revision,
                },
            ),
        ],
    )
    .unwrap()
}

fn stream(layout: &ComponentLayout, rows: &[(ComponentIx, i64, i16)]) -> StreamInventory {
    StreamInventory::new(
        layout,
        rows.iter()
            .map(|&(ix, umol, carry_nmol)| (ix, MaterialAmount::Species { umol, carry_nmol })),
        [],
    )
    .unwrap()
}

fn limit(numerator: u32, denominator: u32) -> WindowLimit {
    WindowLimit {
        numerator,
        denominator,
        critical: true,
    }
}

#[test]
fn measured_wash_can_clear_the_gas_window_but_overload_the_rich_water() {
    let l = layout();
    let window = EffluentWindow::new(
        &l,
        SPECIES,
        [H2, NH3, H2S],
        limit(160, 9),
        Some(limit(1, 100)),
    )
    .unwrap();
    let before = stream(&l, &[(NH3, 10, 0), (H2S, 20, 0), (H2, 70, 0)]);
    let after = stream(&l, &[(NH3, 2, 0), (H2S, 5, 0), (H2, 68, 0)]);
    let wash = |carry| {
        let water = stream(&l, &[(WATER, 800, carry)]);
        let rich = stream(
            &l,
            &[(WATER, 800, carry), (NH3, 8, 0), (H2S, 15, 0), (H2, 2, 0)],
        );
        window.evaluate(&before, &water, &after, &rich)
    };
    let report = wash(0).unwrap();
    assert_eq!(report.before.kp_mol_percent_squared, Some(200.0));
    assert!(report.before.exceeded);
    // Both limits at equality, including a non-binary-representable Kp.
    assert_eq!(report.after.total_nmol, 75_000);
    assert!(!report.after.exceeded);
    assert_eq!(report.paired_nmol, 8_000);
    assert_eq!(report.paired_per_water, Some(0.01));
    assert!(!report.liquid_exceeded);
    let error = wash(-1).unwrap_err();
    assert_eq!(error.refusal_code(), Some(110));
    let EffluentError::Critical(report) = error else {
        panic!("expected a critical window")
    };
    assert_eq!(report.water_nmol, 799_999);
    assert!(!report.after.exceeded);
    assert!(report.liquid_exceeded);
}

#[test]
fn signed_nanomole_difference_matters_above_binary64_resolution() {
    let l = layout();
    let critical = limit(100, 1);
    let diagnostic = WindowLimit {
        critical: false,
        ..critical
    };
    let empty = stream(&l, &[]);
    let evaluate = |carry, bound| {
        let gas = stream(
            &l,
            &[
                (NH3, 1_000_000_000_000_000_000, carry),
                (H2S, 1_000_000_000_000_000_000, 0),
                (WATER, 2_000_000_000_000_000_000, 0),
                (H2, 6_000_000_000_000_000_000, -carry),
            ],
        );
        EffluentWindow::new(&l, SPECIES, [H2S, H2, WATER, NH3], bound, None)
            .unwrap()
            .evaluate(&gas, &empty, &gas, &empty)
    };
    let equal = evaluate(0, critical).unwrap();
    assert_eq!(equal.before.total_nmol, 10_000_000_000_000_000_000_000);
    assert!(!equal.after.exceeded);
    assert!(!evaluate(-1, critical).unwrap().after.exceeded);
    let exceeded = evaluate(1, diagnostic).unwrap();
    assert!(exceeded.after.exceeded);
    assert_eq!(
        equal.after.kp_mol_percent_squared,
        exceeded.after.kp_mol_percent_squared
    );
    assert_eq!(evaluate(1, critical).unwrap_err().refusal_code(), Some(110));
}

#[test]
fn missing_or_invented_capture_and_uncharacterized_diluents_refuse() {
    let l = layout();
    let window = EffluentWindow::new(&l, SPECIES, [H2S, NH3], limit(0, 1), None).unwrap();
    let inlet = stream(&l, &[(H2S, 2, 0), (NH3, 1, 0)]);
    let empty = stream(&l, &[]);
    let water = stream(&l, &[(WATER, 100, 0)]);
    let rich = stream(&l, &[(WATER, 100, 0), (NH3, 1, 0), (H2S, 2, -1)]);
    assert_eq!(
        window.evaluate(&inlet, &water, &empty, &rich).unwrap_err(),
        EffluentError::Unbalanced {
            component: H2S,
            inlet_nmol: 2000,
            outlet_nmol: 1999
        }
    );
    assert_eq!(
        window.evaluate(&inlet, &empty, &empty, &inlet).unwrap_err(),
        EffluentError::MissingLiquidWater,
    );
    let diluted = stream(&l, &[(H2, 10, 0)]);
    assert_eq!(
        window
            .evaluate(&diluted, &empty, &diluted, &empty)
            .unwrap_err(),
        EffluentError::UnexpectedComponent(H2)
    );
    assert_eq!(
        window.evaluate(&empty, &inlet, &empty, &empty).unwrap_err(),
        EffluentError::ImpureWashWater(H2S)
    );
    let trace = StreamInventory::new(&l, [], [(TraceAccount::AmmoniumChloride, 1)]).unwrap();
    assert_eq!(
        window.evaluate(&trace, &empty, &trace, &empty).unwrap_err(),
        EffluentError::TraceInventory
    );
}

#[test]
fn absent_gas_is_distinguished_from_zero_exposure_and_wet_gas_condensation() {
    let l = layout();
    let window = EffluentWindow::new(
        &l,
        SPECIES,
        [NH3, WATER, H2S],
        limit(0, 1),
        Some(limit(1, 10)),
    )
    .unwrap();
    let empty = stream(&l, &[]);
    let clean = stream(&l, &[(NH3, 1, 0)]);
    let bypass = window.evaluate(&clean, &empty, &clean, &empty).unwrap();
    assert_eq!(bypass.after.kp_mol_percent_squared, Some(0.0));
    assert_eq!(bypass.paired_per_water, None);
    let wet = stream(&l, &[(NH3, 2, 0), (H2S, 1, 0), (WATER, 7, 0)]);
    let makeup = stream(&l, &[(WATER, 3, 0)]);
    let rich = stream(&l, &[(NH3, 2, 0), (H2S, 1, 0), (WATER, 10, 0)]);
    let all = window.evaluate(&wet, &makeup, &empty, &rich).unwrap();
    assert_eq!(all.before.kp_mol_percent_squared, Some(200.0));
    assert_eq!(all.after.kp_mol_percent_squared, None);
    assert_eq!(all.injected_water_nmol, 3000);
    assert_eq!(all.water_nmol, 10_000);
    assert_eq!(all.paired_nmol, 1000);
    assert!(!all.liquid_exceeded);
}

#[test]
fn limit_and_species_binding_are_admitted_before_evaluation() {
    let l = layout();
    let screen = |gases: Vec<ComponentIx>, kp| EffluentWindow::new(&l, SPECIES, gases, kp, None);
    assert_eq!(
        screen(vec![NH3, H2S], limit(1, 0)).unwrap_err(),
        EffluentError::InvalidLimit
    );
    assert_eq!(
        screen(vec![NH3, H2S], limit(2501, 1)).unwrap_err(),
        EffluentError::InvalidLimit
    );
    assert_eq!(
        screen(vec![H2S], limit(1, 1)).unwrap_err(),
        EffluentError::MissingGas(NH3)
    );
    assert_eq!(
        screen(vec![NH3, H2S, ALIAS], limit(1, 1)).unwrap_err(),
        EffluentError::DuplicateSpecies(ALIAS)
    );
    let error = screen(vec![NH3, H2S, OIL], limit(1, 1)).unwrap_err();
    assert_eq!(error.refusal_code(), Some(917));
    assert_eq!(error.raised_by(), "forl-basis");
}
