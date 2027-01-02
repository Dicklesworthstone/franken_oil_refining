//! BD-048: rights travel with every claim, and a count over walled claims tells nobody more than the claims would (§7.6, §47.2,
//! §49.3; PO-RET-02). `histories.rs` holds the first half against 10,000 random histories.

mod histories;
mod scene;

use forl_claim::{
    Claim, ClaimError, ClaimKind, ClaimOrigin, Counted, EdgeKind, EvidenceLane, LaneSet, Nobody,
    Population, TransferRequest, TransferValidation, Viewer,
};
use forl_src::{
    DerivationKind, LicenceId, LicenceObligation, PublicRelease, PublicationVerdict, RightsOps,
    RightsRefusal,
};
use forl_types::{
    AxisStamp, Digest32, LaneTag, QuadTemporalStamp, RightsLabel, SourceId, TimeAxis, UtcInstant,
    WallId,
};
use scene::{
    HEAVY, NORTH, Passes, Ran, SOUTH, asked, auditor, bytes, catalogue, computed, imported, reader,
    row, runs, says, site, tenant, wall, walled,
};
use std::cell::Cell;
use std::collections::BTreeSet;

/// Rule 5 of §49.3 with every notice rendered, under this licence.
fn published(label: &RightsLabel, licence: Option<&LicenceId>) -> Result<(), RightsRefusal> {
    let notice = |o| match o {
        LicenceObligation::Attribution(notice) => Some(notice),
        _ => None,
    };
    let rendered_notices = label
        .obligations()?
        .into_iter()
        .filter_map(notice)
        .collect();
    let release = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence,
        rendered_notices: &rendered_notices,
    };
    match label.publication_verdict(&release, &Passes) {
        PublicationVerdict::Publishable => Ok(()),
        PublicationVerdict::Refused(refusal) => Err(refusal),
    }
}

fn packed(label: &RightsLabel) -> Result<RightsLabel, RightsRefusal> {
    RightsLabel::derive(DerivationKind::Pack, &[label])
}

/// The code of a refusal, whose exit is 7 for all of them here.
fn code<T>(said: Result<T, RightsRefusal>) -> Option<u16> {
    let refusal = said.err()?.to_refusal().unwrap();
    assert_eq!(refusal.exit().value(), 7);
    Some(refusal.code().value())
}

fn open_licence() -> LicenceId {
    LicenceId::parse("ODbL-1.0").unwrap()
}

/// A claim made from one claim for each of these rows of the catalogue.
fn made_from(sources: &[&str]) -> Ran {
    let inputs: Vec<Ran> = sources
        .iter()
        .map(|source| imported(HEAVY, row(source), None))
        .collect();
    let edge = EdgeKind::NumericDependency;
    let parents = inputs.iter().map(|claim| claim.parent(edge)).collect();
    computed(parents, RightsLabel::default()).unwrap()
}

#[test]
fn share_alike_internal_only_unpublishable() {
    // A map under a share-alike licence, and spot prices that stay inside.
    let mixed = made_from(&["SRC:GEO-04", "SRC:EIA-15"]);
    let rights = &mixed.body().rights;
    assert!(matches!(
        rights.unpublishable(),
        Some(RightsRefusal::Unpublishable { .. })
    ));
    assert_eq!(code(published(rights, Some(&open_licence()))), Some(508));
    assert_eq!(code(packed(rights)), Some(508));

    // It is the mixture: the map alone may go out under its own licence.
    let map = made_from(&["SRC:GEO-04"]);
    assert_eq!(published(&map.body().rights, Some(&open_licence())), Ok(()));
    // The honest artifact is TIER-A alone.
    let open = made_from(&["SRC:EPA-01"]);
    let rights = &open.body().rights;
    let verdict = rights.publishable_public(LaneTag::PublicObserved, &Passes);
    assert_eq!(verdict, PublicationVerdict::Publishable);
    assert_eq!(packed(rights).as_ref(), Ok(rights));
}

#[test]
fn share_alike_is_508_not_509() {
    let (map, prices) = (row("SRC:GEO-04"), row("SRC:EIA-15"));
    for kind in [DerivationKind::Transform, DerivationKind::Fit] {
        let label = RightsLabel::derive(kind, &[&map, &prices]).unwrap();
        assert!(label.unpublishable().is_some());
        assert_eq!(code(packed(&label)), Some(508));
        assert_eq!(code(published(&label, Some(&open_licence()))), Some(508));
    }
    let reference = row("SRC:ASY-04");
    let fit = RightsLabel::derive(DerivationKind::Fit, &[&map, &reference]);
    assert_eq!(code(fit), Some(509));
}

#[test]
fn reference_only_fit() {
    let fit = |source| {
        let claim = imported(HEAVY, row(source), None);
        let input = claim.parent(EdgeKind::ModelTraining);
        RightsLabel::derive(DerivationKind::Fit, &[input.rights()])
    };
    assert_eq!(code(fit("SRC:ASY-04")), Some(509));
    assert_eq!(fit("SRC:ASY-15"), Ok(row("SRC:ASY-15")));
}

#[test]
fn eia_factor_internal() {
    let catalogue = catalogue();
    let factor = |source| catalogue.market_factor(&[&row(source)]);
    // Retail prices are TIER-A. Without DR-08 whatever is fitted to them could go out.
    let prices = row("SRC:EIA-17");
    let fit = RightsLabel::derive(DerivationKind::Fit, &[&prices]).unwrap();
    assert_eq!(published(&fit, None), Ok(()));

    let inside = factor("SRC:EIA-17").unwrap();
    let claim = imported(HEAVY, prices, None);
    let parents = vec![claim.parent(EdgeKind::NumericDependency)];
    let claim = computed(parents, inside.clone()).unwrap();
    let rights = &claim.body().rights;
    assert_eq!(*rights, inside);
    for obligation in [
        LicenceObligation::NoRawRedistribution,
        LicenceObligation::NoDerivedRedistribution,
    ] {
        assert!(rights.licences.contains(&obligation.id()));
    }
    assert_eq!(code(published(rights, None)), Some(508));
    assert_eq!(code(packed(rights)), Some(508));
    let again = RightsLabel::derive(DerivationKind::RedistributeDerived, &[rights]);
    assert_eq!(code(again), Some(509));

    // The same way for a register of the EPA, which is TIER-A and no price: it goes out.
    assert_eq!(published(&factor("SRC:EPA-01").unwrap(), None), Ok(()));
    // Not TIER-A, or from nowhere: inside. Reference only: no fit at all. Not in the catalogue: nothing.
    assert_eq!(
        code(published(&factor("SRC:ASY-15").unwrap(), None)),
        Some(508)
    );
    let from = |inputs: &[&RightsLabel]| {
        let factor = catalogue.market_factor(inputs).unwrap();
        code(published(&factor, None))
    };
    let (register, prices, unnamed) =
        (row("SRC:EPA-01"), row("SRC:EIA-17"), RightsLabel::default());
    for inside in [
        &[][..],
        &[&unnamed],
        &[&register, &unnamed],
        &[&unnamed, &register],
        &[&register, &prices],
        &[&prices, &register],
    ] {
        assert_eq!(from(inside), Some(508), "{inside:?}");
    }
    // The EIA's grid monitor stands among the maps. The inventory is by a group of the EPA that is called EIAG.
    assert_eq!(from(&[&row("SRC:GEO-19")]), Some(508));
    assert_eq!(from(&[&row("SRC:EPA-17"), &register]), None);
    assert_eq!(code(factor("SRC:ASY-04")), Some(509));
    let unknown = RightsLabel {
        sources: [SourceId::parse("SRC:EIA-99").unwrap()].into(),
        ..RightsLabel::default()
    };
    assert_eq!(code(catalogue.market_factor(&[&unknown])), Some(508));
}

#[test]
fn pilot_taint_join() {
    // The historian's author names no tenant. The claim does.
    let own = RightsLabel {
        walls: [wall()].into(),
        ..RightsLabel::default()
    };
    let historian = imported(HEAVY, own, Some(NORTH));
    let prices = imported(HEAVY, row("SRC:EIA-15"), None);
    let edge = EdgeKind::NumericDependency;
    let parents = vec![historian.parent(edge), prices.parent(edge)];
    let joined = computed(parents, RightsLabel::default()).unwrap();
    let rights = &joined.body().rights;
    assert_eq!(
        *rights,
        RightsLabel::union([&walled(NORTH), &row("SRC:EIA-15")])
    );
    assert!(Viewer::default().read(&prices).is_ok());
    assert!(Viewer::default().read(&joined).is_err());
    assert!(reader(SOUTH).read(&joined).is_err());
    assert!(reader(NORTH).read(&joined).is_ok());
    let outside = Viewer::of_tenant(tenant(NORTH), []);
    assert!(outside.read(&joined).is_err());
    assert_eq!(code(published(rights, None)), Some(508));
}

/// C051: that a number has been in the newspaper lifts no licence.
#[test]
fn no_detaint() {
    let licensed = imported(HEAVY, row("SRC:EIA-15"), None);
    let disclosed = imported(HEAVY, RightsLabel::default(), None);
    for edge in EdgeKind::ALL {
        let parents = vec![
            disclosed.parent(EdgeKind::NumericDependency),
            disclosed.parent(EdgeKind::OriginDocumentation),
            disclosed.parent(EdgeKind::Review),
            licensed.parent(edge),
        ];
        let after = match edge {
            // Only a model is trained and calibrated, and `histories.rs` has those.
            EdgeKind::ModelTraining | EdgeKind::Calibration => continue,
            _ => computed(parents, RightsLabel::default()).unwrap(),
        };
        assert_eq!(after.body().rights, licensed.body().rights, "{edge:?}");
        assert_eq!(code(published(&after.body().rights, None)), Some(508));
    }
}

fn heavy(claim: &forl_claim::ClaimBody<String>) -> bool {
    claim.value == HEAVY
}

#[test]
fn mixed_tenant_count() {
    let (north, south) = (runs(NORTH, 2, 3), runs(SOUTH, 1, 2));
    let everybody = Population::new(north.iter().chain(&south));
    let tally = everybody.tally(heavy);
    assert_eq!(
        *tally.rights(),
        RightsLabel::union([&walled(NORTH), &walled(SOUTH)])
    );
    assert!(tally.rights().confidentiality_view().egress_free());
    let counted = Counted { yes: 3, asked: 5 };
    assert_eq!(tally.read(&auditor()).unwrap(), counted);

    // Both are told the same, and neither whom it is about. Only the operator's log knows that.
    let walls = [NORTH, SOUTH].map(|of| tally.read(&reader(of)).unwrap_err());
    let [to_north, to_south] = walls.each_ref().map(|wall| wall.refusal().unwrap());
    assert_eq!(to_north, to_south);
    let (code, exit) = (to_north.code().value(), to_north.exit().value());
    assert_eq!((code, exit), (301, 7));
    let said = format!("{walls:?} {} {to_north:?} {tally:?}", walls[0]);
    for secret in [NORTH, SOUTH, "trading"] {
        assert!(!said.contains(secret), "{secret} in {said}");
    }
    assert!(!format!("{tally:?}").contains(char::is_numeric));
    assert_eq!(*walls[0].uncovered().0, BTreeSet::from([tenant(SOUTH)]));
    assert_eq!(*walls[1].uncovered().0, BTreeSet::from([tenant(NORTH)]));

    // The honest control: a pilot may count its own, and a claim that comes twice counts once.
    let own = Population::new(north.iter().chain(&north)).tally(heavy);
    let counted = Counted { yes: 2, asked: 3 };
    assert_eq!(own.read(&reader(NORTH)).unwrap(), counted);
    assert!(own.read(&reader(SOUTH)).is_err());
}

/// The count as a claim: of what its reader may see. Two pilots do not enter one, and two customers whose data came another
/// way do.
#[test]
fn a_count_that_others_build_on() {
    let (north, south) = (runs(NORTH, 2, 3), runs(SOUTH, 1, 2));
    let count = |claims: &[&Ran], viewer: &Viewer| {
        let all = Population::new(claims.iter().copied());
        all.count(viewer, site(), says(0, RightsLabel::default()), heavy)
    };
    let own = count(&north.iter().collect::<Vec<_>>(), &reader(NORTH)).unwrap();
    assert_eq!(own.body().value, 2);
    assert_eq!(own.body().inputs.len(), 3);
    assert_eq!(own.body().rights, walled(NORTH));
    let both: Vec<&Ran> = north.iter().chain(&south).collect();
    let two_pilots = Err(ClaimError::WireMalformed {
        field: "pilot_tenant",
    });
    assert_eq!(count(&both, &auditor()), two_pilots);
    // The north gets its own count, and no error that tells it of the south.
    assert_eq!(count(&both, &reader(NORTH)).as_ref(), Ok(&own));
    // Nobody can build on a count over nothing, and the refusal is the same whether others have claims or not.
    let nothing = count(&both, &Viewer::default());
    assert_eq!(nothing, count(&[], &Viewer::default()));
    assert_eq!(nothing, Err(ClaimError::WireMalformed { field: "parents" }));
    let answer = Population::new(both.iter().copied()).ask(&Viewer::default(), |_| true);
    assert_eq!(answer.counted, Counted { yes: 0, asked: 0 });

    let customers = [NORTH, SOUTH].map(|of| imported(HEAVY, walled(of), None));
    let mixed = count(&customers.iter().collect::<Vec<_>>(), &auditor()).unwrap();
    assert_eq!(auditor().read(&mixed).unwrap().value, 2);
    for of in [NORTH, SOUTH] {
        assert!(reader(of).read(&mixed).is_err());
    }
    // An absence is a count too, and hands on the same rights.
    let none = Population::new(&customers);
    let says = says(9, RightsLabel::default());
    let none = none.count(&auditor(), site(), says, |_| false).unwrap();
    assert_eq!(none.body().value, 0);
    assert_eq!(none.body().rights, mixed.body().rights);
}

#[test]
fn absence_carries_rights() {
    let (north, south) = (runs(NORTH, 0, 3), runs(SOUTH, 0, 2));
    let everybody = Population::new(north.iter().chain(&south));
    let tally = everybody.tally(heavy);
    assert_eq!(
        *tally.rights(),
        RightsLabel::union([&walled(NORTH), &walled(SOUTH)])
    );
    for viewer in [reader(NORTH), reader(SOUTH), Viewer::default()] {
        assert_eq!(
            tally
                .read(&viewer)
                .unwrap_err()
                .refusal()
                .unwrap()
                .code()
                .value(),
            301
        );
    }
    assert!(tally.read(&auditor()).unwrap().absent());
    // Of nobody there is nothing to hide.
    let nobody = Population::<String>::new([]).tally(heavy);
    let nobody = nobody.read(&Viewer::default()).unwrap();
    assert_eq!(nobody, Counted { yes: 0, asked: 0 });
}

#[test]
fn count_shape_invariant() {
    // Its own claims and one that everybody may see.
    let mut north = runs(NORTH, 1, 2);
    north.push(imported(HEAVY, row("SRC:EPA-01"), None));
    // What the north may not see: another pilot, more of it, and its own legal department.
    let legal = RightsLabel {
        walls: [WallId::parse("legal").unwrap()].into(),
        ..walled(NORTH)
    };
    let own_but_walled = [imported(HEAVY, legal, Some(NORTH))];
    // And what was made from its data together with somebody else's.
    let of_both = RightsLabel::union([&walled(NORTH), &walled(SOUTH)]);
    let of_both = [imported(HEAVY, of_both, None)];
    let others = [
        Vec::new(),
        runs(SOUTH, 2, 2),
        runs(SOUTH, 40, 90),
        own_but_walled.to_vec(),
        of_both.to_vec(),
    ];
    let everyone = Viewer::auditor(
        [NORTH, SOUTH].map(tenant),
        ["trading", "legal"].map(|id| WallId::parse(id).unwrap()),
    );
    let (mut answers, mut looked_at, mut counts) = (BTreeSet::new(), BTreeSet::new(), Vec::new());
    for planted in &others {
        for turned in [false, true] {
            let mut all: Vec<&Ran> = north.iter().chain(planted).collect();
            if turned {
                all.reverse();
            }
            let all = Population::new(all);
            let looks = Cell::new(0);
            let answer = all.ask(&reader(NORTH), |claim| {
                looks.set(looks.get() + 1);
                heavy(claim)
            });
            assert_eq!(answer.counted, Counted { yes: 2, asked: 3 });
            assert_eq!(
                answer.rights,
                RightsLabel::union([&walled(NORTH), &row("SRC:EPA-01")])
            );
            answers.insert(bytes(&answer));
            looked_at.insert(looks.get());
            counts.push(all.tally(heavy).read(&everyone).unwrap());
        }
    }
    // One answer and one amount of work, whatever else is there.
    assert_eq!((answers.len(), looked_at), (1, BTreeSet::from([3])));
    // The bytes would show it: the auditor's differ, and so does the count over everybody.
    let everybody: Vec<&Ran> = north.iter().chain(&others[1]).collect();
    assert_ne!(
        asked(&everybody, &auditor()),
        asked(&everybody, &reader(NORTH))
    );
    assert_ne!(counts[0], counts[2]);
    // The public sees the one claim, with one pilot or with two.
    let public = Viewer::default();
    let one: Vec<&Ran> = north.iter().collect();
    assert_eq!(asked(&one, &public), asked(&everybody, &public));
    assert_eq!(asked(&[&north[2]], &public), asked(&everybody, &public));
}

/// A validation that was made with a tenant's data takes them along into every claim that cites it.
#[test]
fn a_cited_validation_hands_its_rights_on() {
    let day = (UtcInstant(0), UtcInstant(1));
    let (axis, later) = (TimeAxis::Utc, UtcInstant(1_000));
    let review_by = QuadTemporalStamp::new(axis, day, None, later, later, None).unwrap();
    let about = |rights: RightsLabel| {
        let record = TransferValidation::new(
            Digest32::of("forl.test.model.v1", b"trained on 400 worlds"),
            BTreeSet::new(),
            "SITE-000001",
            BTreeSet::from(["CDU-1".to_owned()]),
            BTreeSet::from([Digest32::of("forl.test.claim.v1", b"holdout")]),
            "rms 1.2%",
            86_400,
            AxisStamp::Utc(review_by.clone()),
            rights,
            "forl-calib",
        );
        record.unwrap()
    };
    let claim = |record: &TransferValidation| {
        let says = says(74_i64, row("SRC:EPA-01"));
        let asked = TransferRequest {
            kind: ClaimKind::Forecast,
            target: "SITE-000001".into(),
            unit: "CDU-1".into(),
            horizon_ns: 3_600,
            at: says.time.clone(),
        };
        let citation = record.admits(&asked, &[]).unwrap();
        let origin = ClaimOrigin::ModelKernel {
            inputs: Vec::new(),
            subject: site(),
            lanes: LaneSet::singleton(EvidenceLane::SyntheticTruth),
            kind: ClaimKind::Forecast,
            pilot_tenant: None,
        };
        Claim::from_origin(origin, says, Some(&citation), &Nobody).unwrap()
    };
    let open = claim(&about(RightsLabel::default()));
    assert_eq!(open.body().rights, row("SRC:EPA-01"));
    let closed = claim(&about(walled(NORTH)));
    let both = RightsLabel::union([&row("SRC:EPA-01"), &walled(NORTH)]);
    assert_eq!(closed.body().rights, both);
    assert!(Viewer::default().read(&closed).is_err() && reader(SOUTH).read(&closed).is_err());
    assert_eq!(reader(NORTH).read(&closed).unwrap().value, 74);
}
