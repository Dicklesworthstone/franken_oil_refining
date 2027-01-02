//! BD-139.1: which published rule governs what, for whom, on which day, and as of when.
//!
//! `made_up.json` has a rule for each way in which two of them can meet. The numbers of the year 2026 are held against the pack that ships.

use forl_qty::MeasureUnitId;
use forl_rulebook::gazette::tariff::{ceiling_on, next_ceiling};
use forl_rulebook::gazette::{
    Averaging, Bound, CompositionEdge as Edge, FacilityDate, Figure, FigureUnit, NoRule,
    Obligations, Proposition, Reading, RegulatoryProcess, RuleEvaluationContext, RulePack,
    RuleValue,
};
use forl_types::{JsonValue, Refusal, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};

const MADE_UP: &str = include_str!("fixtures/bd_139_1/made_up.json");
const US_2026: &str = include_str!("../packs/us-2026.json");
const PROCESS: &str = include_str!("fixtures/bd_139_1/process.json");

fn made_up() -> RulePack {
    RulePack::parse(MADE_UP).unwrap()
}

fn day(text: &str) -> UtcInstant {
    UtcInstant::parse(&format!("{text}T00:00:00Z")).unwrap()
}

/// What happens on `valid`, for somebody who decides on `known`: an old refinery in Texas, and no small one.
fn ctx(valid: &str, known: &str) -> RuleEvaluationContext {
    RuleEvaluationContext {
        site: "site-a".into(),
        legal_entity: "owner-a".into(),
        jurisdictions: ["US", "US-TX"].map(String::from).into(),
        facility_dates: [(FacilityDate::Constructed, Some(day("1998-05-01")))].into(),
        product_use: None,
        classes: [("small-refinery".to_string(), false)].into(),
        grants: BTreeSet::new(),
        valid_at: day(valid),
        known_at: day(known),
    }
}

fn small(mut ctx: RuleEvaluationContext) -> RuleEvaluationContext {
    ctx.classes.insert("small-refinery".into(), true);
    ctx
}

fn about(text: &str) -> Proposition {
    let parts: Vec<_> = text.split('/').collect();
    Proposition::new(parts[0], parts[1], parts[2])
}

fn id_at(pack: &RulePack, what: &str, ctx: &RuleEvaluationContext) -> Result<String, NoRule> {
    let governing = pack.edition_at(&about(what), ctx)?;
    Ok(governing.edition.id.clone())
}

/// The code, the subcase and the exit of the registered refusal.
fn refused(why: &NoRule) -> (u16, Option<&'static str>, u8) {
    let refusal = Refusal::try_from(why).unwrap();
    assert_eq!(refusal.raised_by(), "forl-rulebook");
    (
        refusal.code().value(),
        refusal.subcase(),
        refusal.exit().value(),
    )
}

fn binding(found: &Obligations<'_>) -> Vec<String> {
    let ids = found.active.iter().map(|one| one.edition.id.clone());
    ids.collect()
}

#[test]
fn missing_param_812() {
    let pack = made_up();
    let now = ctx("2026-02-15", "2026-02-15");
    let why = id_at(&pack, "BLEND/US/octane", &now).unwrap_err();
    assert_eq!(why, NoRule::Missing(about("BLEND/US/octane")));
    assert_eq!(refused(&why), (812, None, 3));
    // A rule of another place or another year is no rule for this one.
    for (what, valid) in [
        ("BLEND/US-TX/share", "2026-02-15"),
        ("BLEND/US/share", "2023-12-31"),
    ] {
        let why = id_at(&pack, what, &ctx(valid, "2026-02-15")).unwrap_err();
        assert_eq!(why, NoRule::Missing(about(what)));
    }
}

#[test]
fn future_edition_510_rule_edition() {
    let pack = made_up();
    let later = "RED-BLEND-US-20270101-1";
    let why = pack.read(later, day("2026-08-31")).unwrap_err();
    assert_eq!(why, NoRule::Early(later.into(), day("2026-09-01")));
    assert_eq!(refused(&why), (510, Some("rule_edition"), 3));
    assert!(why.to_string().contains("the later one is a restatement"));
    assert_eq!(pack.read(later, day("2026-09-01")).unwrap().id, later);
    // Who asks for the share of 2027 in August 2026 gets the rule of that time, and no hint that another one comes.
    let early = id_at(&pack, "BLEND/US/share", &ctx("2027-02-01", "2026-08-31"));
    assert_eq!(early.unwrap(), "RED-BLEND-US-20260101-1");
    let after = id_at(&pack, "BLEND/US/share", &ctx("2027-02-01", "2026-09-01"));
    assert_eq!(after.unwrap(), later);
    // The same where there is no earlier rule at all: 812, as if the later one did not exist.
    let first = id_at(&pack, "BLEND/US/share", &ctx("2024-02-01", "2023-05-31")).unwrap_err();
    assert_eq!(refused(&first), (812, None, 3));
    assert!(!first.to_string().contains("RED-"), "{first}");
}

#[test]
fn alias_811_never_emitted() {
    let id = || "X".to_string();
    let every = [
        NoRule::Missing(about("A/US/b")),
        NoRule::Conflict(about("A/US/b"), vec![id(), id()]),
        NoRule::SetAside {
            edition: id(),
            act: id(),
        },
        NoRule::Unstated {
            rule: id(),
            fact: id(),
        },
        NoRule::Unknown(id()),
        NoRule::NotHeld {
            grant: id(),
            holder: id(),
        },
        NoRule::Early(id(), day("2026-01-01")),
    ];
    let codes: Vec<_> = every.iter().map(|why| refused(why).0).collect();
    assert_eq!(codes, [812, 812, 812, 812, 812, 812, 510]);
}

#[test]
fn proposed_never_governs() {
    let pack = made_up();
    let proposal = pack.read("RED-BLEND-US-20260701-1", day("2026-02-01"));
    assert!(proposal.unwrap().proposed);
    let governs = id_at(&pack, "BLEND/US/share", &ctx("2026-07-15", "2026-07-15"));
    assert_eq!(governs.unwrap(), "RED-BLEND-US-20260101-1");
    // Its final form does, and is an edition of its own.
    let text = MADE_UP.replace("\"proposed\": true, ", "");
    let made_final = RulePack::parse(&text).unwrap();
    let governs = id_at(
        &made_final,
        "BLEND/US/share",
        &ctx("2026-07-15", "2026-07-15"),
    );
    assert_eq!(governs.unwrap(), "RED-BLEND-US-20260701-1");
}

#[test]
fn stayed_class_scope() {
    let pack = made_up();
    let during = ctx("2026-04-01", "2026-04-01");
    let share = about("BLEND/US/share");
    // For the class of the stay the rule falls back to the one that the stay names. Everybody else keeps it.
    let of_small = small(during.clone());
    let governing = pack.edition_at(&share, &of_small).unwrap();
    assert_eq!(governing.edition.id, "RED-BLEND-US-20240101-1");
    assert_eq!(governing.via, [Edge::StayedFor("ACT-STAY-1".into())]);
    let governing = pack.edition_at(&share, &during).unwrap();
    assert_eq!(
        (governing.edition.id.as_str(), governing.via.len()),
        ("RED-BLEND-US-20260101-1", 0)
    );
    // Nobody knew of the stay the day before, and after it was lifted it is over.
    for (valid, known, wanted) in [
        ("2026-04-01", "2026-02-28", "RED-BLEND-US-20260101-1"),
        ("2026-02-28", "2026-04-01", "RED-BLEND-US-20260101-1"),
        ("2026-07-31", "2026-08-01", "RED-BLEND-US-20240101-1"),
        ("2026-08-01", "2026-08-01", "RED-BLEND-US-20260101-1"),
        ("2026-08-01", "2026-07-19", "RED-BLEND-US-20240101-1"),
    ] {
        let governs = id_at(&pack, "BLEND/US/share", &small(ctx(valid, known)));
        assert_eq!(governs.unwrap(), wanted, "{valid} as known on {known}");
    }
    // What the state asks was set aside for the class, with nothing in its place. The rest still binds it.
    let found = pack.obligations_at(&of_small).unwrap();
    assert_eq!(
        binding(&found),
        [
            "RED-BLEND-US-20240101-1",
            "RED-REPORT-US-20120101-1",
            "RED-SULFUR-US-20100101-1"
        ]
    );
    let vacated = (
        about("SULFUR/US-TX/fuel-gas"),
        Edge::StayedFor("ACT-VACATE-1".into()),
    );
    assert_eq!(found.lifted, [vacated]);
    let why = id_at(&pack, "SULFUR/US-TX/fuel-gas", &of_small).unwrap_err();
    assert_eq!(
        why,
        NoRule::SetAside {
            edition: "RED-SULFUR-US-TX-20120101-1".into(),
            act: "ACT-VACATE-1".into()
        }
    );
    assert_eq!(refused(&why), (812, None, 3));
}

#[test]
fn overlap_both_apply() {
    let pack = made_up();
    let now = ctx("2026-02-15", "2026-02-15");
    let found = pack.obligations_at(&now).unwrap();
    assert_eq!(
        binding(&found),
        [
            "RED-BLEND-US-20260101-1",
            "RED-REPORT-US-20120101-1",
            "RED-SULFUR-US-20100101-1",
            "RED-SULFUR-US-TX-20120101-1"
        ]
    );
    assert!(found.lifted.is_empty());
    let edges: Vec<_> = found.active.iter().map(|one| one.via.clone()).collect();
    let overlap = |id: &str| vec![Edge::Overlaps(id.into())];
    assert_eq!(
        edges,
        [
            vec![],
            vec![],
            overlap("RED-SULFUR-US-TX-20120101-1"),
            overlap("RED-SULFUR-US-20100101-1")
        ]
    );
    // The report reads a threshold, and says so. Without the threshold it cannot be judged.
    let read: Vec<_> = found.active[1]
        .depends_on
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(read, ["RED-REPORT-US-20120101-2"]);
    let mut lines: Vec<_> = MADE_UP.lines().collect();
    lines.retain(|line| !line.contains("\"id\": \"RED-REPORT-US-20120101-2\""));
    let without = RulePack::parse(&lines.join("\n")).unwrap();
    let why = without.obligations_at(&now).unwrap_err();
    assert_eq!(why, NoRule::Missing(about("REPORT/US/threshold")));
    // Outside Texas its rule asks nothing.
    let mut elsewhere = now;
    elsewhere.jurisdictions.remove("US-TX");
    assert_eq!(pack.obligations_at(&elsewhere).unwrap().active.len(), 3);
}

#[test]
fn a_grant_takes_away_what_it_names_and_nothing_else() {
    let pack = made_up();
    let with = |id: &str, valid: &str, known: &str| {
        let mut ctx = ctx(valid, known);
        ctx.grants.insert(id.into());
        ctx
    };
    let held = with("EX-1", "2026-02-15", "2026-02-15");
    let found = pack.obligations_at(&held).unwrap();
    let share = (about("BLEND/US/share"), Edge::ExemptedBy("EX-1".into()));
    assert_eq!((found.active.len(), &found.lifted[..]), (3, &[share][..]));
    // The rule itself is still what it was: an exemption changes who is bound, and not what the rule says.
    assert_eq!(
        id_at(&pack, "BLEND/US/share", &held).unwrap(),
        "RED-BLEND-US-20260101-1"
    );
    // After its last day it takes away nothing.
    let after = pack.obligations_at(&with("EX-1", "2027-01-01", "2027-01-01"));
    assert_eq!(after.unwrap().active.len(), 4);
    // It counts for whoever holds it, once it is known.
    let early = pack
        .obligations_at(&with("EX-1", "2026-02-15", "2026-02-09"))
        .unwrap_err();
    assert_eq!(early, NoRule::Early("EX-1".into(), day("2026-02-10")));
    // Before that day not even its holder is named.
    let hidden = pack
        .obligations_at(&with("AU-1", "2026-02-15", "2025-11-30"))
        .unwrap_err();
    assert_eq!(hidden, NoRule::Early("AU-1".into(), day("2025-12-01")));
    let stranger = pack
        .obligations_at(&with("AU-1", "2026-02-15", "2026-02-15"))
        .unwrap_err();
    assert_eq!(
        stranger,
        NoRule::NotHeld {
            grant: "AU-1".into(),
            holder: "owner-b".into()
        }
    );
    let nothing = pack
        .obligations_at(&with("EX-9", "2026-02-15", "2026-02-15"))
        .unwrap_err();
    assert_eq!(nothing, NoRule::Unknown("EX-9".into()));
    let mut owner = with("AU-1", "2026-02-15", "2026-02-15");
    owner.legal_entity = "owner-b".into();
    let found = pack.obligations_at(&owner).unwrap();
    let permitted = (
        about("SULFUR/US-TX/fuel-gas"),
        Edge::AuthorizedBy("AU-1".into()),
    );
    assert_eq!(found.lifted, [permitted]);
    // The limit that is left overlaps with none.
    assert!(found.active.iter().all(|one| one.via.is_empty()));
}

#[test]
fn retroactive_restatement() {
    let pack = made_up();
    let before = MADE_UP
        .lines()
        .filter(|line| !line.contains("\"id\": \"RED-CREDIT-US-20260615-1\""));
    let before = before.collect::<Vec<_>>().join("\n").replace(
        "\"6(a)\", \"reading\": \"made up\"},",
        "\"6(a)\", \"reading\": \"made up\"}",
    );
    let before = RulePack::parse(&before).unwrap();
    let amount = about("CREDIT/US/amount");
    // A decision of October 2025 read the first amount. It still does, digit for digit, now that the later rule is in the pack.
    let then = ctx("2025-10-01", "2025-10-01");
    let (old, new) = (
        before.edition_at(&amount, &then).unwrap(),
        pack.edition_at(&amount, &then).unwrap(),
    );
    assert_eq!(old.edition.id, "RED-CREDIT-US-20250101-1");
    assert_eq!((old.edition.digest, old), (new.edition.digest, new));
    // Who looks back in April 2026 finds the second one for the same day, and the first for the days before it.
    let later = "RED-CREDIT-US-20260615-1";
    assert_eq!(
        id_at(&pack, "CREDIT/US/amount", &ctx("2025-10-01", "2026-04-01")).unwrap(),
        later
    );
    assert_eq!(
        id_at(&pack, "CREDIT/US/amount", &ctx("2025-06-30", "2026-04-01")).unwrap(),
        "RED-CREDIT-US-20250101-1"
    );
    // The change is entered on the day of publication, for the days up to it.
    let all = pack.restatements(day("2026-04-01"));
    assert_eq!(pack.restatements(UtcInstant(day("2026-04-01").0 - 1)), []);
    let found: Vec<_> = all
        .iter()
        .map(|r| (r.edition.id.as_str(), r.dated, r.from, r.until))
        .collect();
    assert_eq!(
        found,
        [(
            later,
            day("2026-04-01"),
            day("2025-07-01"),
            day("2026-04-01")
        )]
    );
    // It may even come into force when the days that it governs are over, as the standard of 2025 did. The days after them keep the first amount.
    let row = "\"retroactive_to\": \"2025-07-01\", \"until\": ";
    let ends = |end: &str| {
        assert!(MADE_UP.contains(&format!("{row}null")));
        RulePack::parse(&MADE_UP.replace(&format!("{row}null"), &format!("{row}{end}")))
    };
    let over = ends("\"2026-01-01\"").unwrap();
    let on = |day| id_at(&over, "CREDIT/US/amount", &ctx(day, "2026-12-31")).unwrap();
    assert_eq!(on("2025-12-31"), later);
    assert_eq!(on("2026-01-01"), "RED-CREDIT-US-20250101-1");
    assert_eq!(
        over.restatements(day("2026-12-31"))[0].until,
        day("2026-01-01")
    );
    // A proposal changes no day that is over, whatever it says.
    let asks = MADE_UP.replacen(
        "\"effective\": \"2026-07-01\", ",
        "\"effective\": \"2026-07-01\", \"retroactive_to\": \"2025-09-01\", ",
        1,
    );
    assert_ne!(asks, MADE_UP);
    let asks = RulePack::parse(&asks).unwrap();
    let found = asks.restatements(day("2026-12-31"));
    assert_eq!(
        found
            .iter()
            .map(|r| r.edition.id.as_str())
            .collect::<Vec<_>>(),
        [later]
    );
    // What begins on the day of its publication is no restatement, and neither are the shipping waiver and the letters of the real pack.
    let real = RulePack::parse(US_2026).unwrap();
    let found = real.restatements(day("2026-12-31"));
    assert!(
        found
            .iter()
            .all(|r| r.from.0 + 86_400_000_000_000 < r.dated.0),
        "{found:?}"
    );
    assert!(
        !found.iter().any(|r| r.edition.what.program == "JONES_ACT"),
        "{found:?}"
    );
    let why = ends("\"2025-07-01\"").unwrap_err();
    assert!(why.to_string().contains("ends before it begins"), "{why}");
}

#[test]
fn delayed_ingest_hidden_until_recorded() {
    let pack = made_up();
    let later = "RED-FEE-US-20260401-1";
    // Published on 1 March and recorded on 1 May: in April the desk goes by the old rate.
    let april = id_at(&pack, "FEE/US/rate", &ctx("2026-04-15", "2026-04-30"));
    assert_eq!(april.unwrap(), "RED-FEE-US-20200101-1");
    let why = pack.read(later, day("2026-04-30")).unwrap_err();
    assert_eq!(why, NoRule::Early(later.into(), day("2026-05-01")));
    let may = id_at(&pack, "FEE/US/rate", &ctx("2026-04-15", "2026-05-01"));
    assert_eq!(may.unwrap(), later);
    // Without an old one there is none in April.
    let mut lines: Vec<_> = MADE_UP.lines().collect();
    lines.retain(|line| !line.contains("\"id\": \"RED-FEE-US-20200101-1\""));
    let text = lines
        .join("\n")
        .replace(", \"supersedes\": [\"RED-FEE-US-20200101-1\"]", "");
    let alone = RulePack::parse(&text).unwrap();
    let why = id_at(&alone, "FEE/US/rate", &ctx("2026-04-15", "2026-04-30")).unwrap_err();
    assert_eq!(why, NoRule::Missing(about("FEE/US/rate")));
}

#[test]
fn edition_at_applies_when_context() {
    let pack = made_up();
    let old = ctx("2026-02-15", "2026-02-15");
    let mut new = old.clone();
    new.facility_dates
        .insert(FacilityDate::Constructed, Some(day("2015-01-01")));
    let what = "SULFUR/US/fuel-gas";
    assert_eq!(
        id_at(&pack, what, &old).unwrap(),
        "RED-SULFUR-US-20100101-1"
    );
    assert_eq!(
        id_at(&pack, what, &new).unwrap(),
        "RED-SULFUR-US-20150101-1"
    );
    // A fact that nobody stated is not taken for a no, neither here nor in the list of everything that binds.
    let mut silent = old.clone();
    silent.facility_dates.clear();
    let why = id_at(&pack, what, &silent).unwrap_err();
    let fact = "the day Constructed".to_string();
    let rule = "RED-SULFUR-US-20100101-1".to_string();
    assert_eq!(why, NoRule::Unstated { rule, fact });
    assert_eq!(pack.obligations_at(&silent).unwrap_err(), why);
    // Something that was never built falls under neither.
    let mut never = old;
    never.facility_dates.insert(FacilityDate::Constructed, None);
    assert_eq!(
        id_at(&pack, what, &never).unwrap_err(),
        NoRule::Missing(about(what))
    );
}

/// Nobody can say at which hour of 1 September it was announced. Whoever decided on that day is not taken to have known it.
#[test]
fn a_day_without_an_hour_counts_when_it_is_over() {
    let text = MADE_UP.replace("2026-09-01T00:00:00Z", "2026-09-01");
    let pack = RulePack::parse(&text).unwrap();
    let later = "RED-BLEND-US-20270101-1";
    let why = pack
        .read(later, UtcInstant(day("2026-09-02").0 - 1))
        .unwrap_err();
    assert_eq!(why, NoRule::Early(later.into(), day("2026-09-02")));
    assert_eq!(pack.read(later, day("2026-09-02")).unwrap().id, later);
}

#[test]
fn acts_that_lead_nowhere_are_refused() {
    let share = about("BLEND/US/share");
    let asked = |text: &str, known: &str| {
        let pack = RulePack::parse(text).unwrap();
        let governing = pack.edition_at(&share, &small(ctx("2026-04-01", known)))?;
        Ok(governing.edition.id.clone())
    };
    let set_aside = Err(NoRule::SetAside {
        edition: "RED-BLEND-US-20260101-1".into(),
        act: "ACT-STAY-1".into(),
    });
    // No fallback to a proposal, nor to a rule whose first day is still to come.
    let named = "\"fallback\": \"RED-BLEND-US-20240101-1\"";
    assert_eq!(
        asked(MADE_UP, "2026-09-02").unwrap(),
        "RED-BLEND-US-20240101-1"
    );
    for never in ["RED-BLEND-US-20260701-1", "RED-BLEND-US-20270101-1"] {
        let text = MADE_UP.replace(named, &format!("\"fallback\": \"{never}\""));
        assert_eq!(asked(&text, "2026-09-02"), set_aside, "{never}");
    }
    // Two stays that name different rules, and two that lead in a circle.
    let first = MADE_UP
        .lines()
        .find(|line| line.contains("\"id\": \"ACT-STAY-1\""))
        .unwrap();
    let other = first.replace("ACT-STAY-1", "ACT-STAY-2");
    let bare = other.replace(&format!("{named}, "), "");
    let back = other
        .replace(named, "\"fallback\": \"RED-BLEND-US-20260101-1\"")
        .replace(
            "\"on\": \"RED-BLEND-US-20260101-1\"",
            "\"on\": \"RED-BLEND-US-20240101-1\"",
        );
    for (more, ids) in [
        (bare, ["ACT-STAY-1", "ACT-STAY-2"]),
        (back, ["RED-BLEND-US-20260101-1", "RED-BLEND-US-20240101-1"]),
    ] {
        let text = MADE_UP.replace(first, &format!("{first}\n{more}"));
        let ids = ids.map(String::from).into();
        assert_eq!(
            asked(&text, "2026-04-01"),
            Err(NoRule::Conflict(share.clone(), ids))
        );
    }
}

#[test]
fn two_rules_without_an_order_are_refused() {
    let pack = MADE_UP.replace(", \"supersedes\": [\"RED-FEE-US-20200101-1\"]", "");
    let pack = RulePack::parse(&pack).unwrap();
    let why = id_at(&pack, "FEE/US/rate", &ctx("2026-05-15", "2026-05-15")).unwrap_err();
    let both = ["RED-FEE-US-20200101-1", "RED-FEE-US-20260401-1"].map(String::from);
    assert_eq!(why, NoRule::Conflict(about("FEE/US/rate"), both.into()));
    assert_eq!(refused(&why), (812, None, 3));
}

/// The rows in every rotation and backwards: the answers are the same, and so is the pack.
#[test]
fn the_order_of_the_rows_does_not_matter() {
    let pack = made_up();
    let JsonValue::Object(mut members) = JsonValue::parse(MADE_UP).unwrap() else {
        panic!("a pack is an object")
    };
    let place = members
        .iter()
        .position(|(name, _)| name == "editions")
        .unwrap();
    let JsonValue::Array(rows) = members[place].1.clone() else {
        panic!("editions are a list")
    };
    let mut orders: Vec<Vec<JsonValue>> = (0..rows.len())
        .map(|by| {
            let mut turned = rows.clone();
            turned.rotate_left(by);
            turned
        })
        .collect();
    orders.push(rows.into_iter().rev().collect());
    assert_eq!(orders.len(), 14);
    for order in orders {
        members[place].1 = JsonValue::Array(order);
        let other = RulePack::parse(&JsonValue::Object(members.clone()).render()).unwrap();
        assert_eq!(other, pack);
        let now = ctx("2026-07-15", "2026-07-15");
        assert_eq!(other.obligations_at(&now), pack.obligations_at(&now));
    }
}

#[test]
fn a_pack_that_does_not_hold_together_is_refused() {
    let fault = |from: &str, to: &str, wanted: &str| {
        assert!(MADE_UP.contains(from), "{from}");
        let why = RulePack::parse(&MADE_UP.replacen(from, to, 1))
            .unwrap_err()
            .to_string();
        assert!(why.contains(wanted), "{from} -> {to}: {why}");
    };
    fault(
        "\"paragraph\": \"1(a)\"",
        "\"paragraph\": \" \"",
        "`paragraph` is no text",
    );
    fault("\"document\": \"made up\", ", "", "has no `document`");
    fault(
        "\"announced\": \"2009-06-01T00:00:00Z\", ",
        "",
        "has no `announced`",
    );
    fault(
        "\"recorded\": \"2009-06-01T00:00:00Z\", ",
        "",
        "does not say when it was recorded",
    );
    fault("\"until\": null, ", "", "has no `until`");
    fault(
        "\"until\": null",
        "\"until\": \"2010-01-01\"",
        "ends before it begins",
    );
    fault(
        "\"2009-06-01T00:00:00Z\"",
        "\"2009-02-29\"",
        "which is no day",
    );
    fault(
        "RED-SULFUR-US-20100101-1",
        "RED-SULFUR-US-20100102-1",
        "its id is not RED-SULFUR-US-20100101-",
    );
    fault(
        "RED-REPORT-US-20120101-2",
        "RED-REPORT-US-20120101-1",
        "stands there twice",
    );
    fault(
        "\"retroactive_to\": \"2025-07-01\"",
        "\"retroactive_to\": \"2026-06-15\"",
        "is not retroactive",
    );
    fault(
        "\"supersedes\": [\"RED-FEE-US-20200101-1\"]",
        "\"supersedes\": [\"RED-FEE-US-20210101-1\"]",
        "there is no RED-FEE-US-20210101-1",
    );
    fault(
        "\"supersedes\": [\"RED-FEE-US-20200101-1\"]",
        "\"supersedes\": [\"RED-CREDIT-US-20250101-1\"]",
        "is about something else",
    );
    fault(
        "\"supersedes\": [\"RED-FEE-US-20200101-1\"]",
        "\"supersedes\": [\"RED-FEE-US-20260401-1\"]",
        "each take the other's place",
    );
    fault(
        "\"announced\": \"2009-06-01T00:00:00Z\"",
        "\"announced\": \"2262-04-11\"",
        "beyond the last day",
    );
    fault(
        "\"fallback\": \"RED-BLEND-US-20240101-1\"",
        "\"fallback\": \"RED-FEE-US-20200101-1\"",
        "is about something else",
    );
    fault(
        "\"on\": \"ACT-STAY-1\"",
        "\"on\": \"ACT-STAY-2\"",
        "is no act that could be lifted",
    );
    fault(
        "\"param\": \"share\"}]",
        "\"param\": \"shares\"}]",
        "no edition is about BLEND/US/shares",
    );
    fault("\"unit\": \"pct\"", "\"unit\": \"percent\"", "is no unit");
    fault("\"0.0162\"", "\"+0.0162\"", "no decimal number");
    fault("\"0.0162\"", "\"-\"", "no decimal number");
    fault("\"0.0162\"", "\"--1\"", "no decimal number");
    fault(
        "\"over\": \"unit\"",
        "\"over\": \"month\"",
        "a word that it cannot be",
    );
    fault(
        "\"param\": \"fuel-gas\"",
        "\"parameter\": \"fuel-gas\"",
        "has no `param`",
    );
    fault(
        "\"reading\": \"made up\"",
        "\"reading\": \"made up\", \"note\": \"x\"",
        "has `note`, which no row has",
    );
    fault(
        "[{\"dated\": \"constructed\", \"before\": \"2015-01-01\"}]",
        "[{\"dated\": \"constructed\"}]",
        "or every day does",
    );
}

/// Of three rules that each take the next one's place none would govern, and nobody would be told.
#[test]
fn rules_that_replace_each_other_in_a_ring_are_refused() {
    let mut ring = MADE_UP.to_string();
    for (row, before) in [
        ("RED-BLEND-US-20240101-1", "RED-BLEND-US-20270101-1"),
        ("RED-BLEND-US-20260101-1", "RED-BLEND-US-20240101-1"),
        ("RED-BLEND-US-20270101-1", "RED-BLEND-US-20260101-1"),
    ] {
        let old = MADE_UP
            .lines()
            .find(|line| line.contains(&format!("{{\"id\": \"{row}\"")))
            .unwrap();
        let (kept, _) = old.split_once("\"reading\"").unwrap();
        let new = format!("{kept}\"reading\": \"made up\", \"supersedes\": [\"{before}\"]}},");
        ring = ring.replacen(old, &new, 1);
    }
    let why = RulePack::parse(&ring).unwrap_err().to_string();
    assert!(why.contains("each take the other's place"), "{why}");
}

/// A short position is a negative number, and its limit holds at every moment and not on average.
#[test]
fn a_limit_may_be_negative_and_hold_at_every_moment() {
    let text = MADE_UP.replacen(
        "\"at_most\": \"0.0162\", \"unit\": \"pct\", \"over\": \"unit\"",
        "\"at_least\": \"-1000.5\", \"unit\": \"bbl\", \"over\": \"moment\"",
        1,
    );
    let pack = RulePack::parse(&text).unwrap();
    let rule = pack
        .read("RED-SULFUR-US-20100101-1", day("2026-01-01"))
        .unwrap();
    let RuleValue::Limit(limit) = &rule.value else {
        panic!("{rule:?}")
    };
    let unit = FigureUnit::Measured(MeasureUnitId::parse("bbl").unwrap());
    let short = Figure {
        digits: -10_005,
        decimals: 1,
        unit,
    };
    assert_eq!(
        (&limit.bound, limit.averaging),
        (&Bound::AtLeast(short), Averaging::AtAnyTime)
    );
}

/// G-REG-02: a pack fits a site only if every parameter that the site needs has a rule.
#[test]
fn a_site_whose_parameter_has_no_rule_is_told_which() {
    let pack = made_up();
    let now = ctx("2026-02-15", "2026-02-15");
    let needed = ["BLEND/US/share", "SULFUR/US/fuel-gas", "FEE/US/rate"].map(about);
    assert_eq!(pack.gaps(&needed, &now), []);
    let needed = ["BLEND/US/share", "BLEND/US/octane", "FEE/US-TX/rate"].map(about);
    let gaps = ["BLEND/US/octane", "FEE/US-TX/rate"].map(|what| NoRule::Missing(about(what)));
    assert_eq!(pack.gaps(&needed, &now), gaps);
}

#[test]
fn a_context_is_read_as_it_is_written() {
    let text = "{\"schema\": \"forl.rule-context.v1\", \"site\": \"site-a\", \"legal_entity\": \"owner-a\", \"jurisdictions\": [\"US\", \"US-TX\"], \
        \"constructed\": \"1998-05-01\", \"classes\": {\"small-refinery\": false}, \"valid_at\": \"2026-02-15\", \"known_at\": \"2026-02-14T18:00:00Z\"}";
    let read = RuleEvaluationContext::parse(text).unwrap();
    let mut wanted = ctx("2026-02-15", "2026-02-14");
    wanted.known_at = UtcInstant::parse("2026-02-14T18:00:00Z").unwrap();
    assert_eq!(read, wanted);
    let never = RuleEvaluationContext::parse(&text.replace("\"1998-05-01\"", "null")).unwrap();
    assert_eq!(
        never.facility_dates,
        BTreeMap::from([(FacilityDate::Constructed, None)])
    );
    for (from, to, wanted) in [
        ("\"known_at\"", "\"known\"", "has no `known_at`"),
        (
            "\"site\": \"site-a\"",
            "\"site\": \"site-a\", \"county\": \"x\"",
            "has `county`",
        ),
        (": false}", ": \"no\"}", "neither true nor false"),
        ("[\"US\", \"US-TX\"]", "[]", "nothing would bind it"),
    ] {
        let why = RuleEvaluationContext::parse(&text.replace(from, to)).unwrap_err();
        assert!(why.to_string().contains(wanted), "{why}");
    }
}

fn figure(digits: i64, decimals: u32) -> Figure {
    let unit = FigureUnit::Measured(MeasureUnitId::parse("frac").unwrap());
    Figure {
        digits,
        decimals,
        unit,
    }
}

/// Plan §29.4: a ceiling of 100.00 cents on 30 June 2026 is 101.43 cents on 1 July.
#[test]
fn ferc_index_2026() {
    let pack = RulePack::parse(US_2026).unwrap();
    let index = about("FERC_INDEX/US/multiplier");
    let governing = pack
        .edition_at(&index, &ctx("2026-07-01", "2026-07-01"))
        .unwrap();
    assert_eq!(
        governing.edition.value,
        RuleValue::Figure(figure(1_014_290, 6))
    );
    let ceiling =
        |valid: &str, known: &str| ceiling_on(&pack, &index, 10_000, 2025, &ctx(valid, known));
    assert_eq!(ceiling("2026-06-30", "2026-07-01"), Ok(10_000));
    assert_eq!(ceiling("2026-07-01", "2026-07-01"), Ok(10_143));
    assert_eq!(ceiling("2027-06-30", "2026-07-01"), Ok(10_143));
    // The index of the next year is not in the pack, and neither is that of the year before. No year is passed over.
    assert_eq!(
        ceiling("2027-07-01", "2027-07-01"),
        Err(NoRule::Missing(index.clone()))
    );
    let from_2024 = ceiling_on(
        &pack,
        &index,
        10_000,
        2024,
        &ctx("2026-07-01", "2026-07-01"),
    );
    assert_eq!(from_2024, Err(NoRule::Missing(index.clone())));
    // No ceiling is known for a year before the one that it was given for, nor for one that nobody can count.
    for (since, valid) in [
        (2027, "2026-07-01"),
        (2026, "2026-06-30"),
        (i64::MAX, "2026-07-01"),
        (1993, "2026-07-01"),
    ] {
        let found = ceiling_on(&pack, &index, 10_000, since, &ctx(valid, "2026-07-01"));
        assert_eq!(
            found,
            Err(NoRule::Missing(index.clone())),
            "{since} {valid}"
        );
    }
    // FERC replaces the index within its year: the ceiling of the days before stays, and the next year counts from the new one.
    let row = US_2026
        .lines()
        .find(|line| line.contains("RED-FERC_INDEX-US-20260701-1"))
        .unwrap();
    let first = row.trim_end_matches(',');
    let again = |id: &str, figure: &str, from: &str, until: &str, more: &str| {
        let other = first
            .replace("RED-FERC_INDEX-US-20260701-1", id)
            .replace("1.014290", figure)
            .replace(
                "\"effective\": \"2026-07-01\"",
                &format!("\"effective\": \"{from}\""),
            )
            .replace(
                "\"until\": \"2027-07-01\"",
                &format!("\"until\": \"{until}\""),
            )
            .replace(
                "\"announced\": \"2026-05-31\"",
                &format!("\"announced\": \"{from}\""),
            );
        assert_ne!(other, first);
        format!("{}{more}}}", other.strip_suffix('}').unwrap())
    };
    let new = again(
        "RED-FERC_INDEX-US-20270301-1",
        "1.020000",
        "2027-03-01",
        "2027-07-01",
        ", \"supersedes\": [\"RED-FERC_INDEX-US-20260701-1\"]",
    );
    let next = again(
        "RED-FERC_INDEX-US-20270701-1",
        "1.100000",
        "2027-07-01",
        "2028-07-01",
        "",
    );
    let replaced = RulePack::parse(&US_2026.replace(
        row,
        &format!("{first}, {new}, {next}{}", &row[first.len()..]),
    ))
    .unwrap();
    for (valid, want) in [
        ("2026-12-31", 10_143),
        ("2027-02-28", 10_143),
        ("2027-03-01", 10_200),
        ("2027-06-30", 10_200),
        ("2027-07-01", 11_220),
    ] {
        let found = ceiling_on(&replaced, &index, 10_000, 2025, &ctx(valid, "2027-12-31"));
        assert_eq!(found, Ok(want), "{valid}");
    }
    // In April 2026 nobody knew it.
    assert_eq!(
        ceiling("2026-07-01", "2026-04-30"),
        Err(NoRule::Missing(index.clone()))
    );
    // To the nearest hundredth of a cent, and half of one goes up.
    assert_eq!(next_ceiling(10_000, &figure(100_004, 5)), Some(10_000));
    assert_eq!(next_ceiling(10_000, &figure(100_005, 5)), Some(10_001));
    assert_eq!(next_ceiling(u64::MAX, &figure(2, 0)), None);
}

/// The limit in hundredths of a psi. `None`: the edition that governs names no number, but the winter's limit of each place.
fn vapour_pressure(
    pack: &RulePack,
    use_: &str,
    areas: &[&str],
    valid: &str,
    known: &str,
) -> Result<Option<i64>, NoRule> {
    let mut ctx = ctx(valid, known);
    ctx.product_use = Some(use_.into());
    for name in [
        "rvp-7.8-area",
        "rfg-area",
        "sip-fuel-area",
        "no-ethanol-allowance",
    ] {
        ctx.classes.insert(name.into(), areas.contains(&name));
    }
    let governing = pack.edition_at(&about("RVP/US/summer-rvp"), &ctx)?;
    match &governing.edition.value {
        RuleValue::Limit(limit) => match &limit.bound {
            Bound::AtMost(figure) => Ok(Some(figure.digits * 10_i64.pow(2 - figure.decimals))),
            other => panic!("{other:?}"),
        },
        _ => Ok(None),
    }
}

/// Plan §30.6 (DR-G G-03): each letter of the EPA is an edition of its own, nobody reads one before it was written, and afterwards the regulation binds again.
#[test]
fn the_fuel_waivers_of_2026() {
    let pack = RulePack::parse(US_2026).unwrap();
    let plain: &[&str] = &[];
    // The regulation, as it stood before the first letter.
    for (use_, areas, wanted) in [
        ("gasoline-e0", plain, 900),
        ("gasoline-e10", plain, 1_000),
        ("gasoline-e15", plain, 900),
        ("gasoline-e10", &["no-ethanol-allowance"], 900),
        ("gasoline-e0", &["rvp-7.8-area"], 780),
        ("gasoline-e10", &["rvp-7.8-area"], 880),
        ("gasoline-e10", &["rfg-area"], 740),
    ] {
        let known = vapour_pressure(&pack, use_, areas, "2026-07-04", "2026-03-24");
        assert_eq!(known, Ok(Some(wanted)), "{use_} {areas:?}");
        // With the letters it is one gasoline for the whole country: 9.0 psi, and 10 psi with 9 to 15 percent of ethanol.
        let one = if use_ == "gasoline-e0" { 900 } else { 1_000 };
        let waived = vapour_pressure(&pack, use_, areas, "2026-07-04", "2026-06-30");
        assert_eq!(waived, Ok(Some(one)), "{use_} {areas:?}");
    }
    // The letter for 4 July is of 29 June. When that day began, nobody had it.
    let area: &[&str] = &["rvp-7.8-area"];
    let e10 = |valid: &str, known: &str| vapour_pressure(&pack, "gasoline-e10", area, valid, known);
    assert_eq!(e10("2026-07-04", "2026-06-29"), Ok(Some(880)));
    // While it holds, nobody has to say what area they are in. Before that they do.
    let anywhere = |known: &str| {
        let mut ctx = ctx("2026-07-04", known);
        ctx.product_use = Some("gasoline-e10".into());
        id_at(&pack, "RVP/US/summer-rvp", &ctx)
    };
    assert_eq!(anywhere("2026-06-30").unwrap(), "RED-RVP-US-20260630-2");
    let why = anywhere("2026-06-29").unwrap_err();
    assert!(matches!(why, NoRule::Unstated { .. }), "{why:?}");
    // Every day from 1 May to 31 August is covered by exactly one letter.
    let mut moment = day("2026-05-01");
    while moment < day("2026-09-01") {
        let mut now = ctx("2026-05-01", "2026-12-30");
        now.valid_at = moment;
        now.product_use = Some("gasoline-e10".into());
        now.classes.extend(
            [
                "rvp-7.8-area",
                "rfg-area",
                "sip-fuel-area",
                "no-ethanol-allowance",
            ]
            .map(|name| (name.to_string(), false)),
        );
        let governing = pack.edition_at(&about("RVP/US/summer-rvp"), &now).unwrap();
        assert!(
            governing
                .edition
                .source
                .document
                .starts_with("EPA, National Fuel Waiver"),
            "{moment:?}"
        );
        moment = UtcInstant(moment.0 + 86_400_000_000_000);
    }
    // In September the winter's limits of each place, and after the season none.
    assert_eq!(e10("2026-09-01", "2026-09-01"), Ok(None));
    assert_eq!(
        e10("2026-09-16", "2026-09-16"),
        Err(NoRule::Missing(about("RVP/US/summer-rvp")))
    );
    // Before the letter of 20 August they ran out in August: 1 September then falls back to the regulation.
    assert_eq!(e10("2026-09-01", "2026-08-20"), Ok(Some(880)));
}

/// After 17 September the EPA went on for single states, letter by letter: Texas to 1 October, California to 31 October, Arizona into the next year.
#[test]
fn the_state_fuels_of_2026() {
    let pack = RulePack::parse(US_2026).unwrap();
    let asked = |state: &str, valid: &str, known: &str| {
        let mut ctx = ctx(valid, known);
        ctx.product_use = Some("gasoline-e10".into());
        ctx.classes.insert("sip-fuel-area".into(), true);
        for name in ["in-texas", "in-california", "in-arizona"] {
            ctx.classes.insert(name.into(), name == state);
        }
        let governing = pack.edition_at(&about("RVP/US/state-fuel"), &ctx).unwrap();
        match &governing.edition.value {
            RuleValue::Lifted => "lifted",
            RuleValue::Duty(words) if words.starts_with("the limits of ASTM") => "table",
            RuleValue::Duty(_) => "state plan",
            other => panic!("{other:?}"),
        }
    };
    let now = "2026-12-30";
    for state in ["in-texas", "in-california", "in-arizona", "in-ohio"] {
        assert_eq!(asked(state, "2026-03-24", now), "state plan");
        assert_eq!(asked(state, "2026-03-25", now), "lifted");
        assert_eq!(asked(state, "2026-09-17", now), "lifted");
        let after = if state == "in-ohio" {
            "state plan"
        } else {
            "table"
        };
        assert_eq!(asked(state, "2026-09-18", now), after, "{state}");
    }
    for (state, last, next) in [
        ("in-texas", "2026-10-01", "2026-10-02"),
        ("in-california", "2026-10-31", "2026-11-01"),
        ("in-arizona", "2027-01-15", "2027-01-16"),
    ] {
        assert_eq!(asked(state, last, now), "table", "{state}");
        assert_eq!(asked(state, next, now), "state plan", "{state}");
    }
    // Arizona on Christmas Eve is a matter of the letter of 2 December, and New Year's Eve of the one of 21 December.
    assert_eq!(
        asked("in-arizona", "2026-12-24", "2026-12-02"),
        "state plan"
    );
    assert_eq!(asked("in-arizona", "2026-12-24", "2026-12-03"), "table");
    assert_eq!(
        asked("in-arizona", "2026-12-31", "2026-12-21"),
        "state plan"
    );
    assert_eq!(asked("in-arizona", "2026-12-31", "2026-12-22"), "table");
}

/// Plan §30.3 (DR-G G-04, G-07).
#[test]
fn the_shipping_waiver_and_the_credit_of_2026() {
    let pack = RulePack::parse(US_2026).unwrap();
    let vessel = |valid: &str, known: &str| {
        id_at(&pack, "JONES_ACT/US/coastwise-vessel", &ctx(valid, known)).unwrap()
    };
    assert_eq!(
        vessel("2026-03-16", "2026-12-30"),
        "RED-JONES_ACT-US-19200605-1"
    );
    assert_eq!(
        vessel("2026-06-01", "2026-04-24"),
        "RED-JONES_ACT-US-19200605-1"
    );
    assert_eq!(
        vessel("2026-06-01", "2026-04-25"),
        "RED-JONES_ACT-US-20260518-1"
    );
    // The third extension of 13 November runs into the next year. Until that day was over, everybody had to plan with American ships again.
    assert_eq!(
        vessel("2026-12-30", "2026-11-13"),
        "RED-JONES_ACT-US-19200605-1"
    );
    // Since August the waiver holds for a voyage that was approved. The law binds every other one, and who does not say which it is gets no answer.
    let asked = |valid: &str, known: &str, approved: Option<bool>| {
        let mut ctx = ctx(valid, known);
        ctx.classes
            .extend(approved.map(|is| ("approved-foreign-vessel".to_string(), is)));
        id_at(&pack, "JONES_ACT/US/coastwise-vessel", &ctx)
    };
    for (valid, known, extension) in [
        ("2026-09-01", "2026-08-14", "RED-JONES_ACT-US-20260817-1"),
        ("2026-12-30", "2026-11-14", "RED-JONES_ACT-US-20261116-1"),
    ] {
        assert_eq!(asked(valid, known, Some(true)).unwrap(), extension);
        assert_eq!(
            asked(valid, known, Some(false)).unwrap(),
            "RED-JONES_ACT-US-19200605-1"
        );
        let why = asked(valid, known, None).unwrap_err();
        assert!(
            matches!(&why, NoRule::Unstated { rule, .. } if rule == extension),
            "{why}"
        );
    }
    assert_eq!(
        vessel("2027-02-15", "2026-12-30"),
        "RED-JONES_ACT-US-19200605-1"
    );

    let credit = |use_: &str, valid: &str, known: &str| {
        let mut ctx = ctx(valid, known);
        ctx.product_use = Some(use_.into());
        let governing = pack.edition_at(&about("45Z/US/amount-with-wages"), &ctx)?;
        match &governing.edition.value {
            RuleValue::Figure(figure) => Ok(figure.digits),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(credit("aviation-fuel", "2026-02-01", "2025-07-04"), Ok(175));
    assert_eq!(credit("aviation-fuel", "2026-02-01", "2025-07-05"), Ok(100));
    assert_eq!(credit("aviation-fuel", "2025-12-31", "2026-12-30"), Ok(175));
    assert_eq!(credit("road-fuel", "2026-02-01", "2026-02-01"), Ok(100));
    // The law of 2025 lets it run two years longer.
    let nothing = Err(NoRule::Missing(about("45Z/US/amount-with-wages")));
    assert_eq!(credit("road-fuel", "2029-01-01", "2025-07-04"), nothing);
    assert_eq!(credit("road-fuel", "2029-01-01", "2025-07-05"), Ok(100));
    assert_eq!(credit("road-fuel", "2030-01-01", "2026-12-30"), nothing);
}

/// Every row of the pack that ships names its publication and its paragraph, and says who read it there.
#[test]
fn every_edition_has_its_source_and_its_days() {
    let pack = RulePack::parse(US_2026).unwrap();
    assert_eq!(pack.editions().len(), 51);
    let mut ids = BTreeSet::new();
    for one in pack.editions() {
        assert!(!one.source.document.is_empty() && !one.source.paragraph.is_empty());
        assert_eq!(one.seen.announced, one.seen.recorded);
        assert!(one.until.is_none_or(|end| one.starts() < end));
        assert_ne!(one.reading, Reading::MadeUp);
        ids.insert(one.id.as_str());
    }
    let unread = pack
        .editions()
        .iter()
        .filter(|one| one.reading == Reading::Secondary);
    let unread: BTreeSet<_> = unread.map(|one| one.what.program.as_str()).collect();
    assert_eq!(unread, ["FERC_INDEX", "JONES_ACT"].into());
}

/// SplitMix64: the same numbers for the same seed.
fn luck(mut seed: u64) -> impl FnMut() -> u64 {
    move || {
        seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = (seed ^ (seed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The pack without the rules that are to come anyway, so that all that comes is drawn.
fn blend_of_2026() -> RulePack {
    let kept = MADE_UP.lines().filter(|line| {
        ![
            "RED-BLEND-US-20260701-1",
            "RED-BLEND-US-20270101-1",
            "ACT-STAY-1",
            "ACT-LIFT-1",
        ]
        .iter()
        .any(|id| line.contains(&format!("\"id\": \"{id}\"")))
    });
    RulePack::parse(&kept.collect::<Vec<_>>().join("\n")).unwrap()
}

/// Plan §30.2: a proposal, a lead time, then a final rule or a stay. Who decides in that world reads each on its day, and no day earlier.
#[test]
fn made_up_changes_are_announced_like_any_others() {
    let (base, process) = (blend_of_2026(), RegulatoryProcess::parse(PROCESS).unwrap());
    let (from, until) = (day("2027-01-01"), day("2047-01-01"));
    let world = process.draw(&base, from, until, luck(7)).unwrap();
    assert_eq!(process.draw(&base, from, until, luck(7)).unwrap(), world);
    assert_ne!(process.draw(&base, from, until, luck(8)).unwrap(), world);
    let drawn =
        |e: &&forl_rulebook::gazette::RuleEdition| e.source.document.contains("a made-up process");
    let (mut finals, mut proposals, mut stays) = (0, 0, 0);
    for one in world.editions().iter().filter(drawn) {
        assert_eq!(one.reading, Reading::MadeUp);
        let known = one.seen.announced;
        assert!(from < known && known <= one.effective);
        // The day before it is announced the world looks as if it did not exist, for whatever day one asks.
        let mut then = ctx("2027-01-01", "2027-01-01");
        (then.valid_at, then.known_at) = (one.effective, UtcInstant(known.0 - 1));
        assert_ne!(id_at(&world, "BLEND/US/share", &then).unwrap(), one.id);
        assert!(matches!(
            world.read(&one.id, then.known_at),
            Err(NoRule::Early(..))
        ));
        then.known_at = one.effective;
        let governing = world.edition_at(&one.what, &then).unwrap();
        match (one.proposed, governing.edition.id == one.id) {
            (true, false) => proposals += 1,
            (false, true) => finals += 1,
            (false, false) => {
                let stay = Edge::StayedFor(format!("STAY-{}", one.id));
                assert_eq!(governing.via, [stay]);
                assert!(governing.edition.effective < one.effective);
                stays += 1;
            }
            (true, true) => panic!("a proposal governs: {}", one.id),
        }
    }
    // Twenty years have forty reviews. About half of them propose something, and a fifth of that is dropped.
    assert!(
        finals >= 5 && stays >= 1 && proposals > finals + stays,
        "{finals} {stays} {proposals}"
    );
}

/// Every review takes four draws, so another course of events has the same luck later on. And the shares are those of the process.
#[test]
fn the_draws_of_a_made_up_process() {
    let base = blend_of_2026();
    let (from, until) = (day("2027-01-01"), day("2227-01-01"));
    let mut seen = Vec::new();
    for (dropped, stayed) in [(2_000, 3_000), (0, 0), (10_000, 0), (0, 10_000)] {
        let text = PROCESS
            .replace(
                "\"dropped_per_10000\": 2000",
                &format!("\"dropped_per_10000\": {dropped}"),
            )
            .replace(
                "\"stayed_per_10000\": 3000",
                &format!("\"stayed_per_10000\": {stayed}"),
            );
        let process = RegulatoryProcess::parse(&text).unwrap();
        let (mut count, mut next) = (0, luck(11));
        let world = process.draw(&base, from, until, || {
            count += 1;
            next()
        });
        let world = world.unwrap();
        let drawn = world
            .editions()
            .iter()
            .filter(|e| e.source.document.contains("a made-up process"));
        let (proposals, finals): (Vec<_>, Vec<_>) = drawn.partition(|e| e.proposed);
        seen.push((count, proposals.len(), finals.len()));
    }
    // 73,048 days are 405 reviews and a rest.
    assert!(
        seen.iter().all(|(count, _, _)| *count == 4 * 405),
        "{seen:?}"
    );
    let [
        (_, mixed, some),
        (_, all, every),
        (_, _, none),
        (_, stuck, stopped),
    ] = seen[..]
    else {
        panic!("four worlds")
    };
    assert_eq!((none, every, stopped), (0, all, stuck));
    // A fifth is dropped, give or take four standard errors.
    let share = 1.0 - some as f64 / mixed as f64;
    assert!(
        (share - 0.2).abs() < 4.0 * (0.16 / mixed as f64).sqrt(),
        "{share} of {mixed}"
    );
    // Where every rule is stayed it stays in its first state, and half of the reviews propose to leave that.
    let left = stuck as f64 / 405.0;
    assert!(
        (left - 0.5).abs() < 4.0 * (0.25_f64 / 405.0).sqrt(),
        "{left}"
    );
}

#[test]
fn a_process_that_cannot_run_is_refused() {
    for (from, to, wanted) in [
        (
            "\"every_days\": 180",
            "\"every_days\": 149",
            "before the last one is in force",
        ),
        (
            "\"start\": \"eleven\"",
            "\"start\": \"twelve\"",
            "is no state of it",
        ),
        ("{\"eleven\": 1}", "{\"twelve\": 1}", "leads nowhere"),
        (
            "{\"eleven\": 1}",
            "{\"eleven\": 1, \"twelve\": 1}",
            "has `twelve`",
        ),
        (
            "\"stayed_per_10000\": 3000",
            "\"stayed_per_10000\": 10001",
            "more than 10,000",
        ),
        (
            "\"weight\": 3}, {\"days\": 90, \"weight\": 1}",
            "\"weight\": 0}",
            "how long a proposal takes",
        ),
        (
            "{\"eleven\": 1}",
            "{\"eleven\": 18446744073709551615, \"fifteen\": 18446744073709551615}",
            "more than can be counted",
        ),
        (
            "\"weight\": 3}, {\"days\": 90, \"weight\": 1}",
            "\"weight\": 18446744073709551615}, {\"days\": 90, \"weight\": 1}",
            "more than can be counted",
        ),
        (
            "\"every_days\": 180",
            "\"every_days\": -180",
            "no whole number",
        ),
        ("\"15.00\"", "\"15.\"", "no decimal number"),
    ] {
        assert!(PROCESS.contains(from), "{from}");
        let why = RegulatoryProcess::parse(&PROCESS.replace(from, to)).unwrap_err();
        assert!(why.to_string().contains(wanted), "{to}: {why}");
    }
    let process =
        RegulatoryProcess::parse(&PROCESS.replace("RED-BLEND-US-20260101-1", "RED-X")).unwrap();
    let why = process
        .draw(&made_up(), day("2027-01-01"), day("2028-01-01"), luck(1))
        .unwrap_err();
    assert!(why.to_string().contains("there is no RED-X"), "{why}");
    // A rule with an exception: what is drawn in its place would hold for everybody.
    let row = "\"paragraph\": \"4(b)\", ";
    let some = MADE_UP.replacen(
        row,
        &format!("{row}\"applies_when\": [{{\"class\": \"small-refinery\", \"member\": false}}], "),
        1,
    );
    assert_ne!(some, MADE_UP);
    let some = RulePack::parse(&some).unwrap();
    let process = RegulatoryProcess::parse(PROCESS).unwrap();
    let why = process
        .draw(&some, day("2027-01-01"), day("2028-01-01"), luck(1))
        .unwrap_err();
    assert!(why.to_string().contains("holds for some only"), "{why}");
}
