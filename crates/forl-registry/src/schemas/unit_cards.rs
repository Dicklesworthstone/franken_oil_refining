//! `registries/unit_cards.toml` (BD-111; plan §16.2.6, §14.13): the model behind a unit, what it rests on, and its reactions.
//!
//! Load-time rules, each named by its lint id:
//! - `unit_cards/id`: a second row for one card;
//! - `unit_cards/kind`: the card's id names none of the 25 kinds of unit;
//! - `unit_cards/service`: a hydrotreater, a lube step or a header that does not say which, or another unit that does;
//! - `unit_cards/unsourced`: a model that neither names a source nor says what it assumes;
//! - `unit_cards/truth`: a planner's card that names no other card of its unit, or a card above level 0 that names one;
//! - `unit_cards/equation`: a reaction or a formula that cannot be read, or a molecule that is only on one of the two lists;
//! - `unit_cards/proof`: reactions without the digest of their balance, a digest without reactions, or another than the one worked out again.
//!
//! Whether the reactions balance is forl-balance's to say, and forl-unitops asks it when it loads the cards.

use super::atomic_weights::atomic_number;
use crate::read::{Obj, R, document, invariant};
use crate::{ErrorKind, Milestone, RegistrySchema};
use forl_types::{Digest32, Encoder, SpeciesToken, UnitCardId, UnitCardRef};
use std::collections::{BTreeMap, BTreeSet};

pub struct UnitCardTable;

const NAME: &str = "unit_cards";

/// Plan §16.2.1. The enum is forl-unitops', whose test holds the two together.
pub const UNIT_KINDS: [&str; 25] = [
    "cdu",
    "vdu",
    "desalter",
    "gasplant",
    "fcc",
    "hcu",
    "ht",
    "reformer",
    "isom",
    "alky",
    "poly",
    "coker",
    "visb",
    "sda",
    "smr",
    "psa",
    "sru",
    "tgtu",
    "amine",
    "sws",
    "lube",
    "asphaltblow",
    "tank",
    "header",
    "flare",
];

/// What the units of three kinds can work on.
pub const UNIT_SERVICES: [(&str, &[&str]); 3] = [
    (
        "ht",
        &["naphtha", "fcc-gasoline", "kero", "diesel", "vgo", "resid"],
    ),
    (
        "lube",
        &["extraction", "solvent-dewax", "hydro-dewax", "hydrofinish"],
    ),
    (
        "header",
        &[
            "h2",
            "fuel-gas",
            "steam-hp",
            "steam-mp",
            "steam-lp",
            "bfw",
            "condensate",
            "cooling-water",
            "power",
            "wastewater",
        ],
    ),
];

/// What somebody can earn by knowing a unit better than its planner does (§13.4, §24.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeverCredit {
    /// The unit runs by a deeper model than the planner's.
    Full,
    /// The unit runs by the planner's own vector, so only what is decided counts.
    DecisionOnly,
}

/// Atomic numbers and how many atoms of each, in the order of the numbers.
pub type Formula = Vec<(u8, u16)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitReactionRow {
    pub name: String,
    /// As the table writes it: `CH4 + H2O -> CO + 3 H2`.
    pub equation: String,
    /// Negative for what a turnover takes.
    pub coefficients: BTreeMap<SpeciesToken, i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitCardRow {
    pub id: UnitCardId,
    pub kind: &'static str,
    pub service: Option<&'static str>,
    pub model: String,
    /// The zero from which its heats count (§55.3), by name.
    pub energy_ref: String,
    /// Cases of `tests/fixtures/plant/figures.tsv` (`smr/petrokemija`) and sources of `sources.tsv` (`maqbool-2021`).
    pub rests_on: Vec<String>,
    /// What nobody measured.
    pub assumed: Option<String>,
    /// For a vector that only a planner reads: the card by which the unit runs.
    pub truth: Option<UnitCardId>,
    pub species: BTreeMap<SpeciesToken, Formula>,
    pub reactions: Vec<UnitReactionRow>,
    /// Of the balance of `reactions`.
    pub proof: Option<Digest32>,
}

impl UnitCardRow {
    /// The card by which a receipt names this row. Its digest binds everything that the row says, except for the proof, which binds the card.
    pub fn card(&self) -> UnitCardRef {
        let mut body = Encoder::new();
        let mut text = |text: &str| body.field(text.as_bytes());
        text(self.id.as_str());
        text(self.service.unwrap_or(""));
        text(&self.model);
        text(&self.energy_ref);
        text(&self.rests_on.len().to_string());
        self.rests_on.iter().for_each(|case| text(case));
        text(self.assumed.as_deref().unwrap_or(""));
        if let Some(truth) = &self.truth {
            text(truth.as_str());
        }
        for (name, formula) in &self.species {
            text(name.as_str());
            for (z, count) in formula {
                text(&format!("{z}:{count}"));
            }
        }
        for reaction in &self.reactions {
            text(&reaction.name);
            text(&reaction.equation);
        }
        UnitCardRef {
            id: self.id.clone(),
            digest: Digest32::of("forl.unit-card.v1", &body.into_bytes()),
        }
    }

    /// The rung of the model by which the unit runs, `l0` to `l3`.
    pub fn truth_rung(&self) -> &str {
        rung(self.truth.as_ref().unwrap_or(&self.id))
    }

    pub fn credit(&self) -> LeverCredit {
        match self.truth_rung() {
            "l0" => LeverCredit::DecisionOnly,
            _ => LeverCredit::Full,
        }
    }

    /// Hold the row's digest against that of the balance that somebody has just worked out again.
    pub fn confirm(&self, worked_out: Digest32) -> R<()> {
        if self.proof == Some(worked_out) {
            return Ok(());
        }
        let said = format!("the balance of its reactions is blake3:{worked_out}");
        Err(invariant(
            NAME,
            "unit_cards/proof",
            self.id.as_str(),
            "proof",
            said,
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitCardRows {
    pub cards: Vec<UnitCardRow>,
}

fn rung(id: &UnitCardId) -> &str {
    id.as_str().split(':').nth(2).unwrap_or_default()
}

/// `C2H6` is two carbons and six hydrogens.
fn formula(text: &str) -> Option<Formula> {
    let mut atoms = BTreeMap::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut behind = rest.char_indices().skip(1);
        let end = behind.find(|(_, c)| !c.is_ascii_lowercase());
        let (symbol, behind) = rest.split_at(end.map_or(rest.len(), |(at, _)| at));
        rest = behind.trim_start_matches(|c: char| c.is_ascii_digit());
        let count = match &behind[..behind.len() - rest.len()] {
            "" => 1,
            digits => digits
                .parse()
                .ok()
                .filter(|&n| n > 1 && !digits.starts_with('0'))?,
        };
        let twice = atoms.insert(atomic_number(symbol)?, count);
        if twice.is_some() {
            return None;
        }
    }
    (!atoms.is_empty()).then(|| atoms.into_iter().collect())
}

/// Adds one side of an equation: molecules with ` + ` between them, each with its number in front if that is more than one.
fn side(text: &str, sign: i32, all: &mut BTreeMap<SpeciesToken, i32>) -> Option<()> {
    for term in text.split(" + ") {
        let (count, name) = match term.split_once(' ') {
            None => (1, term),
            Some((count, name)) => (count.parse::<u16>().ok().filter(|&n| n > 1)?, name),
        };
        let twice = all.insert(SpeciesToken::parse(name).ok()?, sign * i32::from(count));
        if twice.is_some() {
            return None;
        }
    }
    Some(())
}

fn equation(text: &str) -> Option<BTreeMap<SpeciesToken, i32>> {
    let (takes, makes) = text.split_once(" -> ")?;
    let mut all = BTreeMap::new();
    side(takes, -1, &mut all)?;
    side(makes, 1, &mut all)?;
    Some(all)
}

fn card(mut o: Obj<'_>) -> R<UnitCardRow> {
    let text = o.text("id")?;
    o.set_row(&text);
    let Ok(id) = UnitCardId::parse(&text) else {
        return o.fail(ErrorKind::BadId, "id", format!("{text:?} is no card's id"));
    };
    let named = text.split(':').nth(1).unwrap_or_default();
    let Some(&kind) = UNIT_KINDS.iter().find(|kind| **kind == named) else {
        let said = format!("{named:?} is none of the 25 kinds of unit");
        return Err(o.invariant("unit_cards/kind", "id", said));
    };
    let service = o.opt_str("service")?;
    let known = UNIT_SERVICES.iter().find(|(of, _)| *of == kind);
    let service = match (&service, known) {
        (None, None) => None,
        (Some(said), Some((_, known))) if known.contains(&said.as_str()) => {
            known.iter().copied().find(|one| one == said)
        }
        _ => {
            let said = match known {
                Some((_, known)) => format!("one of {known:?}"),
                None => format!("a {kind} has none"),
            };
            return Err(o.invariant("unit_cards/service", "service", said));
        }
    };
    let model = o.text("model")?;
    let energy_ref = o.text("energy_ref")?;
    let rests_on = o.strs("rests_on")?;
    let assumed = o.opt_str("assumed")?;
    let empty = |text: &String| text.trim().is_empty();
    if rests_on.is_empty() && assumed.is_none() || rests_on.iter().chain(&assumed).any(empty) {
        let said = "the published cases that the model rests on, or what it assumes";
        return Err(o.invariant("unit_cards/unsourced", "rests_on", said));
    }
    let truth = o.opt_str("truth")?;
    let truth = truth.map(|text| UnitCardId::parse(&text).map_err(|_| text));
    let truth = match truth.transpose() {
        Ok(Some(truth)) if rung(&id) != "l0" || rung(&truth) == "l0" => Err(truth.as_str().into()),
        other => other,
    };
    let truth = truth.map_err(|text| {
        let said =
            format!("{text:?}: a card of level 0 names a deeper one, and no other card does");
        o.invariant("unit_cards/truth", "truth", said)
    })?;
    let bad = |o: &Obj<'_>, key: &str, said: String| o.invariant("unit_cards/equation", key, said);
    let mut species = BTreeMap::new();
    let mut reactions = Vec::new();
    if o.has("reactions") {
        for (name, text) in o.map_str("species")? {
            let read = SpeciesToken::parse(&name).ok().zip(formula(&text));
            let Some((token, atoms)) = read else {
                return Err(bad(&o, "species", format!("{name} = {text:?}")));
            };
            species.insert(token, atoms);
        }
        for (name, text) in o.map_str("reactions")? {
            let Some(coefficients) = equation(&text) else {
                return Err(bad(&o, "reactions", format!("{name} = {text:?}")));
            };
            reactions.push(UnitReactionRow {
                name,
                equation: text,
                coefficients,
            });
        }
        let moved: BTreeSet<_> = reactions
            .iter()
            .flat_map(|one| one.coefficients.keys())
            .collect();
        if moved.is_empty() || !species.keys().eq(moved) {
            let said = "not the molecules of the reactions, each with its formula";
            return Err(bad(&o, "species", said.into()));
        }
    }
    let proof = if o.has("proof") {
        Some(o.digest("proof")?)
    } else {
        None
    };
    if proof.is_some() == reactions.is_empty() {
        let said = "reactions and the digest of their balance stand together";
        return Err(o.invariant("unit_cards/proof", "proof", said));
    }
    o.finish()?;
    Ok(UnitCardRow {
        id,
        kind,
        service,
        model,
        energy_ref,
        rests_on,
        assumed,
        truth,
        species,
        reactions,
        proof,
    })
}

impl RegistrySchema for UnitCardTable {
    const NAME: &'static str = NAME;
    const SCHEMA_VERSION: u32 = 1;
    const PHASE: Milestone = Milestone::M1;
    const OWNER: &'static str = "BD-111";
    type Rows = UnitCardRows;

    fn parse(bytes: &[u8]) -> R<UnitCardRows> {
        let t = document(NAME, bytes)?;
        let mut root = Obj::root(NAME, &t);
        root.version("schema_version", 1)?;
        let mut cards: Vec<UnitCardRow> = Vec::new();
        for o in root.tables("card")? {
            let row = card(o)?;
            if cards.iter().any(|one| one.id == row.id) {
                let id = row.id.as_str();
                return Err(invariant(
                    NAME,
                    "unit_cards/id",
                    id,
                    "id",
                    "it is twice there",
                ));
            }
            cards.push(row);
        }
        root.finish()?;
        let lost = cards.iter().find(|row| {
            let runs = |truth: &UnitCardId| {
                let one = cards.iter().find(|one| one.id == *truth);
                one.is_some_and(|one| (one.kind, one.service) == (row.kind, row.service))
            };
            !row.truth.as_ref().is_none_or(runs)
        });
        if let Some(row) = lost {
            let (id, said) = (row.id.as_str(), "no card here for the same kind of unit");
            return Err(invariant(NAME, "unit_cards/truth", id, "truth", said));
        }
        Ok(UnitCardRows { cards })
    }

    fn count(rows: &UnitCardRows) -> usize {
        rows.cards.len()
    }
}
