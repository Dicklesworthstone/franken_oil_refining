//! BD-054: what a stream knows of its cuts goes with them through splits, mixes and changes of the grid, by the integer rule of this
//! crate.

use forl_balance::IntegerApportioner;
use forl_basis::cut::{CutAccount, CutAccount::*, OxygenEvidence};
use forl_basis::{ComponentIx, ComponentKind, RecipientWeight, TbpBasisPair};
use forl_stream::{AtomicWeights, MaterialAmount, SplitError, StreamInventory, TraceAccount};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SpeciesToken};

/// The accounts that a row does not hold.
const BOUND: [CutAccount; 10] = [
    RefractorySulfur,
    BasicNitrogen,
    AromaticCarbon,
    OlefinicCarbon,
    NaphthenicCarbon,
    ParaffinicCarbon,
    ConradsonCarbon,
    Asphaltenes,
    Acid,
    IdealVolume,
];
const GAS: ComponentIx = ComponentIx(180);

fn pair() -> TbpBasisPair {
    let card = DependencyRef {
        kind: ReferenceKind::parse("fixture-cut").unwrap(),
        digest: Digest32::of("fixture", b"structure"),
    };
    let named = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2S").unwrap(),
        atoms: vec![(1, 2), (16, 1)].into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    TbpBasisPair::new(&card, &[named]).unwrap()
}

fn weights(carbon: i64) -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("fixture", b"weights"),
        &[
            (1, 1_007_940),
            (6, carbon),
            (7, 14_006_700),
            (8, 15_999_400),
            (16, 32_060_000),
            (17, 35_453_000),
            (23, 50_941_500),
            (28, 58_693_400),
        ],
    )
    .unwrap()
}

fn row(bulk_umol: [i64; 7], ash_ug: i64) -> MaterialAmount {
    MaterialAmount::Attributed { bulk_umol, ash_ug }
}

fn to(weights: &[u64]) -> Vec<RecipientWeight> {
    let recipient = |(ix, &weight)| RecipientWeight {
        component: ComponentIx(ix as u32),
        weight,
    };
    weights.iter().enumerate().map(recipient).collect()
}

fn accounts(stream: &StreamInventory, ix: u32) -> [Option<i64>; 10] {
    BOUND.map(|account| stream.account(ComponentIx(ix), account))
}

/// Numbers that nobody chose: a linear congruence (Knuth's MMIX).
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((u128::from(self.0) * n as u128) >> 64) as i64
    }

    /// A stream with some cuts, of each of which some accounts are known.
    fn stream(&mut self, pair: &TbpBasisPair, weights: &AtomicWeights) -> StreamInventory {
        let mut rows = vec![];
        let mut cuts = vec![];
        for ix in 0..6 {
            if self.below(4) == 0 {
                continue;
            }
            let component = ComponentIx(ix);
            let bulk = [40, 70, 9, 5, 12, 2, 3].map(|n| 1 + self.below(n));
            rows.push((component, row(bulk, self.below(300))));
            let kinds = [0; 4].map(|_| self.below(bulk[0] / 4 + 1));
            let amounts = [
                self.below(bulk[2] + 1),
                self.below(bulk[3] + 1),
                kinds[0],
                kinds[1],
                kinds[2],
                kinds[3],
                self.below(12 * bulk[0]),
                self.below(12 * bulk[0]),
                self.below(bulk[4] / 2 + 1),
                self.below(900),
            ];
            let said = BOUND.into_iter().zip(amounts);
            let said: Vec<_> = said.filter(|_| self.below(5) != 0).collect();
            cuts.push((component, said, OxygenEvidence::Declared));
        }
        let chlorine = TraceAccount::OrganicChlorine(ComponentIx(3));
        let gas = MaterialAmount::Species {
            umol: 1 + self.below(50),
            carry_nmol: self.below(500) as i16,
        };
        rows.push((GAS, gas));
        let plain = StreamInventory::new(pair.coarse(), rows, [(chlorine, 7)]).unwrap();
        let (stream, short) = plain.with_structure(pair.coarse(), weights, cuts).unwrap();
        assert!(short.is_empty());
        stream
    }
}

/// By hand: 5 µmol of sulfur, 2 of them refractory, in halves. By itself sulfur splits into 3 and 2. Behind its refractory part each
/// child gets 1 of that and the rest of 3 as 2 and 1.
#[test]
fn a_split_takes_the_elements_along_with_their_structure() {
    let pair = pair();
    let weights = weights(12_010_700);
    let ix = ComponentIx(70);
    let plain = StreamInventory::new(
        pair.coarse(),
        [(ix, row([100, 180, 5, 1, 7, 0, 0], 0))],
        [(TraceAccount::OrganicChlorine(ix), 9)],
    )
    .unwrap();
    let said = [(RefractorySulfur, 2), (Acid, 3), (ConradsonCarbon, 1_001)];
    let (known, _) = plain
        .with_structure(
            pair.coarse(),
            &weights,
            [(ix, said, OxygenEvidence::Declared)],
        )
        .unwrap();
    let split = known.split(&IntegerApportioner, &to(&[1, 0, 1])).unwrap();
    let [one, none, other] = [0, 1, 2].map(|i| &split.children[i].1);
    let of = |stream: &StreamInventory, account| stream.account(ix, account);
    assert_eq!([one, other].map(|s| of(s, RefractorySulfur)), [Some(1); 2]);
    assert_eq!([one, other].map(|s| of(s, Sulfur)), [Some(3), Some(2)]);
    // Two acids and one, each with its two atoms of oxygen; the seventh atom belongs to none.
    assert_eq!([one, other].map(|s| of(s, Acid)), [Some(2), Some(1)]);
    assert_eq!([one, other].map(|s| of(s, Oxygen)), [Some(5), Some(2)]);
    assert_eq!(
        [one, other].map(|s| of(s, ConradsonCarbon)),
        [Some(501), Some(500)]
    );
    // Nobody spoke of asphaltenes. A child does not know them, and an empty child has none.
    assert_eq!([one, other].map(|s| of(s, Asphaltenes)), [None; 2]);
    assert_eq!(of(none, Asphaltenes), Some(0));
    assert!(none.rows().is_empty());
    let children = [one.clone(), none.clone(), other.clone()];
    assert_eq!(
        StreamInventory::mix(pair.coarse(), &children).unwrap(),
        known
    );
    // One receipt for each amount that was split: carbon, hydrogen, two parts of sulfur, nitrogen, acid, the oxygen that is left,
    // coke and chlorine.
    assert_eq!(split.receipts.len(), 9);
}

/// One µmol of acid takes both of oxygen. By itself the oxygen goes to both children, and one of them would have an acid without it.
#[test]
fn an_acid_stays_whole() {
    let pair = pair();
    let ix = ComponentIx(9);
    let plain =
        StreamInventory::new(pair.coarse(), [(ix, row([30, 60, 0, 0, 2, 0, 0], 0))], []).unwrap();
    let (known, _) = plain
        .with_structure(
            pair.coarse(),
            &weights(12_010_700),
            [(ix, [(Acid, 1)], OxygenEvidence::Declared)],
        )
        .unwrap();
    let oxygen = |stream: &StreamInventory| {
        let split = stream.split(&IntegerApportioner, &to(&[1, 1])).unwrap();
        split
            .children
            .iter()
            .map(|(_, child)| child.account(ix, Oxygen).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(oxygen(&plain), [1, 1]);
    assert_eq!(oxygen(&known), [2, 0]);
}

/// Two µmol of vanadium weigh 101.88 µg, and one weighs 50.94. So 101 µg of coke fit into the whole and not into its halves.
#[test]
fn what_has_no_children_in_whole_units_is_refused() {
    let pair = pair();
    let ix = ComponentIx(9);
    let plain =
        StreamInventory::new(pair.coarse(), [(ix, row([0, 0, 0, 0, 0, 0, 2], 0))], []).unwrap();
    let (known, _) = plain
        .with_structure(
            pair.coarse(),
            &weights(12_010_700),
            [(ix, [(ConradsonCarbon, 101)], OxygenEvidence::Measured)],
        )
        .unwrap();
    let error = known.split(&IntegerApportioner, &to(&[1, 1])).err();
    assert_eq!(error, Some(SplitError::NoChildren(ix, ConradsonCarbon)));
    assert!(plain.split(&IntegerApportioner, &to(&[1, 1])).is_ok());
}

/// One atom cannot be halved, but its volume can. The second child is a volume and nothing else, and mixing brings it back.
#[test]
fn a_share_can_be_a_volume_alone() {
    let pair = pair();
    let ix = ComponentIx(9);
    let plain = StreamInventory::new(pair.coarse(), [(ix, row([1, 0, 0, 0, 0, 0, 0], 0))], []);
    let cuts = [(ix, [(IdealVolume, 9)], OxygenEvidence::Unmeasured)];
    let (known, _) = plain
        .unwrap()
        .with_structure(pair.coarse(), &weights(12_010_700), cuts)
        .unwrap();
    let split = known.split(&IntegerApportioner, &to(&[1, 1])).unwrap();
    let children: Vec<_> = split.children.into_iter().map(|(_, child)| child).collect();
    let held = |child: &StreamInventory| (child.rows().len(), child.account(ix, IdealVolume));
    assert_eq!(held(&children[0]), (1, Some(5)));
    assert_eq!(held(&children[1]), (0, Some(4)));
    assert_eq!(
        StreamInventory::mix(pair.coarse(), &children).unwrap(),
        known
    );
}

/// 1,000 streams of six cuts: the parts keep every bound and add up, and what is known stays exactly that.
#[test]
fn shares_of_a_stream_are_the_stream() {
    let pair = pair();
    let weights = weights(12_010_700);
    let mut dice = Dice(54);
    let mut split_up = 0;
    let mut shares_of_all = Encoder::new();
    for _ in 0..1_000 {
        let feed = dice.stream(&pair, &weights);
        let shares = [0; 3].map(|_| dice.below(5) as u64);
        if shares == [0; 3] {
            continue;
        }
        let split = feed.split(&IntegerApportioner, &to(&shares)).unwrap();
        split_up += 1;
        let mut children: Vec<_> = split.children.into_iter().map(|(_, s)| s).collect();
        for child in &children {
            shares_of_all.field(child.digest().as_bytes());
            for ix in 0..6 {
                let of = |account| child.account(ComponentIx(ix), account).unwrap_or(0);
                assert!(of(RefractorySulfur) <= of(Sulfur));
                assert!(of(BasicNitrogen) <= of(Nitrogen));
                assert!(2 * of(Acid) <= of(Oxygen));
                assert!(BOUND[2..6].iter().map(|a| of(*a)).sum::<i64>() <= of(Carbon));
                let fg = child.cut_mass_fg(pair.coarse(), &weights, ComponentIx(ix));
                let ug = fg.unwrap() / 1_000_000_000;
                assert!(i128::from(of(ConradsonCarbon).max(of(Asphaltenes))) <= ug);
                // A child with something in it knows what its parent knew.
                if child.rows().contains_key(&ComponentIx(ix)) {
                    let known = accounts(&feed, ix).map(|n| n.is_some());
                    assert_eq!(accounts(child, ix).map(|n| n.is_some()), known);
                }
            }
        }
        let mixed = StreamInventory::mix(pair.coarse(), &children).unwrap();
        assert_eq!(mixed, feed);
        assert_eq!(mixed.digest(), feed.digest());
        children.reverse();
        let turned = StreamInventory::mix(pair.coarse(), &children).unwrap();
        assert_eq!(turned.digest(), feed.digest());
    }
    assert!(split_up > 700, "{split_up} splits");
    // Every machine shares them out to the same bytes.
    let digest = Digest32::of("fixture", &shares_of_all.into_bytes());
    println!("case {{\"case\": \"streams\", \"count\": {split_up}, \"digest\": \"{digest}\"}}");
    assert_eq!(
        digest.to_string(),
        "b421eccb2030c82d6d115ce9a9984499631062077d567037bdea6abf40a4e185"
    );
}

#[test]
fn a_mixture_knows_what_every_feed_knows() {
    let pair = pair();
    let ours = weights(12_010_700);
    let ix = ComponentIx(20);
    let oil = |said: &[(CutAccount, i64)], weights| {
        let plain =
            StreamInventory::new(pair.coarse(), [(ix, row([50, 90, 4, 0, 6, 0, 0], 2))], []);
        let cuts = [(ix, said.to_vec(), OxygenEvidence::Declared)];
        let plain = plain.unwrap();
        plain
            .with_structure(pair.coarse(), weights, cuts)
            .unwrap()
            .0
    };
    let mix = |feeds: &[StreamInventory]| {
        let mixed = StreamInventory::mix(pair.coarse(), feeds).unwrap();
        [Acid, RefractorySulfur].map(|account| mixed.account(ix, account))
    };
    let both = oil(&[(Acid, 2), (RefractorySulfur, 3)], &ours);
    let acid = oil(&[(Acid, 1)], &ours);
    let nobody = oil(&[], &ours);
    assert_eq!(mix(&[both.clone(), both.clone()]), [Some(4), Some(6)]);
    assert_eq!(mix(&[both.clone(), acid.clone()]), [Some(3), None]);
    assert_eq!(mix(&[acid.clone(), both.clone()]), [Some(3), None]);
    assert_eq!(mix(&[both.clone(), nobody.clone()]), [None, None]);
    assert_eq!(mix(&[nobody, both.clone()]), [None, None]);
    // A feed without this cut has nothing to say about it.
    let water = StreamInventory::new(
        pair.coarse(),
        [(
            GAS,
            MaterialAmount::Species {
                umol: 5,
                carry_nmol: 0,
            },
        )],
        [(TraceAccount::CalciumChloride, 3)],
    )
    .unwrap();
    assert_eq!(mix(&[water, both.clone()]), [Some(2), Some(3)]);
    // Two cuts, and nobody knows the acid of one: the two together have no acid number.
    let beside = StreamInventory::new(
        pair.coarse(),
        [(ComponentIx(21), row([50, 90, 4, 0, 6, 0, 0], 2))],
        [],
    );
    let two = StreamInventory::mix(pair.coarse(), &[both.clone(), beside.unwrap()]).unwrap();
    let number = |last| two.acid_number(pair.coarse(), &ours, ix..=ComponentIx(last));
    assert!(number(20).unwrap().is_some());
    assert_eq!(number(21), Ok(None));
    // By other weights the coke was held against another mass. The order does not matter, even if they know different cuts.
    let theirs = oil(&[(Acid, 2)], &weights(12_011_000));
    assert_eq!(mix(&[both.clone(), theirs.clone()]), [None, None]);
    assert_eq!(mix(&[theirs, both.clone()]), [None, None]);
    let elsewhere = StreamInventory::new(
        pair.coarse(),
        [(ComponentIx(21), row([50, 90, 4, 0, 6, 0, 0], 2))],
        [],
    );
    let cuts = [(ComponentIx(21), [(Acid, 2)], OxygenEvidence::Declared)];
    let (elsewhere, _) = elsewhere
        .unwrap()
        .with_structure(pair.coarse(), &weights(12_011_000), cuts)
        .unwrap();
    assert_eq!(mix(&[both.clone(), elsewhere.clone()]), [None, None]);
    assert_eq!(mix(&[elsewhere, both]), [None, None]);
}

#[test]
fn a_finer_grid_and_back_is_the_same_stream() {
    let pair = pair();
    let weights = weights(12_010_700);
    let mut dice = Dice(5);
    let mut shapes = [[1; 5]; 180];
    for (bin, shape) in shapes.iter_mut().enumerate() {
        *shape = [0, 2, bin as u64 + 1, 7, 2];
    }
    let mut refined = 0;
    for _ in 0..200 {
        let feed = dice.stream(&pair, &weights);
        let Ok(fine) = feed.prolong_tbp(&pair, &shapes, &IntegerApportioner) else {
            continue;
        };
        refined += 1;
        let back = fine.inventory.restrict_tbp(&pair).unwrap();
        assert_eq!(back, feed);
        // The children know as much as the cut, and so does each alone.
        for (&ix, _) in fine.inventory.rows().range(..ComponentIx(900)) {
            let known = accounts(&feed, ix.0 / 5).map(|n| n.is_some());
            assert_eq!(accounts(&fine.inventory, ix.0).map(|n| n.is_some()), known);
        }
    }
    assert!(refined > 100, "{refined} streams");
    // If one child says nothing, the cut cannot be known.
    let fine = [ComponentIx(35), ComponentIx(36)];
    let rows = fine.map(|ix| (ix, row([9, 9, 2, 0, 0, 0, 0], 0)));
    let plain = StreamInventory::new(pair.fine(), rows, []).unwrap();
    let sulfur = |said: &[ComponentIx]| {
        let cuts = said
            .iter()
            .map(|&ix| (ix, [(RefractorySulfur, 1)], OxygenEvidence::Measured));
        let (fine, _) = plain.with_structure(pair.fine(), &weights, cuts).unwrap();
        let coarse = fine.restrict_tbp(&pair).unwrap();
        coarse.account(ComponentIx(7), RefractorySulfur)
    };
    assert_eq!(sulfur(&fine), Some(2));
    assert_eq!(sulfur(&fine[..1]), None);
}
