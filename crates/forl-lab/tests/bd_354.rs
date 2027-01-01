//! BD-354: a laboratory reports under the method that was asked for, for samples that the method is for, and says nothing else.
//!
//! The models here report what the test tells them. Those of the protocols are in `bd_360`.

use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_claim::{
    Additive, Claim, ClaimBody, ClaimId, ClaimKind, ClaimOrigin, EditionId, EventObservationClass,
    EvidenceClass, EvidenceLane, LabId, LabModelCardId, LaneSet, MeasurementStatus,
    MethodObservable, MethodObservableKey, MethodResult, MethodStandard, Nobody,
    SampleConditioning, SampleId, Statement, SubjectWorld, TestMethodId, Vouch,
};
use forl_lab::{
    Estimate, Inputs, LabError, LabModelCard, Laboratory, Method, MethodRow, Methods,
    ProtocolModel, Sample, SealBook, VirtualLab,
};
use forl_qty::{ValidRange, ValidityBox};
use forl_registry::schemas::{TEST_METHODS, TestMethodRows, TestMethodTable};
use forl_registry::{ErrorKind, Milestone, RegistryError, hydrate};
use forl_stream::StreamInventory;
use forl_types::{
    AxisStamp, C1Float, DependencyRef, Digest32, FixKind, QuadTemporalStamp, ReferenceKind,
    RightsLabel, SimTimeNs, SpeciesToken, TimeAxis, WorldId,
};
use std::collections::BTreeMap;

const TABLE: &str = include_str!("../../../registries/test_methods.toml");

fn load(text: &str) -> Result<TestMethodRows, RegistryError> {
    hydrate::<TestMethodTable>(Milestone::M1, text.as_bytes())
}

/// What a composition root does: the table's rows, handed over as data.
fn handed(table: &TestMethodRows) -> Result<Methods, LabError> {
    Methods::read(table.methods.iter().map(|row| MethodRow {
        standard: &row.standard,
        edition: &row.edition,
        quantity: &row.quantity,
        needs: &row.needs,
        excludes: &row.excludes,
        limits: &row.limits,
        digest: row.digest,
    }))
}

fn methods() -> Methods {
    handed(&load(TABLE).unwrap()).unwrap()
}

fn key(standard: MethodStandard, edition: &str) -> MethodObservableKey {
    let id = TestMethodId::new(standard, EditionId::parse(edition).unwrap()).unwrap();
    MethodObservableKey::new(id, standard.reports()).unwrap()
}

fn index() -> MethodObservableKey {
    key(MethodStandard::AstmD4737ProcA, "D4737-fixture")
}

fn vapour() -> MethodObservableKey {
    key(MethodStandard::AstmD5191, "D5191-fixture")
}

fn engine() -> MethodObservableKey {
    key(MethodStandard::AstmD613, "D613-fixture")
}

/// Reports what it was told to.
struct Told {
    card: LabModelCard,
    reads: Inputs,
    says: Estimate,
}

impl ProtocolModel for Told {
    fn card(&self) -> &LabModelCard {
        &self.card
    }

    fn read(&self, _: &Sample<'_>) -> Result<Inputs, LabError> {
        Ok(self.reads.clone())
    }

    fn report(&self, _: &Inputs, _: &SampleConditioning) -> Result<Estimate, LabError> {
        Ok(self.says.clone())
    }
}

/// An index of 47.3 for a fuel of 850 kg/m³ that is 90 % recovered at 310 °C. Its card holds from 800 to 900 and from 250 to 400.
fn told() -> Told {
    let range = |input, from, to| ValidRange::new(input, "1", from, to).unwrap();
    let ranges = vec![
        range("density", 800.0, 900.0),
        range("recovered_90_c", 250.0, 400.0),
    ];
    Told {
        card: LabModelCard {
            id: LabModelCardId::parse("lab-card-told").unwrap(),
            method: index().method().clone(),
            inputs: &["recovered_90_c", "density"],
            domain: ValidityBox::new(ranges).unwrap(),
        },
        reads: [("density", 850.0), ("recovered_90_c", 310.0)].into(),
        says: Estimate {
            value: 47.3,
            on_the_way: Inputs::new(),
            band: Some((2.0, 2.0)),
        },
    }
}

/// A dry equivalent of 52 kPa on the way from a total pressure of 58.
fn vapour_told() -> Told {
    let mut model = told();
    model.card.method = vapour().method().clone();
    model.says = Estimate {
        value: 52.0,
        on_the_way: [("total_kpa", 58.0), ("boils_from_c", 31.0)].into(),
        band: None,
    };
    model
}

fn material() -> StreamInventory {
    let kind = |text| ReferenceKind::parse(text).unwrap();
    let card = DependencyRef {
        kind: kind("basis"),
        digest: Digest32::of("test.basis", b"one"),
    };
    let water = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2O").unwrap(),
        standard_state: kind("liquid"),
        atoms: vec![(1, 2), (8, 1)].into(),
    };
    let layout = ComponentLayout::new(card, vec![(ComponentIx(0), water)]).unwrap();
    StreamInventory::new(&layout, [], []).unwrap()
}

fn sample(material: &StreamInventory) -> Sample<'_> {
    let axis = TimeAxis::Sim(WorldId::parse("world-test-1").unwrap());
    let at = SimTimeNs;
    let time = QuadTemporalStamp::new(axis, (at(0), at(1)), None, at(1), at(1), None);
    Sample {
        id: SampleId::parse("TK-104.S1").unwrap(),
        material,
        conditioning: SampleConditioning {
            air_saturated: true,
            ..SampleConditioning::default()
        },
        known: BTreeMap::new(),
        parts: Vec::new(),
        subject: "REF-1/TK-104".into(),
        world: SubjectWorld::Archetype("REF-1".into()),
        lanes: LaneSet::singleton(EvidenceLane::ArchetypeSimulated),
        rests_on: Vec::new(),
        rights: RightsLabel::default(),
        time: AxisStamp::Sim(time.unwrap()),
    }
}

/// What a laboratory with this one model says of the sample, after `change`.
fn says(
    model: Told,
    change: impl FnOnce(&mut Sample<'_>),
) -> Result<Claim<MethodObservable>, LabError> {
    let material = material();
    let mut sample = sample(&material);
    change(&mut sample);
    let method = model.card.method.clone();
    let key = MethodObservableKey::new(method.clone(), method.standard().reports())?;
    let lab = Laboratory::new(methods()).with(Box::new(model))?;
    lab.predict(&sample, &key)
}

/// Code, subcase, exit and raiser of a refusal.
fn refused(error: &LabError) -> (u16, Option<&'static str>, u8, &'static str) {
    let refusal = error.refusal().unwrap();
    let (code, exit) = (refusal.code().value(), refusal.exit().value());
    (code, refusal.subcase(), exit, refusal.raised_by())
}

fn told_out(claim: &Claim<MethodObservable>, key: &MethodObservableKey) -> Option<String> {
    match claim.body().value.under(key).unwrap() {
        MethodResult::OutOfDomain { reason } => Some(reason.clone()),
        MethodResult::InDomain { .. } => None,
    }
}

#[test]
fn the_table_and_the_types_know_the_same_methods() {
    let table = load(TABLE).unwrap();
    assert!(hydrate::<TestMethodTable>(Milestone::M0, TABLE.as_bytes()).is_err());
    let methods = handed(&table).unwrap();
    assert_eq!(methods.iter().count(), table.methods.len());
    for ((known, standard), row) in TEST_METHODS
        .iter()
        .zip(
            // By their words, as the table has them.
            [
                MethodStandard::AstmD4737ProcA,
                MethodStandard::AstmD5191,
                MethodStandard::AstmD613,
                MethodStandard::AstmD6890,
            ],
        )
        .zip(&table.methods)
    {
        let begins = format!("{}-", standard.designation());
        let said = [standard.as_str(), &begins, standard.reports().as_str()];
        assert_eq!(known[..3], said);
        let method = methods.get(&key(standard, &row.edition)).unwrap();
        assert_eq!((method.row(), method.limits()), (row.digest, &row.limits));
        let (edition, digest) = (&row.edition, row.digest);
        println!("case {{\"row\": \"{edition}\", \"digest\": \"{digest}\"}}");
    }
    println!(
        "case {{\"registry\": \"test_methods\", \"digest\": \"{}\"}}",
        table.digest
    );
    assert_eq!(MethodStandard::ALL.len(), TEST_METHODS.len());
}

#[test]
fn a_row_without_its_edition_its_domain_or_its_limits_does_not_load() {
    let rule = |text: &str| match load(text).unwrap_err().kind.clone() {
        ErrorKind::Invariant { rule } => rule,
        ErrorKind::MissingField => "missing",
        other => panic!("{other:?}"),
    };
    let line = |begins: &str| {
        let found = TABLE.lines().find(|line| line.starts_with(begins));
        found.unwrap_or_else(|| panic!("no line {begins:?}"))
    };
    let without = |begins: &str| TABLE.replacen(line(begins), "", 1);
    for field in [
        "edition", "domain", "limits", "standard", "quantity", "unit", "rights", "source", "needs",
        "excludes",
    ] {
        assert_eq!(rule(&without(&format!("{field} = "))), "missing", "{field}");
    }
    assert!(load(&without("precision_ref = ")).is_ok());
    for (from, to, wanted) in [
        ("\"D613-fixture\"", "\"D6137-26\"", "test_methods/edition"),
        ("\"D613-fixture\"", "\"2026\"", "test_methods/edition"),
        ("\"ASTM D613\"", "\"ASTM D975\"", "test_methods/standard"),
        ("\"ASTM D613\"", "\"ASTM D6890\"", "test_methods/standard"),
        ("unit = \"kPa\"", "unit = \"psi\"", "test_methods/standard"),
        ("\"0 to 100\"", "\"100 to 0\"", "test_methods/limits"),
        ("\"0 to 100\"", "\"to\"", "test_methods/limits"),
        ("\"0 to 100\"", "\"0 to NaN\"", "test_methods/limits"),
        ("\"0 to 100\"", "\"0 to inf\"", "test_methods/limits"),
        ("\"0 to 100\"", "\"0-100\"", "test_methods/limits"),
        (
            "{ cetane_number = \"0 to 100\" }",
            "{}",
            "test_methods/limits",
        ),
    ] {
        assert!(TABLE.contains(from), "{from}");
        assert_eq!(rule(&TABLE.replacen(from, to, 1)), wanted, "{from} -> {to}");
    }
    // A table without one of the four, and one with the same edition twice.
    let rows: Vec<&str> = TABLE.split("[[method]]").collect();
    for gone in 1..rows.len() {
        let mut rows = rows.clone();
        rows.remove(gone);
        assert_eq!(rule(&rows.join("[[method]]")), "test_methods/edition");
    }
    assert_eq!(
        rule(&format!("{TABLE}[[method]]{}", rows[1])),
        "test_methods/edition"
    );
}

#[test]
fn a_second_edition_is_a_second_row_and_every_word_of_a_row_counts() {
    let table = load(TABLE).unwrap();
    let rows: Vec<&str> = TABLE.split("[[method]]").collect();
    let older = rows[1].replace("D4737-fixture", "D4737-10");
    let both = load(&format!("{TABLE}[[method]]{older}")).unwrap();
    assert_eq!(both.methods.len(), 5);
    assert!(
        handed(&both)
            .unwrap()
            .get(&key(MethodStandard::AstmD4737ProcA, "D4737-10"))
            .is_ok()
    );

    // The order of the rows says nothing.
    let turned = format!(
        "{}[[method]]{}\n[[method]]{}[[method]]{}[[method]]{}",
        rows[0], rows[4], rows[2], rows[1], rows[3]
    );
    assert_eq!(load(&turned).unwrap(), table);

    for (from, to) in [
        ("to 382", "to 381"),
        ("[\"air_saturated\"]", "[]"),
        ("read on 2027-01-01", "read on 2027-01-02"),
        ("D5191-22, 16", "D5191-22, 17"),
    ] {
        assert!(TABLE.contains(from), "{from}");
        let other = load(&TABLE.replacen(from, to, 1)).unwrap();
        assert_ne!(other.digest, table.digest, "{from}");
        let moved = other.methods.iter().zip(&table.methods);
        assert_eq!(
            moved.filter(|(a, b)| a.digest != b.digest).count(),
            1,
            "{from}"
        );
    }
}

#[test]
fn a_method_without_a_row_or_a_model_stays_pending() {
    let material = material();
    let sample = sample(&material);
    let lab = Laboratory::new(methods()).with(Box::new(told())).unwrap();
    for (asked, lacks) in [
        (key(MethodStandard::AstmD4737ProcA, "D4737-10"), "row"),
        (key(MethodStandard::AstmD5191, "D5191-20a"), "row"),
        (vapour(), "model"),
    ] {
        let error = lab.predict(&sample, &asked).unwrap_err();
        assert!(matches!(&error, LabError::Pending { asked: named, .. } if *named == asked));
        let said = error.to_string();
        let edition = asked.method().edition().as_str();
        assert!(
            said.contains("test_method_id") && said.contains(lacks) && said.contains(edition),
            "{said}"
        );
        assert_eq!(refused(&error), (506, None, 5, "forl-lab"));
    }
    // No model comes in for a method without a row either.
    let mut model = told();
    model.card.method = key(MethodStandard::AstmD4737ProcA, "D4737-10")
        .method()
        .clone();
    let error = Laboratory::new(methods())
        .with(Box::new(model))
        .err()
        .unwrap();
    assert!(matches!(error, LabError::Pending { .. }));
}

#[test]
fn an_index_never_meets_a_specification_on_the_engine() {
    let claim = says(told(), |_| ()).unwrap();
    let value = &claim.body().value;
    let error = LabError::from(value.under(&engine()).unwrap_err());
    let wanted = (113, Some("method_observable_mismatch"), 3, "forl-lab");
    assert_eq!(refused(&error), wanted);
    let fix = error.refusal().unwrap();
    assert!(
        matches!(fix.fix(), FixKind::NarrowClaim { .. }),
        "{:?}",
        fix.fix()
    );
    let (code, subcase, exit, raiser) = refused(&error);
    println!(
        "case {{\"code\": {code}, \"subcase\": \"{}\", \"exit\": {exit}, \"raised_by\": \"{raiser}\", \"reported\": \"{}\", \"asked\": \"{}\"}}",
        subcase.unwrap(),
        index(),
        engine(),
    );

    // And it does meet one on itself.
    let MethodResult::InDomain {
        value, discrepancy, ..
    } = value.under(&index()).unwrap()
    else {
        panic!("out of the domain")
    };
    assert_eq!(value.value(), 47.3);
    assert_eq!(discrepancy.unwrap().below, C1Float::new(2.0));
}

/// The same statement with another value in it.
fn statement(
    body: &ClaimBody<MethodObservable>,
    value: MethodObservable,
) -> Statement<MethodObservable> {
    Statement {
        subject: body.subject.clone(),
        prop_key: body.prop_key.clone(),
        support: body.support.clone(),
        additivity: body.additivity.clone(),
        value,
        epistemic: body.epistemic,
        validity_box: "lab-card-told".into(),
        rights: body.rights.clone(),
        authority: body.authority.clone(),
        time: body.time.clone(),
        supersedes: None,
    }
}

#[test]
fn a_prediction_is_a_forecast_by_a_model_and_names_its_card_and_row() {
    let claim = says(told(), |_| ()).unwrap();
    let body = claim.body();
    assert_eq!((body.kind, body.record), (ClaimKind::Forecast, None));
    assert!(
        body.evidence
            .members()
            .contains(&EvidenceClass::ModelledUncalibrated)
    );
    assert!(!claim.gate_eligible_for_site_claim());
    assert_eq!(body.scope.validity_box, "lab-card-told");
    let card = LabModelCardId::parse("lab-card-told").unwrap();
    assert_eq!(*body.value.status(), MeasurementStatus::Estimated { card });
    let row = methods().get(&index()).unwrap().row();
    assert_eq!(
        (body.value.protocol(), body.value.sample().as_str()),
        (row, "TK-104.S1")
    );

    // The same number, said to be a laboratory's measurement, is no forecast of a model.
    let lab = LabId::parse("LAB-1").unwrap();
    let measured = MeasurementStatus::Measured { lab };
    let of = MethodObservable::new(
        index(),
        body.value.sample().clone(),
        measured,
        body.value.conditioning().clone(),
        row,
        body.value.under(&index()).unwrap().clone(),
    );
    let says = statement(body, of);
    let origin = ClaimOrigin::ModelKernel {
        inputs: Vec::new(),
        subject: body.subject_world.clone(),
        lanes: body.lanes,
        kind: ClaimKind::Forecast,
        pilot_tenant: None,
    };
    let error = Claim::from_origin(origin, says, None, &Nobody).unwrap_err();
    assert_eq!(error.refusal().unwrap().code().value(), 208);
}

#[test]
fn a_sample_that_the_method_is_not_for_gets_a_reason_and_no_number() {
    for additive in [Additive::Biodiesel, Additive::CetaneImprover] {
        let claim = says(told(), |sample| {
            sample.conditioning.holds.insert(additive);
        });
        let reason = told_out(&claim.unwrap(), &index()).unwrap();
        assert!(reason.contains(additive.as_str()), "{reason}");
        // The vapour pressure does not mind either of them.
        let claim = says(vapour_told(), |sample| {
            sample.conditioning.holds.insert(additive);
        });
        assert_eq!(told_out(&claim.unwrap(), &vapour()), None);
    }
    let claim = says(vapour_told(), |sample| {
        sample.conditioning.air_saturated = false
    });
    assert!(
        told_out(&claim.unwrap(), &vapour())
            .unwrap()
            .contains("air")
    );
    let claim = says(told(), |sample| sample.conditioning.air_saturated = false);
    assert_eq!(told_out(&claim.unwrap(), &index()), None);
}

#[test]
fn nothing_beyond_a_limit_is_moved_inside() {
    // (what the model reads at 90 %, what comes out)
    for (at, out) in [
        (310.0, false),
        (382.0, false),
        (382.1, true),
        (399.0, true),
        (900.0, true),
    ] {
        let mut model = told();
        model.reads.insert("recovered_90_c", at);
        let claim = says(model, |_| ()).unwrap();
        let reason = told_out(&claim, &index());
        assert_eq!(reason.is_some(), out, "{at}");
        assert!(reason.is_none_or(|reason| reason.contains(&at.to_string())));
    }
    // The total pressure has the limit, and the dry equivalent has none.
    for (total, dry, out) in [
        (7.0, 3.0, false),
        (6.9, 2.9, true),
        (130.0, 121.7, false),
        (130.1, 121.8, true),
    ] {
        let mut model = vapour_told();
        model.says.value = dry;
        model.says.on_the_way.insert("total_kpa", total);
        let claim = says(model, |_| ()).unwrap();
        assert_eq!(told_out(&claim, &vapour()).is_some(), out, "{total}");
    }
    // A limit on the number itself.
    let methods = methods();
    let engine = methods.get(&engine()).unwrap();
    let beyond = |value| engine.beyond(&[("cetane_number", value)].into()).is_some();
    assert_eq!(
        [-0.1, 0.0, 100.0, 100.1, f64::NAN].map(beyond),
        [true, false, false, true, true]
    );
}

#[test]
fn a_model_says_where_its_sample_lies_on_every_limit() {
    let mut model = vapour_told();
    model.says.on_the_way.remove("total_kpa");
    let error = says(model, |_| ()).unwrap_err();
    assert!(error.to_string().contains("total_kpa"), "{error}");
    assert!(error.refusal().is_err(), "a fault of the model has no code");

    // It reads what its card names, no more and no less.
    let (mut less, mut more) = (told(), told());
    less.reads.remove("density");
    more.reads.insert("sulfur", 1.0);
    for model in [less, more] {
        assert!(matches!(says(model, |_| ()), Err(LabError::Model { .. })));
    }
}

#[test]
fn outside_its_card_a_model_says_nothing() {
    let mut model = told();
    model.reads.insert("density", 920.0);
    let error = says(model, |_| ()).unwrap_err();
    assert!(error.to_string().contains("lab-card-told"), "{error}");
    assert_eq!(refused(&error), (106, None, 3, "forl-qty"));
    for value in [f64::NAN, f64::INFINITY] {
        let mut model = told();
        model.says.value = value;
        assert!(matches!(says(model, |_| ()), Err(LabError::Claim(_))));
    }
}

#[test]
fn a_model_comes_in_once_and_with_a_range_for_each_input() {
    let twice = Laboratory::new(methods()).with(Box::new(told()));
    let twice = twice.unwrap().with(Box::new(told())).err().unwrap();
    assert!(twice.to_string().contains("another model"), "{twice}");
    for inputs in [&[][..], &["density", "sulfur"]] {
        let mut model = told();
        model.card.inputs = inputs;
        let error = Laboratory::new(methods())
            .with(Box::new(model))
            .err()
            .unwrap();
        assert!(error.to_string().contains("range"), "{error}");
    }
}

#[test]
fn a_row_says_only_what_a_sample_can_say_of_itself() {
    let limits = BTreeMap::from([("cetane_number".to_owned(), (0.0, 100.0))]);
    let row = |standard, edition, quantity| MethodRow {
        standard,
        edition,
        quantity,
        needs: &[],
        excludes: &[],
        limits: &limits,
        digest: Digest32::of("test.row", b"one"),
    };
    let honest = row("ASTM D613", "D613-fixture", "cetane_number");
    assert!(Method::read(&honest).is_ok());
    for wrong in [
        row("ASTM D975", "D975-26", "cetane_number"),
        row("ASTM D613", "D4737-fixture", "cetane_number"),
        row("ASTM D613", "D613-fixture", "cetane_index"),
        row("ASTM D613", "D613-fixture", "octane"),
        MethodRow {
            needs: &["ice".to_owned()],
            ..honest
        },
        MethodRow {
            excludes: &["lead".to_owned()],
            ..honest
        },
    ] {
        assert!(
            matches!(Method::read(&wrong), Err(LabError::Row { .. })),
            "{wrong:?}"
        );
    }
    assert!(matches!(
        Methods::read([honest, honest]),
        Err(LabError::Row { .. })
    ));
}

/// Holds every laboratory's sheet.
struct Sheets;

impl Vouch for Sheets {
    fn has_record(&self, _: Digest32, _: &str) -> bool {
        true
    }

    fn issued(&self, _: ClaimId) -> bool {
        false
    }
}

#[test]
fn a_measurement_is_no_prediction() {
    let claim = says(told(), |_| ()).unwrap();
    let body = claim.body();
    let lab = LabId::parse("LAB-1").unwrap();
    let value = MethodObservable::new(
        index(),
        body.value.sample().clone(),
        MeasurementStatus::Measured { lab },
        body.value.conditioning().clone(),
        body.value.protocol(),
        body.value.under(&index()).unwrap().clone(),
    );
    let origin = ClaimOrigin::InstrumentOrLabQa {
        record: Digest32::of("test.sheet", b"one"),
        lane: EvidenceLane::SyntheticTruth,
        subject: body.subject_world.clone(),
        observation_class: Some(EventObservationClass::InferredFromAggregates),
        pilot_tenant: None,
    };
    let measured = Claim::from_origin(origin, statement(body, value), None, &Sheets).unwrap();
    let mut book = SealBook::default();
    let error = book.seal(&measured, SimTimeNs(100)).unwrap_err();
    assert_eq!((error, book.head()), (LabError::Measured, None));
}

#[test]
fn a_prediction_counts_only_if_it_was_sealed_before_its_result() {
    let claim = says(told(), |_| ()).unwrap();
    let mut book = SealBook::default();
    let sealed = book.seal(&claim, SimTimeNs(100)).unwrap();
    let held = |measured: &MethodObservable, there| {
        let sides = book.against(&sealed, measured, SimTimeNs(there));
        sides.map(|(said, came)| (said.clone(), came.clone()))
    };
    let result = |key, sample: &str| {
        let lab = LabId::parse("LAB-1").unwrap();
        MethodObservable::new(
            key,
            SampleId::parse(sample).unwrap(),
            MeasurementStatus::Measured { lab },
            SampleConditioning::default(),
            Digest32::of("test.row", b"one"),
            MethodResult::InDomain {
                value: C1Float::new(46.1),
                repeatability: None,
                reproducibility: None,
                discrepancy: None,
            },
        )
    };
    let measured = result(index(), "TK-104.S1");
    let number = |of: &MethodResult| match of {
        MethodResult::InDomain { value, .. } => value.value(),
        MethodResult::OutOfDomain { reason } => panic!("{reason}"),
    };
    let (said, came) = held(&measured, 101).unwrap();
    assert_eq!((number(&said), number(&came)), (47.3, 46.1));
    let late = (510, Some("prediction_receipt_late"), 3, "forl-lab");
    for there in [100, 99] {
        let error = held(&measured, there).unwrap_err();
        assert_eq!(refused(&error), late);
    }
    // Of another method, or of another sample, for which nothing was sealed.
    let engine = result(engine(), "TK-104.S1");
    let other = held(&engine, 101).unwrap_err();
    assert_eq!(refused(&other).0, 113);
    let other = result(index(), "TK-104.S2");
    let other = held(&other, 101).unwrap_err();
    assert!(other.to_string().contains("TK-104.S2"), "{other}");
    assert_eq!(refused(&other), late);

    // The seal binds the prediction and the moment.
    let seal = |claim, at| SealBook::default().seal(claim, SimTimeNs(at)).unwrap();
    let (again, later) = (seal(&claim, 100), seal(&claim, 101));
    let mut model = told();
    model.says.value = 47.4;
    let changed = says(model, |_| ()).unwrap();
    let changed = seal(&changed, 100);
    assert_eq!(again.digest(), sealed.digest());
    assert!(later.digest() != sealed.digest() && changed.digest() != sealed.digest());
}
