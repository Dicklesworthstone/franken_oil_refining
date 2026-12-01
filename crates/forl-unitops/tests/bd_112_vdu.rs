use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, InventoryError, MaterialAmount,
    StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, ReferenceKind, SpeciesToken};
use forl_unitops::wash::{WashLawError, WashZoneLaw};
use forl_unitops::{WashCardError, WashError, WashPoint, WashZoneCard};

fn layout(tag: &[u8]) -> ComponentLayout {
    let rev = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("fixture", tag),
    };
    ComponentLayout::new(
        rev.clone(),
        vec![
            (
                ComponentIx(3),
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse("H2O").unwrap(),
                    standard_state: ReferenceKind::parse("liquid").unwrap(),
                    atoms: vec![(1, 2), (8, 1)].into(),
                },
            ),
            (
                ComponentIx(8),
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("resid").unwrap(),
                    characterization: rev,
                },
            ),
        ],
    )
    .unwrap()
}

fn point(wash_kg_per_hour: u64, entrained_parts: u64, total_parts: u64) -> WashPoint {
    WashPoint {
        wash_kg_per_hour,
        entrained_parts,
        total_parts,
    }
}

fn empty(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(layout, [], []).unwrap()
}

#[test]
fn one_percent_carryover_dilutes_nickel_in_the_actual_mixed_mass() {
    // A one-day interval with integer toy weights C=12, H=1, Ni=59.
    let layout = layout(b"c0");
    let weights = AtomicWeights::new(
        Digest32::of("fixture", b"toy weights"),
        &[(6, 12_000_000), (1, 1_000_000), (28, 59_000_000)],
    )
    .unwrap();
    let stock = |mass_kg: i64, nickel_kg: i64| {
        let nickel_umol = nickel_kg * 1_000_000_000 / 5900 * 100;
        let carrier_ug = mass_kg * 1_000_000_000 - nickel_umol * 59;
        let carbon_umol = carrier_ug / 1400 * 100;
        let hydrogen_umol = carrier_ug - 12 * carbon_umol;
        StreamInventory::new(
            &layout,
            [(
                ComponentIx(8),
                MaterialAmount::Attributed {
                    bulk_umol: [carbon_umol, hydrogen_umol, 0, 0, 0, nickel_umol, 0],
                    ash_ug: 0,
                },
            )],
            [],
        )
        .unwrap()
    };
    let clean = stock(100_000, 0);
    let residue = stock(1_000_000, 100);
    let before = StreamInventory::mix(&layout, &[clean.clone(), residue.clone()]).unwrap();
    let card = WashZoneCard::new(vec![point(10, 1, 100), point(20, 0, 1)]).unwrap();
    let no_carryover = card.run(&layout, 20, clean.clone(), &residue).unwrap();
    assert_eq!(no_carryover.hvgo, clean);
    assert_eq!(no_carryover.vacuum_residue, residue);

    // At a fractional wash rate one kg/h above the minimum, e₀=0.02
    // and κ=ln 2 give the same 1% carryover as the tabulated witness.
    let law = WashZoneLaw::new(9.875, 0.02, std::f64::consts::LN_2, 100).unwrap();
    let evaluated = law.run(&layout, 10.875, clean.clone(), &residue).unwrap();
    let products = card.run(&layout, 10, clean, &residue).unwrap();
    assert_eq!(evaluated.point.wash_kg_per_hour, 10.875);
    assert!((evaluated.point.modeled_fraction - 0.01).abs() < 1e-15);
    assert_eq!(
        (evaluated.point.entrained_parts, evaluated.point.total_parts),
        (1, 100)
    );
    assert_eq!(evaluated.hvgo, products.hvgo);
    assert_eq!(evaluated.vacuum_residue, products.vacuum_residue);
    assert_eq!(evaluated.receipts, products.receipts);
    let hvgo = products.hvgo.elements(&layout).unwrap();
    let mass_fg = weights.mass_fg(&hvgo).unwrap();
    let fg_per_kg = 1_000_000_000_000_000_000_i128;
    assert_eq!(mass_fg, 110_000 * fg_per_kg);
    let nickel_fg = hvgo.atoms_nmol[28] * 59_000_000;
    // Initial nickel rounded down to 100 µmol; carryover within 1 µmol.
    assert!((fg_per_kg - nickel_fg).abs() < 59_000_000_000);
    let ppm = nickel_fg as f64 / mass_fg as f64 * 1e6;
    assert!((ppm - 9.090909).abs() < 0.00001);
    assert_eq!(products.receipts.len(), 3);
    assert_eq!(
        StreamInventory::mix(&layout, &[products.hvgo, products.vacuum_residue]).unwrap(),
        before
    );
}

#[test]
fn species_grains_and_trace_accounts_follow_the_liquid() {
    let basis = layout(b"mixed");
    let feed = StreamInventory::new(
        &basis,
        [(
            ComponentIx(3),
            MaterialAmount::Species {
                umol: 2,
                carry_nmol: -100,
            },
        )],
        [
            (TraceAccount::SodiumChloride, 8),
            (TraceAccount::OrganicChlorine(ComponentIx(8)), 6),
        ],
    )
    .unwrap();
    let card = WashZoneCard::new(vec![point(5, 1, 1), point(6, 1, 2)]).unwrap();
    let all = card.run(&basis, 5, empty(&basis), &feed).unwrap();
    assert_eq!(all.hvgo, feed);
    assert_eq!(all.vacuum_residue, empty(&basis));
    let half = card.run(&basis, 6, empty(&basis), &feed).unwrap();
    for leg in [&half.hvgo, &half.vacuum_residue] {
        assert_eq!(leg.traces()[&TraceAccount::SodiumChloride], 4);
        assert_eq!(
            leg.traces()[&TraceAccount::OrganicChlorine(ComponentIx(8))],
            3
        );
        let MaterialAmount::Species { umol, carry_nmol } = leg.rows()[&ComponentIx(3)] else {
            panic!("lost species identity");
        };
        assert_eq!(umol * 1000 + i64::from(carry_nmol), 950);
    }
    assert_eq!(
        StreamInventory::mix(&basis, &[half.hvgo, half.vacuum_residue]).unwrap(),
        feed
    );
}

#[test]
fn uncharacterized_rates_and_cross_revision_material_are_refused() {
    let basis = layout(b"a");
    let card = WashZoneCard::new(vec![point(5, 1, 10), point(9, 1, 15)]).unwrap();
    for rate in [0, 4, 6, 10, u64::MAX] {
        assert_eq!(
            card.run(&basis, rate, empty(&basis), &empty(&basis))
                .unwrap_err()
                .refusal_code(),
            Some(106)
        );
    }
    let other = empty(&layout(b"other"));
    assert_eq!(
        card.run(&basis, 5, empty(&basis), &other).unwrap_err(),
        WashError::Inventory(InventoryError::LayoutMismatch)
    );
}

#[test]
fn card_admission_checks_exact_shares_and_ordering() {
    assert_eq!(WashZoneCard::new(vec![]).unwrap_err(), WashCardError::Empty);
    for invalid in [point(0, 0, 0), point(0, 2, 1)] {
        assert_eq!(
            WashZoneCard::new(vec![invalid]).unwrap_err(),
            WashCardError::InvalidFraction
        );
    }
    assert_eq!(
        WashZoneCard::new(vec![point(2, 1, 2), point(2, 0, 1)]).unwrap_err(),
        WashCardError::UnorderedRates
    );
    assert_eq!(
        WashZoneCard::new(vec![point(1, u64::MAX - 1, u64::MAX), point(2, 1, 1)]).unwrap_err(),
        WashCardError::IncreasingEntrainment
    );
}

#[test]
fn modeled_entrainment_and_quantized_carryover_decrease_with_wash_rate() {
    let law = WashZoneLaw::new(5.125, 0.376, 0.8, 1_000_000).unwrap();
    let mut previous = law.evaluate(5.125).unwrap();
    assert_eq!(previous.entrained_parts, 376_000);
    for i in 1..=2000 {
        let rate = 5.125 + f64::from(i) / 128.0;
        let next = law.evaluate(rate).unwrap();
        assert!(next.modeled_fraction < previous.modeled_fraction);
        assert!(next.entrained_parts <= previous.entrained_parts);
        let applied = next.entrained_parts as f64 / next.total_parts as f64;
        assert!((applied - next.modeled_fraction).abs() <= 0.50000001e-6);
        previous = next;
    }
}

#[test]
fn exact_card_weights_cover_ties_wide_denominators_and_underflow() {
    let applied = |fraction, denominator| {
        WashZoneLaw::new(0.0, fraction, 0.0, denominator)
            .unwrap()
            .evaluate(f64::MAX)
            .unwrap()
            .entrained_parts
    };
    assert_eq!(applied(0.25, 2), 0);
    assert_eq!(applied(0.75, 2), 2);
    assert_eq!(applied(0.5, u64::MAX), 1u64 << 63);
    assert_eq!(applied(1.0, u64::MAX), u64::MAX);
    assert_eq!(applied(0.5, u64::MAX - 2), (1u64 << 63) - 2);
    assert_eq!(applied(f64::from_bits(1), u64::MAX), 0);
    let none = WashZoneLaw::new(0.0, 0.0, 1.0, 100).unwrap();
    assert_eq!(none.evaluate(3.75).unwrap().modeled_fraction, 0.0);
    let steep = WashZoneLaw::new(2.0, 1.0, f64::MAX, 1000).unwrap();
    assert_eq!(steep.evaluate(2.0).unwrap().entrained_parts, 1000);
    assert_eq!(steep.evaluate(f64::MAX).unwrap().entrained_parts, 0);
}

#[test]
fn wash_card_and_operating_domain_are_checked_before_routing() {
    use WashLawError::*;
    for (min, base, decay, den, error) in [
        (f64::NAN, 0.1, 1.0, 1, InvalidMinimumRate),
        (-1.0, 0.1, 1.0, 1, InvalidMinimumRate),
        (0.0, f64::NAN, 1.0, 1, InvalidBaseFraction),
        (0.0, 1.001, 1.0, 1, InvalidBaseFraction),
        (0.0, 0.1, -0.1, 1, InvalidDecayCoefficient),
        (0.0, 0.1, f64::INFINITY, 1, InvalidDecayCoefficient),
        (0.0, 0.0, 0.0, 0, ZeroDenominator),
    ] {
        assert_eq!(WashZoneLaw::new(min, base, decay, den).unwrap_err(), error);
    }
    let law = WashZoneLaw::new(1.5, 0.01, 2.0, 1000).unwrap();
    assert_eq!(law.evaluate(1.499).unwrap_err().refusal_code(), Some(106));
    assert_eq!(
        law.evaluate(f64::NAN).unwrap_err(),
        WashError::InvalidWashRate
    );
    assert_eq!(
        law.evaluate(f64::INFINITY).unwrap_err(),
        WashError::InvalidWashRate
    );
}
