use crate::contaminants::{BOUND, Contaminant, ContaminantError, ContaminantProfile, Reading};
use crate::{
    AsOf, AssayAmounts, AssayRevision, AssayRights, DependencyRef, Digest32, EvidenceLane,
    ReferenceKind, SimTimeNs,
};
use forl_basis::cut::CutAccount;
use forl_basis::{
    ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, LayoutError, RecipientWeight,
    TbpBasisPair, TbpGrid,
};
use forl_types::{Encoder, TimeRefusal};
use std::collections::BTreeMap;

/// The nine measured accounts, and the parts of three of them.
const COLUMNS: usize = 9 + BOUND.len();

/// One allocation of a nonzero measured account across fine slots between
/// two measured knots. The column identity includes account, interval, assay,
/// and the exact fine and coarse layouts.
#[derive(Debug)]
pub struct CutAllocation<R> {
    pub lower_c: i16,
    pub upper_c: i16,
    /// Columns 0 through 6 are C, H, S, N, O, Ni, V in µmol. Column 7 is
    /// ash in µg and column 8 is organic Cl in nmol. If the assay knows its
    /// refractory sulfur, basic nitrogen or acid, these are columns 9 to 11 in
    /// µmol, and columns 2 to 4 hold only the atoms that they do not take.
    pub column: usize,
    pub receipt: R,
}

#[derive(Debug, Eq, PartialEq)]
pub enum AssayCutError<E> {
    Time(TimeRefusal),
    Unavailable,
    OutsideValidity {
        valid_at: SimTimeNs,
    },
    ReferenceOnly,
    Layout(LayoutError),
    Apportionment {
        lower_c: i16,
        upper_c: i16,
        column: usize,
        source: E,
    },
    InvalidAllocation {
        lower_c: i16,
        upper_c: i16,
        column: usize,
    },
}

impl<E> AssayCutError<E> {
    /// The apportioner's error keeps its own code and its own crate: read them from the `source`.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Time(_) => Some(TimeRefusal::CODE),
            Self::ReferenceOnly => Some(509),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Time(error) => Some(error.subcase()),
            _ => None,
        }
    }

    /// `forl-types` detects a time refusal; this crate only relays it.
    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Time(_) => TimeRefusal::RAISER,
            _ => "forl-assay",
        }
    }
}

/// A physical inventory in the supplied TBP coarse basis. A measured residue
/// has its own open-ended component after all named and boiling-point slots.
#[derive(Debug)]
pub struct AssayCut<R> {
    layout: ComponentLayout,
    rows: BTreeMap<ComponentIx, AssayAmounts>,
    base_layout: Digest32,
    lane: EvidenceLane,
    as_of: AsOf<SimTimeNs>,
    residue_slot: Option<ComponentIx>,
    endpoint_c: i16,
    revision: Digest32,
    digest: Digest32,
    receipts: Vec<CutAllocation<R>>,
    contaminants: Option<ContaminantProfile>,
    bound: BTreeMap<CutAccount, BTreeMap<ComponentIx, i64>>,
}

impl<R> AssayCut<R> {
    /// How much of a contaminant the whole crude holds.
    ///
    /// # Errors
    ///
    /// Nobody said how much. That is 203, and never zero.
    pub fn contaminant(&self, contaminant: Contaminant) -> Result<Reading, ContaminantError> {
        let known = self.contaminants.as_ref();
        known.map_or(Err(ContaminantError::Unknown(contaminant)), |known| {
            known.reading(contaminant)
        })
    }

    /// The refractory sulfur, the basic nitrogen or the acid of each cut that has any, in µmol.
    ///
    /// # Errors
    ///
    /// Nobody said how much there is. That is 203.
    pub fn bound(
        &self,
        account: CutAccount,
    ) -> Result<&BTreeMap<ComponentIx, i64>, ContaminantError> {
        let known = self.bound.get(&account);
        known.ok_or(ContaminantError::UnknownInCuts(account))
    }
    pub fn layout(&self) -> &ComponentLayout {
        &self.layout
    }
    /// Coarse TBP basis before any measured endpoint residue is appended.
    pub fn base_layout_digest(&self) -> Digest32 {
        self.base_layout
    }
    pub fn lane(&self) -> EvidenceLane {
        self.lane
    }
    pub fn as_of(&self) -> &AsOf<SimTimeNs> {
        &self.as_of
    }
    pub fn rows(&self) -> &BTreeMap<ComponentIx, AssayAmounts> {
        &self.rows
    }
    pub fn residue_slot(&self) -> Option<ComponentIx> {
        self.residue_slot
    }
    pub fn endpoint_c(&self) -> i16 {
        self.endpoint_c
    }
    pub fn revision_digest(&self) -> Digest32 {
        self.revision
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn receipts(&self) -> &[CutAllocation<R>] {
        &self.receipts
    }
}

fn residue_layout(
    base: &ComponentLayout,
    endpoint: i16,
) -> Result<(ComponentLayout, ComponentIx), LayoutError> {
    // TbpBasisPair guarantees contiguous slots. The last existing slot may be
    // a named species or lump, so residue cannot take any existing slot.
    let slot =
        ComponentIx(u32::try_from(base.slots().len()).map_err(|_| LayoutError::EmptyOrUnordered)?);
    let mut identity = Encoder::new();
    identity.field(base.digest().as_bytes());
    identity.field(&endpoint.to_le_bytes());
    let revision = DependencyRef {
        kind: ReferenceKind::parse("tbp5c-measured-residue").expect("static reference"),
        digest: Digest32::of(
            "forl.assay.endpoint-layout.provisional.v1",
            &identity.into_bytes(),
        ),
    };
    let mut slots = base.slots().to_vec();
    slots.push((
        slot,
        ComponentKind::Pseudocomponent {
            cut: ReferenceKind::parse(&format!("tbp5c.from-{endpoint}c.open"))
                .expect("bounded endpoint token"),
            characterization: revision.clone(),
        },
    ));
    Ok((ComponentLayout::new(revision, slots)?, slot))
}

impl AssayRevision {
    /// Linear interpolation of each measured cumulative column between its
    /// knots gives equal real-valued shares for each 1 °C interval. Apply the
    /// exact apportioner once per source interval and account before summing
    /// into 5 °C slots. No endpoint extrapolation or inferred light ends.
    pub fn cut_as_of<A: ExactApportioner>(
        &self,
        cutoff: &AsOf<SimTimeNs>,
        pair: &TbpBasisPair,
        apportioner: &A,
    ) -> Result<AssayCut<A::Receipt>, AssayCutError<A::Error>> {
        self.cut_at(cutoff.available_through(), cutoff, pair, apportioner)
    }

    /// Evaluate a historical sample at `valid_at` under independent decision
    /// and ledger cutoffs. The material support is half-open, including start.
    pub fn cut_at<A: ExactApportioner>(
        &self,
        valid_at: SimTimeNs,
        cutoff: &AsOf<SimTimeNs>,
        pair: &TbpBasisPair,
        apportioner: &A,
    ) -> Result<AssayCut<A::Receipt>, AssayCutError<A::Error>> {
        if !self
            .evidence()
            .stamp
            .visible_as_of(cutoff)
            .map_err(AssayCutError::Time)?
        {
            return Err(AssayCutError::Unavailable);
        }
        let (start, end) = self.evidence().stamp.valid();
        if valid_at < start || valid_at >= end {
            return Err(AssayCutError::OutsideValidity { valid_at });
        }
        if self.evidence().rights == AssayRights::ReferenceOnly {
            return Err(AssayCutError::ReferenceOnly);
        }
        let (layout, residue_slot) = if self.residue().is_some() {
            let (layout, slot) =
                residue_layout(pair.coarse(), self.endpoint_c()).map_err(AssayCutError::Layout)?;
            (layout, Some(slot))
        } else {
            (pair.coarse().clone(), None)
        };
        let mut out = Encoder::new();
        out.field(self.digest().as_bytes());
        out.field(pair.fine().digest().as_bytes());
        out.field(layout.digest().as_bytes());
        out.field(&valid_at.0.to_le_bytes());
        out.field(&cutoff.available_through().0.to_le_bytes());
        out.field(&cutoff.recorded_through().0.to_le_bytes());
        let mut coarse = BTreeMap::<ComponentIx, [i64; COLUMNS]>::new();
        let mut receipts = Vec::new();
        let curves = BOUND.map(|(account, ..)| self.contaminants()?.curve(account));
        for (interval, knots) in self.knots().windows(2).enumerate() {
            let (lower_c, upper_c) = (knots[0].temperature_c, knots[1].temperature_c);
            let recipients: Vec<_> = (lower_c..upper_c)
                .map(|temperature| RecipientWeight {
                    component: TbpGrid::OneDegree
                        .bin_at_c(temperature)
                        .expect("validated temperature interval"),
                    weight: 1,
                })
                .collect();
            let (low, high) = (knots[0].cumulative.columns(), knots[1].cumulative.columns());
            let mut amounts = [0; COLUMNS];
            for (amount, (low, high)) in amounts.iter_mut().zip(low.into_iter().zip(high)) {
                *amount = high - low;
            }
            // The atoms that a part takes go with it, so that no cut gets acid without its oxygen. A measured crude can show less oxygen than its acids
            // would take. Then each goes by itself.
            let mut takes = [None; COLUMNS];
            for (i, curve) in curves.iter().enumerate() {
                let Some(curve) = curve else { continue };
                let (_, element, each) = BOUND[i];
                let part = curve.through[interval + 1] - curve.through[interval];
                amounts[9 + i] = part;
                let atoms = part.checked_mul(each);
                if let Some(atoms) = atoms.filter(|atoms| *atoms <= amounts[element as usize]) {
                    amounts[element as usize] -= atoms;
                    takes[9 + i] = Some((element as usize, each));
                }
            }
            for (column, amount) in amounts.into_iter().enumerate() {
                if amount == 0 {
                    continue;
                }
                let invalid = || AssayCutError::InvalidAllocation {
                    lower_c,
                    upper_c,
                    column,
                };
                let mut key = Encoder::new();
                key.field(self.digest().as_bytes());
                key.field(pair.fine().digest().as_bytes());
                key.field(layout.digest().as_bytes());
                key.field(&lower_c.to_le_bytes());
                key.field(&upper_c.to_le_bytes());
                key.field(&[column as u8]);
                let key = Digest32::of(
                    "forl.assay.measured-interval-account.provisional.v1",
                    &key.into_bytes(),
                );
                let allocation = apportioner
                    .apportion(key, i128::from(amount), &recipients)
                    .map_err(|source| AssayCutError::Apportionment {
                        lower_c,
                        upper_c,
                        column,
                        source,
                    })?;
                if allocation.amounts.len() != recipients.len() {
                    return Err(invalid());
                }
                out.field(key.as_bytes());
                let mut remaining = amount;
                for (target, &grain) in recipients.iter().zip(&allocation.amounts) {
                    let grain = i64::try_from(grain).map_err(|_| invalid())?;
                    if !(0..=remaining).contains(&grain) {
                        return Err(invalid());
                    }
                    remaining -= grain;
                    out.field(&grain.to_le_bytes());
                    if grain > 0 {
                        let component = ComponentIx(target.component.0 / 5);
                        let row = coarse.entry(component).or_default();
                        row[column] = row[column].checked_add(grain).ok_or_else(invalid)?;
                        if let Some((element, each)) = takes[column] {
                            // Both stay below what the interval has of the element.
                            row[element] += grain * each;
                        }
                    }
                }
                if remaining != 0 {
                    return Err(invalid());
                }
                receipts.push(CutAllocation {
                    lower_c,
                    upper_c,
                    column,
                    receipt: allocation.receipt,
                });
            }
        }
        let mut bound = BTreeMap::new();
        for (i, curve) in curves.iter().enumerate() {
            let Some(curve) = curve else { continue };
            let in_cuts = coarse.iter().map(|(&slot, row)| (slot, row[9 + i]));
            let rest = residue_slot.map(|slot| (slot, curve.residue));
            let held = in_cuts.chain(rest).filter(|(_, amount)| *amount > 0);
            bound.insert(curve.account, held.collect::<BTreeMap<_, _>>());
        }
        let mut rows: BTreeMap<_, _> = coarse
            .into_iter()
            .map(|(slot, row)| {
                let columns = std::array::from_fn(|column| row[column]);
                (slot, AssayAmounts::from_columns(columns))
            })
            .filter(|(_, row)| *row != AssayAmounts::default())
            .collect();
        if let (Some(slot), Some(residue)) = (residue_slot, self.residue())
            && residue != AssayAmounts::default()
        {
            rows.insert(slot, residue);
        }
        for (slot, amount) in &rows {
            out.field(&slot.0.to_le_bytes());
            amount.encode(&mut out);
        }
        for (account, held) in &bound {
            out.field(format!("{account:?}").as_bytes());
            for (slot, amount) in held {
                out.field(&slot.0.to_le_bytes());
                out.field(&amount.to_le_bytes());
            }
        }
        Ok(AssayCut {
            base_layout: pair.coarse().digest(),
            lane: self.evidence().lane,
            as_of: cutoff.clone(),
            layout,
            rows,
            residue_slot,
            endpoint_c: self.endpoint_c(),
            revision: self.digest(),
            digest: Digest32::of("forl.assay.measured-cut.provisional.v1", &out.into_bytes()),
            receipts,
            contaminants: self.contaminants().cloned(),
            bound,
        })
    }
}
