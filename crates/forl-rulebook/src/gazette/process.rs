//! Made-up changes of a rule, for a world that goes on beyond today (plan §30.2, "The policy process").
//!
//! At every review the rule may move to another state. That is proposed first, and after a while it becomes final, unless it is dropped. A court may stay what became
//! final. All of it goes into a pack as editions and acts that say `made up`, with the days on which they are announced, so who decides in that world reads them there
//! like any others. The law by which they were drawn stands in no pack, and nobody who plays is shown it.

use super::read::{R, act, bad, edition, value};
use super::{RulePack, within};
use forl_types::{CivilDate, Digest32, JsonFields as Fields, JsonValue, UtcInstant};

const DAY: i64 = 86_400_000_000_000;
/// The denominator of the chances that a proposal is dropped and that a rule is stayed.
const ALL: u64 = 10_000;

#[derive(Clone, Debug)]
struct PolicyState {
    name: String,
    value: JsonValue,
    /// A weight for each state, this one among them: then the review changes nothing.
    next: Vec<u64>,
}

/// How a rule moves between states (`forl.rule-process.v1`).
#[derive(Clone, Debug)]
pub struct RegulatoryProcess {
    name: String,
    /// The edition that governs when it begins, and the state that this edition is.
    from: String,
    start: usize,
    states: Vec<PolicyState>,
    every_days: u64,
    /// Days from the proposal to the final rule, each with its weight.
    lead: Vec<(u64, u64)>,
    in_force_after_days: u64,
    dropped: u64,
    stayed: u64,
}

/// The place that a draw falls on, if each has its weight. The weights are not all zero.
fn pick(weights: impl Iterator<Item = u64> + Clone, draw: u64) -> usize {
    let all: u128 = weights.clone().map(u128::from).sum();
    let mut left = (u128::from(draw) * all) >> 64;
    let mut place = 0;
    for weight in weights {
        if left < u128::from(weight) {
            break;
        }
        left -= u128::from(weight);
        place += 1;
    }
    place
}

/// Does the sum of these weights fit, so that [`pick`] can count with it?
fn counted<'a>(mut weights: impl Iterator<Item = &'a u64>) -> bool {
    weights
        .try_fold(0_u64, |sum, weight| sum.checked_add(*weight))
        .is_some()
}

fn happens(chance: u64, draw: u64) -> bool {
    pick([chance, ALL - chance].into_iter(), draw) == 0
}

fn text(value: impl Into<String>) -> JsonValue {
    JsonValue::String(value.into())
}

fn object(members: &[(&str, JsonValue)]) -> JsonValue {
    let members = members
        .iter()
        .map(|(name, value)| ((*name).into(), value.clone()));
    JsonValue::Object(members.collect())
}

impl RegulatoryProcess {
    pub fn parse(json: &str) -> R<Self> {
        let json = match JsonValue::parse(json) {
            Ok(json) => json,
            Err(why) => return bad("the process", why.to_string()),
        };
        let mut o = Fields::open("the process", &json)?;
        if o.text("schema")? != "forl.rule-process.v1" {
            return o.fail("is no forl.rule-process.v1");
        }
        let mut names = Vec::new();
        let mut states = Vec::new();
        for (n, row) in o.list("states")?.iter().enumerate() {
            let place = format!("the process states[{n}]");
            let mut row = Fields::open(&place, row)?;
            let kept = row.need("value")?;
            value(Fields::open(&place, kept)?)?;
            names.push(row.text("name")?);
            states.push((kept, row.need("next")?));
            row.finish()?;
        }
        let states = names.iter().zip(states).map(|(name, (value, next))| {
            let mut weights = Fields::open(&format!("the process, from {name}"), next)?;
            let next = names
                .iter()
                .map(|to| Ok(weights.opt(to, Fields::count)?.unwrap_or(0)));
            let next = next.collect::<R<Vec<_>>>()?;
            if next.iter().all(|weight| *weight == 0) {
                return weights.fail("leads nowhere, not even to itself");
            }
            if !counted(next.iter()) {
                return weights.fail("has weights that add up to more than can be counted");
            }
            weights.finish()?;
            let (name, value) = (name.clone(), value.clone());
            Ok(PolicyState { name, value, next })
        });
        let states = states.collect::<R<Vec<_>>>()?;
        let start = o.text("start")?;
        let Some(start) = names.iter().position(|name| *name == start) else {
            return o.fail(format!("{start:?} is no state of it"));
        };
        let process = Self {
            name: o.text("name")?,
            from: o.text("from")?,
            start,
            states,
            every_days: o.count("every_days")?,
            lead: o.each("lead", |mut row| {
                let one = (row.count("days")?, row.count("weight")?);
                row.finish()?;
                Ok(one)
            })?,
            in_force_after_days: o.count("in_force_after_days")?,
            dropped: o.count("dropped_per_10000")?,
            stayed: o.count("stayed_per_10000")?,
        };
        let longest = process
            .lead
            .iter()
            .map(|(days, _)| *days)
            .max()
            .unwrap_or(0);
        if process.dropped > ALL || process.stayed > ALL {
            return o.fail("a chance is more than 10,000 in 10,000");
        }
        if process.lead.iter().all(|(_, weight)| *weight == 0) {
            return o.fail("says not how long a proposal takes");
        }
        if !counted(process.lead.iter().map(|(_, weight)| weight)) {
            return o.fail("has lead times whose weights add up to more than can be counted");
        }
        if process.every_days == 0
            || longest.saturating_add(process.in_force_after_days) > process.every_days
        {
            return o.fail("a review would begin before the last one is in force");
        }
        o.finish()?;
        Ok(process)
    }

    /// `base` with all that is announced from `from` on, and proposed before `until`.
    ///
    /// Each review takes four draws, whatever comes of it. So two worlds with the same draws and another course of events have the same luck at every later review.
    pub fn draw(
        &self,
        base: &RulePack,
        from: UtcInstant,
        until: UtcInstant,
        mut chance: impl FnMut() -> u64,
    ) -> R<RulePack> {
        let mut pack = base.clone();
        let Some(first) = pack.editions.iter().find(|one| one.id == self.from) else {
            return bad(&self.name, format!("there is no {}", self.from));
        };
        let what = first.what.clone();
        let known = pack
            .editions
            .iter()
            .filter(|one| one.what == what && !one.proposed);
        // A change for everybody would take the exceptions away with the rule.
        if let Some(one) = known.clone().find(|one| !one.applies_when.is_empty()) {
            let why = format!(
                "{} holds for some only, and what is drawn would hold for everybody",
                one.id
            );
            return bad(&self.name, why);
        }
        let mut before: Vec<JsonValue> = known.map(|one| text(&one.id)).collect();
        let (mut now, mut governs) = (self.start, self.from.clone());
        let begin = from.0.div_euclid(DAY) + i64::from(from.0.rem_euclid(DAY) != 0);
        let days = |count: u64| i64::try_from(count).unwrap_or(i64::MAX);
        let date = |day: i64| match CivilDate::from_day_number(day) {
            Some(date) => Ok(date.to_string()),
            None => bad(&self.name, "goes on beyond the year 9999"),
        };
        for review in 1_i64.. {
            let Some(day) = days(self.every_days)
                .checked_mul(review)
                .and_then(|d| d.checked_add(begin))
            else {
                break;
            };
            if !day
                .checked_mul(DAY)
                .is_some_and(|at| within(from, Some(until), UtcInstant(at)))
            {
                break;
            }
            let luck = [chance(), chance(), chance(), chance()];
            let next = pick(self.states[now].next.iter().copied(), luck[0]);
            if next == now {
                continue;
            }
            let lead = self.lead[pick(self.lead.iter().map(|(_, weight)| *weight), luck[1])].0;
            let last = day + days(lead);
            let effective = date(last + days(self.in_force_after_days))?;
            let head = format!(
                "RED-{}-{}-{}-",
                what.program,
                what.jurisdiction,
                effective.replace('-', "")
            );
            let state = &self.states[next];
            let paper = [
                (
                    "document",
                    text(format!("{}, a made-up process", self.name)),
                ),
                (
                    "paragraph",
                    text(format!("review {review}: {}", state.name)),
                ),
                ("reading", text("made up")),
            ];
            let dropped = happens(self.dropped, luck[2]);
            let mut id = String::new();
            for (proposed, announced) in [(true, day), (false, last)] {
                if dropped && !proposed {
                    continue;
                }
                let taken = |id: &String| pack.editions.iter().any(|one| one.id == *id);
                let free = (1_u32..)
                    .map(|n| format!("{head}{n}"))
                    .find(|id| !taken(id));
                id = free.unwrap_or_default();
                let moment = text(format!("{}T00:00:00Z", date(announced)?));
                let mut row = vec![
                    ("id", text(&id)),
                    ("program", text(&what.program)),
                    ("jurisdiction", text(&what.jurisdiction)),
                    ("param", text(&what.param)),
                    ("value", state.value.clone()),
                    ("effective", text(&effective)),
                    ("until", JsonValue::Null),
                    ("announced", moment.clone()),
                    ("recorded", moment),
                    ("proposed", JsonValue::Bool(proposed)),
                    ("supersedes", JsonValue::Array(before.clone())),
                ];
                row.extend(paper.clone());
                let row = object(&row);
                let digest = Digest32::of("forl.rule-edition.v1", row.render().as_bytes());
                pack.editions
                    .push(edition(Fields::open(&self.name, &row)?, false, digest)?);
            }
            if dropped {
                continue;
            }
            before.push(text(&id));
            if happens(self.stayed, luck[3]) {
                // The court speaks on the day the rule would come into force. What governed before goes on.
                let moment = text(format!("{effective}T00:00:00Z"));
                let mut row = vec![
                    ("id", text(format!("STAY-{id}"))),
                    ("kind", text("stay")),
                    ("on", text(&id)),
                    ("fallback", text(&governs)),
                    ("effective", text(&effective)),
                    ("until", JsonValue::Null),
                    ("announced", moment.clone()),
                    ("recorded", moment),
                ];
                row.extend(paper);
                pack.acts
                    .push(act(Fields::open(&self.name, &object(&row))?, false)?);
            } else {
                (now, governs) = (next, id);
            }
        }
        pack.in_order()
    }
}
