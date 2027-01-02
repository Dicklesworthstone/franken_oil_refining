//! A pack's JSON, read strictly: every field is known, and every row names its publication and its paragraph.

use super::{
    Act, ActKind, Averaging, Bound, Citation, Condition, FacilityDate, Figure, FigureUnit, Grant,
    LimitSpec, Proposition, Reading, RuleEdition, RuleEvaluationContext, RulePack, RuleValue, Seen,
};
use forl_qty::{CurrencyId, MeasureUnitId};
use forl_types::{Digest32, FieldError, JsonFields as Fields, JsonValue, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};

/// Why a pack or a context cannot be read: the row, and what is wrong in it.
pub type PackError = FieldError;

pub(super) type R<T> = Result<T, PackError>;

/// When something said on this day was known: if the hour is not stated, once the day is over. Before that it would be hindsight.
fn said(o: &mut Fields<'_>, k: &str) -> R<UtcInstant> {
    let hour = o.peek(k).and_then(|day| day.as_str());
    let hour = hour.is_some_and(|day| day.contains('T'));
    let day = o.day(k)?;
    let over = if hour { 0 } else { 86_400_000_000_000 };
    match day.0.checked_add(over) {
        Some(moment) => Ok(UtcInstant(moment)),
        None => o.fail(format!(
            "`{k}` lies beyond the last day that can be counted"
        )),
    }
}

/// The field has to stand there. `null` says that there is none.
fn day_or_null(o: &mut Fields<'_>, k: &str) -> R<Option<UtcInstant>> {
    match o.peek(k) {
        Some(JsonValue::Null) => o.need(k).map(|_| None),
        _ => o.day(k).map(Some),
    }
}

pub(super) fn bad<T>(row: &str, what: impl Into<String>) -> R<T> {
    Err(PackError::new(row, what))
}

fn proposition(mut o: Fields<'_>) -> R<Proposition> {
    let what = Proposition::new(
        &o.text("program")?,
        &o.text("jurisdiction")?,
        &o.text("param")?,
    );
    o.finish()?;
    Ok(what)
}

fn figure(o: &mut Fields<'_>, k: &str) -> R<Figure> {
    let (text, unit) = (o.text(k)?, o.text("unit")?);
    let size = text.strip_prefix('-').unwrap_or(&text);
    let (whole, part) = size.split_once('.').unwrap_or((size, ""));
    let digits = format!("{whole}{part}");
    let plain = !whole.is_empty()
        && !text.ends_with('.')
        && digits.len() < 19
        && digits.bytes().all(|b| b.is_ascii_digit());
    let Some(digits) = digits.parse::<i64>().ok().filter(|_| plain) else {
        return o.fail(format!("`{k}` is {text:?}, which is no decimal number"));
    };
    let measured = |text: &str| MeasureUnitId::parse(text).ok();
    let price = || {
        let (money, per) = unit.split_once('/')?;
        Some(FigureUnit::Price(
            CurrencyId::parse(money).ok()?,
            measured(per)?,
        ))
    };
    let Some(unit) = measured(&unit).map(FigureUnit::Measured).or_else(price) else {
        return o.fail(format!("{unit:?} is no unit"));
    };
    Ok(Figure {
        digits: if text.starts_with('-') {
            -digits
        } else {
            digits
        },
        decimals: part.len() as u32,
        unit,
    })
}

fn bound(o: &mut Fields<'_>) -> R<Bound> {
    match o.peek("at_least").is_some() {
        true => figure(o, "at_least").map(Bound::AtLeast),
        false => figure(o, "at_most").map(Bound::AtMost),
    }
}

fn limit(o: &mut Fields<'_>) -> R<LimitSpec> {
    let quantity = o.text("quantity")?;
    let averaging = match o.opt("rolling_days", Fields::count)? {
        Some(days) => match u32::try_from(days) {
            Ok(days) if days > 0 => Averaging::RollingDays(days),
            _ => return o.fail("`rolling_days` is no number of days"),
        },
        None => {
            let words = [
                ("unit", Averaging::PerUnit),
                ("batch", Averaging::PerBatch),
                ("year", Averaging::Annual),
                ("moment", Averaging::AtAnyTime),
            ];
            o.pick("over", &words)?
        }
    };
    let row = format!("{} cap", o.row());
    let cap = match o.opt("cap", Fields::need)? {
        None => None,
        Some(json) => {
            let mut inner = Fields::open(&row, json)?;
            let cap = bound(&mut inner)?;
            inner.finish()?;
            Some(cap)
        }
    };
    Ok(LimitSpec {
        quantity,
        bound: bound(o)?,
        averaging,
        cap,
    })
}

pub(super) fn value(mut o: Fields<'_>) -> R<RuleValue> {
    let value = match o.text("kind")?.as_str() {
        "figure" => RuleValue::Figure(figure(&mut o, "figure")?),
        "limit" => RuleValue::Limit(limit(&mut o)?),
        "duty" => RuleValue::Duty(o.text("duty")?),
        "lifted" => RuleValue::Lifted,
        other => return o.fail(format!("{other:?} is no kind of value")),
    };
    o.finish()?;
    Ok(value)
}

const FACILITY_DATES: [(&str, FacilityDate); 3] = [
    ("constructed", FacilityDate::Constructed),
    ("modified", FacilityDate::Modified),
    ("reconstructed", FacilityDate::Reconstructed),
];

fn condition(mut o: Fields<'_>) -> R<Condition> {
    let one = if o.peek("product_use").is_some() {
        let uses: BTreeSet<_> = o.texts("product_use")?.into_iter().collect();
        if uses.is_empty() {
            return o.fail("names no use of a product");
        }
        Condition::ProductUse(uses)
    } else if o.peek("class").is_some() {
        Condition::Class {
            name: o.text("class")?,
            member: o.flag("member")?,
        }
    } else {
        let which = o.pick("dated", &FACILITY_DATES)?;
        let (from, before) = (o.opt("from", Fields::day)?, o.opt("before", Fields::day)?);
        if from.is_none() && before.is_none()
            || from
                .zip(before)
                .is_some_and(|(from, before)| from >= before)
        {
            return o.fail("no day lies within its bounds, or every day does");
        }
        Condition::Dated {
            which,
            from,
            before,
        }
    };
    o.finish()?;
    Ok(one)
}

/// What every row of a pack has: when it could be known, where it stands, and who read it there.
fn known(o: &mut Fields<'_>, as_announced: bool) -> R<(Seen, Citation, Reading)> {
    let announced = said(o, "announced")?;
    let recorded = match o.opt("recorded", said)? {
        Some(day) => day,
        None if as_announced => announced,
        None => return o.fail("does not say when it was recorded, and neither does the pack"),
    };
    let source = Citation {
        document: o.text("document")?,
        paragraph: o.text("paragraph")?,
    };
    let words = [
        ("primary", Reading::Primary),
        ("secondary", Reading::Secondary),
        ("made up", Reading::MadeUp),
    ];
    let reading = o.pick("reading", &words)?;
    Ok((
        Seen {
            announced,
            recorded,
        },
        source,
        reading,
    ))
}

/// The first day in force and the first one no more. A rule may come into force when the days that it governs are over: those began on `governs_from`.
fn span(
    o: &mut Fields<'_>,
    governs_from: Option<UtcInstant>,
) -> R<(UtcInstant, Option<UtcInstant>)> {
    let (effective, until) = (o.day("effective")?, day_or_null(o, "until")?);
    match until.is_some_and(|end| end <= governs_from.unwrap_or(effective)) {
        true => o.fail("ends before it begins"),
        false => Ok((effective, until)),
    }
}

pub(super) fn edition(mut o: Fields<'_>, as_announced: bool, digest: Digest32) -> R<RuleEdition> {
    let id = o.text("id")?;
    o.rename(&id);
    let what = Proposition::new(
        &o.text("program")?,
        &o.text("jurisdiction")?,
        &o.text("param")?,
    );
    let day: String = match o.peek("effective").and_then(|day| day.as_str()) {
        Some(day) => day.chars().take(10).filter(|c| *c != '-').collect(),
        None => String::new(),
    };
    let retroactive_to = o.opt("retroactive_to", Fields::day)?;
    let (effective, until) = span(&mut o, retroactive_to)?;
    let head = format!("RED-{}-{}-{day}-", what.program, what.jurisdiction);
    let number = id.strip_prefix(&head).unwrap_or_default();
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return o.fail(format!("its id is not {head} and a number"));
    }
    if retroactive_to.is_some_and(|day| day >= effective) {
        return o.fail("what it governs from the day it is in force on is not retroactive");
    }
    let (seen, source, reading) = known(&mut o, as_announced)?;
    let row = o.row().to_owned();
    let edition = RuleEdition {
        id,
        what,
        value: value(Fields::open(&row, o.need("value")?)?)?,
        effective,
        retroactive_to,
        until,
        seen,
        proposed: o.opt("proposed", Fields::flag)?.unwrap_or(false),
        applies_when: o.each("applies_when", condition)?,
        supersedes: o.texts("supersedes")?,
        refers_to: o.each("refers_to", proposition)?,
        source,
        reading,
        digest,
    };
    o.finish()?;
    Ok(edition)
}

pub(super) fn act(mut o: Fields<'_>, as_announced: bool) -> R<Act> {
    let id = o.text("id")?;
    o.rename(&id);
    let (effective, until) = span(&mut o, None)?;
    let (seen, source, reading) = known(&mut o, as_announced)?;
    let act = Act {
        id,
        kind: o.pick(
            "kind",
            &[
                ("stay", ActKind::Stay),
                ("vacatur", ActKind::Vacatur),
                ("lift", ActKind::Lift),
            ],
        )?,
        on: o.text("on")?,
        scope: o.each("scope", condition)?,
        fallback: o.opt("fallback", Fields::text)?,
        effective,
        until,
        seen,
        source,
        reading,
    };
    if act.kind == ActKind::Lift && act.fallback.is_some() {
        return o.fail("what ends an act has no rule of its own to put in its place");
    }
    o.finish()?;
    Ok(act)
}

fn grant(mut o: Fields<'_>, as_announced: bool) -> R<Grant> {
    let id = o.text("id")?;
    o.rename(&id);
    let (effective, until) = span(&mut o, None)?;
    let (seen, source, reading) = known(&mut o, as_announced)?;
    let grant = Grant {
        id,
        holder: o.text("holder")?,
        authorization: o.pick("kind", &[("exemption", false), ("authorization", true)])?,
        covers: o.each("covers", proposition)?,
        effective,
        until,
        seen,
        source,
        reading,
    };
    if grant.covers.is_empty() {
        return o.fail("covers nothing");
    }
    o.finish()?;
    Ok(grant)
}

/// Rows in the order of their ids. An id may stand there once.
fn sorted<T>(mut rows: Vec<T>, id: impl Fn(&T) -> &str) -> R<Vec<T>> {
    rows.sort_by(|a, b| id(a).cmp(id(b)));
    match rows.windows(2).find(|two| id(&two[0]) == id(&two[1])) {
        Some(two) => bad(id(&two[0]), "stands there twice"),
        None => Ok(rows),
    }
}

impl RulePack {
    /// Read a pack (`forl.rule-pack.v1`). The order of its rows does not matter.
    pub fn parse(text: &str) -> Result<Self, PackError> {
        let json = match JsonValue::parse(text) {
            Ok(json) => json,
            Err(why) => return bad("the pack", why.to_string()),
        };
        let mut root = Fields::open("the pack", &json)?;
        if root.text("schema")? != "forl.rule-pack.v1" {
            return root.fail("is no forl.rule-pack.v1");
        }
        let name = root.text("name")?;
        let as_announced = root.flag("recorded_as_announced")?;
        let mut editions = Vec::new();
        for row in root.list("editions")? {
            let digest = Digest32::of("forl.rule-edition.v1", row.render().as_bytes());
            editions.push(edition(
                Fields::open("an edition", row)?,
                as_announced,
                digest,
            )?);
        }
        let pack = Self {
            name,
            editions,
            acts: root.each("acts", |row| act(row, as_announced))?,
            grants: root.each("grants", |row| grant(row, as_announced))?,
        };
        root.finish()?;
        pack.in_order()
    }

    /// The pack with its rows in the order of their ids, if it holds together.
    pub(super) fn in_order(mut self) -> R<Self> {
        self.editions = sorted(self.editions, |row| &row.id)?;
        self.acts = sorted(self.acts, |row| &row.id)?;
        self.grants = sorted(self.grants, |row| &row.id)?;
        self.holds_together()?;
        Ok(self)
    }

    /// Every id that a row names is there, and stands for the same proposition.
    fn holds_together(&self) -> R<()> {
        let same = |row: &str, id: &str, what: &Proposition| match self.edition(id) {
            Some(other) if other.what == *what => Ok(()),
            Some(_) => bad(row, format!("{id} is about something else")),
            None => bad(row, format!("there is no {id}")),
        };
        for one in &self.editions {
            for id in &one.supersedes {
                same(&one.id, id, &one.what)?;
            }
            // Whatever it goes before, directly or through others, may not go before it.
            let (mut open, mut been) = (vec![one], BTreeSet::new());
            while let Some(next) = open.pop() {
                for id in &next.supersedes {
                    if *id == one.id {
                        let what = format!("it and {} would each take the other's place", next.id);
                        return bad(&one.id, what);
                    }
                    if been.insert(id) {
                        open.extend(self.edition(id));
                    }
                }
            }
        }
        for act in &self.acts {
            match act.kind {
                ActKind::Lift
                    if self
                        .acts
                        .iter()
                        .any(|on| on.id == act.on && on.kind != ActKind::Lift) => {}
                ActKind::Lift => {
                    return bad(
                        &act.id,
                        format!("{} is no act that could be lifted", act.on),
                    );
                }
                _ => match self.edition(&act.on) {
                    None => return bad(&act.id, format!("there is no {}", act.on)),
                    Some(on) => act
                        .fallback
                        .iter()
                        .try_for_each(|id| same(&act.id, id, &on.what))?,
                },
            }
        }
        for grant in &self.grants {
            for what in &grant.covers {
                if !self.editions.iter().any(|one| one.what == *what) {
                    return bad(&grant.id, format!("no edition is about {what}"));
                }
            }
        }
        Ok(())
    }
}

impl RuleEvaluationContext {
    /// Read a context (`forl.rule-context.v1`).
    pub fn parse(text: &str) -> Result<Self, PackError> {
        let json = match JsonValue::parse(text) {
            Ok(json) => json,
            Err(why) => return bad("the context", why.to_string()),
        };
        let mut o = Fields::open("the context", &json)?;
        if o.text("schema")? != "forl.rule-context.v1" {
            return o.fail("is no forl.rule-context.v1");
        }
        let mut facility_dates = BTreeMap::new();
        for (name, which) in FACILITY_DATES {
            if o.peek(name).is_some() {
                facility_dates.insert(which, day_or_null(&mut o, name)?);
            }
        }
        let mut classes = BTreeMap::new();
        if let Some(stated) = o.opt("classes", Fields::need)? {
            let mut inner = Fields::open("the context's classes", stated)?;
            for name in inner.names() {
                classes.insert(name.to_string(), inner.flag(name)?);
            }
        }
        let ctx = Self {
            site: o.text("site")?,
            legal_entity: o.text("legal_entity")?,
            jurisdictions: o.texts("jurisdictions")?.into_iter().collect(),
            facility_dates,
            product_use: o.opt("product_use", Fields::text)?,
            classes,
            grants: o.texts("grants")?.into_iter().collect(),
            valid_at: o.day("valid_at")?,
            known_at: o.day("known_at")?,
        };
        if ctx.jurisdictions.is_empty() {
            return o.fail("names no jurisdiction, so nothing would bind it");
        }
        o.finish()?;
        Ok(ctx)
    }
}
