//! Exact crude/slop origin accounting (§14.7). Apply retention once per physical step.
use crate::{AtomicWeights, InventoryError, StreamInventory};
use forl_basis::ComponentLayout;
use forl_types::{Digest32, Encoder};
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};

/// An origin is qualified by the edition of the grade card governing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OriginId {
    pub source: Digest32,
    pub card: Digest32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TauRet {
    numerator: u32,
    denominator: u32,
}

impl TauRet {
    /// World retention is the smaller of one percent and the cards' presence thresholds.
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, OriginError> {
        if numerator == 0 || u64::from(numerator) * 100 > u64::from(denominator) {
            return Err(OriginError::InvalidThreshold);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    // ceil(total * p/q), with the division first so even i128::MAX is admissible.
    fn minimum_mass(self, total: i128) -> i128 {
        let p = i128::from(self.numerator);
        let q = i128::from(self.denominator);
        (total / q) * p + ((total % q) * p + q - 1) / q
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OriginBudget {
    /// Maximum explicit origins in each retained vector after truncation. A
    /// caller budgeting a whole job must also account for the inflows, the
    /// aggregation map and the conservative residual-card set.
    pub max_entries: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OriginError {
    InvalidThreshold,
    InvalidMass,
    MissingAttribution,
    Overflow,
    RetentionBudget,
    ResidualHistoryRequired,
    InvalidResidualHistory,
    Inventory(InventoryError),
    MassMismatch {
        attributed_fg: i128,
        material_fg: i128,
    },
}

impl OriginError {
    /// §14.7 specifies 105 for both retention and unresolved re-entry refusals.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::RetentionBudget | Self::ResidualHistoryRequired => Some(105),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OriginVec {
    entries: SmallVec<[(OriginId, i128); 8]>,
    residual_fg: i128,
    residual_cards: BTreeSet<Digest32>,
}

/// An optional exact breakdown of this particular input's residual, supplied by
/// its movement history. The caller owns the provenance of the breakdown.
/// Its mass and card membership are verified against the input when needed.
#[derive(Clone, Copy)]
pub struct OriginInflow<'a> {
    pub origins: &'a OriginVec,
    pub residual_history: Option<&'a [(OriginId, i128)]>,
}

fn add(total: &mut i128, term: i128) -> Result<(), OriginError> {
    *total = total.checked_add(term).ok_or(OriginError::Overflow)?;
    Ok(())
}

impl OriginVec {
    pub fn single(origin: OriginId, mass_fg: i128) -> Result<Self, OriginError> {
        if mass_fg < 0 {
            return Err(OriginError::InvalidMass);
        }
        let mut result = Self::default();
        if mass_fg > 0 {
            result.entries.push((origin, mass_fg));
        }
        Ok(result)
    }

    pub fn entries(&self) -> &[(OriginId, i128)] {
        &self.entries
    }

    pub fn residual_fg(&self) -> i128 {
        self.residual_fg
    }

    /// Possible grade cards in the hidden mass. An opaque physical split can
    /// leave an outlet with a strict subset of its parent's actual cards.
    pub fn residual_cards(&self) -> &BTreeSet<Digest32> {
        &self.residual_cards
    }

    pub fn total_fg(&self) -> i128 {
        // Every constructor proves the total fits and all its terms are nonnegative.
        self.entries
            .iter()
            .fold(self.residual_fg, |sum, e| sum + e.1)
    }

    /// Certified upper bound, even without access to movement history.
    pub fn bound_fg(&self, origin: OriginId) -> i128 {
        let explicit = self
            .entries
            .binary_search_by_key(&origin, |e| e.0)
            .map(|i| self.entries[i].1)
            .unwrap_or(0);
        explicit + self.residual_fg
    }

    pub fn crosses_threshold(&self, origin: OriginId, tau: TauRet) -> bool {
        let bound = self.bound_fg(origin);
        bound > 0 && bound >= tau.minimum_mass(self.total_fg())
    }

    pub fn check_mass(
        &self,
        stream: &StreamInventory,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
    ) -> Result<(), OriginError> {
        let elements = stream.elements(layout).map_err(OriginError::Inventory)?;
        let material_fg = weights.mass_fg(&elements).map_err(OriginError::Inventory)?;
        let attributed_fg = self.total_fg();
        if material_fg != attributed_fg {
            return Err(OriginError::MassMismatch {
                attributed_fg,
                material_fg,
            });
        }
        Ok(())
    }

    pub fn digest(&self) -> Digest32 {
        let mut bytes = Encoder::new();
        bytes.field(&(self.entries.len() as u64).to_le_bytes());
        for (id, mass) in &self.entries {
            bytes.field(id.source.as_bytes());
            bytes.field(id.card.as_bytes());
            bytes.field(&mass.to_le_bytes());
        }
        bytes.field(&self.residual_fg.to_le_bytes());
        for card in &self.residual_cards {
            bytes.field(card.as_bytes());
        }
        Digest32::of("forl.origin-vector.provisional.v1", &bytes.into_bytes())
    }

    /// Mix authoritative crude/slop streams and their origin ledgers as a single
    /// operation. Each input must be attributed in the same atomic-weight edition.
    pub fn mix_streams(
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        streams: &[StreamInventory],
        inflows: &[OriginInflow<'_>],
        tau: TauRet,
        budget: OriginBudget,
    ) -> Result<(StreamInventory, Self), OriginError> {
        if streams.len() != inflows.len() {
            return Err(OriginError::MissingAttribution);
        }
        for (stream, inflow) in streams.iter().zip(inflows) {
            inflow.origins.check_mass(stream, layout, weights)?;
        }
        let merged = StreamInventory::mix(layout, streams).map_err(OriginError::Inventory)?;
        let origins = Self::merge_with_history(inflows, tau, budget)?;
        origins.check_mass(&merged, layout, weights)?;
        Ok((merged, origins))
    }

    pub fn merge_n_ary(
        inflows: &[&Self],
        tau: TauRet,
        budget: OriginBudget,
    ) -> Result<Self, OriginError> {
        Self::aggregate(
            inflows.iter().map(|&origins| OriginInflow {
                origins,
                residual_history: None,
            }),
            tau,
            budget,
        )
    }

    pub fn merge_with_history(
        inflows: &[OriginInflow<'_>],
        tau: TauRet,
        budget: OriginBudget,
    ) -> Result<Self, OriginError> {
        Self::aggregate(inflows.iter().copied(), tau, budget)
    }

    fn restore_residual(
        &self,
        rows: &[(OriginId, i128)],
        explicit: &mut BTreeMap<OriginId, i128>,
    ) -> Result<(), OriginError> {
        // After an opaque split, residual_cards is a conservative superset.
        let mut remaining = self.residual_fg;
        for &(id, mass) in rows {
            if mass <= 0 || mass > remaining || !self.residual_cards.contains(&id.card) {
                return Err(OriginError::InvalidResidualHistory);
            }
            remaining -= mass;
            add(explicit.entry(id).or_default(), mass)?;
        }
        if remaining != 0 {
            return Err(OriginError::InvalidResidualHistory);
        }
        Ok(())
    }

    fn needs_history(&self, explicit: &BTreeMap<OriginId, i128>, minimum: i128) -> bool {
        self.residual_fg > 0
            && (self.residual_fg >= minimum
                || explicit.iter().any(|(id, mass)| {
                    self.residual_cards.contains(&id.card) && *mass + self.residual_fg >= minimum
                }))
    }

    fn aggregate<'a>(
        inflows: impl Iterator<Item = OriginInflow<'a>> + Clone,
        tau: TauRet,
        budget: OriginBudget,
    ) -> Result<Self, OriginError> {
        let mut total = 0;
        let mut explicit = BTreeMap::<OriginId, i128>::new();
        let mut result = Self::default();
        for input in inflows.clone() {
            let v = input.origins;
            add(&mut total, v.total_fg())?;
            add(&mut result.residual_fg, v.residual_fg)?;
            result
                .residual_cards
                .extend(v.residual_cards.iter().copied());
            for &(id, mass) in v.entries() {
                add(explicit.entry(id).or_default(), mass)?;
            }
        }
        let minimum = tau.minimum_mass(total);
        // A new explicit grade with a different card cannot re-enter any of the
        // hidden cohorts. For a possible match, include the whole hidden mass.
        if result.needs_history(&explicit, minimum) {
            // Restore supplied histories. An unrelated input is allowed to have
            // no history if the remaining uncertainty cannot reach the threshold.
            result.residual_fg = 0;
            result.residual_cards.clear();
            for input in inflows {
                if input.origins.residual_fg == 0 {
                    continue;
                }
                if let Some(rows) = input.residual_history {
                    input.origins.restore_residual(rows, &mut explicit)?;
                } else {
                    add(&mut result.residual_fg, input.origins.residual_fg)?;
                    result
                        .residual_cards
                        .extend(input.origins.residual_cards.iter().copied());
                }
            }
            if result.needs_history(&explicit, minimum) {
                return Err(OriginError::ResidualHistoryRequired);
            }
        }
        for (id, mass) in explicit {
            if mass < minimum {
                result.residual_fg += mass;
                result.residual_cards.insert(id.card);
            } else {
                if result.entries.len() == budget.max_entries {
                    return Err(OriginError::RetentionBudget);
                }
                result.entries.push((id, mass));
            }
        }
        Ok(result)
    }
}

mod split;
pub use split::{AttributedSplit, OriginSplitError};
