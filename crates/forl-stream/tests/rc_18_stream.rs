//! A stream inventory computes its digest once, and only once its rows are final (RC-18.5). The atomic weights keep theirs (RC-18.1), and
//! a layout keeps the names of the columns that every split of it asks for (RC-18.3).

use forl_basis::ColumnSplit;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, InventoryError,
    MaterialAmount, RecipientWeight, StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SpeciesToken, probe_digests};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

const GASES: u32 = 2;
const CUTS: u32 = 6;

fn layout() -> ComponentLayout {
    let kind = |s: &str| ReferenceKind::parse(s).unwrap();
    let revision = DependencyRef {
        kind: kind("basis"),
        digest: Digest32::of("test.rc-18", b"layout"),
    };
    let gas = |(name, z, n)| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        standard_state: kind("gas"),
        atoms: vec![(z, n)].into(),
    };
    let gases = [("H2", 1, 2), ("N2", 7, 2)].into_iter().map(gas);
    let cuts = (0..CUTS).map(|k| ComponentKind::Pseudocomponent {
        cut: kind(&format!("cut-{k}")),
        characterization: revision.clone(),
    });
    let slots = gases
        .chain(cuts)
        .zip(0..)
        .map(|(kind, ix)| (ComponentIx(ix), kind));
    ComponentLayout::new(revision.clone(), slots.collect()).unwrap()
}

/// SplitMix64: a fixed seed gives the same inventories on every machine.
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> i64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n) as i64
    }

    fn inventory(&mut self, layout: &ComponentLayout) -> StreamInventory {
        let mut rows = Vec::new();
        for ix in 0..GASES + CUTS {
            if self.below(4) == 0 {
                continue;
            }
            let amount = if ix < GASES {
                MaterialAmount::Species {
                    umol: 1 + self.below(1_000),
                    carry_nmol: self.below(1999) as i16 - 999,
                }
            } else {
                MaterialAmount::Attributed {
                    bulk_umol: std::array::from_fn(|_| self.below(500)),
                    ash_ug: self.below(20),
                }
            };
            rows.push((ComponentIx(ix), amount));
        }
        let traces = [
            (TraceAccount::Mercury, self.below(5)),
            (TraceAccount::SodiumChloride, self.below(5)),
        ];
        StreamInventory::new(layout, rows, traces).unwrap()
    }
}

/// How many stream digests `work` computes, leaving out the hashes that only check a remembered one.
fn computed<T>(work: impl FnOnce() -> T) -> (T, u32) {
    let made = Rc::new(Cell::new(0));
    let sink = Rc::clone(&made);
    let result = probe_digests(
        move |record| {
            let ours = record.tag == Some("forl.stream-inventory.provisional.v1");
            sink.set(sink.get() + u32::from(ours && !record.verification));
        },
        work,
    );
    (result, made.get())
}

fn rebuilt(layout: &ComponentLayout, stock: &StreamInventory) -> StreamInventory {
    let rows = stock.rows().iter().map(|(&ix, &row)| (ix, row));
    let traces = stock
        .traces()
        .iter()
        .map(|(&account, &nmol)| (account, nmol));
    StreamInventory::new(layout, rows, traces).unwrap()
}

#[test]
fn remembered_equals_recomputed() {
    let layout = layout();
    let mut random = Random(18);
    for _ in 0..1000 {
        let stock = random.inventory(&layout);
        let (digest, made) = computed(|| {
            let first = stock.digest();
            assert_eq!(first, stock.digest());
            assert_eq!(first, stock.digest());
            first
        });
        assert_eq!(made, 1);
        assert_eq!(digest, rebuilt(&layout, &stock).digest());
    }
}

#[test]
fn clone_keeps_digest() {
    let layout = layout();
    let stock = Random(5).inventory(&layout);
    // Copies share one digest, whether they are made before it is known or after.
    let early = stock.clone();
    let ((), made) = computed(|| {
        assert_eq!(early.digest(), stock.digest());
        assert_eq!(stock.clone().digest(), stock.digest());
    });
    assert_eq!(made, 1);
}

#[test]
fn equality_ignores_memory() {
    let layout = layout();
    let stock = Random(7).inventory(&layout);
    let fresh = rebuilt(&layout, &stock);
    let printed = format!("{stock:?}");
    stock.digest();
    assert_eq!(stock, fresh);
    assert_eq!(format!("{stock:?}"), printed);
    assert_eq!(format!("{fresh:?}"), printed);
}

/// Whole-number shares by weight; what is left goes to the last recipient with any weight.
struct Shares;
impl ExactApportioner for Shares {
    type Receipt = ();
    type Error = ();
    fn apportion(
        &self,
        _column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        let sum: i128 = recipients.iter().map(|r| i128::from(r.weight)).sum();
        let mut amounts: Box<[i128]> = recipients
            .iter()
            .map(|r| total * i128::from(r.weight) / sum)
            .collect();
        let last = recipients.iter().rposition(|r| r.weight > 0).ok_or(())?;
        amounts[last] += total - amounts.iter().sum::<i128>();
        Ok(ColumnSplit {
            amounts,
            receipt: (),
        })
    }
}

#[test]
fn children_of_a_split_are_fresh() {
    let layout = layout();
    let mut random = Random(11);
    for _ in 0..200 {
        let parent = random.inventory(&layout);
        let digest = parent.digest();
        let recipients: Vec<_> = (0..3)
            .map(|k| RecipientWeight {
                component: ComponentIx(k),
                weight: 1 + random.below(9) as u64,
            })
            .collect();
        let children: Vec<_> = parent.split(&Shares, &recipients).unwrap().children;
        let children: Vec<_> = children.into_iter().map(|(_, child)| child).collect();
        for child in &children {
            let (made_digest, made) = computed(|| child.digest());
            assert_eq!(made, 1, "a child starts without a digest");
            assert_eq!(made_digest, rebuilt(&layout, child).digest());
        }
        let whole = StreamInventory::mix(&layout, &children).unwrap();
        assert_eq!(whole.elements(&layout), parent.elements(&layout));
        assert_eq!(parent.digest(), digest);
        assert_eq!(whole.digest(), rebuilt(&layout, &whole).digest());
    }
}

/// Passes everything on to `Shares` and keeps the names and totals it was asked for.
#[derive(Default)]
struct Names(RefCell<Vec<(Digest32, i128)>>);
impl ExactApportioner for Names {
    type Receipt = ();
    type Error = ();
    fn apportion(
        &self,
        column: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        self.0.borrow_mut().push((column, total));
        Shares.apportion(column, total, recipients)
    }
}

/// These fields, one after the other, as a record.
fn fields(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Encoder::new();
    parts.iter().for_each(|part| out.field(part));
    out.into_bytes()
}

/// The name of a column, written a second time.
fn name(layout: &ComponentLayout, kind: &[u8], key: &[u8], column: u8) -> Digest32 {
    let record = fields(&[layout.digest().as_bytes(), kind, key, &[column]]);
    Digest32::of("forl.stream-apportionment.provisional.v1", &record)
}

/// An apportioner gets the name of the account with each total: layout, kind, key and column. It goes into the receipt, and nothing else
/// tells the receipts of two accounts with the same total apart. So every kind of name is written out here (RC-17).
#[test]
fn a_split_names_every_account_it_divides() {
    let layout = layout();
    let rows = [
        (
            0,
            MaterialAmount::Species {
                umol: 7,
                carry_nmol: 0,
            },
        ),
        (
            1,
            MaterialAmount::Species {
                umol: 3,
                carry_nmol: -250,
            },
        ),
        (
            4,
            MaterialAmount::Attributed {
                bulk_umol: [5, 0, 3, 0, 0, 0, 1],
                ash_ug: 2,
            },
        ),
    ];
    let salt = [(TraceAccount::SodiumChloride, 9)];
    let stock = StreamInventory::new(&layout, rows.map(|(ix, row)| (ComponentIx(ix), row)), salt);
    let recipients = [0, 1].map(|k| RecipientWeight {
        component: ComponentIx(k),
        weight: 1,
    });
    let names = Names::default();
    stock.unwrap().split(&names, &recipients).unwrap();

    let name = |kind: &[u8], key: &[u8], column| name(&layout, kind, key, column);
    let (hydrogen, nitrogen, cut) = (0u32.to_le_bytes(), 1u32.to_le_bytes(), 4u32.to_le_bytes());
    let grains = fields(&[&nitrogen, &3i64.to_le_bytes(), &(-250i16).to_le_bytes()]);
    // No component, then one sodium and one chlorine.
    let salt = fields(&[&[], &[11], &1u16.to_le_bytes(), &[17], &1u16.to_le_bytes()]);
    let expected = [
        (name(b"species", &hydrogen, 0), 7),
        (name(b"species-grains-v2", &grains, 1), 2750),
        (name(b"attributed", &cut, 0), 5),
        (name(b"attributed", &cut, 2), 3),
        (name(b"attributed", &cut, 6), 1),
        (name(b"attributed", &cut, 7), 2),
        (name(b"trace", &salt, 0), 9),
    ];
    assert_eq!(names.0.take(), expected);
}

/// A thousand random editions of the atomic weights.
#[test]
fn stored_equals_recomputed() {
    let mut random = Random(181);
    for n in 0..1000u32 {
        let revision = Digest32::of("test.rc-18.1", &n.to_le_bytes());
        let mut weights = [0i64; 119];
        for _ in 0..random.below(40) {
            weights[1 + random.below(118) as usize] = 1 + random.below(1 << 40);
        }
        // The order in which they are given does not matter, and an element without a weight counts as zero.
        let mut given: Vec<_> = (1..).zip(weights[1..].iter().copied()).collect();
        given.retain(|&(_, weight)| weight != 0);
        if random.below(2) == 0 {
            given.reverse();
        }
        let mut record = Encoder::new();
        record.field(revision.as_bytes());
        weights
            .iter()
            .for_each(|weight| record.field(&weight.to_le_bytes()));
        let digest = Digest32::of("forl.atomic-weights.provisional.v1", &record.into_bytes());
        assert_eq!(
            AtomicWeights::new(revision, &given).unwrap().digest(),
            digest
        );
    }
}

/// Layouts of random slots with gaps between them. Each knows the names of exactly the columns that its slots have.
#[test]
fn a_layout_keeps_the_names_of_its_columns() {
    let mut random = Random(183);
    let kind = |s: &str| ReferenceKind::parse(s).unwrap();
    for n in 0..200u32 {
        let revision = DependencyRef {
            kind: kind("basis"),
            digest: Digest32::of("test.rc-18.3", &n.to_le_bytes()),
        };
        let slots: Vec<_> = (0..40u32)
            .filter(|_| random.below(2) == 0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|ix| {
                let slot = match random.below(4) {
                    0 => ComponentKind::DefinedSpecies {
                        species: SpeciesToken::parse("H2").unwrap(),
                        standard_state: kind("gas"),
                        atoms: vec![(1, 2)].into(),
                    },
                    1 => ComponentKind::AttributedLump {
                        class: kind("lump"),
                        card: revision.clone(),
                    },
                    2 => ComponentKind::Pseudocomponent {
                        cut: kind(&format!("cut-{ix}")),
                        characterization: revision.clone(),
                    },
                    _ => ComponentKind::Unresolved {
                        reason: kind("unknown"),
                    },
                };
                (ComponentIx(ix), slot)
            })
            .collect();
        let Ok(layout) = ComponentLayout::new(revision, slots) else {
            continue;
        };
        let names = layout.split_columns();
        assert_eq!(names.layout(), layout.digest());
        for ix in 0..41 {
            let slot = layout.slots().iter().find(|slot| slot.0.0 == ix);
            let (what, columns): (&[u8], u8) = match slot.map(|slot| &slot.1) {
                Some(ComponentKind::DefinedSpecies { .. }) => (b"species", 1),
                Some(_) => (b"attributed", 8),
                None => (b"", 0),
            };
            for column in 0..10 {
                let expected =
                    (column < columns).then(|| name(&layout, what, &ix.to_le_bytes(), column));
                assert_eq!(names.fixed(ComponentIx(ix), column), expected);
            }
        }
    }
}

/// Material that nobody has resolved yet is stock like any other: a split divides it and names its columns.
#[test]
fn unresolved_material_can_be_split() {
    let kind = |s: &str| ReferenceKind::parse(s).unwrap();
    let revision = DependencyRef {
        kind: kind("basis"),
        digest: Digest32::of("test.rc-18", b"unresolved"),
    };
    let slot = ComponentKind::Unresolved {
        reason: kind("unknown"),
    };
    let layout = ComponentLayout::new(revision, vec![(ComponentIx(3), slot)]).unwrap();
    let row = |bulk_umol, ash_ug| {
        let row = MaterialAmount::Attributed { bulk_umol, ash_ug };
        [(ComponentIx(3), row)]
    };
    let stock = StreamInventory::new(&layout, row([6, 12, 0, 4, 0, 0, 2], 8), []).unwrap();
    let recipients = [0, 1].map(|k| RecipientWeight {
        component: ComponentIx(k),
        weight: 1,
    });
    let names = Names::default();
    let parts = stock.split(&names, &recipients).unwrap().children;
    let half = StreamInventory::new(&layout, row([3, 6, 0, 2, 0, 0, 1], 4), []).unwrap();
    assert_eq!(
        parts,
        [(ComponentIx(0), half.clone()), (ComponentIx(1), half)]
    );
    let expected = [(0, 6), (1, 12), (3, 4), (6, 2), (7, 8)]
        .map(|(column, n)| (name(&layout, b"attributed", &3u32.to_le_bytes(), column), n));
    assert_eq!(names.0.take(), expected);
}

/// A split makes a name only for what the layout cannot know: an amount in nanomoles and a trace. That is so for a stream that was
/// given its rows, for a mix and for the part of a split.
#[test]
fn a_split_makes_no_name_that_the_layout_has() {
    let layout = layout();
    let mut random = Random(12);
    let recipients = [0, 1].map(|k| RecipientWeight {
        component: ComponentIx(k),
        weight: 1 + u64::from(k),
    });
    let split = |stock: &StreamInventory| {
        let named = Rc::new(Cell::new(0));
        let sink = Rc::clone(&named);
        let parts = probe_digests(
            move |record| {
                let ours = record.tag == Some("forl.stream-apportionment.provisional.v1");
                sink.set(sink.get() + u32::from(ours));
            },
            || stock.split(&Shares, &recipients).unwrap().children,
        );
        let carried = |row: &&MaterialAmount| matches!(row, MaterialAmount::Species { carry_nmol, .. } if *carry_nmol != 0);
        let expected = stock.traces().len() + stock.rows().values().filter(carried).count();
        assert_eq!(named.get() as usize, expected);
        parts.into_iter().map(|(_, part)| part)
    };
    for _ in 0..200 {
        let stock = random.inventory(&layout);
        let parts: Vec<_> = split(&stock).collect();
        parts.iter().for_each(|part| drop(split(part)));
        drop(split(&StreamInventory::mix(&layout, &parts).unwrap()));
    }
}

/// A mix of one stream is that stream and keeps its digest. The long way, with an empty stream beside it, gives the same rows.
#[test]
fn a_mix_of_one_stream_is_that_stream() {
    let layout = layout();
    let other = DependencyRef {
        kind: ReferenceKind::parse("basis").unwrap(),
        digest: Digest32::of("test.rc-18", b"another layout"),
    };
    let other = ComponentLayout::new(other, layout.slots().to_vec()).unwrap();
    let empty = StreamInventory::new(&layout, [], []).unwrap();
    let mut random = Random(187);
    for _ in 0..200 {
        let stock = random.inventory(&layout);
        let digest = stock.digest();
        let one = std::slice::from_ref(&stock);
        let (mixed, made) = computed(|| {
            let mixed = StreamInventory::mix(&layout, one).unwrap();
            assert_eq!(mixed.digest(), digest);
            mixed
        });
        assert_eq!(made, 0, "the digest was known");
        assert_eq!(mixed, stock);
        let long = StreamInventory::mix(&layout, &[stock.clone(), empty.clone()]).unwrap();
        assert_eq!(long, stock);
        assert_eq!(long.digest(), digest);
        let refused = StreamInventory::mix(&other, one);
        assert_eq!(refused, Err(InventoryError::LayoutMismatch));
    }
}
