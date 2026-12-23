//! A stream inventory computes its digest once, and only once its rows are final (RC-18.5).

use forl_basis::ColumnSplit;
use forl_stream::{
    ComponentIx, ComponentKind, ComponentLayout, ExactApportioner, MaterialAmount, RecipientWeight,
    StreamInventory, TraceAccount,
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

    let fields = |parts: &[&[u8]]| {
        let mut out = Encoder::new();
        parts.iter().for_each(|part| out.field(part));
        out.into_bytes()
    };
    let name = |kind: &[u8], key: &[u8], column: u8| {
        let record = fields(&[layout.digest().as_bytes(), kind, key, &[column]]);
        Digest32::of("forl.stream-apportionment.provisional.v1", &record)
    };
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
