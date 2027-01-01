//! What is known of the structure of a stream's cuts (§14.4): how much of the sulfur is hard to remove, which kinds of carbon there
//! are, how much acid. These accounts say how the elements of a cut are bound. They are no material of their own. Each is known or
//! not known by itself, because an assay measures some of them and not the others. What is not known is never zero.

use super::*;
use forl_basis::cut::{
    AttributeError, CutAccount, CutAccount::*, CutAmounts, CutSplitError, ElementWeights,
    OxygenEvidence, OxygenShort,
};
use forl_types::{Refusal, RegistryError};
use std::ops::RangeInclusive;

/// The row of a slot holds the first accounts of a cut: seven elements and the ash.
const OF_THE_ROW: usize = 8;
/// The others, each if it is known.
pub(crate) type Bound = [Option<i64>; CutAmounts::LEN - OF_THE_ROW];
const UNKNOWN: Bound = [None; CutAmounts::LEN - OF_THE_ROW];
const NOTHING: Bound = [Some(0); CutAmounts::LEN - OF_THE_ROW];

/// One equivalent of potassium hydroxide, in mg/µmol.
const MG_KOH_PER_UMOL: f64 = 0.056_105_6;
const FG_PER_G: f64 = 1e15;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Structure {
    /// The weights by which each cut was found to be heavier than its coke.
    pub weights: ElementWeights,
    pub cuts: BTreeMap<ComponentIx, Bound>,
}

/// Why a stream does not take what somebody says about its cuts.
#[derive(Debug, Eq, PartialEq)]
pub enum StructureError {
    Inventory(InventoryError),
    /// Only a boiling cut has these accounts.
    NotACut(ComponentIx),
    /// The stream itself says what elements and ash the cut has.
    OfTheRow(ComponentIx, CutAccount),
    /// Somebody says two things about one account.
    Twice(ComponentIx, CutAccount),
    Inconsistent {
        component: ComponentIx,
        error: AttributeError,
    },
}

impl StructureError {
    /// 105, except for an error of the inventory itself.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        match self {
            Self::Inventory(_) => Ok(None),
            _ => Refusal::new(105, None, "forl-stream", format!("{self:?}")).map(Some),
        }
    }
}

/// The acid of a cut in µmol of potassium hydroxide, from its acid number in mg/g. Nothing comes back if it is no amount.
pub fn acid_umol(mg_koh_per_g: f64, mass_fg: i128) -> Option<i64> {
    let umol = mg_koh_per_g * (mass_fg as f64 / FG_PER_G) / MG_KOH_PER_UMOL;
    // 2^63 is the first float that is no i64.
    (0.0..9_223_372_036_854_775_808.0)
        .contains(&umol)
        .then(|| umol.round() as i64)
}

pub(crate) fn split_error<E>(cut: ComponentIx, error: CutSplitError<E>) -> SplitError<E> {
    match error {
        CutSplitError::Apportionment(error) => SplitError::Apportionment(error),
        CutSplitError::NotConserved { .. } => SplitError::InvalidAllocation,
        CutSplitError::NoChildren(account) => SplitError::NoChildren(cut, account),
    }
}

impl Structure {
    /// Add up what is known. A sum is known only if every part is.
    pub fn gathered(
        weights: ElementWeights,
        parts: impl IntoIterator<Item = (ComponentIx, Bound)>,
    ) -> Result<Self, InventoryError> {
        let mut cuts = BTreeMap::new();
        for (ix, part) in parts {
            for (sum, more) in cuts.entry(ix).or_insert(NOTHING).iter_mut().zip(part) {
                *sum = match (*sum, more) {
                    (Some(sum), Some(more)) => {
                        Some(sum.checked_add(more).ok_or(InventoryError::Overflow)?)
                    }
                    _ => None,
                };
            }
        }
        Ok(Self { weights, cuts })
    }

    /// The one form in which a stream keeps it: a slot without a row holds nothing that is not said, and what says no more than
    /// the rows do is left out. Nothing comes back if nothing is known.
    pub fn settled(mut self, rows: &BTreeMap<ComponentIx, MaterialAmount>) -> Option<Self> {
        self.cuts.retain(|ix, known| {
            if rows.contains_key(ix) {
                return *known != UNKNOWN;
            }
            *known = known.map(|n| Some(n.unwrap_or(0)));
            *known != NOTHING
        });
        (!self.cuts.is_empty()).then_some(self)
    }
}

/// A share of a cut knows the accounts that the whole cut knew.
pub(crate) fn share_of(whole: &Bound, share: &CutAmounts) -> Bound {
    let mut known = *whole;
    for (known, n) in known.iter_mut().zip(&share.0[OF_THE_ROW..]) {
        *known = known.map(|_| *n);
    }
    known
}

/// The first accounts of a cut as a row of a stream, if there is anything in them.
pub(crate) fn row_of(cut: &CutAmounts) -> Option<MaterialAmount> {
    let mut bulk_umol = [0; 7];
    bulk_umol.copy_from_slice(&cut.0[..7]);
    let ash_ug = cut[Ash];
    (cut.0[..OF_THE_ROW] != [0; OF_THE_ROW])
        .then_some(MaterialAmount::Attributed { bulk_umol, ash_ug })
}

impl StreamInventory {
    /// The same stream, knowing these accounts of its cuts. What it knew before is forgotten. Beside each cut whose measured or
    /// unknown oxygen is too little for its acids, that comes back too.
    ///
    /// # Errors
    ///
    /// The accounts of a cut contradict each other or the stream's own elements.
    pub fn with_structure<A: IntoIterator<Item = (CutAccount, i64)>>(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        cuts: impl IntoIterator<Item = (ComponentIx, A, OxygenEvidence)>,
    ) -> Result<(Self, BTreeMap<ComponentIx, OxygenShort>), StructureError> {
        use StructureError::*;
        if self.layout_digest() != layout.digest() {
            return Err(Inventory(InventoryError::LayoutMismatch));
        }
        let weights = weights.of_a_cut().map_err(Inventory)?;
        let mut known = BTreeMap::new();
        let mut short = BTreeMap::new();
        for (component, accounts, oxygen) in cuts {
            if !matches!(
                slot(layout, component).map_err(Inventory)?,
                ComponentKind::Pseudocomponent { .. }
            ) {
                return Err(NotACut(component));
            }
            let bound = known.entry(component).or_insert(UNKNOWN);
            for (account, amount) in accounts {
                let place = (account as usize)
                    .checked_sub(OF_THE_ROW)
                    .ok_or(OfTheRow(component, account))?;
                if bound[place].replace(amount).is_some() {
                    return Err(Twice(component, account));
                }
            }
            let checked = self.cut_with(component, bound).check(&weights, oxygen);
            let missing = checked.map_err(|error| Inconsistent { component, error })?;
            short.extend(missing.map(|missing| (component, missing)));
        }
        let cuts = known;
        Ok((self.knowing(Structure { weights, cuts }), short))
    }

    /// One account of a cut, if it is known. An empty slot has nothing in any. A defined species has no such accounts.
    pub fn account(&self, ix: ComponentIx, account: CutAccount) -> Option<i64> {
        if matches!(self.rows().get(&ix), Some(MaterialAmount::Species { .. })) {
            return None;
        }
        let known = self.known(ix);
        match (account as usize).checked_sub(OF_THE_ROW) {
            Some(place) => known[place],
            None => Some(self.cut_with(ix, &known)[account]),
        }
    }

    /// What is known of a slot that is no defined species.
    fn known(&self, ix: ComponentIx) -> Bound {
        let known = self.structure().and_then(|s| s.cuts.get(&ix));
        let without = if self.rows().contains_key(&ix) {
            UNKNOWN
        } else {
            NOTHING
        };
        known.copied().unwrap_or(without)
    }

    /// A cut for the rules of forl-basis, with nothing in the accounts that are not known. They bind nothing then.
    pub(crate) fn cut_with(&self, ix: ComponentIx, known: &Bound) -> CutAmounts {
        let mut cut = CutAmounts::default();
        if let Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) = self.rows().get(&ix) {
            cut.0[..7].copy_from_slice(bulk_umol);
            cut[Ash] = *ash_ug;
        }
        for (n, known) in cut.0[OF_THE_ROW..].iter_mut().zip(known) {
            *n = known.unwrap_or(0);
        }
        cut
    }

    /// What is known of every cut that holds anything.
    pub(crate) fn bound(&self) -> impl Iterator<Item = (ComponentIx, Bound)> + '_ {
        let filled = self.rows().iter().filter_map(|(&ix, row)| match row {
            MaterialAmount::Species { .. } => None,
            MaterialAmount::Attributed { .. } => Some((ix, self.known(ix))),
        });
        // A volume may stand without a row.
        let others = self.structure().into_iter().flat_map(|s| &s.cuts);
        let others = others.filter(|(ix, _)| !self.rows().contains_key(ix));
        filled.chain(others.map(|(&ix, &known)| (ix, known)))
    }

    /// The acid number of these cuts together in mg KOH/g: their acid by their mass, so that of a mixture is the mean by mass
    /// (§14.4; whether real oils mix like that is not known). Nothing comes back if the acid of a filled slot is not known, or if
    /// they weigh nothing.
    ///
    /// # Errors
    ///
    /// The layout is another one, or an element has no weight.
    pub fn acid_number(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        cuts: RangeInclusive<ComponentIx>,
    ) -> Result<Option<f64>, InventoryError> {
        let (mut acid, mut mass) = (0_i128, 0_i128);
        for &ix in self.rows().range(cuts).map(|(ix, _)| ix) {
            let Some(umol) = self.account(ix, Acid) else {
                return Ok(None);
            };
            acid += i128::from(umol);
            mass += self.cut_mass_fg(layout, weights, ix)?;
        }
        Ok((mass > 0).then(|| acid as f64 * MG_KOH_PER_UMOL / (mass as f64 / FG_PER_G)))
    }
}
