//! Standing-order fallback must distinguish unavailable evidence from false.
#![forbid(unsafe_code)]

use forl_claim::KnowledgeState;
use forl_gym_contract::{
    ChannelDomain, ChannelDomains, ChannelRef, CmpOp, Comparison, Guard, GuardEvaluationError,
    eval_guard, eval_guard_checked,
};
use forl_qty::Rational;
use std::collections::BTreeMap;
use std::num::NonZeroU128;

fn channel() -> ChannelRef {
    ChannelRef::parse("product-stock").unwrap()
}

fn rational(numerator: i128, denominator: u128) -> Rational {
    Rational::new(numerator, NonZeroU128::new(denominator).unwrap())
}

fn comparison(coefficient: Rational, op: CmpOp, rhs: Rational) -> Comparison {
    Comparison {
        terms: vec![(channel(), coefficient)],
        op,
        rhs,
    }
}

fn guard() -> Guard {
    Guard {
        comparisons: vec![comparison(
            Rational::from_int(1),
            CmpOp::Ge,
            Rational::from_int(5),
        )],
    }
}

fn values(state: KnowledgeState<Rational>) -> BTreeMap<ChannelRef, KnowledgeState<Rational>> {
    BTreeMap::from([(channel(), state)])
}

fn known(value: Rational) -> KnowledgeState<Rational> {
    KnowledgeState::Known {
        value,
        estimated: false,
    }
}

#[test]
fn exact_comparisons_return_a_decidable_result_for_each_operator() {
    let delivered = values(known(rational(3, 2)));
    for (op, expected) in [
        (CmpOp::Lt, true),
        (CmpOp::Le, true),
        (CmpOp::Gt, false),
        (CmpOp::Ge, false),
        (CmpOp::Eq, false),
    ] {
        let guard = Guard {
            comparisons: vec![comparison(rational(1, 3), op, rational(2, 3))],
        };
        assert_eq!(
            eval_guard_checked(&guard, &delivered, &ChannelDomains::new()),
            Ok(expected)
        );
        assert_eq!(
            eval_guard(&guard, &delivered, &ChannelDomains::new()),
            expected
        );
    }
    let equal = Guard {
        comparisons: vec![comparison(rational(2, 3), CmpOp::Eq, Rational::from_int(1))],
    };
    assert_eq!(
        eval_guard_checked(&equal, &delivered, &ChannelDomains::new()),
        Ok(true)
    );
}

#[test]
fn missing_pending_unknown_and_redacted_require_fallback_instead_of_false() {
    let mut cases = vec![BTreeMap::new()];
    cases.extend([
        values(KnowledgeState::Unknown),
        values(KnowledgeState::Pending { expected_at: None }),
        values(KnowledgeState::Redacted {
            reason: "restricted".into(),
        }),
    ]);
    for delivered in cases {
        assert_eq!(
            eval_guard_checked(&guard(), &delivered, &ChannelDomains::new()),
            Err(GuardEvaluationError::UnavailableInput(channel())),
        );
        assert!(!eval_guard(&guard(), &delivered, &ChannelDomains::new()));
    }
    assert_eq!(
        eval_guard_checked(
            &guard(),
            &values(known(Rational::from_int(4))),
            &ChannelDomains::new()
        ),
        Ok(false),
    );
}

#[test]
fn stale_evidence_requires_an_explicit_inclusive_age_limit() {
    let domains = BTreeMap::from([(
        channel(),
        ChannelDomain {
            lo: Some(Rational::from_int(0)),
            hi: Some(Rational::from_int(100)),
            integer: true,
            max_age_ns: 10,
        },
    )]);
    for age_ns in [0, 9, 10] {
        let delivered = values(KnowledgeState::Stale {
            value: Rational::from_int(7),
            age_ns,
        });
        assert_eq!(eval_guard_checked(&guard(), &delivered, &domains), Ok(true));
    }
    let expired = values(KnowledgeState::Stale {
        value: Rational::from_int(7),
        age_ns: 11,
    });
    assert_eq!(
        eval_guard_checked(&guard(), &expired, &domains),
        Err(GuardEvaluationError::StaleInput(channel()))
    );
    assert!(!eval_guard(&guard(), &expired, &domains));
    let fresh_but_undeclared = values(KnowledgeState::Stale {
        value: Rational::from_int(7),
        age_ns: 0,
    });
    assert_eq!(
        eval_guard_checked(&guard(), &fresh_but_undeclared, &ChannelDomains::new()),
        Err(GuardEvaluationError::StaleInput(channel()))
    );
}

#[test]
fn multiplication_accumulation_and_comparison_overflow_are_undecidable() {
    let delivered = values(known(Rational::from_int(i128::MAX)));
    let multiplication = Guard {
        comparisons: vec![comparison(
            Rational::from_int(2),
            CmpOp::Gt,
            Rational::from_int(0),
        )],
    };
    let accumulation = Guard {
        comparisons: vec![Comparison {
            terms: vec![
                (channel(), Rational::from_int(1)),
                (channel(), Rational::from_int(1)),
            ],
            op: CmpOp::Gt,
            rhs: Rational::from_int(0),
        }],
    };
    let comparison = Guard {
        comparisons: vec![comparison(
            Rational::from_int(1),
            CmpOp::Gt,
            Rational::from_int(-1),
        )],
    };
    for guard in [multiplication, accumulation, comparison] {
        assert_eq!(
            eval_guard_checked(&guard, &delivered, &ChannelDomains::new()),
            Err(GuardEvaluationError::Arithmetic)
        );
        assert!(!eval_guard(&guard, &delivered, &ChannelDomains::new()));
    }
}

#[test]
fn declared_comparison_order_stops_before_unneeded_inputs() {
    let known_false = comparison(Rational::from_int(1), CmpOp::Lt, Rational::from_int(0));
    let missing = Comparison {
        terms: vec![(
            ChannelRef::parse("unreleased-input").unwrap(),
            Rational::from_int(1),
        )],
        op: CmpOp::Gt,
        rhs: Rational::from_int(0),
    };
    let delivered = values(known(Rational::from_int(7)));
    let first_false = Guard {
        comparisons: vec![known_false.clone(), missing.clone()],
    };
    assert_eq!(
        eval_guard_checked(&first_false, &delivered, &ChannelDomains::new()),
        Ok(false)
    );
    let first_missing = Guard {
        comparisons: vec![missing, known_false],
    };
    assert_eq!(
        eval_guard_checked(&first_missing, &delivered, &ChannelDomains::new()),
        Err(GuardEvaluationError::UnavailableInput(
            ChannelRef::parse("unreleased-input").unwrap()
        ))
    );
}

#[test]
fn empty_guard_is_true_and_estimated_known_values_remain_usable() {
    assert_eq!(
        eval_guard_checked(
            &Guard {
                comparisons: Vec::new()
            },
            &BTreeMap::new(),
            &ChannelDomains::new()
        ),
        Ok(true)
    );
    let delivered = values(KnowledgeState::Known {
        value: Rational::from_int(7),
        estimated: true,
    });
    assert_eq!(
        eval_guard_checked(&guard(), &delivered, &ChannelDomains::new()),
        Ok(true)
    );
}
