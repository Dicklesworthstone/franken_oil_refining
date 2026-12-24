use forl_balance::{
    ReactionColumn, ReactionExtent, StoichMatrix,
    closure::{AuditError, StepMaterials, audit_material_step},
};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, Refusal, SimTimeNs, SpeciesToken, UnitCardId,
    UnitCardRef, UnitId,
};

fn card() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l1:transfer@0.1.0").unwrap(),
        digest: Digest32::of("test.card", b"transfer"),
    }
}

fn layout() -> ComponentLayout {
    let name = |s| ReferenceKind::parse(s).unwrap();
    let species = |s| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2O").unwrap(),
        atoms: vec![(1, 2), (8, 1)].into(),
        standard_state: name(s),
    };
    let rev = DependencyRef {
        kind: name("basis"),
        digest: Digest32::of("test", b"basis"),
    };
    ComponentLayout::new(
        rev,
        vec![
            (ComponentIx(1), species("liquid")),
            (ComponentIx(5), species("vapour")),
        ],
    )
    .unwrap()
}

fn water(layout: &ComponentLayout, amount: i64) -> StreamInventory {
    StreamInventory::new(
        layout,
        [(
            ComponentIx(1),
            MaterialAmount::Species {
                umol: amount,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap()
}

#[test]
fn closure_includes_opening_and_closing_holdup_and_declared_sinks() {
    let basis = layout();
    let weights = AtomicWeights::new(basis.digest(), &[(1, 1_007_940), (8, 15_999_000)]).unwrap();
    let feeds = [water(&basis, 10)];
    let products = [water(&basis, 8)];
    let before = [water(&basis, 5)];
    let after = [water(&basis, 6)];
    let sinks = [water(&basis, 1)];
    let mut step = StepMaterials {
        inflows: &feeds,
        outflows: &products,
        holdup_before: &before,
        holdup_after: &after,
        sinks: &sinks,
    };
    let audit = |s: &StepMaterials| {
        audit_material_step(
            &UnitId::parse("test/CDU-1").unwrap(),
            SimTimeNs(9),
            &card(),
            &basis,
            &weights,
            s,
        )
    };
    let closed = audit(&step).unwrap();
    assert_eq!(
        closed.feed_mass_fg,
        10_000 * (2 * 1_007_940_i128 + 15_999_000)
    );
    assert_eq!(closed.holdup_delta.atoms_nmol[8], 1000);
    step.sinks = &[];
    assert_eq!(
        audit(&step).unwrap_err(),
        AuditError::ElementResidual {
            atomic_number: 1,
            nmol: 2000
        }
    );
}

#[test]
fn admitted_reaction_preserves_unrelated_species_and_submicromole_inventory() {
    let layout = layout();
    let matrix = StoichMatrix::admit_in_layout(
        card(),
        &layout,
        &[ComponentIx(1), ComponentIx(5)],
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![-1, 1].into(),
        }],
    )
    .unwrap();
    let feed = StreamInventory::new(
        &layout,
        [(
            ComponentIx(1),
            MaterialAmount::Species {
                umol: 8,
                carry_nmol: -7,
            },
        )],
        [(TraceAccount::SodiumChloride, 9)],
    )
    .unwrap();
    let product = matrix
        .apply_to_stream(&layout, &feed, &[(0, ReactionExtent(7))])
        .unwrap();
    assert_eq!(feed.elements(&layout), product.elements(&layout));
    assert_eq!(product.traces(), feed.traces());
    assert_eq!(
        product.rows()[&ComponentIx(5)],
        MaterialAmount::Species {
            umol: 7,
            carry_nmol: 0
        }
    );
    assert_ne!(product.digest(), feed.digest());
    assert!(
        matrix
            .apply_to_stream(&layout, &feed, &[(0, ReactionExtent(8))])
            .is_err()
    );
    assert_eq!(
        feed.rows()[&ComponentIx(1)],
        MaterialAmount::Species {
            umol: 8,
            carry_nmol: -7
        }
    );
}

/// The same component numbers can mean something else in another edition of the layout.
#[test]
fn a_stream_of_another_layout_edition_does_not_react() {
    use forl_balance::{ReactionError::LayoutMismatch, closure::StreamReactionError::Reaction};
    let own = layout();
    let edition = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test", b"other-edition"),
    };
    let other = ComponentLayout::new(edition, own.slots().to_vec()).unwrap();
    let matrix = StoichMatrix::admit_in_layout(
        card(),
        &own,
        &[ComponentIx(1), ComponentIx(5)],
        vec![ReactionColumn {
            index: 0,
            coefficients: vec![-1, 1].into(),
        }],
    )
    .unwrap();
    let extents = [(0, ReactionExtent(7))];
    let react =
        |layout, feed: &ComponentLayout| matrix.apply_to_stream(layout, &water(feed, 8), &extents);
    assert!(react(&own, &own).is_ok());
    for (layout, feed) in [(&own, &other), (&other, &own), (&other, &other)] {
        assert_eq!(react(layout, feed), Err(Reaction(LayoutMismatch)));
    }
}

#[test]
fn hydrolysis_settles_water_carry_on_the_second_step_and_neutralization_closes() {
    use TraceAccount::*;
    use forl_balance::trace::{TraceReaction::*, TraceReactionError, apply_trace_extents};
    let layout = layout();
    let water = ComponentIx(1);
    let feed = StreamInventory::new(
        &layout,
        [(
            water,
            MaterialAmount::Species {
                umol: 2,
                carry_nmol: 0,
            },
        )],
        [(MagnesiumChloride, 600), (SodiumHydroxide, 1200)],
    )
    .unwrap();
    let extents = [(MagnesiumChlorideHydrolysis { water }, 300)];
    let first = apply_trace_extents(&layout, &feed, &extents).unwrap();
    let second = apply_trace_extents(&layout, &first, &extents).unwrap();
    assert_eq!(
        first.rows()[&water],
        MaterialAmount::Species {
            umol: 2,
            carry_nmol: -600
        }
    );
    assert_eq!(
        second.rows()[&water],
        MaterialAmount::Species {
            umol: 1,
            carry_nmol: -200
        }
    );
    assert_eq!(second.traces()[&HydrogenChloride], 1200);
    assert_eq!(second.traces()[&MagnesiumHydroxide], 600);
    assert!(!second.traces().contains_key(&MagnesiumChloride));
    assert_eq!(
        apply_trace_extents(&layout, &second, &extents),
        Err(TraceReactionError::InsufficientTrace(MagnesiumChloride))
    );
    let neutral = apply_trace_extents(
        &layout,
        &second,
        &[(HydrogenChlorideNeutralization { water }, 1200)],
    )
    .unwrap();
    let direct = apply_trace_extents(&layout, &feed, &[(MagnesiumCausticExchange, 600)]).unwrap();
    assert_eq!(neutral, direct);
    assert_eq!(direct.traces()[&SodiumChloride], 1200);
    assert_eq!(feed.elements(&layout), direct.elements(&layout));
    assert_eq!(
        apply_trace_extents(
            &layout,
            &feed,
            &[(AmmoniumChlorideFormation { ammonia: water }, 1)]
        ),
        Err(TraceReactionError::WrongBulkSpecies(water))
    );
}

/// CaCl2 + 2 H2O = Ca(OH)2 + 2 HCl, down to the last of the water.
#[test]
fn calcium_chloride_hydrolysis_may_take_the_last_water() {
    use TraceAccount::*;
    use forl_balance::trace::{TraceReaction::*, TraceReactionError, apply_trace_extents};
    let layout = layout();
    let water = ComponentIx(1);
    let wet = |umol, carry_nmol| (water, MaterialAmount::Species { umol, carry_nmol });
    let feed = StreamInventory::new(&layout, [wet(1, 200)], [(CalciumChloride, 700)]).unwrap();
    let react = |extent| {
        let extents = [(CalciumChlorideHydrolysis { water }, extent)];
        apply_trace_extents(&layout, &feed, &extents)
    };
    let dry = react(600).unwrap();
    let salts = [
        (CalciumChloride, 100),
        (CalciumHydroxide, 600),
        (HydrogenChloride, 1200),
    ];
    assert_eq!(
        dry,
        StreamInventory::new(&layout, [wet(0, 0)], salts).unwrap()
    );
    assert_eq!(dry.elements(&layout), feed.elements(&layout));
    assert_eq!(react(601), Err(TraceReactionError::InsufficientBulk(water)));
}

/// NH3 + HCl = NH4Cl, one of each.
#[test]
fn ammonium_chloride_takes_one_ammonia_for_each_hydrogen_chloride() {
    use TraceAccount::*;
    use forl_balance::trace::{TraceReaction::*, TraceReactionError, apply_trace_extents};
    let ammonia = ComponentIx(2);
    let name = |s| ReferenceKind::parse(s).unwrap();
    let layout = ComponentLayout::new(
        DependencyRef {
            kind: name("basis"),
            digest: Digest32::of("test", b"ammonia"),
        },
        vec![(
            ammonia,
            ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse("NH3").unwrap(),
                atoms: vec![(1, 3), (7, 1)].into(),
                standard_state: name("gas"),
            },
        )],
    )
    .unwrap();
    let gas = |umol, carry_nmol| (ammonia, MaterialAmount::Species { umol, carry_nmol });
    let feed = StreamInventory::new(&layout, [gas(2, 0)], [(HydrogenChloride, 1500)]).unwrap();
    let form = |extent| {
        let extents = [(AmmoniumChlorideFormation { ammonia }, extent)];
        apply_trace_extents(&layout, &feed, &extents)
    };
    let salt = form(1500).unwrap();
    assert_eq!(
        salt,
        StreamInventory::new(&layout, [gas(1, -500)], [(AmmoniumChloride, 1500)]).unwrap()
    );
    assert_eq!(salt.elements(&layout), feed.elements(&layout));
    assert_eq!(
        form(1501),
        Err(TraceReactionError::InsufficientTrace(HydrogenChloride))
    );
}

/// 3 in and 1 out raise a stock from 5 to 7, and 1 in and 3 out lower it again. An evaluator that takes the change of stock off once more is 2 umol out.
#[test]
fn a_change_of_stock_counts_once() {
    let basis = layout();
    let weights = AtomicWeights::new(basis.digest(), &[(1, 1_007_940), (8, 15_999_000)]).unwrap();
    let oxygen = |stream: &[StreamInventory]| stream[0].elements(&basis).unwrap().atoms_nmol[8];
    for ([open, inflow, outflow, close], doubled) in [([5, 3, 1, 7], -2000), ([7, 1, 3, 5], 2000)] {
        let [before, feed, product, after] =
            [open, inflow, outflow, close].map(|umol| [water(&basis, umol)]);
        let closed = audit_material_step(
            &UnitId::parse("test/TK-1").unwrap(),
            SimTimeNs(9),
            &card(),
            &basis,
            &weights,
            &StepMaterials {
                inflows: &feed,
                outflows: &product,
                holdup_before: &before,
                holdup_after: &after,
                sinks: &[],
            },
        )
        .unwrap();
        let change = closed.holdup_delta.atoms_nmol[8];
        assert_eq!(change, 1000 * i128::from(close - open));
        let once = oxygen(&feed) - oxygen(&product) - change;
        assert_eq!((once, once - change), (0, doubled));
    }
}

/// 2^63 - 1 umol of water hold 2000 (2^63 - 1) nmol of hydrogen, and a declared weight can push their mass past an i128, alone or in the sum.
#[test]
fn a_mass_beyond_an_i128_is_refused_and_never_wraps() {
    let basis = layout();
    let audit = |hydrogen, streams: &[StreamInventory]| {
        let weights = AtomicWeights::new(basis.digest(), &[(1, hydrogen), (8, 1)]).unwrap();
        audit_material_step(
            &UnitId::parse("test/CDU-1").unwrap(),
            SimTimeNs(9),
            &card(),
            &basis,
            &weights,
            &StepMaterials {
                inflows: streams,
                outflows: streams,
                ..Default::default()
            },
        )
    };
    let full = || water(&basis, i64::MAX);
    // About 2000 x 2^126 fg in one stream.
    let alone = audit(i64::MAX, &[full()]).unwrap_err();
    assert_eq!(alone, AuditError::Inventory(InventoryError::Overflow));
    // 1.66e38 fg are below 2^127 = 1.70e38. Two such streams are not, and wrapped they would weigh less than nothing.
    let heavy = 9_000_000_000_000_000;
    let mass = audit(heavy, &[full()]).unwrap().feed_mass_fg;
    let most = i128::from(i64::MAX);
    assert_eq!(mass, 2000 * most * i128::from(heavy) + 1000 * most);
    assert!(mass.wrapping_add(mass) < 0);
    let together = audit(heavy, &[full(), full()]).unwrap_err();
    assert_eq!(together, AuditError::Overflow);
    for error in [alone, together] {
        assert_eq!(error.refusal_code(), Some(102));
        let refusal = Refusal::new(102, None, "forl-balance", format!("{error:?}")).unwrap();
        assert_eq!(refusal.exit().value(), 3);
    }
}
