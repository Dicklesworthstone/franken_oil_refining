//! BD-123.2: every move of oil stands in the ledger once, with exactly one event for the accounts, and a custody transfer has its ten numbers (plan sections
//! 20.5 and 44.7). The oil, the cards and the tables here are made up.

/// The farm, its papers and its random days.
#[allow(dead_code, reason = "the tests of forl-ledger use another part of it")]
#[path = "support/moves.rs"]
mod moves;
mod support;
/// The cards and the made-up tables of the volume tests.
#[allow(
    dead_code,
    reason = "the volume tests of forl-qty use the rest of this module"
)]
#[path = "../../forl-qty/tests/support/mod.rs"]
mod volumes;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::ColumnSplit;
use forl_claim::{Claim, ClaimError, ClaimId, ClaimKind, ClaimPayload, EdgeKind};
use forl_qty::{
    Amount, BasisVolumeAmount, CustodyStatus, MassMedium, MeasureUnitId, NonCustodyReason,
    ObservedTemp, QtyError, Quantity, Rational, StdTemp, TableScope, VolumeStage,
};
use forl_stream::{
    ComponentIx, ElementInventory, ExactApportioner, RecipientWeight, SplitError, StreamInventory,
};
use forl_tankage::*;
use forl_types::Refusal;
use moves::*;
use support::{Fixture, tank};
use volumes::{Site, over};

// ---------------------------------------------------------------------------------------------- the ten numbers of a cargo

/// The claim's value.
fn said<T: ClaimPayload>(claim: &Claim<T>) -> &T {
    &claim.body().value
}

fn barrels(claim: &Claim<BasisVolumeAmount>) -> f64 {
    said(claim).amount.value() as f64 / BBL as f64
}

fn float(fraction: &Rational) -> f64 {
    fraction.num() as f64 / fraction.den().get() as f64
}

fn refused(result: Result<CustodyMeasurement, MeasurementError>) -> u16 {
    let Err(MeasurementError::Quantity(error)) = result else {
        panic!("{result:?}");
    };
    Refusal::try_from(&error).unwrap().code().value()
}

#[test]
fn mpms_worked_example() {
    let m = inside(&cargo());
    assert_eq!(barrels(m.gov()), 99_800.0);
    // How much the oil swells for a degree, and what that makes of 20 of them (section 20.5).
    let alpha: f64 = 4.721e-4;
    let by_hand = (-alpha * 20.0 * (1.0 + 0.8 * alpha * 20.0)).exp();
    let ctl = float(said(m.ctpl()));
    assert!((ctl - by_hand).abs() < 2e-7, "{ctl} {by_hand}");
    assert_eq!((ctl * 1e5).round(), 99_053.0);
    assert_eq!(barrels(m.gsv()).round(), 98_855.0);
    assert_eq!(barrels(m.nsv()).round(), 98_361.0);
    // 13,292.397 t in vacuum, worked out apart from this crate, and 1.2 kg/m³ of air carry 16.8 t of them.
    let in_air = said(m.mass_in_air()).value();
    assert!((in_air - 13_275_622.794_539).abs() < 1e-3, "{in_air}");
    let in_vacuum = in_air * (1.0 - 1.2 / 8_000.0) / (1.0 - 1.2 / 850.0);
    assert_eq!((in_vacuum / 1_000.0).round(), 13_292.0);
    let reason = NonCustodyReason::LicensedTableMissing;
    assert_eq!(m.grade(), &CustodyStatus::NonCustody { reason });
    assert_eq!(m.refusal(), None);
    println!(
        "case {{\"gsv_bbl\": {}, \"nsv_bbl\": {}, \"ctl\": {ctl}, \"mass_in_vacuum_t\": {}}}",
        barrels(m.gsv()),
        barrels(m.nsv()),
        in_vacuum / 1_000.0
    );

    // W-QTY-2: 90 °F, a table that says 0.9850, and 0.30 % of sediment and water.
    let site = Site::new("90\t850\t0\t0.9850\n");
    let warm = gauged(100_000, 90.0, 200, over(3, 1_000));
    let m = measured(&warm, &FOR_A_TICKET, Some(site.licensed()), sheet()).unwrap();
    let volumes = [m.gov(), m.gsv(), m.nsv()].map(barrels);
    assert_eq!(volumes, [99_800.0, 98_303.0, 98_008.09]);
}

#[test]
fn ctl_invariants() {
    let factor = |fahrenheit| {
        let m = inside(&gauged(100_000, fahrenheit, 200, over(5, 1_000)));
        *said(m.ctpl())
    };
    assert_eq!(factor(60.0), Rational::from_int(1));
    let course: Vec<f64> = (0..=60)
        .map(|n| float(&factor(5.0 * f64::from(n))))
        .collect();
    assert!(
        course.windows(2).all(|pair| pair[1] < pair[0]),
        "{course:?}"
    );
}

/// All ten are there, each says whether it was read or worked out, and the record they were read from has to be known.
#[test]
fn custody_measurement_fields() {
    let m = inside(&gauged(100_000, 90.0, 200, over(3, 1_000)));
    assert_eq!(barrels(m.tov()), 100_000.0);
    assert_eq!(*said(m.free_water()), 200 * BBL);
    assert_eq!(
        said(m.tov()).amount.value() - said(m.free_water()),
        said(m.gov()).amount.value()
    );
    assert_eq!(*said(m.ctsh()), Rational::from_int(1));
    assert_eq!(*said(m.csw()), over(997, 1_000));
    assert_eq!(said(m.density_60()).value(), 850.0);
    let product = float(said(m.ctpl())) * barrels(m.gov());
    assert!((barrels(m.gsv()) - product).abs() < 0.01);
    let stages = [m.tov(), m.gov(), m.gsv(), m.nsv()].map(|claim| said(claim).basis.stage.name());
    assert_eq!(BTreeSet::from(stages).len(), 4, "{stages:?}");

    let kinds = [m.tov(), m.gov(), m.gsv(), m.nsv()].map(|claim| claim.body().kind);
    assert_eq!(kinds, [ClaimKind::Observation; 4]);
    let from_the_sheet = |record: &Option<Digest32>| *record == Some(sheet());
    let read = [
        from_the_sheet(&m.tov().body().record),
        from_the_sheet(&m.free_water().body().record),
        from_the_sheet(&m.density_60().body().record),
        from_the_sheet(&m.ctsh().body().record),
        from_the_sheet(&m.csw().body().record),
    ];
    assert_eq!(read, [true; 5]);
    // The others name no record. They name the numbers that they were worked out from.
    let from = |record: Option<Digest32>, inputs: &[(EdgeKind, ClaimId)]| {
        assert_eq!(record, None);
        let numeric = |(edge, _): &(EdgeKind, ClaimId)| *edge == EdgeKind::NumericDependency;
        assert!(inputs.iter().all(numeric), "{inputs:?}");
        inputs.iter().map(|(_, id)| *id).collect::<BTreeSet<_>>()
    };
    let [tov, water, gov, shell, factor, csw, gsv, nsv, density, _] = m.ids().map(ClaimId);
    let (gov_, factor_, mass) = (m.gov().body(), m.ctpl().body(), m.mass_in_air().body());
    let (gsv_, nsv_) = (m.gsv().body(), m.nsv().body());
    for (found, wanted) in [
        (from(gov_.record, &gov_.inputs), vec![tov, water]),
        (from(factor_.record, &factor_.inputs), vec![tov, density]),
        (from(gsv_.record, &gsv_.inputs), vec![gov, shell, factor]),
        (from(nsv_.record, &nsv_.inputs), vec![gsv, csw]),
        (from(mass.record, &mass.inputs), vec![nsv, density]),
    ] {
        assert_eq!(found, BTreeSet::from_iter(wanted));
    }
    assert_eq!(BTreeSet::from(m.ids()).len(), 10);
    // A claim of a made-up world never counts for a site.
    assert!(!m.nsv().gate_eligible_for_site_claim());

    let forged = Digest32::of("bd-123-2-fixture", b"another sheet");
    let forged = measured(&cargo(), &INSIDE, None, forged);
    assert!(
        matches!(
            forged,
            Err(MeasurementError::Claim(ClaimError::NotVouchedFor { .. }))
        ),
        "{forged:?}"
    );
}

/// Each of the ten numbers changes what the ledger binds, and so does nothing else.
#[test]
fn another_reading_is_another_measurement() {
    let first = inside(&cargo()).ids();
    assert_eq!(first, inside(&cargo()).ids());
    let mut more_water = cargo();
    more_water.free_water = Amount::new(201 * BBL);
    let mut dirtier = cargo();
    dirtier.sediment_and_water = over(6, 1_000);
    let mut larger = cargo();
    larger.shell = over(1_001, 1_000);
    let gross = [&cargo(), &larger].map(|gauged| barrels(inside(gauged).gsv()));
    assert!((gross[1] / gross[0] - 1.001).abs() < 1e-6, "{gross:?}");
    // In the plan's order: TOV, FW, GOV, CTSh, CTPL, CSW, GSV, NSV, density, mass.
    for (gauged, moved) in [
        (more_water, vec![1, 2, 6, 7, 9]),
        (dirtier, vec![5, 7, 9]),
        (larger, vec![3, 6, 7, 9]),
    ] {
        let other = inside(&gauged).ids();
        let differs: Vec<_> = (0..10).filter(|n| first[*n] != other[*n]).collect();
        assert_eq!(differs, moved);
    }
}

#[test]
fn custody_grade_refusal() {
    let m = measured(&cargo(), &FOR_A_TICKET, None, sheet()).unwrap();
    let refusal = m.refusal().expect("a ticket was asked for");
    assert_eq!((refusal.code().value(), refusal.exit().value()), (209, 3));
    assert!(matches!(m.grade(), CustodyStatus::NonCustody { .. }));
    // The volume comes all the same, and it is the open equation's.
    assert_eq!(barrels(m.gsv()).round(), 98_855.0);
    println!(
        "case {{\"code\": 209, \"exit\": {}, \"key\": {:?}, \"nsv_bbl\": {}}}",
        refusal.exit().value(),
        refusal.key(),
        barrels(m.nsv())
    );
}

#[test]
fn user_table_licensed_grade() {
    let site = Site::new("80\t850\t0\t0.9850\n");
    let m = measured(&cargo(), &FOR_A_TICKET, Some(site.licensed()), sheet()).unwrap();
    let CustodyStatus::CustodyGrade { hook, table, scope } = m.grade() else {
        panic!("{:?}", m.grade());
    };
    assert_eq!(hook, &site.receipt.hook);
    assert_eq!(*table, Digest32::of_content(&site.table));
    assert_eq!(*scope, TableScope::Fixture);
    assert_eq!(m.refusal(), None);
    // What the table says carries the table's licence, and what was read does not.
    let licences = |claim: &Claim<BasisVolumeAmount>| claim.body().rights.licences.len();
    assert_eq!([m.gov(), m.gsv(), m.nsv()].map(licences), [0, 1, 1]);
    assert_eq!(m.mass_in_air().body().rights.licences.len(), 1);
}

#[test]
fn custody_grade_digest_mismatch() {
    let mut site = Site::new("80\t850\t0\t0.9850\n");
    let digit = site.table.len() - 2;
    site.table[digit] = b'1';
    let m = measured(&cargo(), &FOR_A_TICKET, Some(site.licensed()), sheet()).unwrap();
    let reason = NonCustodyReason::OtherBytes;
    assert_eq!(m.grade(), &CustodyStatus::NonCustody { reason });
    assert_eq!(m.refusal().unwrap().code().value(), 209);
    assert_eq!(barrels(m.gsv()).round(), 98_855.0);
}

#[test]
fn stage_skip_refused() {
    let t_obs = ObservedTemp::from_fahrenheit(80.0).unwrap();
    let std = StdTemp::Std60F;
    for stage in [
        VolumeStage::Gov { t_obs },
        VolumeStage::Gsv { std },
        VolumeStage::Nsv { std },
    ] {
        let mut skipped = cargo();
        skipped.tov.basis.stage = stage;
        assert_eq!(refused(measured(&skipped, &INSIDE, None, sheet())), 105);
    }
    // A mass that was weighed in air is not weighed again, and no vacuum passes for air.
    let kilogram = MeasureUnitId::parse("kg").unwrap();
    let air = MassMedium::InAir {
        rho_air_kg_m3: 1.2,
        rho_weights_kg_m3: 8_000.0,
    };
    let liquid = cargo().density_60;
    for (medium, into) in [(air, air), (MassMedium::Vacuum, MassMedium::Vacuum)] {
        let mass = Quantity::new(1_000.0, kilogram.clone(), medium).unwrap();
        let twice = mass.in_air(into, &liquid);
        assert!(
            matches!(twice, Err(QtyError::BasisMismatch { .. })),
            "{twice:?}"
        );
    }
    let mass = Quantity::new(1_000.0, kilogram, MassMedium::Vacuum).unwrap();
    let back = mass.in_air(air, &liquid).unwrap().in_vacuum(&liquid);
    assert!((back.unwrap().value() - 1_000.0).abs() < 1e-9);
}

// ------------------------------------------------------------------------------------------------------------- the ledger

fn add(sum: &mut ElementInventory, oil: &ElementInventory, sign: i128) {
    for (sum, more) in sum.atoms_nmol.iter_mut().zip(oil.atoms_nmol) {
        *sum += sign * more;
    }
    sum.ash_ug += sign * oil.ash_ug;
}

fn elements(f: &Fixture, oil: &StreamInventory) -> ElementInventory {
    oil.elements(&f.layout).unwrap()
}

/// Two dozen random runs of two hundred moves. Each tank's closing stock has to follow from its opening one and the ledger alone, atom by atom.
#[test]
fn one_event_per_movement() {
    let f = Fixture::new();
    let (mut accepted, mut turned_down) = (0, 0);
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for run in 0..24 {
        let mut random = Random(run);
        let (mut farm, mut ledger) = (farm(&f), ledger());
        let opening = farm.clone();
        let mut known = Vec::new();
        for hour in 1..=200 {
            let before = (farm.digest(), ledger.clone());
            let moved = one_move(&f, &mut random, (&mut farm, &mut ledger), hour);
            if moved.is_empty() {
                assert_eq!((farm.digest(), &ledger), (before.0, &before.1));
                turned_down += 1;
            }
            accepted += moved.len();
            known.extend(moved);
        }
        let written: Vec<Known> = ledger.entries().iter().map(written).collect();
        assert_eq!(written, known, "run {run}");
        for (_, kind) in &known {
            *kinds.entry(format!("{kind:?}")).or_default() += 1;
        }
        closes(&f, &ledger, &opening, &farm);
        let records: Vec<_> = ledger.entries().iter().map(Entry::record).collect();
        assert_eq!(chain(records.iter().map(Vec::as_slice)), ledger.head());
    }
    assert!(
        accepted > 2_000 && turned_down > 400,
        "{accepted} {turned_down}"
    );
    assert!(
        kinds.len() == 5 && kinds.values().all(|n| *n > 40),
        "{kinds:?}"
    );
    println!("case {{\"moves\": {accepted}, \"refused\": {turned_down}, \"kinds\": {kinds:?}}}");
}

/// Number and arm of an entry. Its event tells of this movement and of no other values.
fn written(entry: &Entry) -> Known {
    let movement = entry.movement();
    let id = movement.id.as_str().to_owned();
    assert_eq!(entry.event().movement(), &movement.id);
    let kind = match entry.event() {
        LedgerMovementEvent::Custody(event) => {
            assert!(movement.from.is_border() || movement.to.is_border());
            assert_eq!(event.custody.approval.act.as_str(), CUSTODY_ACT);
            None
        }
        LedgerMovementEvent::Internal(event) => {
            assert!(!movement.from.is_border() && !movement.to.is_border());
            assert_eq!((&event.from, &event.to), (&movement.from, &movement.to));
            assert_eq!(event.amount, movement.amount);
            assert_eq!(event.mass_fg, movement.mass_fg);
            Some(event.kind)
        }
    };
    (id, kind)
}

fn closes(f: &Fixture, ledger: &MovementLedger, opening: &TankFarm<'_>, closing: &TankFarm<'_>) {
    for (id, tank) in closing.tanks() {
        let first = opening.tank(id).unwrap();
        let mut sum = elements(f, first.inventory());
        let mut mass = first.mass_fg() as i128;
        for entry in ledger.entries() {
            let movement = entry.movement();
            let oil = elements(f, movement.amount.inventory());
            let node = NodeRef::Tank(id.clone());
            for (end, sign) in [(&movement.from, -1), (&movement.to, 1)] {
                if *end == node {
                    add(&mut sum, &oil, sign);
                    mass += sign * movement.mass_fg as i128;
                }
            }
        }
        let now = elements(f, tank.inventory());
        assert_eq!(sum.atoms_nmol, now.atoms_nmol, "{id:?}");
        assert_eq!(sum.ash_ug, now.ash_ug, "{id:?}");
        assert_eq!(mass, tank.mass_fg() as i128, "{id:?}");
    }
}

fn batch(ledger: &MovementLedger) -> (Vec<Movement>, Vec<LedgerMovementEvent>) {
    let both = |entry: &Entry| (entry.movement().clone(), entry.event().clone());
    ledger.entries().iter().map(both).unzip()
}

fn moved(id: &str) -> MovementId {
    MovementId::parse(id).unwrap()
}

#[test]
fn ledger_event_bijection_by_movement_id() {
    use InternalMoveKind::{BlendDraw, TankToTank, UnitCharge, UnitRundown};
    let f = Fixture::new();
    let (farm, ledger) = day(&f);
    let written: Vec<Known> = ledger.entries().iter().map(written).collect();
    let expected = [
        ("m/1", None),
        ("m/2", Some(UnitCharge)),
        ("m/3", Some(UnitRundown)),
        ("m/4", Some(TankToTank)),
        ("m/5", Some(BlendDraw)),
        ("m/6", Some(BlendDraw)),
        ("m/7", None),
    ];
    assert_eq!(written, expected.map(|(id, kind)| (id.to_owned(), kind)));
    closes(&f, &ledger, &self::farm(&f), &farm);
    let (movements, mut events) = batch(&ledger);
    let ids = |list: &[LedgerMovementEvent]| -> BTreeSet<_> {
        list.iter().map(|event| event.movement().clone()).collect()
    };
    let moves: BTreeSet<_> = movements.iter().map(|one| one.id.clone()).collect();
    assert_eq!((moves.len(), ids(&events)), (7, moves));
    // The events may come in any order. They are paired by number, and the ledger is the same.
    events.reverse();
    let mut again = self::ledger();
    again.append(movements, events).unwrap();
    assert_eq!(again, ledger);
    assert_eq!(ledger.get(&moved("m/4")), Some(&ledger.entries()[3]));
    assert_eq!(ledger.get(&moved("m/8")), None);
    let tickets = ledger
        .entries()
        .iter()
        .filter(|entry| matches!(entry.event(), LedgerMovementEvent::Custody(_)))
        .count();
    println!(
        "case {{\"movements\": 7, \"events\": 7, \"custody\": {tickets}, \"acts\": {tickets}}}"
    );
}

/// Two events of one move and none of another have the right count, and the batch is refused before the ledger takes any of it.
#[test]
fn planted_duplicate_id_plus_omitted_id_same_count_rejected() {
    let f = Fixture::new();
    let (_, whole) = day(&f);
    let refuses = |spoil: &dyn Fn(&mut Vec<Movement>, &mut Vec<LedgerMovementEvent>)| {
        let (mut movements, mut events) = batch(&whole);
        spoil(&mut movements, &mut events);
        let count = (movements.len(), events.len());
        let mut ledger = ledger();
        let refusal = ledger.append(movements, events).unwrap_err();
        assert_eq!(ledger, self::ledger());
        (refusal, count)
    };
    let (refusal, count) = refuses(&|_, events| events[1] = events[2].clone());
    assert_eq!(count, (7, 7));
    assert_eq!(refusal, LedgerRefusal::TwoEvents(moved("m/3")));
    assert_eq!(refusal.refusal_code(), Some(902));
    let (refusal, count) = refuses(&|moves, _| moves[1] = moves[2].clone());
    assert_eq!(count, (7, 7));
    assert_eq!(refusal, LedgerRefusal::MovedTwice(moved("m/3")));
    let (refusal, _) = refuses(&|_, events| drop(events.remove(4)));
    assert_eq!(refusal, LedgerRefusal::WithoutEvent(moved("m/5")));
    let (refusal, _) = refuses(&|moves, _| drop(moves.remove(4)));
    assert_eq!(refusal, LedgerRefusal::EventWithoutMovement(moved("m/5")));

    // An event that tells of other oil, of other places, or in the other arm.
    fn inner(event: &mut LedgerMovementEvent) -> &mut InternalMovementEvent {
        match event {
            LedgerMovementEvent::Internal(event) => event,
            LedgerMovementEvent::Custody(_) => panic!("an internal event was asked for"),
        }
    }
    let other = LedgerRefusal::OtherValues(moved("m/3"));
    let (refusal, _) = refuses(&|_, events| inner(&mut events[2]).mass_fg += 1);
    assert_eq!(refusal, other);
    let (refusal, _) = refuses(&|moves, events| {
        inner(&mut events[2]).amount = moves[3].amount.clone();
    });
    assert_eq!(refusal, other);
    let (refusal, _) = refuses(&|_, events| inner(&mut events[2]).from = port("CDU", 2));
    assert_eq!(refusal, other);
    let arm = |id| LedgerRefusal::OtherArm(moved(id));
    let (refusal, _) = refuses(&|_, events| {
        inner(&mut events[2]).kind = InternalMoveKind::UnitCharge;
    });
    assert_eq!(refusal, arm("m/3"));
    let (refusal, _) = refuses(&|_, events| {
        inner(&mut events[2]).kind = InternalMoveKind::BlendDraw;
    });
    assert_eq!(refusal, arm("m/3"));
    // The papers of the cargo for the charge, and the price of the charge for the cargo.
    let (refusal, _) = refuses(&|_, events| {
        let LedgerMovementEvent::Custody(event) = &mut events[0] else {
            panic!("the first move is a cargo")
        };
        event.movement = moved("m/2");
        inner(&mut events[1]).movement = moved("m/1");
    });
    assert_eq!(refusal, arm("m/1"));

    // A lineup that leads elsewhere, and one that nobody knows.
    let (refusal, _) = refuses(&|moves, _| moves[3].lineup = LineupId::parse("blend-2").unwrap());
    assert_eq!(refusal, LedgerRefusal::OtherLineup(moved("m/4")));
    let nowhere = LineupId::parse("nowhere").unwrap();
    let (refusal, _) = refuses(&|moves, _| moves[3].lineup = nowhere.clone());
    assert_eq!(refusal, LedgerRefusal::UnknownLineup(nowhere));

    // What stands in the ledger does not come a second time.
    let mut twice = whole.clone();
    let (moves, events) = batch(&whole);
    let refusal = twice.append(moves, events).unwrap_err();
    assert_eq!(refusal, LedgerRefusal::MovedTwice(moved("m/1")));
    assert_eq!(twice, whole);
}

/// Oil that stays inside has no place for a ticket (the documentation of `InternalMovementEvent` does not compile with one), and papers for it are refused.
#[test]
fn internal_has_no_ticket() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let before = (farm.digest(), ledger.clone());
    let o = order("m/1", "charge", 1);
    let to = port("CDU", 0);
    let papers = custody("1", true);
    let refused = ledger.draw(&mut farm, o, &tank(1), to, &part(1, 1), papers);
    let other = LedgerError::Ledger(LedgerRefusal::OtherArm(moved("m/1")));
    assert_eq!(refused.unwrap_err(), other);
    // Nor does oil cross the border on a price alone.
    let o = order("m/1", "load", 1);
    let price = Account::Internal(price());
    let refused = ledger.draw(&mut farm, o, &tank(3), rack(), &part(1, 1), price);
    assert_eq!(refused.unwrap_err(), other);
    assert_eq!((farm.digest(), ledger), before);
}

#[test]
fn custody_requires_ha() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let before = (farm.digest(), ledger.clone());
    let mut papers = papers("1", true);
    papers.approval.act = HumanActId::parse("HA-SHIFT-HANDOVER").unwrap();
    let act = papers.approval.act.clone();
    let papers = Account::Custody(Box::new(papers));
    let o = order("m/1", "load", 1);
    let refused = ledger.draw(&mut farm, o, &tank(3), rack(), &part(1, 1), papers);
    let refusal = LedgerRefusal::OtherAct(act);
    assert_eq!(refusal.refusal_code(), None);
    assert!(refusal.to_string().contains(CUSTODY_ACT));
    assert_eq!(refused.unwrap_err(), LedgerError::Ledger(refusal));
    assert_eq!((farm.digest(), ledger), before);
}

/// A product and a blend need a certificate to leave, and crude does not.
#[test]
fn a_product_leaves_only_with_its_certificate() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let half = part(1, 1);
    for (from, lineup) in [(3, "load"), (4, "load-4")] {
        let before = (farm.digest(), ledger.clone());
        let mut load = |coa| {
            let o = order(&format!("m/{from}"), lineup, 1);
            ledger.draw(&mut farm, o, &tank(from), rack(), &half, custody("1", coa))
        };
        let refusal = LedgerRefusal::NoCertificate(tank(from));
        assert_eq!(refusal.refusal_code(), None);
        assert_eq!(load(false).unwrap_err(), LedgerError::Ledger(refusal));
        load(true).unwrap();
        assert_ne!((farm.digest(), ledger.clone()), before);
    }
    let o = order("m/1", "crude-out", 1);
    let papers = custody("3", false);
    ledger
        .draw(&mut farm, o, &tank(1), berth(), &half, papers)
        .unwrap();
    assert_eq!(ledger.entries().len(), 3);
}

/// 116 before anything moves: for the two ends, and for the pipe between them.
#[test]
fn a_lineup_keeps_the_classes_apart() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let before = (farm.digest(), ledger.clone());
    let o = order("m/1", "crude-astray", 1);
    let half = part(1, 1).fraction;
    let astray = ledger.transfer(&mut farm, o, [&tank(1), &tank(2)], half, &BY, price());
    let code = |error| match error {
        LedgerError::Farm(MovementError::Tank(error)) => error.refusal_code(),
        other => panic!("{other:?}"),
    };
    assert_eq!(code(astray.unwrap_err()), Some(116));
    // Both ends are clean, and the pipe is not.
    let made = TankContents::plain(oil_of(&f, [50, 30, 1]));
    let made = incoming("run-1", "clean", made);
    let o = order("m/1", "rundown-through-crude", 1);
    let price = Account::Internal(price());
    let through = ledger.fill(&mut farm, o, port("CDU", 1), &tank(2), made, price);
    let Err(LedgerError::Farm(MovementError::Tank(error))) = through else {
        panic!("{through:?}");
    };
    assert_eq!(error.refusal_code(), Some(116));
    // On its way out only the pipe is left to ask.
    let o = order("m/1", "crude-out-through-clean", 1);
    let papers = custody("1", false);
    let out = ledger.draw(&mut farm, o, &tank(1), berth(), &part(1, 1), papers);
    assert_eq!(code(out.unwrap_err()), Some(116));
    assert_eq!((farm.digest(), ledger), before);
}

/// Gives up at one of its calls.
struct GivesUpAt(usize, Cell<usize>);

impl ExactApportioner for GivesUpAt {
    type Receipt = ApportionmentReceipt;
    type Error = ApportionmentError;
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<Self::Receipt>, Self::Error> {
        let call = self.1.get() + 1;
        self.1.set(call);
        if call == self.0 {
            return Err(ApportionmentError::ProductOutOfRange);
        }
        IntegerApportioner.apportion(column, total, recipients)
    }
}

/// The amount in the ledger is the one that the allocator gave, its receipts are bound, and what it refuses comes back unchanged.
#[test]
fn draw_movement_receipt_digest() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let third = part(1, 2).fraction;
    let before = (farm.digest(), ledger.clone());
    let o = || order("m/1", "store", 1);
    let gives_up = GivesUpAt(3, Cell::new(0));
    let by = Divider {
        allocator: &gives_up,
        digest: ApportionmentReceipt::digest_all,
    };
    let refused = ledger.transfer(&mut farm, o(), [&tank(2), &tank(4)], third, &by, price());
    let Err(LedgerError::Farm(MovementError::Split(SplitError::Apportionment(error)))) = refused
    else {
        panic!("{refused:?}");
    };
    assert_eq!(error, ApportionmentError::ProductOutOfRange);
    assert_eq!(ApportionmentError::CODE, 102);
    assert_eq!(ApportionmentError::RAISED_BY, "forl-balance");
    assert_eq!((farm.digest(), ledger.clone()), before);

    let stock = farm.tank(&tank(2)).unwrap().inventory().clone();
    let done = ledger.transfer(&mut farm, o(), [&tank(2), &tank(4)], third, &BY, price());
    let done = done.unwrap();
    let split = stock
        .split(
            &IntegerApportioner,
            &[(0, 2), (1, 1)].map(|(component, weight)| RecipientWeight {
                component: ComponentIx(component),
                weight,
            }),
        )
        .unwrap();
    let movement = ledger.entries()[0].movement();
    assert_eq!(movement.amount.inventory(), &split.children[1].1);
    assert_eq!(movement.amount, done.contents);
    let receipts = ApportionmentReceipt::digest_all(&split.receipts);
    let none = ApportionmentReceipt::digest_all(&[]);
    assert_eq!(movement.allocation, Some([receipts, none]));

    // Each draw of a blend has its own.
    let draws = [("m/2", "blend-2", 2), ("m/3", "blend-4", 4)].map(|(id, lineup, source)| {
        let source = tank(source);
        let fraction = third;
        (order(id, lineup, 2), BlendDraw { source, fraction })
    });
    let blend = ledger.blend(&mut farm, draws.into(), &tank(3), &lenient(), &BY, &price());
    let blend = blend.unwrap();
    for (entry, drawn) in ledger.entries()[1..].iter().zip(&blend.withdrawals) {
        let movement = entry.movement();
        assert_eq!(movement.amount, drawn.contents);
        let receipts = ApportionmentReceipt::digest_all(&drawn.material_receipts);
        assert_eq!(movement.allocation, Some([receipts, none]));
        println!(
            "case {{\"movement\": {:?}, \"receipts\": \"{receipts}\"}}",
            movement.id.as_str()
        );
    }
}

/// Every byte of every record counts, and so do their number and their order.
#[test]
fn hash_chain() {
    let f = Fixture::new();
    let (_, ledger) = day(&f);
    let mut records: Vec<Vec<u8>> = ledger.entries().iter().map(Entry::record).collect();
    let head = |records: &[Vec<u8>]| chain(records.iter().map(Vec::as_slice));
    assert_eq!(head(&records), ledger.head());
    let mut flipped = 0;
    for n in 0..records.len() {
        for byte in 0..records[n].len() {
            records[n][byte] ^= 1;
            assert_ne!(head(&records), ledger.head(), "record {n}, byte {byte}");
            records[n][byte] ^= 1;
            flipped += 1;
        }
    }
    assert_eq!(head(&records), ledger.head());
    records.swap(1, 2);
    assert_ne!(head(&records), ledger.head());
    records.swap(1, 2);
    let last = records.pop().unwrap();
    assert_ne!(head(&records), ledger.head());
    records.last_mut().unwrap().extend(last);
    assert_ne!(head(&records), ledger.head());
    println!(
        "case {{\"flipped\": {flipped}, \"head\": \"{}\"}}",
        ledger.head()
    );
}

/// Two entries that differ in one fact have two records.
#[test]
fn a_record_binds_every_fact() {
    let f = Fixture::new();
    let (_, ledger) = day(&f);
    let (movements, events) = batch(&ledger);
    let same = |n: usize| matched(vec![movements[n].clone()], vec![events[n].clone()]).unwrap();
    let mut seen = BTreeSet::from([0, 3].map(|n| same(n)[0].record()));
    let mut another = |n: usize, spoil: &dyn Fn(&mut Movement, &mut LedgerMovementEvent)| {
        let (mut movement, mut event) = (movements[n].clone(), events[n].clone());
        spoil(&mut movement, &mut event);
        let entry = matched(vec![movement], vec![event]).unwrap();
        assert!(
            seen.insert(entry[0].record()),
            "nothing tells the two apart"
        );
    };
    another(3, &|m, _| m.at = SimTimeNs(9));
    another(3, &|m, _| m.lineup = LineupId::parse("blend-2").unwrap());
    another(3, &|m, _| m.executed_by = Executor::FieldCrew);
    another(3, &|m, _| m.executed_by = Executor::ReferenceCast);
    another(3, &|m, _| m.stamp = stamp(1, 4));
    another(3, &|m, _| m.allocation = None);
    another(3, &|m, _| m.allocation = m.allocation.map(|[a, b]| [b, a]));
    fn inner(event: &mut LedgerMovementEvent) -> &mut InternalMovementEvent {
        match event {
            LedgerMovementEvent::Internal(event) => event,
            LedgerMovementEvent::Custody(_) => panic!("an internal event was asked for"),
        }
    }
    another(3, &|_, e| inner(e).kind = InternalMoveKind::BlendDraw);
    another(3, &|_, e| {
        inner(e).valuation = ValuationPolicyRef::parse("transfer-price").unwrap();
    });
    another(3, &|m, e| {
        m.mass_fg += 1;
        inner(e).mass_fg += 1;
    });
    another(3, &|m, e| {
        m.amount = movements[4].amount.clone();
        inner(e).amount = m.amount.clone();
    });
    another(3, &|m, e| {
        m.to = at(3);
        inner(e).to = at(3);
    });
    another(3, &|m, e| {
        m.id = moved("m/9");
        inner(e).movement = moved("m/9");
    });
    another(0, &|m, _| m.from = berth());
    another(0, &|m, _| m.from = NodeRef::Berth(named("line-1")));
    another(0, &|m, _| m.from = NodeRef::Rack(named("line-1")));
    fn papers(event: &mut LedgerMovementEvent) -> &mut Custody {
        match event {
            LedgerMovementEvent::Custody(event) => &mut event.custody,
            LedgerMovementEvent::Internal(_) => panic!("a custody event was asked for"),
        }
    }
    another(0, &|_, e| {
        papers(e).ticket = TicketId::parse("TKT-9").unwrap();
    });
    another(0, &|_, e| {
        papers(e).title_from = PartyId::parse("PTY-000009").unwrap();
    });
    another(0, &|_, e| {
        papers(e).title_to = PartyId::parse("PTY-000009").unwrap();
    });
    another(0, &|_, e| {
        papers(e).title_point = TitlePointId::parse("other").unwrap();
    });
    another(0, &|_, e| {
        papers(e).coa = Some(CertificateId::parse("COA-9").unwrap());
    });
    another(0, &|_, e| {
        papers(e).approval.record = Digest32::from_bytes([9; 32]);
    });
    another(0, &|_, e| {
        papers(e).measured = inside(&gauged(100_001, 80.0, 200, over(5, 1_000)));
    });
    // The same numbers, and only the reason why they have no custody grade is another.
    let mut site = Site::new("80\t850\t0\t0.9850\n");
    let good = site.table.clone();
    site.table.clear();
    let other = measured(&cargo(), &INSIDE, Some(site.licensed()), sheet()).unwrap();
    assert_eq!(other.ids(), inside(&cargo()).ids());
    another(0, &|_, e| papers(e).measured = other.clone());
    site.table = good;
    let graded = measured(&cargo(), &FOR_A_TICKET, Some(site.licensed()), sheet()).unwrap();
    another(0, &|_, e| papers(e).measured = graded.clone());
    assert_eq!(seen.len(), 2 + 25);
}

/// A move of nothing stands in the ledger with nothing, and a tank that is out of service moves nothing else.
#[test]
fn nothing_may_move_while_a_tank_is_out() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let out = TankAvailabilityTransition {
        tank: tank(3),
        at: SimTimeNs(1),
        expected_farm: farm.digest(),
        availability: TankAvailability::OutOfService,
        decision: Digest32::from_bytes([1; 32]),
    };
    farm.transition_availability(out).unwrap();
    let before = (farm.digest(), ledger.clone());
    let mut load = |id: &str, draw| {
        let o = order(id, "load", 2);
        ledger.draw(&mut farm, o, &tank(3), rack(), &draw, custody("1", true))
    };
    let refused = load("m/1", part(1, 1)).unwrap_err();
    let out = TankError::OutOfService(tank(3));
    assert_eq!(refused, LedgerError::Farm(MovementError::Tank(out)));
    let nothing = load("m/2", part(0, 1)).unwrap();
    assert_eq!(nothing.receipt.moved_mass_fg(), 0);
    let stock = farm.tank(&tank(3)).unwrap().inventory().digest();
    assert_eq!(
        stock,
        self::farm(&f).tank(&tank(3)).unwrap().inventory().digest()
    );
    assert_eq!(before.1.entries().len() + 1, ledger.entries().len());
    assert_eq!(ledger.entries()[0].movement().mass_fg, 0);
}

/// A blend that misses its specification, or that has nothing to draw, leaves everything as it was.
#[test]
fn a_refused_blend_moves_nothing() {
    let f = Fixture::new();
    let (mut farm, mut ledger) = (farm(&f), ledger());
    let before = (farm.digest(), ledger.clone());
    let draw = BlendDraw {
        source: tank(2),
        fraction: part(1, 1).fraction,
    };
    let draws = vec![(order("m/1", "blend-2", 1), draw)];
    let strict = sulfur_at_most(1, 1_000_000);
    let refused = ledger.blend(&mut farm, draws, &tank(3), &strict, &BY, &price());
    assert!(
        matches!(
            refused,
            Err(LedgerError::Blend(BlendError::OffSpecification(_)))
        ),
        "{refused:?}"
    );
    let empty = ledger.blend(&mut farm, Vec::new(), &tank(3), &strict, &BY, &price());
    let empty = empty.unwrap_err();
    assert_eq!(empty, LedgerError::Blend(BlendError::EmptyRecipe));
    assert_eq!((farm.digest(), ledger), before);
}
