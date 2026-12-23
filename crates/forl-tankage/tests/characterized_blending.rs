mod support;

use forl_balance::IntegerApportioner;
use forl_stream::blend::{BlendGrade, CharacterizedStock, RefutasCard};
use forl_tankage::{
    BlendDraw, BlendError, CharacterizedBlendError, CoverageVerdict, DrawFraction,
    ElementMassFractionLimit, ElementQualitySpec, MassEnvelope, MaterialAmount, OriginPolicy,
    ReceiptInput, SegregationRegistry, SimTimeNs, StreamInventory, TankBlendProfile, TankContents,
    TankFarm, TankProfileError, TankSeed, TankService, TankSpec,
};
use forl_types::{DependencyRef, Digest32, PassportId, ReferenceKind, TankId};
use std::collections::BTreeMap;
use support::{Fixture, RESIDUE, class, tank};

const TEMPERATURE: u32 = 313_150;

fn digest(name: &str) -> Digest32 {
    Digest32::of("characterized-tank-blend-fixture", name.as_bytes())
}

fn source(name: &str) -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("characterization").unwrap(),
        digest: digest(name),
    }
}

fn oil(f: &Fixture, carbon: i64, sulfur: i64) -> StreamInventory {
    StreamInventory::new(
        &f.layout,
        [(
            RESIDUE,
            MaterialAmount::Attributed {
                bulk_umol: [carbon, 0, sulfur, 0, 0, 0, 0],
                ash_ug: 0,
            },
        )],
        [],
    )
    .unwrap()
}

fn seed(number: u8, inventory: StreamInventory) -> TankSeed {
    TankSeed {
        spec: TankSpec {
            id: tank(number),
            service: if number >= 3 {
                TankService::Blend
            } else {
                TankService::Intermediate
            },
            segregation: class("fuel"),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: u128::MAX,
            },
        },
        contents: TankContents::plain(inventory),
    }
}

fn farm(f: &Fixture, entries: Vec<TankSeed>) -> TankFarm<'_> {
    TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(vec![class("fuel")], vec![(class("fuel"), class("fuel"))])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        entries,
    )
    .unwrap()
}

fn seeded(f: &Fixture, heel: StreamInventory) -> TankFarm<'_> {
    farm(
        f,
        vec![
            seed(1, oil(f, 8, 0)),
            seed(2, oil(f, 8, 0)),
            seed(3, heel),
            seed(4, f.empty()),
        ],
    )
}

fn profile(f: &Fixture, farm: &TankFarm<'_>, number: u8, viscosity: f64) -> TankBlendProfile {
    TankBlendProfile::new(
        farm,
        &tank(number),
        CharacterizedStock::new(
            &f.layout,
            &f.weights,
            farm.tank(&tank(number)).unwrap().inventory().clone(),
            source(&format!("stock-{number}")),
            TEMPERATURE,
            viscosity,
        )
        .unwrap(),
    )
    .unwrap()
}

fn profiles(f: &Fixture, farm: &TankFarm<'_>) -> BTreeMap<TankId, TankBlendProfile> {
    [
        (tank(1), profile(f, farm, 1, 10.0)),
        (tank(2), profile(f, farm, 2, 380.0)),
    ]
    .into_iter()
    .collect()
}

fn draws(withdraw: u64, retain: u64) -> Vec<BlendDraw> {
    [1, 2]
        .into_iter()
        .map(|number| BlendDraw {
            source: tank(number),
            fraction: DrawFraction::new(withdraw, retain).unwrap(),
        })
        .collect()
}

fn card() -> RefutasCard {
    RefutasCard::new(source("refutas"), TEMPERATURE, [0.3, 2_000.0]).unwrap()
}

fn grade(low: f64, high: f64) -> BlendGrade {
    BlendGrade::new(TEMPERATURE, [low, high]).unwrap()
}

fn sulfur(numerator: u64, denominator: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-BLEND-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator: numerator,
        maximum_denominator: denominator,
    }])
    .unwrap()
}

#[test]
fn actual_equal_mass_stock_satisfies_nonlinear_viscosity_and_exact_sulfur_together() {
    let f = Fixture::new();
    let mut farm = seeded(&f, f.empty());
    let profiles = profiles(&f, &farm);
    let result = farm
        .blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 0),
            &profiles,
            None,
            &sulfur(0, 1),
            &card(),
            &grade(40.0, 45.0),
            &IntegerApportioner,
        )
        .unwrap();
    // Independently evaluated Refutas value; a linear average would be 195 cSt.
    assert!((result.quality.viscosity_cst() - 42.161_653_792_505_49).abs() < 1e-9);
    assert!(result.physical.quality.passed());
    assert!(result.assessment.passed());
    assert_eq!(
        result.quality.inventory_digest(),
        farm.tank(&tank(3)).unwrap().inventory().digest()
    );
    assert_eq!(farm.tank(&tank(3)).unwrap().mass_fg(), 192_000_000_000);
    assert_eq!(farm.tank(&tank(3)).unwrap().generation(), 1);
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 0);
    assert_eq!(farm.tank(&tank(2)).unwrap().mass_fg(), 0);
    result.destination_profile.check(&farm, &tank(3)).unwrap();
    for (id, profile) in &result.remaining_profiles {
        profile.check(&farm, id).unwrap();
    }
    assert!(farm.tank(&tank(3)).unwrap().coverage().is_none());
}

#[test]
fn high_viscosity_heel_refuses_an_otherwise_passing_recipe_without_spending_coverage() {
    let f = Fixture::new();
    let mut farm = seeded(&f, oil(&f, 8, 0));
    let profiles = profiles(&f, &farm);
    let heel = profile(&f, &farm, 3, 1_000.0);
    let release = digest("release");
    for number in [1, 2, 3] {
        let mass = farm.tank(&tank(number)).unwrap().mass_fg();
        farm.release(&tank(number), release, mass).unwrap();
    }
    let before = farm.digest();
    let error = farm
        .blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 0),
            &profiles,
            Some(&heel),
            &sulfur(0, 1),
            &card(),
            &grade(40.0, 45.0),
            &IntegerApportioner,
        )
        .unwrap_err();
    let CharacterizedBlendError::OffSpecification {
        quality,
        assessment,
    } = error
    else {
        panic!("the actual complete-stock viscosity must refuse")
    };
    assert!((quality.viscosity_cst() - 99.234_288_697_167_4).abs() < 1e-9);
    assert!(!assessment.passed());
    assert_eq!(farm.digest(), before);
    for number in [1, 2, 3] {
        assert!(matches!(
            farm.check_coverage(&tank(number), release, 1).unwrap(),
            CoverageVerdict::Covered { .. }
        ));
    }
}

#[test]
fn missing_heel_characterization_cannot_silently_ignore_existing_stock() {
    let f = Fixture::new();
    let mut farm = seeded(&f, oil(&f, 8, 0));
    let profiles = profiles(&f, &farm);
    let before = farm.digest();
    assert!(matches!(farm.blend_characterized(
        &tank(3), SimTimeNs(1), draws(1, 0), &profiles, None,
        &sulfur(0, 1), &card(), &grade(0.3, 2_000.0), &IntegerApportioner,
    ), Err(CharacterizedBlendError::MissingHeelProfile(id)) if id == tank(3)));
    assert_eq!(farm.digest(), before);
}

#[test]
fn actual_integer_child_masses_determine_the_viscosity_weights() {
    let f = Fixture::new();
    let mut farm = farm(
        &f,
        vec![
            seed(1, oil(&f, 3, 0)),
            seed(2, oil(&f, 4, 0)),
            seed(3, f.empty()),
        ],
    );
    let profiles = profiles(&f, &farm);
    let result = farm
        .blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 1),
            &profiles,
            None,
            &sulfur(0, 1),
            &card(),
            &grade(78.0, 80.0),
            &IntegerApportioner,
        )
        .unwrap();
    // Retention wins the odd carbon quantum: actual withdrawals are 1 and 2
    // carbon micromoles. The nominal half-draw recipe is not the mass basis.
    assert_eq!(
        result.physical.withdrawals[0].receipt.moved_mass_fg(),
        12_000_000_000
    );
    assert_eq!(
        result.physical.withdrawals[1].receipt.moved_mass_fg(),
        24_000_000_000
    );
    assert!((result.quality.viscosity_cst() - 79.031_911_209_863_3).abs() < 1e-9);
    assert_eq!(farm.tank(&tank(1)).unwrap().mass_fg(), 24_000_000_000);
    assert_eq!(farm.tank(&tank(2)).unwrap().mass_fg(), 24_000_000_000);
}

#[test]
fn derived_remaining_and_destination_profiles_support_a_second_real_blend() {
    let f = Fixture::new();
    let mut farm = seeded(&f, f.empty());
    let initial_profiles = profiles(&f, &farm);
    let first = farm
        .blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 1),
            &initial_profiles,
            None,
            &sulfur(0, 1),
            &card(),
            &grade(40.0, 45.0),
            &IntegerApportioner,
        )
        .unwrap();
    // Reusing an opening profile after a draw is rejected by its inventory
    // binding even though a homogeneous withdrawal does not change generation.
    assert!(initial_profiles[&tank(1)].check(&farm, &tank(1)).is_err());
    let second = farm
        .blend_characterized(
            &tank(3),
            SimTimeNs(2),
            draws(1, 0),
            &first.remaining_profiles,
            Some(&first.destination_profile),
            &sulfur(0, 1),
            &card(),
            &grade(40.0, 45.0),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(farm.tank(&tank(3)).unwrap().generation(), 2);
    assert_eq!(farm.tank(&tank(3)).unwrap().mass_fg(), 192_000_000_000);
    assert!((second.quality.viscosity_cst() - first.quality.viscosity_cst()).abs() < 1e-9);
    second.destination_profile.check(&farm, &tank(3)).unwrap();
    assert_ne!(first.digest(), second.digest());
}

#[test]
fn identical_material_reintroduced_later_cannot_reactivate_an_old_generation_profile() {
    let f = Fixture::new();
    let mut farm = seeded(&f, f.empty());
    let profiles = profiles(&f, &farm);
    let original = farm.tank(&tank(1)).unwrap().inventory().clone();
    farm.withdraw(
        &tank(1),
        SimTimeNs(1),
        DrawFraction::new(1, 0).unwrap(),
        &IntegerApportioner,
    )
    .unwrap();
    farm.receive(
        &tank(1),
        SimTimeNs(2),
        vec![ReceiptInput {
            id: ReferenceKind::parse("replacement-stock").unwrap(),
            segregation: class("fuel"),
            contents: TankContents::plain(original.clone()),
        }],
    )
    .unwrap();
    assert_eq!(farm.tank(&tank(1)).unwrap().inventory(), &original);
    let before = farm.digest();
    let error = farm
        .blend_characterized(
            &tank(3),
            SimTimeNs(3),
            draws(1, 0),
            &profiles,
            None,
            &sulfur(0, 1),
            &card(),
            &grade(40.0, 45.0),
            &IntegerApportioner,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        CharacterizedBlendError::Profile(TankProfileError::StaleGeneration { .. })
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn exact_sulfur_failure_still_rolls_back_the_complete_characterized_operation() {
    let f = Fixture::new();
    let mut farm = farm(
        &f,
        vec![
            seed(1, oil(&f, 8, 1)),
            seed(2, oil(&f, 8, 0)),
            seed(3, f.empty()),
        ],
    );
    let profiles = profiles(&f, &farm);
    let before = farm.digest();
    assert!(matches!(
        farm.blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 0),
            &profiles,
            None,
            &sulfur(0, 1),
            &card(),
            &grade(0.3, 2_000.0),
            &IntegerApportioner,
        ),
        Err(CharacterizedBlendError::Physical(
            BlendError::OffSpecification(_)
        ))
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn grade_at_another_temperature_refuses_and_preserves_every_tank() {
    let f = Fixture::new();
    let mut farm = seeded(&f, f.empty());
    let profiles = profiles(&f, &farm);
    let before = farm.digest();
    let wrong_temperature = BlendGrade::new(373_150, [40.0, 45.0]).unwrap();
    assert!(matches!(
        farm.blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 0),
            &profiles,
            None,
            &sulfur(0, 1),
            &card(),
            &wrong_temperature,
            &IntegerApportioner,
        ),
        Err(CharacterizedBlendError::Rule(_))
    ));
    assert_eq!(farm.digest(), before);
}

#[test]
fn declaration_order_does_not_change_physical_or_property_evidence() {
    let f = Fixture::new();
    let mut a = seeded(&f, oil(&f, 8, 0));
    let mut b = a.clone();
    let profiles = profiles(&f, &a);
    let heel = profile(&f, &a, 3, 100.0);
    let mut reversed = draws(1, 1);
    reversed.reverse();
    let first = a
        .blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 1),
            &profiles,
            Some(&heel),
            &sulfur(0, 1),
            &card(),
            &grade(0.3, 2_000.0),
            &IntegerApportioner,
        )
        .unwrap();
    let second = b
        .blend_characterized(
            &tank(3),
            SimTimeNs(1),
            reversed,
            &profiles,
            Some(&heel),
            &sulfur(0, 1),
            &card(),
            &grade(0.3, 2_000.0),
            &IntegerApportioner,
        )
        .unwrap();
    assert_eq!(a.digest(), b.digest());
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.physical.receipt, second.physical.receipt);
    assert_eq!(
        first.destination_profile.digest(),
        second.destination_profile.digest()
    );
}

/// The bytes under a blend's digest, into an empty tank and onto a heel.
#[test]
fn characterized_blends_keep_their_digests() {
    let f = Fixture::new();
    let digests = [f.empty(), oil(&f, 8, 0)].map(|opening| {
        let mut farm = seeded(&f, opening);
        let profiles = profiles(&f, &farm);
        let stocked = farm.tank(&tank(3)).unwrap().mass_fg() > 0;
        let heel = stocked.then(|| profile(&f, &farm, 3, 100.0));
        farm.blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 1),
            &profiles,
            heel.as_ref(),
            &sulfur(0, 1),
            &card(),
            &grade(0.3, 2_000.0),
            &IntegerApportioner,
        )
        .unwrap()
        .digest()
        .to_string()
    });
    assert_eq!(
        digests,
        [
            "9c67558fcab70e5e8f0fb8e323e2fdeeebec1526522c86fe302794dc340a2ebd",
            "f39c7724456370f22f8d97c3ce7cbe45dfc183a2857fa5e72c47348a02d78e6e",
        ]
    );
}

#[test]
fn successful_receipt_preserves_the_existing_release_invalidation_rules() {
    let f = Fixture::new();
    let mut farm = seeded(&f, oil(&f, 8, 0));
    let profiles = profiles(&f, &farm);
    let heel = profile(&f, &farm, 3, 50.0);
    let release = digest("old-destination-release");
    farm.release(&tank(3), release, 96_000_000_000).unwrap();
    farm.blend_characterized(
        &tank(3),
        SimTimeNs(1),
        draws(1, 0),
        &profiles,
        Some(&heel),
        &sulfur(0, 1),
        &card(),
        &grade(0.3, 2_000.0),
        &IntegerApportioner,
    )
    .unwrap();
    assert!(matches!(
        farm.check_coverage(&tank(3), release, 1).unwrap(),
        CoverageVerdict::StaleGeneration { .. }
    ));
}

#[test]
fn mismatched_or_extra_source_profiles_are_rejected_atomically() {
    let f = Fixture::new();
    let mut farm = seeded(&f, f.empty());
    let before = farm.digest();
    let mut sources = profiles(&f, &farm);
    sources.insert(tank(1), sources[&tank(2)].clone());
    assert!(matches!(
        farm.blend_characterized(
            &tank(3),
            SimTimeNs(1),
            draws(1, 0),
            &sources,
            None,
            &sulfur(0, 1),
            &card(),
            &grade(40.0, 45.0),
            &IntegerApportioner,
        ),
        Err(CharacterizedBlendError::Profile(
            TankProfileError::WrongTank { .. }
        ))
    ));
    let mut sources = profiles(&f, &farm);
    sources.insert(tank(4), sources[&tank(1)].clone());
    assert!(matches!(farm.blend_characterized(
        &tank(3), SimTimeNs(1), draws(1, 0), &sources, None,
        &sulfur(0, 1), &card(), &grade(40.0, 45.0), &IntegerApportioner,
    ), Err(CharacterizedBlendError::UnexpectedSourceProfile(id)) if id == tank(4)));
    assert_eq!(farm.digest(), before);
}
