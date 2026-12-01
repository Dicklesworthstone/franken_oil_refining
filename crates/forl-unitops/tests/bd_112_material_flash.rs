use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::flash::Phase;
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::separation::{
    FlashBinding, FlashConditions, MaterialFlashError, PhaseOutlet, flash_inventory,
};
use std::collections::BTreeMap;

fn reference() -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("fixture").unwrap(),
        digest: Digest32::of("fixture", b"flash"),
    }
}
fn conditions(pressure_pa: f64) -> FlashConditions {
    FlashConditions {
        temperature_k: 350.0,
        pressure_pa,
        beta_tolerance: 1e-13,
        iterations: 50,
        recovery_denominator: 3,
    }
}

#[test]
fn pressure_moves_molecules_and_carries_explicit_free_trace_routes() {
    let names = ["CH4", "C2H6"];
    let layout = ComponentLayout::new(
        reference(),
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                (
                    ComponentIx(i as u32),
                    ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse(name).unwrap(),
                        atoms: if i == 0 {
                            vec![(1, 4), (6, 1)]
                        } else {
                            vec![(1, 6), (6, 2)]
                        }
                        .into(),
                        standard_state: ReferenceKind::parse("fixture-phase").unwrap(),
                    },
                )
            })
            .collect(),
    )
    .unwrap();
    // Synthetic property cards chosen to produce K = (2, 1/2).
    let low = LeeKeslerCard::new(600.0, 1e6, 0.2, 300.0, 450.0).unwrap();
    let high = LeeKeslerCard::new(600.0, 4e6, 0.2, 300.0, 450.0).unwrap();
    let p = 2.0 * low.saturation_pressure_pa(350.0).unwrap();
    let stock = |n| MaterialAmount::Species {
        umol: n,
        carry_nmol: 0,
    };
    let feed = StreamInventory::new(
        &layout,
        [(ComponentIx(0), stock(30)), (ComponentIx(1), stock(30))],
        [(TraceAccount::SodiumChloride, 1)],
    )
    .unwrap();
    let weights = AtomicWeights::new(reference().digest, &[]).unwrap();
    let bindings = BTreeMap::from([
        (ComponentIx(0), FlashBinding::Defined(high)),
        (ComponentIx(1), FlashBinding::Defined(low)),
    ]);
    let routes = BTreeMap::from([(TraceAccount::SodiumChloride, PhaseOutlet::Liquid)]);
    let run = |pressure| {
        flash_inventory(
            &layout,
            &feed,
            &weights,
            &bindings,
            &routes,
            conditions(pressure),
        )
        .unwrap()
    };
    let mid = run(p);
    assert_eq!(mid.equilibrium.phase, Phase::TwoPhase);
    assert!((mid.equilibrium.vapor_fraction - 0.5).abs() < 1e-12);
    assert_eq!(mid.vapor.rows()[&ComponentIx(0)], stock(20));
    assert_eq!(mid.vapor.rows()[&ComponentIx(1)], stock(10));
    assert_eq!(mid.liquid.traces()[&TraceAccount::SodiumChloride], 1);
    assert_eq!(
        StreamInventory::mix(&layout, &[mid.vapor, mid.liquid]).unwrap(),
        feed
    );
    // With no carrier vapor, mechanical entrainment cannot produce overhead.
    let law = forl_unitops::wash::WashZoneLaw::new(5.0, 0.5, 0.1, 1000).unwrap();
    let inactive =
        forl_unitops::vacuum::wash_flash_products(&layout, run(3.0 * p), &law, 5.0).unwrap();
    assert_eq!(inactive.equilibrium.phase, Phase::Liquid);
    assert_eq!(inactive.applied_entrained_parts, 0);
    assert_eq!(inactive.bottoms, feed);
    let active = forl_unitops::vacuum::wash_flash_products(&layout, run(p), &law, 5.0).unwrap();
    assert_eq!(active.applied_entrained_parts, 500);
    assert_eq!(active.overhead.rows()[&ComponentIx(0)], stock(25));
    assert_eq!(active.overhead.rows()[&ComponentIx(1)], stock(20));
    assert_eq!(
        StreamInventory::mix(&layout, &[active.overhead, active.bottoms]).unwrap(),
        feed
    );
    assert_eq!(run(0.25 * p).equilibrium.phase, Phase::Vapor);
}

#[test]
fn attributed_stock_needs_a_representable_molar_characterization_or_an_explicit_bypass() {
    let ix = ComponentIx(4);
    let layout = ComponentLayout::new(
        reference(),
        vec![(
            ix,
            ComponentKind::Pseudocomponent {
                cut: ReferenceKind::parse("cut").unwrap(),
                characterization: reference(),
            },
        )],
    )
    .unwrap();
    let feed = StreamInventory::new(&layout, [], [(TraceAccount::OrganicChlorine(ix), 1)]).unwrap();
    let weights = AtomicWeights::new(reference().digest, &[(17, 35_450_000)]).unwrap();
    let card = LeeKeslerCard::new(600.0, 1e6, 0.2, 300.0, 450.0).unwrap();
    let run = |b| {
        flash_inventory(
            &layout,
            &feed,
            &weights,
            &BTreeMap::from([(ix, b)]),
            &BTreeMap::new(),
            conditions(10_000_000.0),
        )
    };
    assert_eq!(
        run(FlashBinding::Defined(card)).unwrap_err(),
        MaterialFlashError::WrongStockKind(ix)
    );
    assert_eq!(
        run(FlashBinding::Attributed {
            pressure: card,
            molar_mass_fg_per_nmol: 100_000_000
        })
        .unwrap_err(),
        MaterialFlashError::MoleGrain(ix)
    );
    let cut = run(FlashBinding::Attributed {
        pressure: card,
        molar_mass_fg_per_nmol: 35_450_000,
    })
    .unwrap();
    assert_eq!(cut.liquid, feed);
    let bypass = run(FlashBinding::Bypass(PhaseOutlet::Liquid)).unwrap();
    assert_eq!(bypass.equilibrium.phase, Phase::NoFlow);
    assert_eq!(bypass.liquid, feed);
}
