//! BD-140: `forl-gym-contract` slice 1 (identity, admission, the contract traits and the gym types).
//!
//! Run: `cargo test -p forl-gym-contract --test bd_140 -- --nocapture --test-threads 1` (budget: 1 core, 1 GiB, 120 s).
//! `BD140-IDS` lines carry the fixture ids for the e2e script.

use forl_claim::KnowledgeState;
use forl_gym_contract::canon::{Canon, Opaque};
use forl_gym_contract::*;
use forl_qty::Rational;
use forl_registry::toml::{self, Value};
use forl_types::{
    AccessClass, ClockName, Digest32, Refusal, SeatId, SeatScope, SimDurationNs, SimTimeNs, TagId,
};
use std::collections::BTreeMap;
use std::num::NonZeroU128;

#[path = "bd_140/laws.rs"]
mod laws;

const M0: &[u8] = include_bytes!("../../../tests/fixtures/bd_140/m0.toml");
const M0_RESEED: &[u8] = include_bytes!("../../../tests/fixtures/bd_140/m0_reseed.toml");
const SOURCES: [(&str, &str); 9] = [
    ("lib.rs", include_str!("../src/lib.rs")),
    ("canon.rs", include_str!("../src/canon.rs")),
    ("contract.rs", include_str!("../src/contract.rs")),
    ("gym.rs", include_str!("../src/gym.rs")),
    ("battery.rs", include_str!("../src/battery.rs")),
    ("policy.rs", include_str!("../src/policy.rs")),
    ("feasible.rs", include_str!("../src/feasible.rs")),
    ("hazard.rs", include_str!("../src/hazard.rs")),
    ("ident.rs", include_str!("../src/ident.rs")),
];

fn d(label: &str) -> Digest32 {
    Digest32::of_content(label.as_bytes())
}

fn r(n: i128) -> Rational {
    Rational::from_int(n)
}

fn frac(n: i128, den: u128) -> Rational {
    Rational::new(n, NonZeroU128::new(den).unwrap())
}

fn seat_id(s: &str) -> SeatId {
    SeatId::parse(s).expect("seat id")
}

fn token<T>(parse: fn(&str) -> Option<T>, s: &str) -> T {
    parse(s).expect("token")
}

fn seat() -> SeatSpec {
    SeatSpec {
        id: seat_id("seat-planner-1"),
        role: Role::Planner,
        scope: SeatScope::Company,
        clocks: Vec::new(),
        verbs: VerbSetRef(d("verbs:planner")),
        obs: ObsSchemaRef(d("obs:planner")),
        access: AccessClass::Actor,
        wake: WakePolicy {
            triggers: Vec::new(),
            budget_per_season: 120,
            max_delta_bytes: 4096,
            cascade_depth: 2,
            max_moves_per_wake: DEFAULT_MAX_MOVES_PER_WAKE,
        },
        classes: vec![token(DecisionClassId::parse, "DC-PLAN")],
        occupant: Occupant::Reference(token(CastId::parse, "BL-LP")),
    }
}

struct Fixture {
    manifest: BatteryManifest,
}

fn text(t: &toml::Table, k: &str) -> String {
    match t.get(k) {
        Some(Value::String(s)) => s.clone(),
        other => panic!("fixture key {k}: {other:?}"),
    }
}

/// Builds the manifest from a fixture, deriving the commitments in the identity order.
fn load(bytes: &[u8]) -> Fixture {
    let t = toml::parse(bytes).expect("fixture parses");
    let casts = match t.get("casts") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                Value::String(s) => CastRef(d(s)),
                other => panic!("cast {other:?}"),
            })
            .collect(),
        other => panic!("casts {other:?}"),
    };
    let mut manifest = BatteryManifest {
        grammar: MANIFEST_GRAMMAR,
        prices: PriceListRef(d(&text(&t, "prices"))),
        mark_policy: MarkPolicyRef(d(&text(&t, "mark_policy"))),
        casts,
        emulator_pin: EmulatorPin(d(&text(&t, "emulator_pin"))),
        scenario: ScenarioRef(d(&text(&t, "scenario"))),
        study: StudyDeclRef(d(&text(&t, "study"))),
        seats: vec![seat()],
        fixed_slots: Vec::new(),
        decision_service: Some(DecisionServiceModel::m1_zero_latency()),
        horizon: None,
        attribution: AttributionDecl {
            columns: Vec::new(),
        },
        coordination: CoordinationProtocol::default(),
        commitments: Commitments {
            seed_blocks: Vec::new(),
            truth: d(""),
            baseline_results: d(""),
        },
    };
    // Identity order: the design first (no commitment can reach it), then block key -> seeds -> commitment.
    let design = manifest.design_id();
    let blocks: Vec<(SeedBlockId, SeedBlockCommitment)> = match t.get("seed_block") {
        Some(Value::Array(rows)) => rows
            .iter()
            .map(|row| {
                let Value::Table(row) = row else {
                    panic!("seed_block row")
                };
                let id = token(SeedBlockId::parse, &text(row, "id"));
                let key = BlockKey::derive(&design, &id);
                (
                    id,
                    SeedBlockCommitment::commit(&key, text(row, "seeds").as_bytes()),
                )
            })
            .collect(),
        other => panic!("seed_block {other:?}"),
    };
    let cache = CastCache::commit(
        &blocks.iter().map(|(_, c)| *c).collect::<Vec<_>>(),
        text(&t, "cast_runs").as_bytes(),
    );
    let baseline =
        BaselineResultsCommitment::commit(&cache, text(&t, "baseline_results").as_bytes());
    manifest.commitments = Commitments {
        seed_blocks: blocks.into_iter().map(|(id, c)| (id, c.0)).collect(),
        truth: d(&text(&t, "truth")),
        baseline_results: baseline.0,
    };
    Fixture { manifest }
}

#[test]
fn design_id_ignores_seed_commitments() {
    let (a, b) = (load(M0).manifest, load(M0_RESEED).manifest);
    assert_eq!(a.design_bytes(), b.design_bytes());
    assert_eq!(a.design_id(), b.design_id());
    assert_ne!(a.commitments, b.commitments);
    assert_ne!(a.battery_id(), b.battery_id());
    for (name, m) in [("m0", &a), ("m0_reseed", &b)] {
        println!(
            "BD140-IDS {{\"manifest\":\"{name}\",\"design_id\":\"{}\",\"battery_id\":\"{}\"}}",
            m.design_id().as_str(),
            m.battery_id().0
        );
    }
}

#[test]
fn battery_id_changes_with_each_commitment() {
    let base = load(M0).manifest;
    let mut variants = Vec::new();
    let mut m = base.clone();
    m.commitments.seed_blocks[0].1 = d("other seeds");
    variants.push(m);
    let mut m = base.clone();
    m.commitments.truth = d("other truth");
    variants.push(m);
    let mut m = base.clone();
    m.commitments.baseline_results = d("other baseline");
    variants.push(m);
    for m in &variants {
        assert_eq!(m.design_id(), base.design_id());
        assert_ne!(m.battery_id(), base.battery_id());
    }
}

/// One manifest field edit.
type Edit = fn(&mut BatteryManifest);

#[test]
fn manifest_field_change_mints_new_battery() {
    let base = load(M0).manifest;
    let edits: [(&str, Edit); 7] = [
        ("price", |m| m.prices = PriceListRef(d("kpi-prices:other"))),
        ("mark policy", |m| {
            m.mark_policy = MarkPolicyRef(d("marks:other"))
        }),
        ("cast", |m| m.casts.push(CastRef(d("cast:bl-other")))),
        ("emulator pin", |m| {
            m.emulator_pin = EmulatorPin(d("emulator:other"))
        }),
        ("scenario", |m| {
            m.scenario = ScenarioRef(d("scenario:other"))
        }),
        ("study (utility, entitlement)", |m| {
            m.study = StudyDeclRef(d("study:other"))
        }),
        ("decision service", |m| {
            m.decision_service = Some(DecisionServiceModel {
                calibration: Some(d("trace")),
                ..DecisionServiceModel::m1_zero_latency()
            })
        }),
    ];
    for (what, edit) in edits {
        let mut m = base.clone();
        edit(&mut m);
        assert_ne!(
            m.design_id(),
            base.design_id(),
            "{what} must change DesignId"
        );
        assert_ne!(
            m.battery_id(),
            base.battery_id(),
            "{what} must change BatteryId"
        );
    }
}

#[test]
fn identity_order_and_block_keys_use_design_id_only() {
    let m = load(M0).manifest;
    let design = m.design_id();
    assert!(design.as_str().starts_with("b3:") && design.as_str().len() == 3 + 64);
    let block = token(SeedBlockId::parse, "B1");
    let key = BlockKey::derive(&design, &block);
    // 10^4 commitment sets: block keys never move, battery ids always do.
    let mut seen = std::collections::BTreeSet::new();
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    for _ in 0..10_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let mut other = m.clone();
        other.commitments.truth = Digest32::of("bd140.prop", &state.to_be_bytes());
        assert_eq!(BlockKey::derive(&other.design_id(), &block), key);
        seen.insert(other.battery_id());
    }
    assert_eq!(seen.len(), 10_000);
    // The chain: seeds -> commitment -> cast cache -> baseline -> battery; changing the seeds moves every later link.
    let c1 = SeedBlockCommitment::commit(&key, b"seeds-1");
    let c2 = SeedBlockCommitment::commit(&key, b"seeds-2");
    assert_ne!(c1, c2);
    let (k1, k2) = (
        CastCache::commit(&[c1], b"runs"),
        CastCache::commit(&[c2], b"runs"),
    );
    assert_ne!(k1, k2);
    assert_ne!(
        BaselineResultsCommitment::commit(&k1, b"results"),
        BaselineResultsCommitment::commit(&k2, b"results")
    );
}

#[test]
fn coordination_protocol_slot_empty() {
    let m = load(M0).manifest;
    assert!(m.coordination.is_empty());
    let bytes = m.design_bytes();
    assert!(
        !bytes.windows(12).any(|w| w == b"coordination"),
        "an empty slot is never written"
    );
    let mut filled = m.clone();
    filled.coordination.protocol = Some(Opaque {
        schema: "coordination".into(),
        version: 1,
        bytes: vec![1],
    });
    assert_ne!(filled.design_id(), m.design_id());
}

#[test]
fn reserved_fields_share_one_grammar() {
    let m = load(M0).manifest;
    let mut populated = m.clone();
    populated.attribution = AttributionDecl {
        columns: vec![
            token(AttributionColumnId::parse, "pool-blend"),
            token(AttributionColumnId::parse, "pool-crude"),
        ],
    };
    populated.horizon = Some(
        HorizonLaw::geometric(
            frac(99, 100),
            SimDurationNs(1),
            120,
            HorizonEstimator::SurvivalWeighted,
        )
        .unwrap(),
    );
    assert_eq!(m.grammar, populated.grammar);
    assert!(m.validate_m1().is_ok() && populated.validate_m1().is_ok());
    assert_ne!(m.design_id(), populated.design_id());
    assert_eq!(
        populated.design_bytes(),
        populated.clone().design_bytes(),
        "deterministic"
    );
}

#[test]
fn horizon_law_gamma_is_factor() {
    let geo = |g| {
        HorizonLaw::geometric(
            g,
            SimDurationNs(86_400_000_000_000),
            24,
            HorizonEstimator::SurvivalWeighted,
        )
    };
    for bad in [r(0), r(1), frac(3, 2), frac(-1, 2)] {
        assert_eq!(geo(bad), Err(ManifestError::GammaNotFactor), "{bad:?}");
    }
    assert!(geo(frac(9934, 10_000)).is_ok());
    let mut m = load(M0).manifest;
    m.horizon = Some(HorizonLaw::Geometric {
        gamma: frac(105, 100),
        period: SimDurationNs(1),
        censor_at: 3,
        estimator: HorizonEstimator::DrawnH,
    });
    assert_eq!(m.validate_m1(), Err(ManifestError::GammaNotFactor));
}

#[test]
fn decision_service_latency_explicit_zero_m1() {
    let m = load(M0).manifest;
    assert!(m.validate_m1().is_ok());
    let zero = DecisionServiceModel::m1_zero_latency().canonical_bytes();
    assert!(
        zero.windows(4).any(|w| w == b"Zero"),
        "L = 0 is written explicitly"
    );
    let mut omitted = m.clone();
    omitted.decision_service = None;
    assert_eq!(
        omitted.validate_m1(),
        Err(ManifestError::DecisionServiceMissing)
    );
    let mut keyed = m.clone();
    keyed.decision_service = Some(DecisionServiceModel {
        latency: LatencyLaw::Keyed { law: d("latency") },
        ..DecisionServiceModel::m1_zero_latency()
    });
    assert_eq!(keyed.validate_m1(), Err(ManifestError::LatencyNotZeroAtM1));
}

fn ch(s: &str) -> ChannelRef {
    token(ChannelRef::parse, s)
}

fn domains() -> ChannelDomains {
    let dom = |lo, hi, integer| ChannelDomain {
        lo: Some(r(lo)),
        hi: Some(r(hi)),
        integer,
        max_age_ns: 1_000,
    };
    BTreeMap::from([
        (ch("x"), dom(0, 100, false)),
        (ch("n"), dom(0, 100, true)),
        (ch("y"), dom(-50, 50, false)),
    ])
}

fn cmp1(channel: &str, op: CmpOp, rhs: Rational) -> Comparison {
    Comparison {
        terms: vec![(ch(channel), r(1))],
        op,
        rhs,
    }
}

fn band(series: &str, bounds: Vec<(CmpOp, Rational)>) -> WakeTrigger {
    WakeTrigger::MarketBand {
        series: token(SeriesId::parse, series),
        band: Band { bounds },
    }
}

fn rule(comparisons: Vec<Comparison>) -> GuardAction {
    GuardAction {
        guard: Guard { comparisons },
        action: BoundedAction {
            kind: ActionKind::Setpoint,
            actuator: token(ActuatorRef::parse, "FIC-101.SP"),
            body: Opaque {
                schema: "setpoint".into(),
                version: 1,
                bytes: vec![0],
            },
        },
    }
}

fn order(rules: Vec<GuardAction>, escalate_when: Vec<WakeTrigger>) -> StandingOrder {
    let rule_ir = PolicyIr {
        inputs: vec![ch("x"), ch("y"), ch("n")],
        outputs: vec![token(ActuatorRef::parse, "FIC-101.SP")],
        rules,
        counters: Vec::new(),
    };
    StandingOrder {
        id: token(StandingOrderId::parse, "SO-1"),
        seat: seat_id("seat-planner-1"),
        scope: OrderScope(d("scope:apc")),
        rule: rule_ir,
        limits: EnvelopeRef(d("envelope")),
        escalate_when,
        critical: Vec::new(),
        expires: SimTimeNs(10_000),
        renew_lead_ns: SimDurationNs(100),
        fallback: SafeFallbackRef(d("fallback")),
        cost_bound: IrCost(100_000),
    }
}

fn ctx(domains: &ChannelDomains) -> AdmissionContext<'_> {
    const CRITICAL: [CriticalTriggerRef; 1] = [CriticalTriggerRef(Digest32::from_bytes([7; 32]))];
    AdmissionContext {
        now: SimTimeNs(0),
        domains,
        critical: &CRITICAL,
    }
}

fn refusal_resolves(code: u16, subcase: Option<&str>, exit: u8) {
    let refusal = Refusal::new(code, subcase, "forl-gym", "bd_140 mapping check".into())
        .expect("registered raiser");
    assert_eq!(refusal.exit().value(), exit, "{code} {subcase:?}");
}

#[test]
fn policy_ir_bounds() {
    let dom = domains();
    let escalate = vec![band("x", vec![(CmpOp::Gt, r(90))])];
    let one = || rule(vec![cmp1("x", CmpOp::Gt, r(50))]);
    assert!(admit(order(vec![one(); 64], escalate.clone()), ctx(&dom)).is_ok());
    let e = admit(order(vec![one(); 65], escalate.clone()), ctx(&dom)).unwrap_err();
    assert_eq!(e, AdmissionError::TooManyRules { rules: 65 });
    assert_eq!(e.refusal(), (702, None));
    let eight = vec![cmp1("x", CmpOp::Gt, r(1)); 8];
    assert!(
        admit(
            order(vec![rule(eight.clone())], escalate.clone()),
            ctx(&dom)
        )
        .is_ok()
    );
    let mut nine = eight;
    nine.push(cmp1("y", CmpOp::Lt, r(1)));
    assert_eq!(
        admit(order(vec![rule(nine)], escalate.clone()), ctx(&dom)).unwrap_err(),
        AdmissionError::GuardTooLong {
            rule: 0,
            comparisons: 9
        }
    );
    let mut costly = order(vec![one(); 10], escalate.clone());
    costly.cost_bound = IrCost(5);
    assert!(matches!(
        admit(costly, ctx(&dom)),
        Err(AdmissionError::CostOverBound { .. })
    ));
    let undeclared_input = order(
        vec![rule(vec![cmp1("z", CmpOp::Gt, r(1))])],
        escalate.clone(),
    );
    assert!(matches!(
        admit(undeclared_input, ctx(&dom)),
        Err(AdmissionError::InputUndeclared { .. })
    ));
    // Mandatory expiry and escalation (711).
    for expires in [SimTimeNs(i64::MAX), SimTimeNs(0), SimTimeNs(-5)] {
        let mut o = order(vec![one()], escalate.clone());
        o.expires = expires;
        let e = admit(o, ctx(&dom)).unwrap_err();
        assert_eq!(e, AdmissionError::NoExpiry { expires });
        assert_eq!(e.refusal(), (711, None));
    }
    let e = admit(order(vec![one()], Vec::new()), ctx(&dom)).unwrap_err();
    assert_eq!(
        e,
        AdmissionError::NoEscalationTrigger { absent: Vec::new() }
    );
    assert_eq!(e.refusal(), (711, None));
    refusal_resolves(711, None, 3);
    refusal_resolves(702, None, 2);
    // Critical triggers are attached when the author omits them, and never stand in for the author's trigger.
    let admitted = admit(order(vec![one()], escalate.clone()), ctx(&dom)).unwrap();
    assert_eq!(
        admitted.order().critical,
        vec![CriticalTriggerRef(Digest32::from_bytes([7; 32]))]
    );
    let mut only_critical = order(vec![one()], Vec::new());
    only_critical.critical = vec![CriticalTriggerRef(Digest32::from_bytes([7; 32]))];
    assert!(matches!(
        admit(only_critical, ctx(&dom)),
        Err(AdmissionError::NoEscalationTrigger { .. })
    ));
    // An impossible author predicate never satisfies the trigger rule.
    let e = admit(
        order(
            vec![one()],
            vec![band("x", vec![(CmpOp::Gt, r(10_i128.pow(30)))])],
        ),
        ctx(&dom),
    )
    .unwrap_err();
    let AdmissionError::NoEscalationTrigger { absent } = e else {
        panic!("expected NoEscalationTrigger")
    };
    assert_eq!(absent[0].reason, AbsenceReason::Unsatisfiable);
}

fn absence(trigger: WakeTrigger) -> Option<AbsenceReason> {
    trigger_can_fire(&trigger, &domains())
        .err()
        .map(|(reason, _)| reason)
}

#[test]
fn impossible_author_trigger() {
    let e30 = r(10_i128.pow(30));
    assert_eq!(
        absence(band("x", vec![(CmpOp::Gt, e30)])),
        Some(AbsenceReason::Unsatisfiable)
    );
    assert_eq!(
        absence(band("x", vec![(CmpOp::Gt, r(5)), (CmpOp::Lt, r(3))])),
        Some(AbsenceReason::Unsatisfiable)
    );
    assert_eq!(absence(band("x", vec![(CmpOp::Gt, r(90))])), None);
    assert_eq!(
        absence(band("w", vec![(CmpOp::Gt, r(90))])),
        Some(AbsenceReason::RangeUndeclared)
    );
    // Measure zero on a continuous channel is absent; the same predicate on an integer channel can fire.
    assert_eq!(
        absence(band("x", vec![(CmpOp::Ge, r(100))])),
        Some(AbsenceReason::Unsatisfiable)
    );
    assert_eq!(
        absence(band("x", vec![(CmpOp::Eq, r(40))])),
        Some(AbsenceReason::Unsatisfiable)
    );
    assert_eq!(absence(band("n", vec![(CmpOp::Ge, r(100))])), None);
    assert_eq!(
        absence(band(
            "n",
            vec![(CmpOp::Gt, frac(199, 2)), (CmpOp::Lt, r(100))]
        )),
        Some(AbsenceReason::Unsatisfiable)
    );
    // SOL approach: within the margin of a declared limit.
    let sol = |tag: &str, m| WakeTrigger::AlarmOrSolApproach {
        tag: TagId::parse(tag).expect("tag"),
        margin: m,
    };
    assert_eq!(absence(sol("x", r(5))), None);
    assert_eq!(
        absence(sol("w", r(5))),
        Some(AbsenceReason::RangeUndeclared)
    );
    // Event triggers name no channel predicate.
    assert_eq!(
        absence(WakeTrigger::Clock(
            ClockName::parse("shift").expect("clock")
        )),
        None
    );
    // Admission end to end: the absent trigger is named with its reason, a live one admits.
    let dom = domains();
    let e = admit(
        order(
            vec![],
            vec![
                band("x", vec![(CmpOp::Gt, r(5)), (CmpOp::Lt, r(3))]),
                band("w", vec![(CmpOp::Gt, r(1))]),
            ],
        ),
        ctx(&dom),
    )
    .unwrap_err();
    let AdmissionError::NoEscalationTrigger { absent } = e else {
        panic!("expected NoEscalationTrigger")
    };
    let reasons: Vec<_> = absent
        .iter()
        .map(|a| (a.index, a.reason.as_str()))
        .collect();
    assert_eq!(reasons, vec![(0, "unsatisfiable"), (1, "range_undeclared")]);
    assert!(
        admit(
            order(
                vec![],
                vec![
                    band("w", vec![(CmpOp::Gt, r(1))]),
                    band("x", vec![(CmpOp::Gt, r(90))])
                ]
            ),
            ctx(&dom)
        )
        .is_ok()
    );
}

#[test]
fn impossible_trigger_undecidable_absent() {
    // Overflow inside the exact check: undecidable, so absent.
    let wide = BTreeMap::from([(
        ch("x"),
        ChannelDomain {
            lo: Some(r(-i128::MAX)),
            hi: Some(r(i128::MAX)),
            integer: false,
            max_age_ns: 0,
        },
    )]);
    let guard = Guard {
        comparisons: vec![cmp1("x", CmpOp::Gt, r(0))],
    };
    assert_eq!(
        guard_can_fire(&guard, &wide).unwrap_err().0,
        AbsenceReason::Undecidable
    );
    // A multi-channel comparison over integer channels that the relaxation cannot settle: undecidable.
    let ints = BTreeMap::from([
        (
            ch("n"),
            ChannelDomain {
                lo: Some(r(0)),
                hi: Some(r(10)),
                integer: true,
                max_age_ns: 0,
            },
        ),
        (
            ch("m"),
            ChannelDomain {
                lo: Some(r(0)),
                hi: Some(r(10)),
                integer: true,
                max_age_ns: 0,
            },
        ),
    ]);
    let sum = Guard {
        comparisons: vec![Comparison {
            terms: vec![(ch("n"), r(2)), (ch("m"), r(2))],
            op: CmpOp::Eq,
            rhs: r(7),
        }],
    };
    assert_eq!(
        guard_can_fire(&sum, &ints).unwrap_err().0,
        AbsenceReason::Undecidable
    );
    // An undeclared range is absent; x > 90 on [0, 100] stays admitted.
    assert_eq!(
        absence(band("q", vec![(CmpOp::Gt, r(1))])),
        Some(AbsenceReason::RangeUndeclared)
    );
    assert_eq!(absence(band("x", vec![(CmpOp::Gt, r(90))])), None);
    // Several channels, continuous: x + y > 140 is feasible on x ≤ 100, y ≤ 50; x + y > 150 is not.
    let two = |rhs| Guard {
        comparisons: vec![Comparison {
            terms: vec![(ch("x"), r(1)), (ch("y"), r(1))],
            op: CmpOp::Gt,
            rhs,
        }],
    };
    assert!(guard_can_fire(&two(r(140)), &domains()).is_ok());
    assert_eq!(
        guard_can_fire(&two(r(150)), &domains()).unwrap_err().0,
        AbsenceReason::Unsatisfiable
    );
    // An integer channel beside a continuous one: the continuous channel is never rounded (10.5 < x < 10.7 can fire).
    let mixed = Guard {
        comparisons: vec![
            cmp1("x", CmpOp::Gt, frac(21, 2)),
            cmp1("x", CmpOp::Lt, frac(107, 10)),
            cmp1("n", CmpOp::Ge, r(3)),
        ],
    };
    assert!(guard_can_fire(&mixed, &domains()).is_ok());
    // An integer channel sharing a comparison with a continuous one: undecidable unless the relaxation is infeasible.
    let shared = |rhs| Guard {
        comparisons: vec![Comparison {
            terms: vec![(ch("n"), r(1)), (ch("x"), r(1))],
            op: CmpOp::Gt,
            rhs,
        }],
    };
    assert_eq!(
        guard_can_fire(&shared(r(50)), &domains()).unwrap_err().0,
        AbsenceReason::Undecidable
    );
    assert_eq!(
        guard_can_fire(&shared(r(200)), &domains()).unwrap_err().0,
        AbsenceReason::Unsatisfiable
    );
}

#[test]
fn guard_reads_delivered_values_only() {
    let dom = domains();
    let guard = Guard {
        comparisons: vec![cmp1("x", CmpOp::Gt, r(50))],
    };
    let at = |state| BTreeMap::from([(ch("x"), state)]);
    assert!(eval_guard(
        &guard,
        &at(KnowledgeState::Known {
            value: r(60),
            estimated: false
        }),
        &dom
    ));
    assert!(!eval_guard(
        &guard,
        &at(KnowledgeState::Known {
            value: r(40),
            estimated: false
        }),
        &dom
    ));
    assert!(!eval_guard(
        &guard,
        &at(KnowledgeState::Pending { expected_at: None }),
        &dom
    ));
    assert!(!eval_guard(&guard, &at(KnowledgeState::Unknown), &dom));
    assert!(eval_guard(
        &guard,
        &at(KnowledgeState::Stale {
            value: r(60),
            age_ns: 1_000
        }),
        &dom
    ));
    assert!(
        !eval_guard(
            &guard,
            &at(KnowledgeState::Stale {
                value: r(60),
                age_ns: 1_001
            }),
            &dom
        ),
        "never stale-true"
    );
    assert!(!eval_guard(&guard, &BTreeMap::new(), &dom));
}

fn abstain(wake_on: Option<WakeTrigger>) -> AgentMove {
    AgentMove::Abstain {
        reason: token(AbstainReason::parse, "idle"),
        wake_on,
    }
}

#[test]
fn move_batch_cap() {
    let cap = DEFAULT_MAX_MOVES_PER_WAKE;
    assert!(MoveBatch::new(vec![abstain(None); 8], cap).is_ok());
    let e = MoveBatch::new(vec![abstain(None); 9], cap).unwrap_err();
    assert_eq!(e, BatchError::OverCap { moves: 9, cap: 8 });
    assert_eq!(e.refusal(), (702, Some("move_batch_over_cap")));
    refusal_resolves(702, Some("move_batch_over_cap"), 2);
    assert_eq!(
        MoveBatch::new(Vec::new(), cap).unwrap_err(),
        BatchError::Empty
    );
    let t = WakeTrigger::HandoffResolved {
        id: token(HandoffId::parse, "H-1"),
    };
    let batch = MoveBatch::new(vec![abstain(None), abstain(Some(t.clone()))], cap).unwrap();
    assert_eq!(batch.wake_on(), Some(&t));
}

#[test]
fn receipt_idempotent() {
    let o = order(
        vec![rule(vec![cmp1("x", CmpOp::Gt, r(50))])],
        vec![band("x", vec![(CmpOp::Gt, r(90))])],
    );
    let owner = o.seat.clone();
    let install = OrderReceipt {
        seat: owner.clone(),
        op: StandingOrderOp::Install(o.clone()),
    };
    let mut next = o.clone();
    next.id = token(StandingOrderId::parse, "SO-2");
    let replace = OrderReceipt {
        seat: owner.clone(),
        op: StandingOrderOp::Replace {
            supersedes: o.id.clone(),
            next,
        },
    };
    let mut book = OrderBook::default();
    assert_eq!(book.apply(&install), Ok(true));
    let after_install = book.digest();
    assert_eq!(
        book.apply(&install),
        Ok(false),
        "applying a receipt twice is a no-op"
    );
    assert_eq!(book.digest(), after_install);
    assert_eq!(book.apply(&replace), Ok(true));
    let mut replay = OrderBook::default();
    for receipt in [&install, &replace, &install] {
        replay.apply(receipt).unwrap();
    }
    assert_eq!(replay.digest(), book.digest(), "replay is bitwise");
    // Replace or Revoke of an order the seat does not own: 702 precheck.
    let intruder = OrderReceipt {
        seat: seat_id("seat-trader-1"),
        op: StandingOrderOp::Revoke {
            id: token(StandingOrderId::parse, "SO-2"),
            reason: "not mine".into(),
        },
    };
    let e = book.apply(&intruder).unwrap_err();
    assert!(matches!(e, OpError::NotOwner { .. }));
    assert_eq!(e.refusal(), (702, None));
    // A seat cannot install an order in another seat's name, nor replace its own order onto another order's id.
    let mut foreign = o.clone();
    foreign.id = token(StandingOrderId::parse, "SO-3");
    let forged = OrderReceipt {
        seat: seat_id("seat-trader-1"),
        op: StandingOrderOp::Install(foreign.clone()),
    };
    assert!(matches!(book.apply(&forged), Err(OpError::NotOwner { .. })));
    assert_eq!(
        book.apply(&OrderReceipt {
            seat: owner.clone(),
            op: StandingOrderOp::Install(foreign)
        }),
        Ok(true)
    );
    let mut clash = o.clone();
    clash.id = token(StandingOrderId::parse, "SO-3");
    let onto = OrderReceipt {
        seat: owner,
        op: StandingOrderOp::Replace {
            supersedes: token(StandingOrderId::parse, "SO-2"),
            next: clash,
        },
    };
    assert!(matches!(
        book.apply(&onto),
        Err(OpError::DuplicateOrder { .. })
    ));
    assert!(
        book.get(&token(StandingOrderId::parse, "SO-2")).is_some(),
        "a refused op leaves the book unchanged"
    );
}

#[test]
fn gym_types_plan_fields() {
    // Plan sketches: §35.3, §35.4, §35.5, §35.7, §10.4 (WakePolicy appends §34.7's max_moves_per_wake).
    let golden: [(&str, &[&str], &[&str]); 9] = [
        (
            "SeatSpec",
            SeatSpec::FIELDS,
            &[
                "id", "role", "scope", "clocks", "verbs", "obs", "access", "wake", "classes",
                "occupant",
            ],
        ),
        (
            "DecisionCardLite",
            DecisionCardLite::FIELDS,
            &[
                "id",
                "seat",
                "as_of",
                "class",
                "verb",
                "args",
                "alternatives",
                "slots",
                "flip_conditions",
                "authority",
                "cites",
            ],
        ),
        (
            "AuthorityClass",
            AuthorityClass::FIELDS,
            &["class", "level", "actor", "approver", "scope", "effect"],
        ),
        (
            "WakePolicy",
            WakePolicy::FIELDS,
            &[
                "triggers",
                "budget_per_season",
                "max_delta_bytes",
                "cascade_depth",
                "max_moves_per_wake",
            ],
        ),
        (
            "TypedHandoff",
            TypedHandoff::FIELDS,
            &[
                "id",
                "kind",
                "from",
                "to",
                "passports",
                "deadline",
                "obligation",
                "body",
            ],
        ),
        (
            "DecisionServiceModel",
            DecisionServiceModel::FIELDS,
            &[
                "class",
                "latency",
                "queue",
                "retries",
                "availability",
                "calibration",
            ],
        ),
        (
            "FixedSlot",
            FixedSlot::FIELDS,
            &[
                "id",
                "task",
                "family",
                "observable",
                "horizon",
                "rule",
                "resolution",
                "baseline",
                "contract",
                "condition",
                "track",
            ],
        ),
        (
            "StandingOrder",
            StandingOrder::FIELDS,
            &[
                "id",
                "seat",
                "scope",
                "rule",
                "limits",
                "escalate_when",
                "critical",
                "expires",
                "renew_lead_ns",
                "fallback",
                "cost_bound",
            ],
        ),
        (
            "PolicyIr",
            PolicyIr::FIELDS,
            &["inputs", "outputs", "rules", "counters"],
        ),
    ];
    for (name, fields, plan) in golden {
        assert_eq!(fields, plan, "{name} fields follow the plan sketch");
    }
    assert_eq!(Role::ALL.len(), 10);
    // Field names are encoded in declaration order, so reordering a record's fields changes its digest.
    let bytes = seat().canonical_bytes();
    let pos = |name: &str| {
        bytes
            .windows(name.len())
            .position(|w| w == name.as_bytes())
            .unwrap()
    };
    let order: Vec<usize> = SeatSpec::FIELDS.iter().map(|f| pos(f)).collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
}

#[test]
fn single_home_in_this_crate() {
    for (file, src) in SOURCES {
        for banned in [
            "enum KnowledgeState",
            "enum ActionCondition",
            "struct SeatId",
            "enum SeatScope",
            "enum AccessClass",
            "struct ClockDecl",
            "struct AttributionColumns",
            "struct DesignId",
        ] {
            assert!(!src.contains(banned), "{file} re-declares `{banned}`");
        }
        for import in [
            "forl_truth",
            "forl_observe",
            "forl_world",
            "forl_arena",
            "forl_registry",
            "forl_warrant",
        ] {
            assert!(!src.contains(import), "{file} imports {import}");
        }
    }
    let manifest = include_str!("../Cargo.toml");
    let deps = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .split("\n[")
        .next()
        .unwrap();
    let forl: Vec<&str> = deps
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|n| n.starts_with("forl-"))
        .collect();
    assert_eq!(forl, ["forl-types", "forl-qty", "forl-claim"]);
}

#[test]
fn channel_value_wraps_claim_knowledge_state() {
    let project: fn(ChannelValue) -> KnowledgeState<Rational> = |v| v.state;
    let _ = project;
}

#[test]
fn season_and_obs_delta_shapes() {
    assert!(SeasonId::parse("b3abc/W1.Planning.3").is_some());
    assert!(SeasonId::parse("b3abc/W4.Planning.3").is_none());
    assert!(SeasonId::parse("b3abc/W1.Trading.3").is_none());
    assert!(SeasonId::parse("b3abc/W1.Ops.x").is_none());
    assert!(ObsDelta::new(vec![0; 4096], false, 1, 4096).is_some());
    assert!(
        ObsDelta::new(vec![0; 4097], true, 1, 8192).is_none(),
        "the 4 kB cap holds whatever the policy says"
    );
    assert!(
        HandoffKind::LiquidityAlert.company_level() && !HandoffKind::PlanHandoff.company_level()
    );
    assert!(AutonomyRank::new(4).is_some() && AutonomyRank::new(5).is_none());
}
