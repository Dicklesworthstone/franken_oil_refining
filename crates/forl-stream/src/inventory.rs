//! The inventory type, and the digest it remembers.
//!
//! The material is private to this module and shared by every copy, so nothing can change a row once an inventory exists.
//! That is what makes it safe to remember the digest.

use super::structure::Structure;
use super::*;
use forl_basis::SplitColumns;
use std::sync::{Arc, OnceLock};

const SCHEMA: &str = "forl.stream-inventory.provisional.v1";

/// An exact stock of material. It never changes; a copy shares its rows and its digest.
///
/// Nobody outside this crate can write a row. A species changes by a new inventory, and forl-balance admits that only with the
/// extents that explain it:
///
/// ```compile_fail,E0616
/// fn more(stream: &mut forl_stream::StreamInventory) {
///     stream.0.rows.clear();
/// }
/// ```
#[derive(Clone)]
pub struct StreamInventory(Arc<Material>);

struct Material {
    /// Which layout, with the names that its splits need.
    layout: Arc<SplitColumns>,
    rows: StreamRows,
    traces: BTreeMap<TraceAccount, i64>,
    /// What is known of the cuts beside their rows, in its one form.
    structure: Option<Structure>,
    /// Filled the first time somebody asks. Two threads that race write the same value.
    digest: OnceLock<Digest32>,
}

/// Equality and `Debug` look at the material only, never at whether the digest is known yet.
impl PartialEq for StreamInventory {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (&self.0, &other.0);
        Arc::ptr_eq(a, b)
            || (self.layout_digest() == other.layout_digest()
                && a.rows == b.rows
                && a.traces == b.traces
                && a.structure == b.structure)
    }
}
impl Eq for StreamInventory {}

impl std::fmt::Debug for StreamInventory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StreamInventory")
            .field("layout", &self.layout_digest())
            .field("rows", &self.0.rows)
            .field("traces", &self.0.traces)
            .field("structure", &self.0.structure)
            .finish()
    }
}

impl StreamInventory {
    /// Finished rows that the crate has already checked: whole amounts, zero stocks left out.
    pub(crate) fn assembled(
        layout: &Arc<SplitColumns>,
        rows: StreamRows,
        traces: BTreeMap<TraceAccount, i64>,
        structure: Option<Structure>,
    ) -> Self {
        Self(Arc::new(Material {
            layout: Arc::clone(layout),
            structure: structure.and_then(|s| s.settled(&rows)),
            rows,
            traces,
            digest: OnceLock::new(),
        }))
    }

    /// Admit a sparse material inventory. Absent components have zero inventory.
    pub fn new(
        layout: &ComponentLayout,
        rows: impl IntoIterator<Item = (ComponentIx, MaterialAmount)>,
        traces: impl IntoIterator<Item = (TraceAccount, i64)>,
    ) -> Result<Self, InventoryError> {
        let rows = rows.into_iter();
        // What an iterator says of its length is a hint, so it does not get to ask for any amount of memory.
        let room = rows.size_hint().0.min(1 << 12);
        let mut admitted = Vec::<(ComponentIx, MaterialAmount)>::with_capacity(room);
        let mut admitted_traces = BTreeMap::new();
        for (ix, amount) in rows {
            let kind = slot(layout, ix)?;
            match (kind, amount) {
                (
                    ComponentKind::DefinedSpecies { .. },
                    MaterialAmount::Species { umol, carry_nmol },
                ) => {
                    if umol < 0
                        || carry_nmol.unsigned_abs() >= 1000
                        || (umol == 0 && carry_nmol < 0)
                    {
                        return Err(InventoryError::InvalidAmount(ix));
                    }
                }
                (ComponentKind::DefinedSpecies { .. }, _) | (_, MaterialAmount::Species { .. }) => {
                    return Err(InventoryError::ComponentKind(ix));
                }
                (_, MaterialAmount::Attributed { bulk_umol, ash_ug }) => {
                    if ash_ug < 0 || bulk_umol.iter().any(|&x| x < 0) {
                        return Err(InventoryError::InvalidAmount(ix));
                    }
                }
            }
            // Most callers bring the slots in order.
            if admitted.last().is_none_or(|last| last.0 < ix) {
                admitted.push((ix, amount));
            } else {
                match admitted.binary_search_by_key(&ix, |row| row.0) {
                    Ok(_) => return Err(InventoryError::DuplicateComponent(ix)),
                    Err(place) => admitted.insert(place, (ix, amount)),
                }
            }
        }
        for (account, amount) in traces {
            if let TraceAccount::OrganicChlorine(ix) = account
                && !matches!(slot(layout, ix)?, ComponentKind::Pseudocomponent { .. })
            {
                return Err(InventoryError::InvalidTrace(account));
            }
            if amount < 0 || admitted_traces.insert(account, amount).is_some() {
                return Err(InventoryError::InvalidTrace(account));
            }
        }
        admitted_traces.retain(|_, v| *v != 0);
        admitted.retain(|(_, row)| match row {
            MaterialAmount::Species { umol, carry_nmol } => *umol != 0 || *carry_nmol != 0,
            MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                *ash_ug != 0 || bulk_umol.iter().any(|&n| n != 0)
            }
        });
        Ok(Self::assembled(
            layout.split_columns(),
            StreamRows::in_order(admitted),
            admitted_traces,
            None,
        ))
    }

    /// The same material, of which this is known and nothing else.
    pub(crate) fn knowing(&self, structure: Structure) -> Self {
        let (rows, traces) = (self.0.rows.clone(), self.0.traces.clone());
        Self::assembled(&self.0.layout, rows, traces, Some(structure))
    }

    /// These slots and traces of the stream, with all that is known of them. What it does not have is left out.
    pub fn part(
        &self,
        slots: impl IntoIterator<Item = ComponentIx>,
        traces: impl IntoIterator<Item = TraceAccount>,
    ) -> Self {
        let mut rows = Vec::new();
        let mut structure = self.0.structure.clone();
        let cuts = structure.as_mut().map(|s| std::mem::take(&mut s.cuts));
        for ix in slots {
            rows.extend(self.0.rows.get(&ix).map(|row| (ix, *row)));
            if let (Some(part), Some(cuts)) = (&mut structure, &cuts) {
                part.cuts.extend(cuts.get(&ix).map(|known| (ix, *known)));
            }
        }
        // A slot that is asked for twice is there once.
        rows.sort_unstable_by_key(|row: &(ComponentIx, _)| row.0);
        rows.dedup_by_key(|row| row.0);
        let amount = |trace| Some((trace, *self.0.traces.get(&trace)?));
        let traces = traces.into_iter().filter_map(amount).collect();
        Self::assembled(
            &self.0.layout,
            StreamRows::in_order(rows),
            traces,
            structure,
        )
    }

    /// The same stream over another layout. `place` says where each slot goes, and what is known of a cut goes with it.
    ///
    /// # Errors
    ///
    /// Two slots go to one place, or a place is not there or is of another kind.
    pub fn onto(
        &self,
        layout: &ComponentLayout,
        place: impl Fn(ComponentIx) -> ComponentIx,
    ) -> Result<Self, InventoryError> {
        let rows = self.0.rows.iter().map(|(&ix, &row)| (place(ix), row));
        let traces = self.0.traces.iter().map(|(&trace, &amount)| match trace {
            TraceAccount::OrganicChlorine(ix) => (TraceAccount::OrganicChlorine(place(ix)), amount),
            other => (other, amount),
        });
        let moved = Self::new(layout, rows, traces)?;
        let Some(structure) = &self.0.structure else {
            return Ok(moved);
        };
        let mut cuts = BTreeMap::new();
        for (&ix, &known) in &structure.cuts {
            let there = place(ix);
            if !matches!(slot(layout, there)?, ComponentKind::Pseudocomponent { .. }) {
                return Err(InventoryError::ComponentKind(there));
            }
            if cuts.insert(there, known).is_some() {
                return Err(InventoryError::DuplicateComponent(there));
            }
        }
        let weights = structure.weights;
        Ok(moved.knowing(Structure { weights, cuts }))
    }

    /// The digest is computed once and remembered. Builds with debug assertions, every test among them, hash the rows again
    /// at each call and stop on a difference. A release build does the same with
    /// `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true`.
    pub fn digest(&self) -> Digest32 {
        let digest = *self.0.digest.get_or_init(|| {
            let mut record = DigestEncoder::new(SCHEMA);
            self.write(&mut record);
            record.digest()
        });
        if cfg!(debug_assertions)
            && let Err(stale) = digest.verify(SCHEMA, &self.canonical_bytes())
        {
            panic!("a remembered digest no longer matches its rows: {stale:?}");
        }
        digest
    }

    fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = Encoder::new();
        self.write(&mut bytes);
        bytes.into_bytes()
    }

    fn write(&self, e: &mut impl Fields) {
        e.field(self.layout_digest().as_bytes());
        e.field(&(self.0.rows.len() as u64).to_le_bytes());
        for (&ix, row) in &self.0.rows {
            e.fields([ix.0.to_le_bytes()]);
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    e.fields([[0]]);
                    e.fields([umol.to_le_bytes()]);
                    e.fields([carry_nmol.to_le_bytes()]);
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    let [c, h, s, n, o, ni, v] = bulk_umol.map(i64::to_le_bytes);
                    e.fields([[1]]);
                    e.fields([c, h, s, n, o, ni, v, ash_ug.to_le_bytes()]);
                }
            }
        }
        for (&account, &nmol) in &self.0.traces {
            let mut trace = account.identity_fields();
            trace.field(&nmol.to_le_bytes());
            e.field(&trace.into_bytes());
        }
        // Nothing where nothing is known. The first byte of a trace is the length of its slot, 0 or 4, so no trace reads like this.
        if let Some(structure) = &self.0.structure {
            e.field(b"structure");
            e.fields(structure.weights.0.map(i64::to_le_bytes));
            for (ix, known) in &structure.cuts {
                e.fields([ix.0.to_le_bytes()]);
                // An empty field where the account is not known.
                for n in known {
                    e.field(n.map(i64::to_le_bytes).as_ref().map_or(&[], |n| n));
                }
            }
        }
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.0.layout.layout()
    }
    pub(crate) fn split_columns(&self) -> &Arc<SplitColumns> {
        &self.0.layout
    }
    pub(crate) fn structure(&self) -> Option<&Structure> {
        self.0.structure.as_ref()
    }
    pub fn rows(&self) -> &StreamRows {
        &self.0.rows
    }
    pub fn traces(&self) -> &BTreeMap<TraceAccount, i64> {
        &self.0.traces
    }

    /// Material on each component's cut-rate basis, in femtograms. Include
    /// the organic chlorine carried by a component even when that trace is its
    /// only stock. Free salts and whole-stream traces have separate routings.
    pub fn cut_masses_fg(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
    ) -> Result<BTreeMap<ComponentIx, i128>, InventoryError> {
        if self.layout_digest() != layout.digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let trace_only = self.0.traces.keys().filter_map(|account| match account {
            TraceAccount::OrganicChlorine(ix) if !self.0.rows.contains_key(ix) => Some(*ix),
            _ => None,
        });
        self.0
            .rows
            .keys()
            .copied()
            .chain(trace_only)
            .map(|ix| Ok((ix, self.cut_mass_fg(layout, weights, ix)?)))
            .collect()
    }

    /// Mass of one material slot and its bound chlorine at this layout edition.
    /// A known empty slot contributes zero.
    pub fn cut_mass_fg(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        ix: ComponentIx,
    ) -> Result<i128, InventoryError> {
        if self.layout_digest() != layout.digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let row = self.0.rows.get(&ix).copied();
        if row.is_none() {
            slot(layout, ix)?;
        }
        let chlorine = self.0.traces.get(&TraceAccount::OrganicChlorine(ix));
        let chlorine = i128::from(chlorine.copied().unwrap_or(0));
        // Without a row, the slot weighs what its chlorine weighs.
        let (bulk_umol, ash_ug) = match row {
            Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) => (bulk_umol, ash_ug),
            None => ([0; 7], 0),
            Some(species) => {
                let mut elements = ElementInventory::default();
                elements.add_row(layout, ix, species)?;
                elements.atoms_nmol[17] += chlorine;
                return weights.mass_fg(&elements);
            }
        };
        let [c, h, s, n, o, ni, v] = bulk_umol.map(|umol| i128::from(umol) * 1000);
        let atoms = [
            (1, h),
            (6, c),
            (7, n),
            (8, o),
            (16, s),
            (17, chlorine),
            (23, v),
            (28, ni),
        ];
        weights.mass_of(ash_ug.into(), atoms)
    }

    /// Derive atoms independently of a unit kernel's asserted totals.
    pub fn elements(&self, layout: &ComponentLayout) -> Result<ElementInventory, InventoryError> {
        if layout.digest() != self.layout_digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        let mut totals = ElementInventory::default();
        // There are at most 2^32 distinct component indices. Even summing i64::MAX
        // µmol × 1000 × u16::MAX over all of them uses fewer than 122 signed bits.
        let mut attributed = [0i128; 8];
        for (&ix, &amount) in &self.0.rows {
            let MaterialAmount::Attributed { bulk_umol, ash_ug } = amount else {
                totals.add_row(layout, ix, amount)?;
                continue;
            };
            for (total, value) in attributed
                .iter_mut()
                .zip(bulk_umol.into_iter().chain([ash_ug]))
            {
                *total += i128::from(value);
            }
        }
        let [bulk_umol @ .., ash_ug] = attributed;
        for (z, umol) in BULK_ELEMENTS.into_iter().zip(bulk_umol) {
            totals.atoms_nmol[usize::from(z)] += umol * 1000;
        }
        totals.ash_ug += ash_ug;
        for (&account, &nmol) in &self.0.traces {
            for &(z, count) in account.formula() {
                totals.atoms_nmol[usize::from(z)] += i128::from(nmol) * i128::from(count);
            }
        }
        Ok(totals)
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    /// The mistake the check exists for: a child that takes over its parent's digest with rows of its own.
    #[test]
    #[should_panic(expected = "no longer matches its rows")]
    fn a_digest_copied_into_changed_rows_is_caught() {
        let kind = forl_types::ReferenceKind::parse("test").unwrap();
        let revision = forl_types::DependencyRef {
            digest: Digest32::of("test", b"layout"),
            kind: kind.clone(),
        };
        let nothing = ComponentKind::Unresolved { reason: kind };
        let layout = ComponentLayout::new(revision, vec![(ComponentIx(0), nothing)]).unwrap();
        let layout = layout.split_columns();
        let traces = |nmol| BTreeMap::from([(TraceAccount::Mercury, nmol)]);
        let nothing = StreamRows::in_order(Vec::new());
        let parent = StreamInventory::assembled(layout, nothing.clone(), traces(2), None);
        parent.digest();
        let child = StreamInventory(Arc::new(Material {
            layout: Arc::clone(layout),
            rows: nothing,
            traces: traces(1),
            structure: None,
            digest: parent.0.digest.clone(),
        }));
        child.digest();
    }
}
