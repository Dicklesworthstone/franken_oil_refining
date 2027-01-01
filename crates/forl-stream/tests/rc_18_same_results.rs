//! Mixes, element sums, cut masses and records against a plain second writing of each rule, on random streams (RC-18.7). The amounts and the
//! weights reach the ends of their ranges, so the refusals are compared too.

use forl_stream::{
    AtomicWeights, BULK_ELEMENTS, ComponentIx, ComponentKind, ComponentLayout, ElementInventory,
    InventoryError, MaterialAmount, StreamInventory, TraceAccount,
};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SpeciesToken, probe_digests};
use std::{cell::RefCell, collections::BTreeMap, ops::Bound, rc::Rc};

fn kind(name: &str) -> ReferenceKind {
    ReferenceKind::parse(name).unwrap()
}

const SPECIES: [(&str, &[(u8, u16)]); 4] = [
    ("H2", &[(1, 2)]),
    ("HCl", &[(1, 1), (17, 1)]),
    ("Ar", &[(18, 1)]),
    ("FeC5O5", &[(6, 5), (8, 5), (26, 1)]),
];

/// The accounts that the streams here have, with the slot they belong to and their atoms.
fn trace(account: TraceAccount) -> (Vec<u8>, &'static [(u8, u16)]) {
    match account {
        TraceAccount::OrganicChlorine(ix) => (ix.0.to_le_bytes().into(), &[(17, 1)]),
        TraceAccount::Mercury => (Vec::new(), &[(80, 1)]),
        TraceAccount::MagnesiumHydroxide => (Vec::new(), &[(12, 1), (8, 2), (1, 2)]),
        other => panic!("{other:?}"),
    }
}

/// Species, cuts, a lump and an unresolved slot in turn, with gaps between their indices.
fn layout(tag: &[u8]) -> ComponentLayout {
    let revision = DependencyRef {
        kind: kind("basis"),
        digest: Digest32::of("test.rc-18-7", tag),
    };
    let slots = (0..12u32).map(|k| {
        let what = match (k % 3, k) {
            (0, _) => ComponentKind::DefinedSpecies {
                species: SpeciesToken::parse(SPECIES[k as usize / 3].0).unwrap(),
                standard_state: kind("gas"),
                atoms: SPECIES[k as usize / 3].1.into(),
            },
            (_, 5) => ComponentKind::AttributedLump {
                class: kind("solids"),
                card: revision.clone(),
            },
            (_, 10) => ComponentKind::Unresolved {
                reason: kind("not-measured"),
            },
            _ => ComponentKind::Pseudocomponent {
                cut: kind(&format!("cut-{k}")),
                characterization: revision.clone(),
            },
        };
        (ComponentIx(2 * k + 1), what)
    });
    ComponentLayout::new(revision.clone(), slots.collect()).unwrap()
}

/// SplitMix64: a fixed seed gives the same streams on every machine.
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    /// Nothing, a small amount or one of any size up to `i64::MAX >> spare`.
    fn amount(&mut self, spare: u32) -> i64 {
        match self.below(4) {
            0 => 0,
            1 => self.below(1_000) as i64,
            // Every sixth of these is not made smaller, so that sums leave their range.
            _ => (self.next() >> (1 + spare)) as i64 >> (self.below(40).pow(2) / 40),
        }
    }

    fn stream(&mut self, layout: &ComponentLayout, spare: u32) -> StreamInventory {
        let (mut rows, mut traces) = (Vec::new(), Vec::new());
        for (ix, slot) in layout.slots() {
            if matches!(slot, ComponentKind::Pseudocomponent { .. }) && self.below(3) == 0 {
                traces.push((TraceAccount::OrganicChlorine(*ix), self.amount(spare)));
            }
            if self.below(4) == 0 {
                continue;
            }
            let row = if matches!(slot, ComponentKind::DefinedSpecies { .. }) {
                let umol = self.amount(spare);
                let lowest = if umol == 0 { 0 } else { -999 };
                MaterialAmount::Species {
                    umol,
                    carry_nmol: lowest + self.below((1_000 - lowest) as u64) as i16,
                }
            } else {
                MaterialAmount::Attributed {
                    bulk_umol: std::array::from_fn(|_| self.amount(spare)),
                    ash_ug: self.amount(spare),
                }
            };
            rows.push((*ix, row));
        }
        for account in [TraceAccount::Mercury, TraceAccount::MagnesiumHydroxide] {
            traces.push((account, self.amount(spare)));
        }
        StreamInventory::new(layout, rows, traces).unwrap()
    }
}

/// Every atom of these rows and traces, one after the other.
fn atoms_of<'a>(
    layout: &ComponentLayout,
    rows: impl IntoIterator<Item = (&'a ComponentIx, &'a MaterialAmount)>,
    traces: impl IntoIterator<Item = (&'a TraceAccount, &'a i64)>,
) -> ElementInventory {
    let mut sum = ElementInventory::default();
    for (ix, row) in rows {
        let slot = layout.slots().iter().find(|slot| slot.0 == *ix).unwrap();
        match (&slot.1, row) {
            (
                ComponentKind::DefinedSpecies { atoms, .. },
                MaterialAmount::Species { umol, carry_nmol },
            ) => {
                for &(z, count) in atoms.iter() {
                    let nmol = i128::from(*umol) * 1_000 + i128::from(*carry_nmol);
                    sum.atoms_nmol[usize::from(z)] += nmol * i128::from(count);
                }
            }
            (_, MaterialAmount::Attributed { bulk_umol, ash_ug }) => {
                for (k, z) in BULK_ELEMENTS.into_iter().enumerate() {
                    sum.atoms_nmol[usize::from(z)] += i128::from(bulk_umol[k]) * 1_000;
                }
                sum.ash_ug += i128::from(*ash_ug);
            }
            other => panic!("{other:?}"),
        }
    }
    for (&account, &nmol) in traces {
        for &(z, count) in trace(account).1 {
            sum.atoms_nmol[usize::from(z)] += i128::from(nmol) * i128::from(count);
        }
    }
    sum
}

/// Ash first, then each element that is there, from the lightest on.
fn mass_of(atoms: &ElementInventory, weights: &BTreeMap<u8, i64>) -> Result<i128, InventoryError> {
    let mut mass = atoms
        .ash_ug
        .checked_mul(1_000_000_000)
        .ok_or(InventoryError::Overflow)?;
    for (z, &amount) in (0..).zip(&atoms.atoms_nmol) {
        if amount == 0 {
            continue;
        }
        let Some(&weight) = weights.get(&z) else {
            return Err(InventoryError::MissingWeight(z));
        };
        mass = amount
            .checked_mul(i128::from(weight))
            .and_then(|part| mass.checked_add(part))
            .ok_or(InventoryError::Overflow)?;
    }
    Ok(mass)
}

#[test]
fn element_sums_and_cut_masses_follow_the_plain_rule() {
    let layout = layout(b"one");
    let mut random = Random(187);
    let (mut weighed, mut missing, mut too_large) = (0, [0; 119], 0);
    for round in 0..4_000 {
        let stream = random.stream(&layout, 0);
        let atoms = atoms_of(&layout, stream.rows(), stream.traces());
        assert_eq!(stream.elements(&layout).unwrap(), atoms);

        // Every other round an element has no weight, and in some rounds a weight is near the end of its range.
        let mut weights: BTreeMap<u8, i64> = BTreeMap::new();
        for z in [1, 6, 7, 8, 12, 16, 17, 18, 23, 26, 28, 80] {
            let huge = round % 5 == 0 && random.below(4) == 0;
            weights.insert(
                z,
                if huge {
                    i64::MAX
                } else {
                    1 + random.below(1 << 40) as i64
                },
            );
        }
        if round % 2 == 0 {
            for _ in 0..1 + random.below(3) {
                let known: Vec<u8> = weights.keys().copied().collect();
                weights.remove(&known[random.below(known.len() as u64) as usize]);
            }
        }
        let pairs: Vec<_> = weights.iter().map(|(&z, &weight)| (z, weight)).collect();
        let edition = AtomicWeights::new(Digest32::of("test", b"weights"), &pairs).unwrap();
        assert_eq!(edition.mass_fg(&atoms), mass_of(&atoms, &weights));

        let mut masses = Ok(BTreeMap::new());
        for (ix, slot) in layout.slots() {
            let row = stream.rows().range(ix..=ix).next();
            let chlorine = TraceAccount::OrganicChlorine(*ix);
            let chlorine = stream.traces().get_key_value(&chlorine);
            let expected = mass_of(&atoms_of(&layout, row, chlorine), &weights);
            assert_eq!(
                stream.cut_mass_fg(&layout, &edition, *ix),
                expected,
                "{slot:?}"
            );
            match expected {
                Err(InventoryError::MissingWeight(z)) => missing[usize::from(z)] += 1,
                Err(_) => too_large += 1,
                Ok(_) => weighed += 1,
            }
            if row.is_none() && chlorine.is_none() {
                continue;
            }
            // Of several cuts that cannot be weighed, those with a row come first.
            let place = (row.is_none(), *ix);
            masses = match (masses, expected) {
                (Ok(mut masses), Ok(mass)) => {
                    masses.insert(*ix, mass);
                    Ok(masses)
                }
                (Ok(_), Err(why)) => Err((place, why)),
                (Err(before), Err(why)) if place < before.0 => Err((place, why)),
                (failed, _) => failed,
            };
        }
        let masses = masses.map_err(|(_, why)| why);
        assert_eq!(stream.cut_masses_fg(&layout, &edition), masses);
    }
    assert!(
        weighed > 10_000 && too_large > 500,
        "{weighed}, {too_large}"
    );
    for z in [1, 6, 7, 8, 16, 17, 23, 28] {
        assert!(missing[z] > 20, "element {z}: {}", missing[z]);
    }
}

/// The rows of a stream lie in one block. Whoever reads them sees what a map of them would show, in whatever order they came.
#[test]
fn rows_read_like_a_map() {
    let layout = layout(b"one");
    let mut random = Random(18_187);
    let (mut twice, mut backwards) = (0, 0);
    for _ in 0..2_000 {
        let stream = random.stream(&layout, 0);
        let (rows, map) = (stream.rows(), stream.rows().to_map());
        assert!(rows.iter().eq(&map) && rows.into_iter().rev().eq(map.iter().rev()));
        assert!(rows.keys().eq(map.keys()) && rows.values().eq(map.values()));
        assert_eq!((rows.len(), rows.is_empty()), (map.len(), map.is_empty()));
        assert_eq!(rows.iter().len(), map.len());
        assert_eq!(format!("{rows:?} {rows:#?}"), format!("{map:?} {map:#?}"));
        for ix in (0..26).map(ComponentIx) {
            assert_eq!(rows.get(&ix), map.get(&ix));
            assert_eq!(rows.contains_key(&ix), map.contains_key(&ix));
            if map.contains_key(&ix) {
                assert_eq!(rows[&ix], map[&ix]);
            }
        }
        let mut end = || {
            let ix = ComponentIx(random.below(26) as u32);
            match random.below(3) {
                0 => Bound::Included(ix),
                1 => Bound::Excluded(ix),
                _ => Bound::Unbounded,
            }
        };
        let (from, to) = (end(), end());
        let within = |ix: &ComponentIx| {
            (match from {
                Bound::Included(from) => from <= *ix,
                Bound::Excluded(from) => from < *ix,
                Bound::Unbounded => true,
            }) && match to {
                Bound::Included(to) => *ix <= to,
                Bound::Excluded(to) => *ix < to,
                Bound::Unbounded => true,
            }
        };
        let expected = map.iter().filter(|(ix, _)| within(ix));
        assert!(rows.range((from, to)).eq(expected), "{from:?} to {to:?}");

        // The same rows in another order, and with one of them a second time.
        let mut mixed: Vec<_> = map.iter().map(|(&ix, &row)| (ix, row)).collect();
        for k in (1..mixed.len()).rev() {
            mixed.swap(k, random.below(k as u64 + 1) as usize);
        }
        backwards += u32::from(!mixed.is_sorted_by_key(|row| row.0));
        let traces = || stream.traces().iter().map(|(&trace, &nmol)| (trace, nmol));
        let again = StreamInventory::new(&layout, mixed.clone(), traces()).unwrap();
        assert_eq!((&again, again.digest()), (&stream, stream.digest()));
        let Some(&(ix, row)) = mixed.first() else {
            continue;
        };
        let asked: Vec<_> = mixed.iter().take(5).map(|row| row.0).collect();
        let part = stream.part(asked.iter().chain(&asked).copied(), []);
        let expected = map.iter().filter(|(ix, _)| asked.contains(ix));
        assert!(part.rows().iter().eq(expected));
        mixed.insert(random.below(mixed.len() as u64 + 1) as usize, (ix, row));
        let refused = StreamInventory::new(&layout, mixed, traces());
        assert_eq!(refused, Err(InventoryError::DuplicateComponent(ix)));
        twice += 1;
    }
    assert!(twice > 1_900 && backwards > 1_500, "{twice}, {backwards}");
}

/// Of any elements: amounts below nothing, sums that leave 128 bits, and atoms that no stream has.
#[test]
fn the_mass_of_any_elements_follows_the_plain_rule() {
    let mut random = Random(187_000);
    let weights: BTreeMap<u8, i64> =
        [(1, 1_007_975), (6, 12_010_600), (8, i64::MAX), (80, 3)].into();
    let pairs: Vec<_> = weights.iter().map(|(&z, &weight)| (z, weight)).collect();
    let edition = AtomicWeights::new(Digest32::of("test", b"any"), &pairs).unwrap();
    let (mut fine, mut below_nothing, mut too_large, mut missing) = (0, 0, 0, [0; 119]);
    for _ in 0..20_000 {
        let mut any = |one_of: u64| {
            let wide = i128::from(random.next()) << 64 | i128::from(random.next());
            if random.below(one_of) == 0 {
                wide >> random.below(127)
            } else {
                0
            }
        };
        let mut atoms = ElementInventory {
            ash_ug: any(2),
            ..Default::default()
        };
        for (z, one_of) in [(0, 20), (1, 2), (6, 2), (8, 4), (80, 2), (118, 20)] {
            atoms.atoms_nmol[z] = any(one_of);
        }
        let mass = edition.mass_fg(&atoms);
        assert_eq!(mass, mass_of(&atoms, &weights));
        match mass {
            Ok(mass) => {
                fine += 1;
                below_nothing += u32::from(mass < 0);
            }
            Err(InventoryError::MissingWeight(z)) => missing[usize::from(z)] += 1,
            Err(_) => too_large += 1,
        }
    }
    println!(
        "{fine} fine, {below_nothing} below nothing, {too_large} too large, {} and {}",
        missing[0], missing[118]
    );
    assert!(fine > 5_000 && below_nothing > 1_000 && too_large > 1_000);
    assert!(missing[0] > 200 && missing[118] > 200);
}

#[test]
fn a_slot_or_a_layout_that_is_not_there_is_refused() {
    let (layout, other) = (layout(b"one"), layout(b"another"));
    let stream = Random(1).stream(&layout, 0);
    let weights = AtomicWeights::new(Digest32::of("test", b"weights"), &[(1, 1)]).unwrap();
    let unknown = ComponentIx(2);
    assert_eq!(
        stream.cut_mass_fg(&layout, &weights, unknown),
        Err(InventoryError::UnknownComponent(unknown))
    );
    // The refusal of the layout comes first.
    for refusal in [
        stream.cut_mass_fg(&other, &weights, unknown).err(),
        stream.cut_mass_fg(&other, &weights, ComponentIx(1)).err(),
        stream.cut_masses_fg(&other, &weights).err(),
        stream.elements(&other).err(),
    ] {
        assert_eq!(refusal, Some(InventoryError::LayoutMismatch));
    }
}

/// Every account of its own, in the order of the feeds. A species settles its carries at the end.
fn mixed(
    layout: &ComponentLayout,
    feeds: &[StreamInventory],
) -> Result<StreamInventory, InventoryError> {
    let mut species = BTreeMap::<ComponentIx, (i128, i128)>::new();
    let mut accounts = BTreeMap::<(ComponentIx, usize), i64>::new();
    let mut traces = BTreeMap::<TraceAccount, i64>::new();
    let add = |total: &mut i64, value: i64| {
        *total = total.checked_add(value).ok_or(InventoryError::Overflow)?;
        Ok(())
    };
    for feed in feeds {
        if feed.layout_digest() != layout.digest() {
            return Err(InventoryError::LayoutMismatch);
        }
        for (&ix, &row) in feed.rows() {
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let (whole, carry) = species.entry(ix).or_default();
                    *whole += i128::from(umol);
                    *carry += i128::from(carry_nmol);
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (k, umol) in bulk_umol.into_iter().enumerate() {
                        add(accounts.entry((ix, k)).or_default(), umol)?;
                    }
                    add(accounts.entry((ix, 7)).or_default(), ash_ug)?;
                }
            }
        }
        for (&account, &nmol) in feed.traces() {
            add(traces.entry(account).or_default(), nmol)?;
        }
    }
    let mut rows = Vec::new();
    for (ix, (whole, carry)) in species {
        let (mut umol, mut carry) = (whole + carry / 1_000, carry % 1_000);
        if umol > i128::from(i64::MAX) && carry < 0 {
            (umol, carry) = (umol - 1, carry + 1_000);
        }
        let umol = i64::try_from(umol).map_err(|_| InventoryError::Overflow)?;
        let carry_nmol = carry as i16;
        rows.push((ix, MaterialAmount::Species { umol, carry_nmol }));
    }
    for &(ix, first) in accounts.keys() {
        if first == 0 {
            let bulk_umol = std::array::from_fn(|k| accounts[&(ix, k)]);
            let ash_ug = accounts[&(ix, 7)];
            rows.push((ix, MaterialAmount::Attributed { bulk_umol, ash_ug }));
        }
    }
    Ok(StreamInventory::new(layout, rows, traces).expect("a mix is an admissible stream"))
}

#[test]
fn a_mix_adds_every_account_by_itself() {
    let (layout, other) = (layout(b"one"), layout(b"another"));
    let mut random = Random(1_870);
    let (mut fine, mut too_large, mut foreign) = (0, 0, 0);
    for round in 0..4_000 {
        let feeds: Vec<_> = (0..random.below(6))
            .map(|_| {
                let of = if random.below(20) == 0 {
                    &other
                } else {
                    &layout
                };
                random.stream(of, if round % 2 == 0 { 0 } else { 3 })
            })
            .collect();
        let expected = mixed(&layout, &feeds);
        let mix = StreamInventory::mix(&layout, &feeds);
        if let (Ok(mix), Ok(expected)) = (&mix, &expected) {
            assert_eq!(mix.digest(), expected.digest());
        }
        assert_eq!(mix, expected);
        match mix {
            Ok(_) => fine += 1,
            Err(InventoryError::LayoutMismatch) => foreign += 1,
            Err(_) => too_large += 1,
        }
    }
    assert!(
        fine > 1_500 && too_large > 300 && foreign > 100,
        "{fine}, {too_large}, {foreign}"
    );
}

/// A sum may pass the end of the range only where a carry brings it back.
#[test]
fn a_species_at_the_end_of_its_range_settles_the_same() {
    let layout = layout(b"one");
    let stream = |umol, carry_nmol| {
        let row = MaterialAmount::Species { umol, carry_nmol };
        StreamInventory::new(&layout, [(ComponentIx(1), row)], []).unwrap()
    };
    let mut fits = 0;
    for whole in -2..=2 {
        for carry in [-999, -501, -500, -1, 0, 1, 500, 501, 999] {
            for other in [-999, -500, -499, 0, 499, 500, 999] {
                let feeds = [
                    stream(i64::MAX / 2 + whole, carry),
                    stream(i64::MAX / 2 + 1, other),
                ];
                let mix = StreamInventory::mix(&layout, &feeds);
                fits += u32::from(mix.is_ok());
                assert_eq!(mix, mixed(&layout, &feeds));
            }
        }
    }
    assert!((100..300).contains(&fits), "{fits}");
}

/// The record of a stream, field by field, and what the probe reports of it.
#[test]
fn the_record_is_written_as_before() {
    let layout = layout(b"one");
    let mut random = Random(18_700);
    for _ in 0..1_000 {
        let stream = random.stream(&layout, 0);
        let mut record = Encoder::new();
        record.field(layout.digest().as_bytes());
        record.field(&(stream.rows().len() as u64).to_le_bytes());
        for (ix, row) in stream.rows() {
            record.field(&ix.0.to_le_bytes());
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    record.field(&[0]);
                    record.field(&umol.to_le_bytes());
                    record.field(&carry_nmol.to_le_bytes());
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    record.field(&[1]);
                    bulk_umol
                        .iter()
                        .for_each(|n| record.field(&n.to_le_bytes()));
                    record.field(&ash_ug.to_le_bytes());
                }
            }
        }
        for (&account, nmol) in stream.traces() {
            let (slot, atoms) = trace(account);
            let mut inner = Encoder::new();
            inner.field(&slot);
            for (z, count) in atoms {
                inner.field(&[*z]);
                inner.field(&count.to_le_bytes());
            }
            inner.field(&nmol.to_le_bytes());
            record.field(&inner.into_bytes());
        }
        let record = record.into_bytes();
        let tag = "forl.stream-inventory.provisional.v1";
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        let digest = probe_digests(
            move |hashed| {
                if hashed.tag == Some(tag) {
                    sink.borrow_mut().push(hashed.canonical.to_vec());
                }
            },
            || stream.digest(),
        );
        assert_eq!(digest, Digest32::of(tag, &record));
        assert!(seen.borrow().iter().all(|bytes| *bytes == record));
        assert!(!seen.borrow().is_empty());
    }
}
