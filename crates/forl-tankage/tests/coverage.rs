use forl_tankage::{CoverageError, CoverageVerdict, ReleaseCoverage};
use forl_types::{Digest32, TankId};

fn tank(number: u8) -> TankId {
    TankId::parse(&format!("site/TK-{number}")).unwrap()
}

fn spec(name: &str) -> Digest32 {
    Digest32::of("coverage-test-spec", name.as_bytes())
}

#[test]
fn creation_cannot_cover_more_stock_than_exists() {
    assert_eq!(
        ReleaseCoverage::new(tank(1), 3, spec("diesel"), 101, 100),
        Err(CoverageError::ExceedsStock {
            covered_fg: 101,
            stock_fg: 100
        })
    );
    let empty = ReleaseCoverage::new(tank(1), 3, spec("diesel"), 0, 0).unwrap();
    assert_eq!(empty.remaining_fg(), 0);
    assert_eq!(
        empty.check(&tank(1), 3, spec("diesel"), 0),
        CoverageVerdict::Covered { remaining_fg: 0 }
    );
    assert_eq!(
        empty.check(&tank(1), 3, spec("diesel"), 1),
        CoverageVerdict::CoverageExhausted {
            requested_fg: 1,
            remaining_fg: 0
        }
    );
}

#[test]
fn pure_preflight_and_rejected_consumption_spend_nothing() {
    let original = ReleaseCoverage::new(tank(1), 3, spec("diesel"), 80, 100).unwrap();
    assert_eq!(
        original.check(&tank(1), 3, spec("diesel"), 25),
        CoverageVerdict::Covered { remaining_fg: 55 }
    );
    assert_eq!(original.remaining_fg(), 80);
    for (id, generation, specification, quantity, expected) in [
        (
            tank(2),
            3,
            spec("diesel"),
            25,
            CoverageVerdict::WrongTank {
                released: tank(1),
                current: tank(2),
            },
        ),
        (
            tank(1),
            4,
            spec("diesel"),
            25,
            CoverageVerdict::StaleGeneration {
                released: 3,
                current: 4,
            },
        ),
        (
            tank(1),
            3,
            spec("jet"),
            25,
            CoverageVerdict::SpecMismatch {
                released_spec_digest: spec("diesel"),
                effective_spec_digest: spec("jet"),
            },
        ),
        (
            tank(1),
            3,
            spec("diesel"),
            81,
            CoverageVerdict::CoverageExhausted {
                requested_fg: 81,
                remaining_fg: 80,
            },
        ),
    ] {
        let mut coverage = original.clone();
        assert_eq!(
            coverage.consume(&id, generation, specification, quantity),
            expected
        );
        assert_eq!(coverage, original);
        assert_eq!(coverage.digest(), original.digest());
    }
}

#[test]
fn repeated_draws_share_one_remaining_quantity() {
    let mut coverage = ReleaseCoverage::new(tank(1), 7, spec("diesel"), 100, 120).unwrap();
    assert_eq!(
        coverage.consume(&tank(1), 7, spec("diesel"), 30),
        CoverageVerdict::Covered { remaining_fg: 70 }
    );
    assert_eq!(
        coverage.consume(&tank(1), 7, spec("diesel"), 70),
        CoverageVerdict::Covered { remaining_fg: 0 }
    );
    let exhausted = coverage.clone();
    assert_eq!(
        coverage.consume(&tank(1), 7, spec("diesel"), 1),
        CoverageVerdict::CoverageExhausted {
            requested_fg: 1,
            remaining_fg: 0
        }
    );
    assert_eq!(coverage, exhausted);
    assert_eq!(coverage.generation(), 7);
}

#[test]
fn coverage_identity_binds_tank_generation_specification_and_quantity() {
    let base = ReleaseCoverage::new(tank(1), 7, spec("diesel"), 100, 120).unwrap();
    assert_eq!(base.tank(), &tank(1));
    assert_eq!(base.spec_digest(), spec("diesel"));
    assert_eq!(
        base.digest(),
        ReleaseCoverage::new(tank(1), 7, spec("diesel"), 100, 120)
            .unwrap()
            .digest()
    );
    for changed in [
        ReleaseCoverage::new(tank(2), 7, spec("diesel"), 100, 120).unwrap(),
        ReleaseCoverage::new(tank(1), 8, spec("diesel"), 100, 120).unwrap(),
        ReleaseCoverage::new(tank(1), 7, spec("jet"), 100, 120).unwrap(),
        ReleaseCoverage::new(tank(1), 7, spec("diesel"), 99, 120).unwrap(),
    ] {
        assert_ne!(base.digest(), changed.digest());
    }
}

#[test]
fn exact_large_quantities_never_pass_through_floating_point() {
    let quantity = (1_u128 << 100) + 17;
    let mut coverage =
        ReleaseCoverage::new(tank(1), 1, spec("diesel"), quantity, quantity).unwrap();
    assert_eq!(
        coverage.consume(&tank(1), 1, spec("diesel"), quantity - 1),
        CoverageVerdict::Covered { remaining_fg: 1 }
    );
    assert_eq!(coverage.remaining_fg(), 1);
    assert_eq!(
        coverage.consume(&tank(1), 1, spec("diesel"), 2),
        CoverageVerdict::CoverageExhausted {
            requested_fg: 2,
            remaining_fg: 1
        }
    );
}
