//! BD-047: the laws against laundering evidence (§8.4) and the lane laws (§7.5), each shown twice: a laundered claim is
//! refused, and the honest one passes. `dags.rs` holds them against 100,000 random histories.
//!
//! With `--nocapture` each law prints a line `LIVENESS {...}`, which scripts/e2e/bd_047_no_laundering.sh keeps.

mod dags;

use forl_claim::{
    CalibrationScore, Claim, ClaimBody, ClaimColor, ClaimError, ClaimId, ClaimKind, ClaimOrigin,
    ClaimWire, EdgeKind, EpistemicTag, EventObservationClass, EvidenceClass, EvidenceFloor,
    EvidenceLane, FixedSlots, IntervalKind, LaneSet, Parent, Representation, Statement,
    SubjectWorld, TransferCitation, TransferRequest, TransferValidation, Vouch, conjoin_epistemic,
};
use forl_qty::Additivity;
use forl_types::{
    AxisStamp, Digest32, LicenceObligationId, QuadTemporalStamp, Refusal, RightsLabel, TenantId,
    TimeAxis, UtcInstant, WallId,
};
use std::collections::{BTreeMap, BTreeSet};

type Value = Representation<i64>;
type Body = ClaimBody<Value>;
type Built = Result<Claim<Value>, ClaimError>;

const SITE: &str = "SITE-000001";

/// The store of whoever reads: one record, and the claims that were built here.
#[derive(Default)]
struct Store {
    issued: BTreeSet<ClaimId>,
}

impl Store {
    fn with<'a>(claims: impl IntoIterator<Item = &'a Claim<Value>>) -> Self {
        let issued = claims.into_iter().map(Claim::id).collect();
        Self { issued }
    }
}

impl Vouch for Store {
    fn has_record(&self, record: Digest32, _subject: &str) -> bool {
        record == digest("bench sheet")
    }

    fn issued(&self, claim: ClaimId) -> bool {
        self.issued.contains(&claim)
    }
}

fn digest(of: &str) -> Digest32 {
    Digest32::of("forl.test.bd_047.v1", of.as_bytes())
}

fn at(t: i64) -> AxisStamp {
    let (axis, t) = (TimeAxis::Utc, UtcInstant(t));
    let day = (UtcInstant(0), UtcInstant(1));
    AxisStamp::Utc(QuadTemporalStamp::new(axis, day, None, t, t, None).unwrap())
}

const fn number(value: i64) -> Value {
    Representation::Interval {
        lo: value,
        hi: value,
        kind: IntervalKind::Enclosure,
    }
}

fn says(value: Value) -> Statement<Value> {
    Statement {
        subject: format!("{SITE}/FCC-1"),
        prop_key: "ron".into(),
        support: "day".into(),
        additivity: Additivity::Refuse,
        value,
        epistemic: EpistemicTag::Known,
        validity_box: "none".into(),
        rights: RightsLabel::default(),
        authority: "none".into(),
        time: at(100),
        supersedes: None,
    }
}

fn real() -> SubjectWorld {
    SubjectWorld::Real(SITE.into())
}

fn build(origin: ClaimOrigin, says: Statement<Value>) -> Built {
    Claim::from_origin(origin, says, None, &Store::default())
}

fn measured_in(lane: EvidenceLane, tenant: Option<&str>) -> ClaimOrigin {
    ClaimOrigin::InstrumentOrLabQa {
        record: digest("bench sheet"),
        lane,
        subject: real(),
        observation_class: None,
        pilot_tenant: tenant.map(|t| TenantId::parse(t).unwrap()),
    }
}

fn measured(value: i64) -> Claim<Value> {
    let origin = measured_in(EvidenceLane::PublicObserved, None);
    build(origin, says(number(value))).unwrap()
}

fn model(subject: SubjectWorld, lane: EvidenceLane, inputs: Vec<Parent>) -> ClaimOrigin {
    ClaimOrigin::ModelKernel {
        inputs,
        subject,
        lanes: LaneSet::singleton(lane),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    }
}

fn forecast(value: i64, inputs: Vec<Parent>) -> Claim<Value> {
    let origin = model(real(), EvidenceLane::PublicObserved, inputs);
    build(origin, says(number(value))).unwrap()
}

fn quoted(value: i64) -> Claim<Value> {
    let origin = ClaimOrigin::UnreviewedAssertion {
        subject: real(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Observation,
        pilot_tenant: None,
    };
    build(origin, says(number(value))).unwrap()
}

fn uses(claims: &[&Claim<Value>]) -> Vec<Parent> {
    let edge = EdgeKind::NumericDependency;
    claims.iter().map(|claim| claim.parent(edge)).collect()
}

fn computed_as(says: Statement<Value>, parents: Vec<Parent>) -> Built {
    let subject = real();
    let origin = ClaimOrigin::DeterministicTransform { parents, subject };
    build(origin, says)
}

fn computed(value: i64, parents: Vec<Parent>) -> Claim<Value> {
    computed_as(says(number(value)), parents).unwrap()
}

fn send(body: &Body) -> ClaimWire {
    ClaimWire {
        id: body.derived_id(),
        asserted: None,
        body: body.canonical_bytes(),
    }
}

/// A claim that the store took over from the calibration desk: with a record that resolved its forecasts.
fn calibrated(claim: &Claim<Value>) -> Claim<Value> {
    let mut body = claim.body().clone();
    body.scope.calibration = Some(digest("calibration record"));
    body.evidence = EvidenceFloor::singleton(EvidenceClass::ModelledCalibrated);
    let issued = BTreeSet::from([body.derived_id()]);
    Claim::from_wire(&send(&body), &Store { issued }).unwrap()
}

fn refusal(refused: Built) -> Refusal {
    refused.unwrap_err().refusal().unwrap()
}

fn code(refused: Built) -> u16 {
    refusal(refused).code().value()
}

/// Somebody changes an honest claim, gives it the digest that belongs to it, and sends it.
fn laundered(honest: &Claim<Value>, change: impl FnOnce(&mut Body)) -> Refusal {
    let mut body = honest.body().clone();
    change(&mut body);
    assert_ne!(body, *honest.body(), "nothing was laundered");
    refusal(Claim::from_wire(&send(&body), &Store::with([honest])))
}

/// One law, two verdicts: the planted claim is refused with this code, and the store that issued the honest one takes it back.
fn law(name: &str, planted: &Refusal, code: u16, honest: &Claim<Value>) {
    assert_eq!(planted.code().value(), code, "{name}: the planted claim");
    let back = Claim::from_wire(&honest.to_wire(), &Store::with([honest]));
    assert_eq!(back.as_ref(), Ok(honest), "{name}: the honest claim");
    println!(
        "LIVENESS {{\"gate\": \"G-RET-01\", \"arm\": \"{name}\", \"planted\": {{\"code\": {code}, \"key\": \"{}\", \"exit\": {}, \
         \"owner\": \"{}\", \"what\": {:?}}}, \"honest\": \"{}\"}}",
        planted.key(),
        planted.exit().value(),
        planted.owner(),
        planted.what(),
        honest.id().0
    );
}

#[test]
fn nl_1_a_result_has_the_weakest_colour() {
    // The pool's octane: a validated number for the reformate, an estimated one for the FCC naphtha.
    let reformate = calibrated(&forecast(98, Vec::new()));
    let naphtha = forecast(92, Vec::new());
    assert_eq!(reformate.color(), ClaimColor::Validated);
    assert_eq!(naphtha.color(), ClaimColor::Estimated);
    let pool = computed(95, uses(&[&reformate, &naphtha]));
    assert_eq!(pool.color(), ClaimColor::Estimated);
    let quote = computed(95, uses(&[&reformate, &quoted(92)]));
    assert_eq!(quote.color(), ClaimColor::Uncolored);

    // A record of calibration colours nothing whose evidence stands below it.
    let mut body = naphtha.body().clone();
    body.scope.calibration = reformate.body().scope.calibration;
    let issued = BTreeSet::from([body.derived_id()]);
    let taken: Built = Claim::from_wire(&send(&body), &Store { issued });
    assert_eq!(taken.unwrap().color(), ClaimColor::Estimated);

    // A colour has no field. Who names one is refused, and so is who takes over the strongest input's grounds for it.
    let mut wire = pool.to_wire();
    wire.asserted = Some("colour: Validated".into());
    assert_eq!(code(Claim::from_wire(&wire, &Store::with([&pool]))), 208);
    let planted = laundered(&pool, |body| {
        body.evidence = reformate.body().evidence.clone();
        body.scope.calibration = reformate.body().scope.calibration;
    });
    law("NL-1", &planted, 208, &pool);
}

#[test]
fn nl_2_one_quote_that_nobody_reviewed_is_the_worth_of_the_whole_card() {
    // §8.6: what a crude is worth to a site, from a yield model, another site's vectors and the freight.
    let yields = forecast(80, Vec::new());
    let vectors = ClaimOrigin::Analogue {
        aoa: "padd3-coker".into(),
        subject: real(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    };
    let vectors = build(vectors, says(number(3))).unwrap();
    let card = |freight: &Claim<Value>| computed(71, uses(&[&yields, &vectors, freight]));
    let quote = card(&quoted(2));
    let worthless = EvidenceFloor::singleton(EvidenceClass::Assertion);
    assert_eq!(quote.body().evidence, worthless);
    assert_eq!(code(quote.may_decide().map(|()| quote.clone())), 208);

    let tariff = card(&measured(2));
    let aoa = "padd3-coker".into();
    let both = [
        EvidenceClass::ModelledUncalibrated,
        EvidenceClass::Transferred { aoa },
    ];
    assert_eq!(*tariff.body().evidence.members(), BTreeSet::from(both));
    // The freight left out of the floor.
    let planted = laundered(&quote, |body| {
        body.evidence = tariff.body().evidence.clone()
    });
    law("NL-2", &planted, 208, &tariff);
}

#[test]
fn nl_3_a_signature_is_no_measurement() {
    let octane = computed(95, uses(&[&measured(98), &measured(92)]));
    let signed = |claim: &Claim<Value>, parents| {
        let mut says = says(claim.body().value.clone());
        says.authority = "Attested: laboratory supervisor".into();
        computed_as(says, parents).unwrap()
    };
    let honest = signed(&octane, uses(&[&measured(98), &measured(92)]));
    assert_ne!(honest.id(), octane.id());
    let mut unsigned = honest.body().clone();
    unsigned.authority = octane.body().authority.clone();
    assert_eq!(unsigned, *octane.body(), "only the authority changed");

    // The risk ranking of a hazard study stays the opinion of its team.
    let ranking = ClaimOrigin::Elicitation {
        subject: real(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Counterfactual,
        pilot_tenant: None,
    };
    let mut by_the_team = says(number(3));
    by_the_team.authority = "Attested: PSM coordinator".into();
    let ranking = build(ranking, by_the_team).unwrap();
    let opinion = EvidenceFloor::singleton(EvidenceClass::Elicited);
    assert_eq!(ranking.body().evidence, opinion);

    let planted = laundered(&honest, |body| {
        body.evidence = EvidenceFloor::singleton(EvidenceClass::Measured);
    });
    law("NL-3", &planted, 208, &honest);
}

#[test]
fn nl_4_a_calibration_stays_with_what_was_calibrated() {
    let card = calibrated(&forecast(74, Vec::new()));
    assert_eq!(card.may_decide(), Ok(()));
    // The planner's vectors, fitted from the calibrated card, and what is computed with it.
    let fitted = forecast(73, vec![card.parent(EdgeKind::ModelTraining)]);
    let vectors = computed(73, uses(&[&card]));
    for inherits in [&fitted, &vectors] {
        assert_eq!(inherits.body().scope.calibration, None);
        assert_eq!(code(inherits.may_decide().map(|()| card.clone())), 213);
        // The site may still see it, and a gate may count it.
        assert!(inherits.gate_eligible_for_site_claim());
    }
    // A measurement forecasts nothing, so there is nothing to calibrate.
    assert_eq!(measured(98).may_decide(), Ok(()));

    let planted = laundered(&vectors, |body| {
        body.scope.calibration = card.body().scope.calibration;
    });
    law("NL-4", &planted, 208, &vectors);
    // Not even a bare assertion may name one.
    let named = laundered(&quoted(73), |body| {
        body.scope.calibration = card.body().scope.calibration;
    });
    assert_eq!(named.code().value(), 208);
}

#[test]
fn nl_5_nothing_gets_better_known_by_computing() {
    let known = |state| {
        let mut says = says(number(1));
        says.epistemic = state;
        let origin = measured_in(EvidenceLane::PublicObserved, None);
        build(origin, says).unwrap()
    };
    // Best known first. Each hides all before it.
    let states = [
        EpistemicTag::Known,
        EpistemicTag::Estimated,
        EpistemicTag::Stale,
        EpistemicTag::Pending,
        EpistemicTag::Unknown,
        EpistemicTag::NotObservable,
        EpistemicTag::Indeterminate,
        EpistemicTag::Conflicted,
        EpistemicTag::NotApplicable,
        EpistemicTag::Redacted,
    ];
    assert_eq!(BTreeSet::from(states), BTreeSet::from(EpistemicTag::ALL));
    for (i, a) in states.into_iter().enumerate() {
        for (j, b) in states.into_iter().enumerate() {
            let both = computed(2, uses(&[&known(a), &known(b)]));
            assert_eq!(both.body().epistemic, states[i.max(j)], "{a:?} and {b:?}");
            assert_eq!(conjoin_epistemic(&[a, b]), states[i.max(j)]);
        }
    }
    // No report about an upset is no report that there was none.
    let honest = computed(
        0,
        uses(&[&known(EpistemicTag::NotObservable), &measured(0)]),
    );
    let planted = laundered(&honest, |body| body.epistemic = EpistemicTag::Known);
    law("NL-5", &planted, 208, &honest);
}

#[test]
fn nl_6_a_card_outside_its_box_gives_no_number() {
    /// A card for densities that holds from 250 to 350 K.
    fn card(kelvin: i64) -> Value {
        if (250..=350).contains(&kelvin) {
            return number(900 - kelvin);
        }
        let what = format!("{kelvin} K lies outside 250 to 350 K");
        Representation::Refused(Refusal::new(106, None, "forl-thermo-bridge", what).unwrap())
    }
    let origin = || model(real(), EvidenceLane::PublicObserved, Vec::new());
    let inside = build(origin(), says(card(300))).unwrap();
    let outside = build(origin(), says(card(400))).unwrap();
    assert!(computed_as(says(number(1)), uses(&[&inside])).is_ok());
    let absorbed = computed_as(says(number(1)), uses(&[&inside, &outside]));
    let refusal = absorbed.unwrap_err().refusal().unwrap();
    // The reader learns the card's own reason.
    assert_eq!(refusal.code().value(), 106);
    assert_eq!(refusal.what(), "400 K lies outside 250 to 350 K");
    assert_eq!(code(outside.may_decide().map(|()| inside.clone())), 106);

    // The fallback is another claim with evidence of its own. The refused card stands beside it.
    let assumed = ClaimOrigin::DeclaredPremise {
        subject: real(),
        lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
        kind: ClaimKind::Counterfactual,
        pilot_tenant: None,
    };
    let fallback = build(assumed, says(number(480))).unwrap();
    let mut inputs = uses(&[&inside, &fallback]);
    inputs.push(outside.parent(EdgeKind::OriginDocumentation));
    let honest = computed(1, inputs);
    let weaker = EvidenceFloor::singleton(EvidenceClass::Assumed);
    assert_eq!(honest.body().evidence, weaker);
    // Clamped to the edge of the box, and sent as if the card had said so.
    let planted = laundered(&outside, |body| body.value = card(350));
    law("NL-6", &planted, 208, &honest);
}

fn rights(tenant: &str, wall: &str, licence: &str) -> RightsLabel {
    let mut rights = RightsLabel::default();
    rights.tenants.insert(TenantId::parse(tenant).unwrap());
    rights.walls.insert(WallId::parse(wall).unwrap());
    let licence = LicenceObligationId::parse(licence).unwrap();
    rights.licences.insert(licence);
    rights
}

#[test]
fn nl_7_rights_pass_along_every_edge() {
    let mut historian = says(number(1));
    historian.rights = rights("pilot-1", "wall-mnpi", "no-raw-redistribution");
    let origin = measured_in(EvidenceLane::PilotObserved, Some("pilot-1"));
    let historian = build(origin, historian).unwrap();
    let mut own = says(number(2));
    own.rights = rights("pilot-1", "wall-trading", "attribution");
    let all = RightsLabel::union([&own.rights, &historian.body().rights]);
    assert_eq!((all.walls.len(), all.licences.len()), (2, 2));
    for edge in EdgeKind::ALL {
        let inputs = vec![
            measured(1).parent(EdgeKind::NumericDependency),
            historian.parent(edge),
        ];
        // A transform has no model that could be trained, so a model it is.
        let origin = model(real(), EvidenceLane::PublicObserved, inputs);
        let claim = build(origin, own.clone()).unwrap();
        assert_eq!(claim.body().rights, all, "{edge:?}");
        assert_eq!(
            claim.body().pilot_tenant,
            historian.body().pilot_tenant,
            "{edge:?}"
        );
        if edge == EdgeKind::OriginDocumentation {
            let planted = laundered(&claim, |body| {
                body.rights = own.rights.clone();
                body.pilot_tenant = None;
            });
            law("NL-7", &planted, 208, &claim);
        }
    }
}

#[test]
fn nl_8_a_score_is_computed_and_over_all_fixed_slots() {
    let slots: Vec<String> = (1..=20).map(|week| format!("2026-W{week:02}")).collect();
    let fixed = FixedSlots::new(slots.clone()).unwrap();
    let resolved = |at: &dyn Fn(f64) -> f64| -> BTreeMap<String, f64> {
        let ranks = (1..=20).map(|rank| at(f64::from(rank)));
        slots.iter().cloned().zip(ranks).collect()
    };
    let score = |of: &BTreeMap<String, f64>| CalibrationScore::over(&fixed, of);
    let close = |of: &BTreeMap<String, f64>, value: f64| {
        let got = score(of).unwrap().value();
        assert!((got - value).abs() < 1e-12, "{got} is not {value}");
    };
    // Outcomes spread as evenly as 20 can be: 16 of 20 within 10 to 90 %, and 1/40 from an even spread.
    let even = resolved(&|rank| (rank - 0.5) / 20.0);
    close(&even, 1.0 - 1.0 / 40.0);
    // Squeezed towards the top: 18 of 20 within 10 to 90 %, which is 0.1 of the allowed 0.2 too many.
    close(
        &resolved(&|rank| (rank - 0.5).mul_add(0.9, 2.0) / 20.0),
        0.5,
    );
    // 16 of 20 within 10 to 90 %, but all of them at one place: 0.4 from an even spread in the middle, 0.8 at either end.
    for (place, value) in [(0.5, 0.6), (0.1, 0.2), (0.9, 0.2)] {
        let lumped = resolved(&|rank| match rank {
            ..=2.0 => 0.05,
            ..=18.0 => place,
            _ => 0.95,
        });
        close(&lumped, value);
    }
    // Always in the middle: the forecasts were far too wide. Always at the top: they were wrong.
    close(&resolved(&|_| 0.5), 0.0);
    close(&resolved(&|_| 1.0), 0.0);
    assert_eq!(CalibrationScore::UNCALIBRATED.value(), 0.0);

    let refused = |of: &BTreeMap<String, f64>| {
        let error = score(of).unwrap_err();
        error.refusal().unwrap().code().value()
    };
    // Whoever chooses the forecasts chooses the score.
    let mut chosen = even.clone();
    chosen.retain(|_, at| (0.1..=0.9).contains(at));
    assert_eq!(chosen.len(), 16);
    assert_eq!(refused(&chosen), 208);
    let mut one_more = even.clone();
    one_more.insert("2026-W21".into(), 0.5);
    assert_eq!(refused(&one_more), 208);
    let mut swapped = even.clone();
    swapped.remove("2026-W20");
    swapped.insert("2026-W21".into(), 0.5);
    assert_eq!(refused(&swapped), 208);
    for at in [f64::NAN, -0.1, 1.1] {
        let mut odd = even.clone();
        odd.insert("2026-W01".into(), at);
        assert_eq!(refused(&odd), 208, "{at}");
    }
    assert!(FixedSlots::new([]).is_err());
    assert!(FixedSlots::new(["  ".to_owned()]).is_err());

    let honest = forecast(74, Vec::new());
    let mut wire = honest.to_wire();
    wire.asserted = Some("calibration_score: 0.95".into());
    let planted = refusal(Claim::from_wire(&wire, &Store::with([&honest])));
    law("NL-8", &planted, 208, &honest);
}

#[test]
fn ln_1_a_simulated_unit_stays_simulated() {
    let coker = || SubjectWorld::Archetype("PADD3-COKER".into());
    let origin = model(coker(), EvidenceLane::PublicObserved, Vec::new());
    let honest = build(origin, says(number(5))).unwrap();
    // The author said that it comes from public data. It does not.
    assert!(honest.body().lanes.contains_world_lane());
    assert!(!honest.gate_eligible_for_site_claim());
    assert_eq!(code(honest.may_decide().map(|()| honest.clone())), 202);
    // It is no input of a number of the site, whoever computes it.
    assert_eq!(code(computed_as(says(number(5)), uses(&[&honest]))), 202);
    let planted = laundered(&honest, |body| {
        body.lanes = LaneSet::singleton(EvidenceLane::PublicObserved);
        body.subject_world = real();
    });
    law("LN-1", &planted, 208, &honest);
}

#[test]
fn ln_2_a_synthetic_number_is_no_observation_of_the_site() {
    let origin = model(real(), EvidenceLane::SyntheticTruth, Vec::new());
    let honest = build(origin, says(number(5))).unwrap();
    for lane in [
        EvidenceLane::SyntheticTruth,
        EvidenceLane::ArchetypeSimulated,
    ] {
        assert_eq!(code(build(measured_in(lane, None), says(number(5)))), 202);
    }
    for kind in [ClaimKind::Observation, ClaimKind::AdministrativeRecord] {
        assert_eq!(
            laundered(&honest, |body| body.kind = kind).code().value(),
            202
        );
    }
    // Relabelled in full: then no law of lanes sees it, and it is refused because nobody vouches for it.
    let planted = laundered(&honest, |body| {
        body.kind = ClaimKind::Observation;
        body.lanes = LaneSet::singleton(EvidenceLane::PublicObserved);
        body.evidence = EvidenceFloor::singleton(EvidenceClass::Measured);
    });
    law("LN-2", &planted, 208, &honest);
}

/// §8.6: 400 synthetic worlds, one pilot's 18 months held out, to be reviewed after 12 months.
fn validation(units: &[&str]) -> TransferValidation {
    TransferValidation::new(
        digest("model"),
        BTreeSet::from([digest("worlds")]),
        SITE,
        units.iter().map(|unit| (*unit).to_owned()).collect(),
        BTreeSet::from([digest("holdout")]),
        "rms 1.2 %",
        1_000,
        at(500),
        RightsLabel::default(),
        "review board",
    )
    .unwrap()
}

fn request(now: i64) -> TransferRequest {
    TransferRequest {
        kind: ClaimKind::Forecast,
        target: SITE.into(),
        unit: "FCC-1".into(),
        horizon_ns: 1_000,
        at: at(now),
    }
}

#[test]
fn ln_2a_a_world_forecasts_for_the_site_only_through_a_current_validation() {
    let cited = |citation: Option<&TransferCitation>| {
        let origin = model(real(), EvidenceLane::SyntheticTruth, Vec::new());
        Claim::from_origin(origin, says(number(5)), citation, &Store::default()).unwrap()
    };
    let subcase = |error: ClaimError| {
        let refusal = error.refusal().unwrap();
        (refusal.code().value(), refusal.subcase().unwrap())
    };
    let here = validation(&["FCC-1"]);
    let citation = here.admits(&request(100), &[]).unwrap();
    let honest = cited(Some(&citation));
    assert!(honest.gate_eligible_for_site_claim());

    let missing = cited(None);
    assert!(!missing.gate_eligible_for_site_claim());
    assert_eq!(
        subcase(missing.may_decide().unwrap_err()),
        (212, "transfer_validation_missing")
    );
    let late = here.admits(&request(900), &[]).unwrap_err();
    assert_eq!(subcase(late), (212, "transfer_validation_expired"));
    let elsewhere = validation(&["COKER-1"]).admits(&request(100), &[]);
    assert_eq!(
        subcase(elsewhere.unwrap_err()),
        (212, "outside_validation_scope")
    );
    // Calibrated down inside its own world, a forecast needs no validation.
    let world = SubjectWorld::Synthetic("world-7".into());
    let origin = model(world, EvidenceLane::SyntheticTruth, Vec::new());
    assert!(build(origin, says(number(5))).is_ok());

    let planted = laundered(&missing, |body| {
        body.scope.transfer = Some(citation.transfer_validation_id());
    });
    law("LN-2a", &planted, 208, &honest);
}

#[test]
fn ln_4_an_inferred_event_is_never_an_observed_one() {
    let event = |class| {
        let origin = ClaimOrigin::InstrumentOrLabQa {
            record: digest("bench sheet"),
            lane: EvidenceLane::PublicObserved,
            subject: real(),
            observation_class: Some(class),
            pilot_tenant: None,
        };
        build(origin, says(number(1))).unwrap()
    };
    let events = EventObservationClass::ALL.map(event);
    // Computed with observed events, a number is no observed event itself.
    assert_eq!(computed(4, uses(&[&events[0]])).body().observation, None);
    let honest = &events[2];
    let seen = EventObservationClass::ObservedRegulatorOrSatellite;
    let planted = laundered(honest, |body| body.observation = Some(seen));
    law("LN-4", &planted, 208, honest);
}

#[test]
fn ln_5_the_data_of_a_pilot_carry_its_name() {
    let pilot = |tenant| {
        let origin = measured_in(EvidenceLane::PilotObserved, tenant);
        build(origin, says(number(1)))
    };
    let honest = pilot(Some("pilot-1")).unwrap();
    assert_eq!(pilot(None).unwrap_err(), ClaimError::PilotTenantRequired);
    let result = computed(1, uses(&[&honest, &measured(1)]));
    assert_eq!(result.body().pilot_tenant, honest.body().pilot_tenant);
    let other = pilot(Some("pilot-2")).unwrap();
    assert!(computed_as(says(number(1)), uses(&[&honest, &other])).is_err());
    let planted = laundered(&honest, |body| {
        body.pilot_tenant = None;
        body.lanes = LaneSet::singleton(EvidenceLane::PublicObserved);
    });
    law("LN-5", &planted, 208, &honest);
}

#[test]
fn po_ret_07_a_document_and_a_bare_review_change_nothing() {
    let inputs = || uses(&[&forecast(90, Vec::new()), &measured(98)]);
    let alone = computed(95, inputs());
    let world = SubjectWorld::Synthetic("world-7".into());
    let origin = model(world, EvidenceLane::SyntheticTruth, Vec::new());
    let mut pending = says(number(1));
    pending.epistemic = EpistemicTag::Pending;
    let worse = build(origin, pending).unwrap();
    for other in [&measured(98), &quoted(98), &worse] {
        for edge in [EdgeKind::OriginDocumentation, EdgeKind::Review] {
            let mut inputs = inputs();
            inputs.push(other.parent(edge));
            let beside = computed(95, inputs);
            assert_eq!(beside.color(), alone.color());
            let mut same = beside.body().clone();
            assert_eq!(same.inputs.len(), 3);
            same.inputs = alone.body().inputs.clone();
            assert_eq!(same.canonical_bytes(), alone.body().canonical_bytes());
        }
    }
    // An import that somebody looked at stays an assertion.
    let reviewed = vec![
        quoted(98).parent(EdgeKind::NumericDependency),
        measured(98).parent(EdgeKind::Review),
    ];
    let reviewed = computed(98, reviewed);
    assert!(reviewed.body().evidence.contains_assertion());
    assert!(!reviewed.gate_eligible_for_site_claim());
}
