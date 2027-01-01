//! Provenance and staged-movement tests for externally supplied crude screens.
mod support;
use forl_balance::IntegerApportioner;
use forl_tankage::*;
use std::collections::BTreeSet;
use support::{Fixture, class, origin, tank};

fn stock(f: &Fixture, grade: u8, umol: i64) -> TankContents {
    TankContents::tracked(
        f.water(umol, 0),
        OriginVec::single(origin(grade), i128::from(umol) * 18_000_000_000).unwrap(),
    )
}
fn farm(f: &Fixture) -> TankFarm<'_> {
    let seeds = [(1, stock(f, 1, 5)), (2, stock(f, 2, 4))]
        .into_iter()
        .map(|(n, contents)| TankSeed {
            spec: TankSpec {
                id: tank(n),
                service: TankService::Crude,
                segregation: class("oil"),
                envelope: MassEnvelope {
                    heel_fg: 18_000_000_000,
                    minimum_stock_fg: 0,
                    maximum_fg: u128::MAX,
                },
            },
            contents,
        })
        .collect();
    TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("oil")], vec![(class("oil"), class("oil"))]).unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 16,
        },
        seeds,
    )
    .unwrap()
}
fn input(id: &str, stock: TankContents) -> ReceiptInput {
    ReceiptInput {
        id: ReferenceKind::parse(id).unwrap(),
        segregation: class("oil"),
        contents: stock,
    }
}

#[test]
fn actual_heel_and_apportioned_child_checked_before_either_tank_changes() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let before = farm.digest();
    // Parent has 5 µmol. The exact half split awards its odd µmol to retained
    // stock and withdraws 2 µmol. Nominal mass * 1/2 predicts the wrong child.
    let deny = farm.transfer_screened_crude(
        &tank(1),
        &tank(2),
        SimTimeNs(2),
        DrawFraction::new(1, 1).unwrap(),
        &IntegerApportioner,
        |heel, moved| {
            assert_eq!(heel.known, [(origin(2).card, 72_000_000_000)]);
            assert_eq!(moved.known, [(origin(1).card, 36_000_000_000)]);
            assert_eq!((heel.rest_fg, moved.rest_fg), (0, 0));
            Err::<((), Digest32), _>("incompatible")
        },
    );
    assert!(matches!(
        deny,
        Err(CrudeScreenError::Screen("incompatible"))
    ));
    assert_eq!(farm.digest(), before);
    let admitted = farm
        .transfer_screened_crude(
            &tank(1),
            &tank(2),
            SimTimeNs(2),
            DrawFraction::new(1, 1).unwrap(),
            &IntegerApportioner,
            |_, _| Ok::<_, ()>(((), Digest32::of("test-screen", b"admitted"))),
        )
        .unwrap();
    assert_eq!(admitted.movement().receipt.moved_mass_fg(), 36_000_000_000);
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 54_000_000_000);
    assert_eq!(farm.tank(&tank(2)).unwrap().mass_fg(), 108_000_000_000);
}

#[test]
fn preview_and_execution_share_canonical_actual_mass_and_movement_evidence() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let before = farm.digest();
    let mut inputs = vec![
        input("cargo-a", stock(&f, 2, 2)),
        input("cargo-z", stock(&f, 1, 3)),
    ];
    let rule = |heel: &GradeMasses, incoming: &GradeMasses| {
        assert_eq!(heel.known, [(origin(2).card, 72_000_000_000)]);
        assert_eq!(
            incoming.known,
            [
                (origin(1).card, 54_000_000_000),
                (origin(2).card, 36_000_000_000)
            ]
        );
        Ok::<_, ()>(((), Digest32::of("test-screen", b"canonical")))
    };
    let preview = farm
        .assess_crude_receipt(&tank(2), SimTimeNs(1), inputs.clone(), rule)
        .unwrap();
    assert_eq!(before, farm.digest());
    inputs.reverse();
    let accepted = farm
        .receive_screened_crude(&tank(2), SimTimeNs(1), inputs, rule)
        .unwrap();
    assert_eq!(accepted.digest(), preview.digest());
    assert_eq!(accepted.movement().after_farm_digest(), farm.digest());
}

#[test]
fn untracked_contents_cannot_enter_the_screen_and_truncated_ones_say_what_they_can_be() {
    let f = Fixture::new();
    let mut farm = farm(&f);
    let before = farm.digest();
    let unknown = TankContents::plain(f.water(1, 0));
    let deny = farm.receive_screened_crude(
        &tank(1),
        SimTimeNs(1),
        vec![input("unknown", unknown)],
        |_, _| -> Result<((), Digest32), ()> { panic!("untracked crude must not reach the model") },
    );
    assert!(matches!(
        deny,
        Err(CrudeScreenError::MissingOriginAttribution)
    ));
    for hidden in [18_000_000_000, 1] {
        let known = 18_000_000_000 * 1001 - hidden;
        let origins = OriginVec::merge_n_ary(
            &[
                &OriginVec::single(origin(1), known).unwrap(),
                &OriginVec::single(origin(2), hidden).unwrap(),
            ],
            TauRet::new(1, 100).unwrap(),
            OriginBudget { max_entries: 16 },
        )
        .unwrap();
        assert_eq!(origins.residual_fg(), hidden);
        let opaque = TankContents::tracked(f.water(1001, 0), origins);
        let mut seen = None;
        let result = farm.receive_screened_crude(
            &tank(1),
            SimTimeNs(1),
            vec![
                input("opaque", opaque.clone()),
                input("opaque-too", opaque),
                input("plain", stock(&f, 2, 1)),
            ],
            |heel, incoming| {
                assert_eq!((heel.rest_fg, heel.may_be.len()), (0, 0));
                seen = Some(incoming.clone());
                Err::<((), Digest32), _>("no")
            },
        );
        assert!(matches!(result, Err(CrudeScreenError::Screen("no"))));
        let expected = GradeMasses {
            known: vec![
                (origin(1).card, 2 * known),
                (origin(2).card, 18_000_000_000),
            ],
            rest_fg: 2 * hidden,
            may_be: BTreeSet::from([origin(2).card]),
        };
        assert_eq!(seen, Some(expected));
    }
    assert_eq!(farm.digest(), before);
}
