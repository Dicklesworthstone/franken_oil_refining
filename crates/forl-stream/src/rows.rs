//! The rows of an inventory: in the order of their slots, in one block of memory.

use super::{ComponentIx, MaterialAmount};
use std::collections::BTreeMap;
use std::ops::{Bound, Index, RangeBounds};

type Row = (ComponentIx, MaterialAmount);

/// What a stream holds of each slot, in the order of the slots. It reads like a map.
///
/// A crude has some hundred and eighty rows, and every unit makes its products anew in every pass. So they lie side by side, and not in a tree of
/// thirty small blocks.
#[derive(Clone, Eq, PartialEq)]
pub struct StreamRows(Box<[Row]>);

impl StreamRows {
    /// Rows that come in the order of their slots, each slot once.
    pub(crate) fn in_order(rows: Vec<Row>) -> Self {
        debug_assert!(
            rows.is_sorted_by(|a, b| a.0 < b.0),
            "the rows are out of order"
        );
        Self(rows.into_boxed_slice())
    }

    fn place(&self, ix: ComponentIx) -> Result<usize, usize> {
        self.0.binary_search_by_key(&ix, |row| row.0)
    }

    pub fn get(&self, ix: &ComponentIx) -> Option<&MaterialAmount> {
        self.place(*ix).ok().map(|n| &self.0[n].1)
    }

    pub fn contains_key(&self, ix: &ComponentIx) -> bool {
        self.place(*ix).is_ok()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> StreamRowsIter<'_> {
        StreamRowsIter(self.0.iter())
    }

    pub fn keys(
        &self,
    ) -> impl DoubleEndedIterator<Item = &ComponentIx> + ExactSizeIterator + Clone {
        self.0.iter().map(|row| &row.0)
    }

    pub fn values(
        &self,
    ) -> impl DoubleEndedIterator<Item = &MaterialAmount> + ExactSizeIterator + Clone {
        self.0.iter().map(|row| &row.1)
    }

    /// The rows of these slots. None if the range ends before it begins.
    pub fn range(&self, slots: impl RangeBounds<ComponentIx>) -> StreamRowsIter<'_> {
        let before = |ix: &ComponentIx| self.0.partition_point(|row| row.0 < *ix);
        let through = |ix: &ComponentIx| self.0.partition_point(|row| row.0 <= *ix);
        let from = match slots.start_bound() {
            Bound::Included(ix) => before(ix),
            Bound::Excluded(ix) => through(ix),
            Bound::Unbounded => 0,
        };
        let to = match slots.end_bound() {
            Bound::Included(ix) => through(ix),
            Bound::Excluded(ix) => before(ix),
            Bound::Unbounded => self.0.len(),
        };
        StreamRowsIter(self.0[from..to.max(from)].iter())
    }

    /// A map of its own, for whoever makes another inventory of them.
    pub fn to_map(&self) -> BTreeMap<ComponentIx, MaterialAmount> {
        self.0.iter().copied().collect()
    }
}

impl From<BTreeMap<ComponentIx, MaterialAmount>> for StreamRows {
    fn from(rows: BTreeMap<ComponentIx, MaterialAmount>) -> Self {
        Self::in_order(rows.into_iter().collect())
    }
}

/// As a map shows itself.
impl std::fmt::Debug for StreamRows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self).finish()
    }
}

impl Index<&ComponentIx> for StreamRows {
    type Output = MaterialAmount;

    fn index(&self, ix: &ComponentIx) -> &MaterialAmount {
        self.get(ix).expect("the stream holds nothing of this slot")
    }
}

impl<'a> IntoIterator for &'a StreamRows {
    type Item = (&'a ComponentIx, &'a MaterialAmount);
    type IntoIter = StreamRowsIter<'a>;

    fn into_iter(self) -> StreamRowsIter<'a> {
        self.iter()
    }
}

/// The slots of a stream with what it holds of each.
#[derive(Clone)]
pub struct StreamRowsIter<'a>(std::slice::Iter<'a, Row>);

fn apart(row: &Row) -> (&ComponentIx, &MaterialAmount) {
    (&row.0, &row.1)
}

impl<'a> Iterator for StreamRowsIter<'a> {
    type Item = (&'a ComponentIx, &'a MaterialAmount);

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(apart)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl DoubleEndedIterator for StreamRowsIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.next_back().map(apart)
    }
}

impl ExactSizeIterator for StreamRowsIter<'_> {}
