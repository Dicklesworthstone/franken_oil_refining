//! Rules of many programs and jurisdictions as dated data, and which of them bind whom (BD-139.1; plan §30.1 to §30.3).
//!
//! A [`RulePack`] holds what was published: editions of rules, acts of courts and agencies on them, and what was granted to somebody. Two questions are
//! answered from it, each for one subject, for one moment at which something is done, and for one moment at which somebody decides:
//! [`RulePack::edition_at`] gives the one edition that governs a parameter, and [`RulePack::obligations_at`] everything that binds the subject.
//!
//! Nothing is assumed. A parameter without a rule, two rules of which none was said to go before the other, and a fact that a rule asks for and nobody
//! stated are refusals. An answer never says that there is a later rule: to somebody who decides earlier, that would be news.

mod process;
mod read;
pub mod tariff;

use forl_qty::{CurrencyId, MeasureUnitId};
use forl_types::{Digest32, Refusal, RegistryError, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub use process::RegulatoryProcess;
pub use read::PackError;

/// What a rule is about: whose program it is, where it holds, and which number or duty it sets.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Proposition {
    pub program: String,
    pub jurisdiction: String,
    pub param: String,
}

impl Proposition {
    pub fn new(program: &str, jurisdiction: &str, param: &str) -> Self {
        let [program, jurisdiction, param] = [program, jurisdiction, param].map(String::from);
        Self {
            program,
            jurisdiction,
            param,
        }
    }
}

impl fmt::Display for Proposition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}/{}", self.program, self.jurisdiction, self.param)
    }
}

/// The unit of a [`Figure`]: a measurement unit, or money for one of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FigureUnit {
    Measured(MeasureUnitId),
    Price(CurrencyId, MeasureUnitId),
}

/// A number as the rule prints it: `digits / 10^decimals`. It may be negative, as the limit of a short position is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Figure {
    pub digits: i64,
    pub decimals: u32,
    pub unit: FigureUnit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bound {
    AtMost(Figure),
    AtLeast(Figure),
}

/// Over what a limit is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Averaging {
    PerUnit,
    PerBatch,
    Annual,
    RollingDays(u32),
    /// It holds at every moment, as the limit of a position does.
    AtAnyTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitSpec {
    /// What is limited. Two rules that limit the same quantity bind side by side.
    pub quantity: String,
    pub bound: Bound,
    pub averaging: Averaging,
    /// A limit for every single unit beside an average.
    pub cap: Option<Bound>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleValue {
    /// A number that others reckon with, such as an index. It binds nobody by itself.
    Figure(Figure),
    Limit(LimitSpec),
    /// What must be so or be done, in words.
    Duty(String),
    /// The edition says that for its time nothing of the kind is asked. That is a rule too, and not the lack of one.
    Lifted,
}

/// When something could be known. Both count: what was published and not yet recorded is not known here (INV-REG-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub announced: UtcInstant,
    pub recorded: UtcInstant,
}

impl Seen {
    pub fn since(self) -> UtcInstant {
        self.announced.max(self.recorded)
    }

    pub fn by(self, moment: UtcInstant) -> bool {
        self.since() <= moment
    }
}

/// The publication, and the paragraph in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citation {
    pub document: String,
    pub paragraph: String,
}

/// How the text of a rule came into the pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// Read in the publication itself, or in a public body's own list of them.
    Primary,
    /// Taken from somebody who read it. Nobody has held it against the publication.
    Secondary,
    /// Made up for a test or a game.
    MadeUp,
}

/// The dates of a facility that rules ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FacilityDate {
    Constructed,
    Modified,
    Reconstructed,
}

/// Something that has to hold for a subject, so that a rule applies to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    /// The day lies at or after `from` and before `before`.
    Dated {
        which: FacilityDate,
        from: Option<UtcInstant>,
        before: Option<UtcInstant>,
    },
    ProductUse(BTreeSet<String>),
    Class {
        name: String,
        member: bool,
    },
}

/// One publication's word on one [`Proposition`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleEdition {
    /// `RED-<program>-<jurisdiction>-<first day in force>-<number>`.
    pub id: String,
    pub what: Proposition,
    pub value: RuleValue,
    /// The first day on which it is in force.
    pub effective: UtcInstant,
    /// The first day of what it governs, if that is an earlier one.
    pub retroactive_to: Option<UtcInstant>,
    /// The first day that it governs no more. `None`: it names no end.
    pub until: Option<UtcInstant>,
    pub seen: Seen,
    /// A proposal never governs. Its final form is an edition of its own.
    pub proposed: bool,
    /// All of them have to hold.
    pub applies_when: Vec<Condition>,
    /// The editions that this one takes the place of, as long as it governs. After its last day they govern again.
    pub supersedes: Vec<String>,
    /// Parameters that this rule reads.
    pub refers_to: Vec<Proposition>,
    pub source: Citation,
    pub reading: Reading,
    /// The digest of the row as the pack holds it.
    pub digest: Digest32,
}

impl RuleEdition {
    /// The first day of what it governs.
    pub fn starts(&self) -> UtcInstant {
        self.retroactive_to.unwrap_or(self.effective)
    }

    fn governs(&self, moment: UtcInstant) -> bool {
        within(self.starts(), self.until, moment)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActKind {
    Stay,
    Vacatur,
    /// Ends another act.
    Lift,
}

/// What a court or an agency did to an edition after it was published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    pub id: String,
    pub kind: ActKind,
    /// The edition, or for a [`ActKind::Lift`] the act that it ends.
    pub on: String,
    /// For whom. Empty: for everybody.
    pub scope: Vec<Condition>,
    /// The edition that governs instead, if the act names one. Nothing else takes the place of a rule that a court has set aside.
    pub fallback: Option<String>,
    pub effective: UtcInstant,
    pub until: Option<UtcInstant>,
    pub seen: Seen,
    pub source: Citation,
    pub reading: Reading,
}

/// An exemption from some rules, or the permission to do what they forbid. It takes away nothing that it does not name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub id: String,
    /// The site or the legal entity that holds it.
    pub holder: String,
    pub authorization: bool,
    pub covers: Vec<Proposition>,
    pub effective: UtcInstant,
    pub until: Option<UtcInstant>,
    pub seen: Seen,
    pub source: Citation,
    pub reading: Reading,
}

/// Who asks, about what day, and as of when. A fact that is not stated here is not taken for a no.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleEvaluationContext {
    pub site: String,
    pub legal_entity: String,
    pub jurisdictions: BTreeSet<String>,
    /// `None`: it never was, for example, modified.
    pub facility_dates: BTreeMap<FacilityDate, Option<UtcInstant>>,
    pub product_use: Option<String>,
    pub classes: BTreeMap<String, bool>,
    /// The grants that the subject holds, by their ids.
    pub grants: BTreeSet<String>,
    pub valid_at: UtcInstant,
    pub known_at: UtcInstant,
}

/// What stands between a rule and a subject (EDR CD-17). Each names the act, the grant or the edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompositionEdge {
    StayedFor(String),
    ExemptedBy(String),
    AuthorizedBy(String),
    LiftedBy(String),
    Overlaps(String),
}

/// The edition that governs, and the acts that led to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Governing<'a> {
    pub edition: &'a RuleEdition,
    pub via: Vec<CompositionEdge>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveObligation<'a> {
    pub edition: &'a RuleEdition,
    pub depends_on: Vec<&'a RuleEdition>,
    pub via: Vec<CompositionEdge>,
}

/// Everything that binds a subject, and what would have but for an act, a grant or a waiver. Both in the order of their propositions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Obligations<'a> {
    pub active: Vec<ActiveObligation<'a>>,
    pub lifted: Vec<(Proposition, CompositionEdge)>,
}

/// What a rule changes for days before it was published. It is entered on the day of publication, and what was decided before keeps the rule that it had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restatement<'a> {
    pub edition: &'a RuleEdition,
    pub dated: UtcInstant,
    pub from: UtcInstant,
    pub until: UtcInstant,
}

/// Why there is no rule to go by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoRule {
    /// Nothing that was known then governs this for this subject on this day.
    Missing(Proposition),
    /// Several do, and none was said to go before the others.
    Conflict(Proposition, Vec<String>),
    /// It was stayed or set aside for this subject, and the act names nothing in its place.
    SetAside { edition: String, act: String },
    /// Whether it applies hangs on a fact that the context does not state.
    Unstated { rule: String, fact: String },
    /// The pack has no edition or grant of this id.
    Unknown(String),
    /// The grant belongs to somebody else.
    NotHeld { grant: String, holder: String },
    /// It could be known only from this later moment on.
    Early(String, UtcInstant),
}

impl fmt::Display for NoRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(what) => write!(f, "no known rule sets {what} for this subject and day"),
            Self::Conflict(what, ids) => {
                write!(
                    f,
                    "{} all set {what}, and none goes before the others",
                    ids.join(", ")
                )
            }
            Self::SetAside { edition, act } => {
                write!(
                    f,
                    "{act} set {edition} aside here, and names nothing in its place"
                )
            }
            Self::Unstated { rule, fact } => {
                write!(
                    f,
                    "{rule} asks for {fact}, and the context does not state it"
                )
            }
            Self::Unknown(id) => write!(f, "the pack has no {id}"),
            Self::NotHeld { grant, holder } => write!(f, "{grant} was given to {holder}"),
            Self::Early(id, _) => write!(
                f,
                "{id} was not yet known at the time of this decision: use the edition known then, the later one is a restatement"
            ),
        }
    }
}

impl std::error::Error for NoRule {}

/// 510 `rule_edition` for what is read too early, and 812 `rule_parameter_missing` for everything else.
impl TryFrom<&NoRule> for Refusal {
    type Error = RegistryError;

    fn try_from(why: &NoRule) -> Result<Self, RegistryError> {
        let (code, subcase) = match why {
            NoRule::Early(..) => (510, Some("rule_edition")),
            _ => (812, None),
        };
        Self::new(code, subcase, "forl-rulebook", why.to_string())
    }
}

/// The published rules of one or more jurisdictions, each kind in the order of its ids.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulePack {
    pub name: String,
    editions: Vec<RuleEdition>,
    acts: Vec<Act>,
    grants: Vec<Grant>,
}

fn within(from: UtcInstant, until: Option<UtcInstant>, moment: UtcInstant) -> bool {
    from <= moment && until.is_none_or(|end| moment < end)
}

impl Condition {
    /// Does it hold? The error names the fact that is not stated.
    fn holds(&self, ctx: &RuleEvaluationContext) -> Result<bool, String> {
        match self {
            Self::Dated {
                which,
                from,
                before,
            } => match ctx.facility_dates.get(which) {
                None => Err(format!("the day {which:?}")),
                Some(None) => Ok(false),
                Some(Some(day)) => {
                    Ok(from.is_none_or(|f| f <= *day) && before.is_none_or(|b| *day < b))
                }
            },
            Self::ProductUse(uses) => match &ctx.product_use {
                None => Err("the product and its use".into()),
                Some(one) => Ok(uses.contains(one)),
            },
            Self::Class { name, member } => match ctx.classes.get(name) {
                None => Err(format!("whether it is {name}")),
                Some(is) => Ok(is == member),
            },
        }
    }
}

/// Do all hold? One that does not settles it, whatever else is not stated.
fn applies(rule: &str, all: &[Condition], ctx: &RuleEvaluationContext) -> Result<bool, NoRule> {
    let mut unstated = None;
    for one in all {
        match one.holds(ctx) {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(fact) => unstated = unstated.or(Some(fact)),
        }
    }
    match unstated {
        None => Ok(true),
        Some(fact) => Err(NoRule::Unstated {
            rule: rule.into(),
            fact,
        }),
    }
}

impl RulePack {
    pub fn editions(&self) -> &[RuleEdition] {
        &self.editions
    }

    fn edition(&self, id: &str) -> Option<&RuleEdition> {
        self.editions.iter().find(|e| e.id == id)
    }

    /// The edition of this id, for a decision at `known_at`. What came later is refused.
    pub fn read(&self, id: &str, known_at: UtcInstant) -> Result<&RuleEdition, NoRule> {
        let edition = self.edition(id).ok_or_else(|| NoRule::Unknown(id.into()))?;
        match edition.seen.by(known_at) {
            true => Ok(edition),
            false => Err(NoRule::Early(id.into(), edition.seen.since())),
        }
    }

    /// The one edition that governs `what` for this subject (INV-REG-02).
    pub fn edition_at(
        &self,
        what: &Proposition,
        ctx: &RuleEvaluationContext,
    ) -> Result<Governing<'_>, NoRule> {
        let (mut here, mut open) = (Vec::new(), Vec::new());
        for one in &self.editions {
            let counts = one.what == *what && !one.proposed && one.seen.by(ctx.known_at);
            if counts && one.governs(ctx.valid_at) {
                match applies(&one.id, &one.applies_when, ctx) {
                    Ok(true) => here.push(one),
                    Ok(false) => {}
                    Err(why) => open.push((one, why)),
                }
            }
        }
        let replaced =
            |one: &RuleEdition| here.iter().any(|other| other.supersedes.contains(&one.id));
        // A fact that is not stated does no harm where another edition takes the place of the one that asks for it.
        if let Some((_, why)) = open.into_iter().find(|(one, _)| !replaced(one)) {
            return Err(why);
        }
        let left: Vec<_> = here.iter().copied().filter(|one| !replaced(one)).collect();
        match left[..] {
            [] => Err(NoRule::Missing(what.clone())),
            [one] => self.after_acts(one, ctx),
            _ => {
                let ids = left.iter().map(|one| one.id.clone()).collect();
                Err(NoRule::Conflict(what.clone(), ids))
            }
        }
    }

    /// The acts that are in force on `id` for this subject.
    fn acts_on(&self, id: &str, ctx: &RuleEvaluationContext) -> Result<Vec<&Act>, NoRule> {
        let mut out = Vec::new();
        for act in self.acts.iter().filter(|act| act.on == id) {
            let there = act.seen.by(ctx.known_at) && within(act.effective, act.until, ctx.valid_at);
            if there && applies(&act.id, &act.scope, ctx)? && self.acts_on(&act.id, ctx)?.is_empty()
            {
                out.push(act);
            }
        }
        Ok(out)
    }

    /// What governs in place of `one`, once every stay and vacatur has had its say.
    fn after_acts<'a>(
        &'a self,
        mut one: &'a RuleEdition,
        ctx: &RuleEvaluationContext,
    ) -> Result<Governing<'a>, NoRule> {
        let mut via = Vec::new();
        let mut been = vec![one.id.clone()];
        loop {
            let acts = self.acts_on(&one.id, ctx)?;
            let Some(act) = acts.first() else {
                return Ok(Governing { edition: one, via });
            };
            if acts.iter().any(|other| other.fallback != act.fallback) {
                let ids = acts.iter().map(|act| act.id.clone()).collect();
                return Err(NoRule::Conflict(one.what.clone(), ids));
            }
            // The act decides what governs instead, so that edition may have ended. But it has governed once, is known, and applies to this subject.
            let named = act.fallback.as_deref().and_then(|id| self.edition(id));
            let began = |next: &&RuleEdition| {
                !next.proposed && next.seen.by(ctx.known_at) && next.starts() <= ctx.valid_at
            };
            let fit = match named.filter(began) {
                Some(next) => applies(&next.id, &next.applies_when, ctx)?.then_some(next),
                None => None,
            };
            let Some(next) = fit else {
                return Err(NoRule::SetAside {
                    edition: one.id.clone(),
                    act: act.id.clone(),
                });
            };
            if been.contains(&next.id) {
                return Err(NoRule::Conflict(one.what.clone(), been));
            }
            been.push(next.id.clone());
            via.push(CompositionEdge::StayedFor(act.id.clone()));
            one = next;
        }
    }

    /// The grants that the subject holds and that count on this day.
    fn held(&self, ctx: &RuleEvaluationContext) -> Result<Vec<&Grant>, NoRule> {
        let mut out = Vec::new();
        for id in &ctx.grants {
            let found = self.grants.iter().find(|grant| grant.id == *id);
            let grant = found.ok_or_else(|| NoRule::Unknown(id.clone()))?;
            if !grant.seen.by(ctx.known_at) {
                return Err(NoRule::Early(id.clone(), grant.seen.since()));
            }
            if grant.holder != ctx.site && grant.holder != ctx.legal_entity {
                return Err(NoRule::NotHeld {
                    grant: id.clone(),
                    holder: grant.holder.clone(),
                });
            }
            if within(grant.effective, grant.until, ctx.valid_at) {
                out.push(grant);
            }
        }
        Ok(out)
    }

    /// Everything that binds this subject on this day (INV-REG-02). A federal and a state rule both do, and what is lifted for one class binds the others.
    pub fn obligations_at(&self, ctx: &RuleEvaluationContext) -> Result<Obligations<'_>, NoRule> {
        let held = self.held(ctx)?;
        let binding = |e: &&RuleEdition| {
            ctx.jurisdictions.contains(&e.what.jurisdiction)
                && !matches!(e.value, RuleValue::Figure(_))
        };
        let asked: BTreeSet<_> = self
            .editions
            .iter()
            .filter(binding)
            .map(|e| &e.what)
            .collect();
        let mut out = Obligations::default();
        for what in asked {
            let governing = match self.edition_at(what, ctx) {
                Ok(governing) => governing,
                Err(NoRule::Missing(_)) => continue,
                Err(NoRule::SetAside { act, .. }) => {
                    out.lifted
                        .push((what.clone(), CompositionEdge::StayedFor(act)));
                    continue;
                }
                Err(other) => return Err(other),
            };
            let edition = governing.edition;
            if edition.value == RuleValue::Lifted {
                let by = CompositionEdge::LiftedBy(edition.id.clone());
                out.lifted.push((what.clone(), by));
            } else if let Some(grant) = held.iter().find(|grant| grant.covers.contains(what)) {
                let by = match grant.authorization {
                    true => CompositionEdge::AuthorizedBy(grant.id.clone()),
                    false => CompositionEdge::ExemptedBy(grant.id.clone()),
                };
                out.lifted.push((what.clone(), by));
            } else {
                let read = edition
                    .refers_to
                    .iter()
                    .map(|other| self.edition_at(other, ctx));
                let read = read.collect::<Result<Vec<_>, _>>()?;
                out.active.push(ActiveObligation {
                    edition,
                    depends_on: read.iter().map(|governing| governing.edition).collect(),
                    via: governing.via,
                });
            }
        }
        let limits: Vec<_> = out
            .active
            .iter()
            .map(|one| (one.edition.quantity(), &one.edition.id))
            .collect();
        for (place, one) in out.active.iter_mut().enumerate() {
            let Some(mine) = one.edition.quantity() else {
                continue;
            };
            let same = limits
                .iter()
                .enumerate()
                .filter(|(other, (theirs, _))| *other != place && *theirs == Some(mine));
            one.via
                .extend(same.map(|(_, (_, id))| CompositionEdge::Overlaps((*id).clone())));
        }
        Ok(out)
    }

    /// Does every parameter that a site needs have a rule? A pack fits a site only if this list is empty (G-REG-02).
    pub fn gaps(&self, needed: &[Proposition], ctx: &RuleEvaluationContext) -> Vec<NoRule> {
        needed
            .iter()
            .filter_map(|what| self.edition_at(what, ctx).err())
            .collect()
    }

    /// The editions that govern days before their own publication (INV-REG-01), as far as they are known at `known_at`. One that begins on the day on
    /// which it is published is none.
    pub fn restatements(&self, known_at: UtcInstant) -> Vec<Restatement<'_>> {
        let day = 86_400_000_000_000;
        let late = self.editions.iter().filter(|e| {
            let before = e.seen.announced.0.saturating_sub(day) > e.starts().0;
            !e.proposed && e.seen.by(known_at) && before
        });
        late.map(|edition| Restatement {
            edition,
            dated: edition.seen.announced,
            from: edition.starts(),
            until: edition.until.map_or(edition.seen.announced, |end| {
                end.min(edition.seen.announced)
            }),
        })
        .collect()
    }
}

impl RuleEdition {
    fn quantity(&self) -> Option<&str> {
        match &self.value {
            RuleValue::Limit(limit) => Some(&limit.quantity),
            _ => None,
        }
    }
}
