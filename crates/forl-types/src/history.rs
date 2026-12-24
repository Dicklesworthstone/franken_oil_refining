//! Records that only come and never go: the samples that have released a tank, the orders that have been applied. Such a
//! list grows for as long as a plant runs. Every step copies the state that holds it and digests that state, so neither
//! the copy nor the digest may cost more with every record.

use crate::{Digest32, DigestEncoder, Encoder, Fields};
use std::{cmp::Ordering, fmt, sync::Arc};

/// A sorted map whose copies share their entries. A copy costs one pointer. A new entry copies the path to its place, which
/// grows with the logarithm of the map, and only where another copy still needs the old path. No entry can be changed or
/// taken out.
pub struct SharedMap<K, V> {
    root: Link<K, V>,
    len: usize,
}

type Link<K, V> = Option<Arc<Node<K, V>>>;

struct Node<K, V> {
    entry: Arc<(K, V)>,
    /// Of the tree that starts here. The heights of the two sides differ by one at most.
    height: u8,
    sides: [Link<K, V>; 2],
}

fn height<K, V>(link: &Link<K, V>) -> u8 {
    link.as_ref().map_or(0, |node| node.height)
}

impl<K, V> Clone for Node<K, V> {
    fn clone(&self) -> Self {
        Self {
            entry: Arc::clone(&self.entry),
            height: self.height,
            sides: self.sides.clone(),
        }
    }
}

impl<K, V> Node<K, V> {
    fn measure(&mut self) {
        self.height = 1 + self.sides.iter().map(height).max().unwrap_or(0);
    }

    /// The node on this side takes the place of this one, which goes down to the other side.
    fn turn(&mut self, side: usize) {
        let Some(mut next) = self.sides[side].take() else {
            return;
        };
        let top = Arc::make_mut(&mut next);
        self.sides[side] = top.sides[1 - side].take();
        self.measure();
        std::mem::swap(self, top);
        self.sides[1 - side] = Some(next);
        self.measure();
    }

    /// Restore the balance after one side has grown by one.
    fn settle(&mut self) {
        let [left, right] = [height(&self.sides[0]), height(&self.sides[1])];
        if left.abs_diff(right) > 1 {
            let side = usize::from(right > left);
            if let Some(next) = &mut self.sides[side]
                && height(&next.sides[1 - side]) > height(&next.sides[side])
            {
                Arc::make_mut(next).turn(1 - side);
            }
            self.turn(side);
        } else {
            self.measure();
        }
    }
}

fn put<K: Ord, V>(link: &mut Link<K, V>, entry: Arc<(K, V)>) {
    let Some(node) = link else {
        *link = Some(Arc::new(Node {
            entry,
            height: 1,
            sides: [None, None],
        }));
        return;
    };
    let node = Arc::make_mut(node);
    put(&mut node.sides[usize::from(entry.0 > node.entry.0)], entry);
    node.settle();
}

impl<K, V> SharedMap<K, V> {
    pub fn new() -> Self {
        Self { root: None, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// In the order of the keys.
    pub fn iter(&self) -> SharedEntries<'_, K, V> {
        self.entries_from(0)
    }

    /// The last key first.
    pub fn backwards(&self) -> SharedEntries<'_, K, V> {
        self.entries_from(1)
    }

    /// Side 0 starts at the first key, side 1 at the last.
    fn entries_from(&self, side: usize) -> SharedEntries<'_, K, V> {
        let mut found = SharedEntries {
            ahead: Vec::new(),
            side,
        };
        found.down(&self.root);
        found
    }
}

impl<K: Ord, V> SharedMap<K, V> {
    pub fn get(&self, key: &K) -> Option<&V> {
        let mut link = &self.root;
        while let Some(node) = link {
            link = match key.cmp(&node.entry.0) {
                Ordering::Less => &node.sides[0],
                Ordering::Equal => return Some(&node.entry.1),
                Ordering::Greater => &node.sides[1],
            };
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// False if the key is there already. Then nothing changes.
    pub fn insert(&mut self, key: K, value: V) -> bool {
        if self.contains_key(&key) {
            return false;
        }
        put(&mut self.root, Arc::new((key, value)));
        self.len += 1;
        true
    }

    /// The entries from this key on, in the order of the keys.
    pub fn starting_at(&self, first: &K) -> SharedEntries<'_, K, V> {
        let mut found = SharedEntries {
            ahead: Vec::new(),
            side: 0,
        };
        let mut link = &self.root;
        while let Some(node) = link {
            let too_early = node.entry.0 < *first;
            if !too_early {
                found.ahead.push(node);
            }
            link = &node.sides[usize::from(too_early)];
        }
        found
    }
}

impl<K, V> Clone for SharedMap<K, V> {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            len: self.len,
        }
    }
}

impl<K, V> Default for SharedMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: PartialEq, V: PartialEq> PartialEq for SharedMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<K: Eq, V: Eq> Eq for SharedMap<K, V> {}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for SharedMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// The entries of a [`SharedMap`], in the order of their keys or against it.
pub struct SharedEntries<'a, K, V> {
    ahead: Vec<&'a Node<K, V>>,
    /// Where it starts: at the first key (0) or at the last (1).
    side: usize,
}

impl<'a, K, V> SharedEntries<'a, K, V> {
    fn down(&mut self, mut link: &'a Link<K, V>) {
        while let Some(node) = link {
            self.ahead.push(node);
            link = &node.sides[self.side];
        }
    }
}

impl<'a, K, V> Iterator for SharedEntries<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.ahead.pop()?;
        self.down(&node.sides[1 - self.side]);
        Some((&node.entry.0, &node.entry.1))
    }
}

/// What a key or a value of a [`History`] puts under the digest. All values of one type write the same number of fields, so
/// two different entries never write the same bytes.
pub trait HistoryEntry {
    fn write(&self, out: &mut impl Fields);
}

impl HistoryEntry for () {
    fn write(&self, _: &mut impl Fields) {}
}

impl HistoryEntry for u64 {
    fn write(&self, out: &mut impl Fields) {
        out.field(&self.to_le_bytes());
    }
}

impl HistoryEntry for Digest32 {
    fn write(&self, out: &mut impl Fields) {
        out.field(self.as_bytes());
    }
}

/// A [`SharedMap`] with a digest over every entry and over the order in which they came. A new entry is digested once,
/// together with the digest of all before it, and never again. The digest starts as that of the tag alone.
///
/// Two histories with the same entries in another order have different heads.
pub struct History<K, V = ()> {
    tag: &'static str,
    entries: SharedMap<K, Placed<V>>,
    head: Digest32,
}

#[derive(PartialEq, Eq)]
struct Placed<V> {
    place: usize,
    value: V,
}

/// Up to this many entries a build with debug assertions makes the head again at every use. Of a longer history it does so
/// at every multiple of this length.
const CHECKED: usize = 256;

impl<K, V> History<K, V> {
    /// The tag belongs to the entries. What holds the history has a tag of its own.
    pub fn new(tag: &'static str) -> Self {
        Self {
            tag,
            entries: SharedMap::new(),
            head: Digest32::of(tag, &[]),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// In the order of the keys.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries
            .iter()
            .map(|(key, placed)| (key, &placed.value))
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.iter().map(|(_, value)| value)
    }
}

impl<K: Ord, V> History<K, V> {
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key).map(|placed| &placed.value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    /// The entries from this key on, in the order of the keys.
    pub fn starting_at(&self, first: &K) -> impl Iterator<Item = (&K, &V)> {
        let entries = self.entries.starting_at(first);
        entries.map(|(key, placed)| (key, &placed.value))
    }
}

fn link(head: Digest32, key: &impl HistoryEntry, value: &impl HistoryEntry, out: &mut impl Fields) {
    out.field(head.as_bytes());
    key.write(out);
    value.write(out);
}

impl<K: Ord + HistoryEntry, V: HistoryEntry> History<K, V> {
    /// False if the key is there already. Then nothing changes.
    pub fn insert(&mut self, key: K, value: V) -> bool {
        if self.contains_key(&key) {
            return false;
        }
        let mut next = DigestEncoder::new(self.tag);
        link(self.head, &key, &value, &mut next);
        self.head = next.digest();
        let place = self.len();
        self.entries.insert(key, Placed { place, value })
    }

    /// The digest of the last entry and of all before it.
    pub fn head(&self) -> Digest32 {
        if cfg!(debug_assertions) && (self.len() <= CHECKED || self.len().is_multiple_of(CHECKED)) {
            assert_eq!(
                self.head,
                self.head_from_the_entries(),
                "a history of {} has an entry that its digest does not know",
                self.tag
            );
        }
        self.head
    }

    /// The same digest, made again from every entry.
    pub fn head_from_the_entries(&self) -> Digest32 {
        let mut entries: Vec<_> = self.entries.iter().collect();
        entries.sort_unstable_by_key(|(_, placed)| placed.place);
        let start = Digest32::tagged(self.tag, &[], true);
        entries.into_iter().fold(start, |head, (key, placed)| {
            let mut bytes = Encoder::new();
            link(head, key, &placed.value, &mut bytes);
            Digest32::tagged(self.tag, &bytes.into_bytes(), true)
        })
    }

    /// The two fields that stand for the whole history in the digest of what holds it: how many entries, and the head.
    pub fn write(&self, out: &mut impl Fields) {
        out.field(&(self.len() as u64).to_le_bytes());
        out.field(self.head().as_bytes());
    }
}

impl<V: HistoryEntry> History<u64, V> {
    /// For entries without a key of their own. Each gets the next number, from 0 on.
    pub fn push(&mut self, value: V) {
        self.insert(self.len() as u64, value);
    }
}

impl<K, V> Clone for History<K, V> {
    fn clone(&self) -> Self {
        Self {
            tag: self.tag,
            entries: self.entries.clone(),
            head: self.head,
        }
    }
}

impl<K: PartialEq, V: PartialEq> PartialEq for History<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.tag == other.tag && self.head == other.head && self.entries == other.entries
    }
}

impl<K: Eq, V: Eq> Eq for History<K, V> {}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for History<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const TAG: &str = "forl.test.history.v1";

    /// A fixed sequence of numbers without a pattern (xorshift).
    fn numbers(count: usize) -> impl Iterator<Item = u64> {
        let mut state = 20_261_223_u64;
        std::iter::repeat_with(move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        })
        .take(count)
    }

    /// Order, balance and heights of everything below a link. Returns its height.
    fn sound(link: &Link<u64, u64>) -> u8 {
        let Some(node) = link else { return 0 };
        let [left, right] = [sound(&node.sides[0]), sound(&node.sides[1])];
        assert!(left.abs_diff(right) <= 1);
        assert_eq!(node.height, 1 + left.max(right));
        let key = |link: &Link<u64, u64>| link.as_ref().map(|node| node.entry.0);
        assert!(key(&node.sides[0]).is_none_or(|left| left < node.entry.0));
        assert!(key(&node.sides[1]).is_none_or(|right| right > node.entry.0));
        node.height
    }

    #[test]
    fn a_shared_map_holds_what_a_sorted_map_holds() {
        let orders: [Vec<u64>; 4] = [
            (0..2_000).collect(),
            (0..2_000).rev().collect(),
            numbers(2_000).collect(),
            numbers(2_000).map(|n| n % 500).collect(),
        ];
        for keys in orders {
            let (mut shared, mut plain) = (SharedMap::new(), BTreeMap::new());
            let mut copies = Vec::new();
            for (value, key) in keys.into_iter().enumerate() {
                let value = value as u64;
                let new = !plain.contains_key(&key);
                plain.entry(key).or_insert(value);
                assert_eq!(shared.insert(key, value), new);
                if value.is_multiple_of(100) {
                    copies.push((shared.clone(), plain.clone()));
                }
            }
            copies.push((shared, plain));
            for (shared, plain) in &copies {
                let height = sound(&shared.root);
                assert!(f64::from(height) <= 1.45 * (shared.len() as f64 + 2.0).log2());
                assert_eq!(shared.len(), plain.len());
                assert!(shared.iter().eq(plain.iter()));
                assert!(shared.backwards().eq(plain.iter().rev()));
                for first in [0, 1, 250, 1_999, 2_000, u64::MAX] {
                    assert_eq!(shared.get(&first), plain.get(&first));
                    assert!(shared.starting_at(&first).eq(plain.range(first..)));
                }
            }
        }
    }

    /// A step works on a copy. If it is refused, the copy goes and the state is as it was.
    #[test]
    fn a_copy_shares_all_but_the_path_to_a_new_entry() {
        fn nodes(link: &Link<u64, u64>, into: &mut Vec<*const Node<u64, u64>>) {
            if let Some(node) = link {
                into.push(Arc::as_ptr(node));
                node.sides.iter().for_each(|side| nodes(side, into));
            }
        }
        let mut map = SharedMap::new();
        for key in numbers(10_000) {
            map.insert(key, key);
        }
        let mut old = Vec::new();
        nodes(&map.root, &mut old);
        old.sort_unstable();
        for key in numbers(10_100).skip(10_000) {
            let mut copy = map.clone();
            assert!(copy.insert(key, key));
            let mut all = Vec::new();
            nodes(&copy.root, &mut all);
            let new = all.iter().filter(|node| old.binary_search(node).is_err());
            // The path down, and what one turn at most moves beside it.
            assert!(new.count() <= usize::from(sound(&map.root)) + 3);
            assert!(!map.contains_key(&key));
        }
    }

    #[test]
    fn the_head_is_the_same_step_by_step_and_all_at_once() {
        let mut history = History::<u64, Digest32>::new(TAG);
        assert_eq!(history.head(), Digest32::of(TAG, &[]));
        for key in numbers(700) {
            let before = history.head();
            let value = Digest32::of(TAG, &key.to_le_bytes());
            let mut refused = history.clone();
            assert!(refused.insert(key, value));
            assert_ne!(refused.head(), before);
            drop(refused);
            assert_eq!(history.head_from_the_entries(), before);
            assert!(history.insert(key, value));
            assert_eq!(history.head_from_the_entries(), history.head());
            let after = history.head();
            assert!(!history.insert(key, before), "a key comes once");
            assert_eq!(history.head(), after);
            assert_eq!(history.get(&key), Some(&value));
        }
        assert_eq!(history.len(), 700);
    }

    #[test]
    fn a_changed_a_missing_or_a_moved_entry_changes_the_head() {
        let entries: Vec<(u64, Digest32)> = (0..40)
            .map(|key: u64| (key, Digest32::of(TAG, &key.to_le_bytes())))
            .collect();
        let head = |entries: &[(u64, Digest32)]| {
            let mut history = History::new(TAG);
            for &(key, value) in entries {
                assert!(history.insert(key, value));
            }
            history.head()
        };
        let whole = head(&entries);
        for at in 0..entries.len() {
            for byte in 0..32 {
                let mut changed = entries.clone();
                let mut bytes = *changed[at].1.as_bytes();
                bytes[byte] ^= 1;
                changed[at].1 = Digest32::from_bytes(bytes);
                assert_ne!(head(&changed), whole);
            }
            let mut renamed = entries.clone();
            renamed[at].0 += 1_000;
            assert_ne!(head(&renamed), whole);
            let mut missing = entries.clone();
            missing.remove(at);
            assert_ne!(head(&missing), whole);
            if at > 0 {
                let mut moved = entries.clone();
                moved.swap(at - 1, at);
                assert_ne!(head(&moved), whole, "the order counts");
            }
        }
        let mut other = History::<u64, Digest32>::new("forl.test.other-history.v1");
        for (key, value) in entries {
            other.insert(key, value);
        }
        assert_ne!(other.head(), whole, "the tag counts");
    }

    /// The planted fault: an entry that the chain has not seen.
    #[test]
    #[should_panic(expected = "has an entry that its digest does not know")]
    fn an_entry_beside_the_chain_stops_the_check() {
        let mut history = History::<u64>::new(TAG);
        history.insert(1, ());
        let placed = Placed {
            place: 1,
            value: (),
        };
        history.entries.insert(2, placed);
        history.head();
    }
}
