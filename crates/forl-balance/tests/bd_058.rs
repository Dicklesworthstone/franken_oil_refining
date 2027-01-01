//! BD-058, the test that ADR-026 asks for before a schema may freeze: 100,000 steps of a small refinery whose every account closes exactly.
//!
//! It is no model of a refinery. Dice say how far each reaction goes and how each stream is split. What is tried is the arithmetic under every model: the
//! layout of 209 slots, cards that balance, extents, splits, merges and origins, and the audit of each step. Ten units pass material to each other and keep
//! stocks. Twenty-five trains run 4,000 steps each, on eight boiling ranges of their own, so that all 180 are used.

use ReactionCoordinate::{AttributedElement, Species};
use TbpSpecies::*;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_balance::closure::{AuditError, StepMaterials};
use forl_balance::molecular_balance::{MolecularModel, audit_molecular_step};
use forl_balance::realizability::{MolecularSolution, RealizabilityCheck};
use forl_balance::{
    ApportionmentReceipt, IntegerApportioner, ReactionColumn, ReactionExtent, StoichMatrix,
};
use forl_basis::cut::{CutAccount, OxygenEvidence};
use forl_basis::realizability::{
    MolecularTarget, Realizability, RealizabilityOracle, RealizabilityWitness,
};
use forl_basis::{
    ColumnSplit, ComponentIx, ComponentLayout, ExactApportioner, RecipientWeight, TbpBasisPair,
    TbpGrid, TbpLump, TbpSpecies, TbpSpeciesBinding,
};
use forl_stream::origin::{OriginBudget, OriginId, OriginInflow, OriginVec, TauRet};
use forl_stream::{
    AtomicWeights, BULK_ELEMENTS, ElementInventory, InventoryError, MaterialAmount,
    StreamInventory, TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, DigestEncoder, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId,
    UnitCardRef, UnitId,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

const TRAINS: usize = 25;
const STEPS: i64 = 4_000;
const GRID: TbpGrid = TbpGrid::FiveDegrees;
/// The first slot behind the boiling ranges.
const NAMED: u32 = 180;
/// pg/µmol. Hydrogen and sulfur are LC-1's.
const WEIGHTS: [(u8, i64); 9] = [
    (1, 1_007_940),
    (6, 12_011_000),
    (7, 14_007_000),
    (8, 15_999_000),
    (16, 32_060_000),
    (17, 35_450_000),
    (23, 50_942_000),
    (28, 58_693_000),
    (80, 200_592_000),
];

/// What may be wrong with the refinery. Each has to stop it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fault {
    None,
    /// Every stream keeps its mass in whole milligrams.
    MassInMilligrams,
    /// Splits go by quotas in binary64.
    FloatQuota,
    /// CH4 + H2O = CO + 2 H2.
    TwoHydrogens,
    /// The regenerator burns coke as if it were a molecule.
    CokeIsAMolecule,
    /// The butenes have one hydrogen more than any mixture of ethene and propene.
    NoMixture,
}

/// Where the refinery stopped, and why.
#[derive(Debug)]
struct Stopped {
    code: Option<u16>,
    why: String,
}

fn stop(unit: &str, code: Option<u16>, why: impl Debug) -> Stopped {
    let why = format!("{unit}: {why:?}");
    Stopped { code, why }
}

struct Dice(u64);

impl Dice {
    fn below(&mut self, limit: i64) -> i64 {
        // Knuth's numbers (MMIX).
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
        ((u128::from(self.0) * limit as u128) >> 64) as i64
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, self.below(last as i64 + 1) as usize);
        }
    }

    /// Less than a µmol, of either sign.
    fn carry(&mut self) -> i16 {
        self.below(1_999) as i16 - 999
    }
}

fn gas(species: TbpSpecies) -> ReactionCoordinate {
    Species(species.slot(GRID))
}

fn atom(component: ComponentIx, atomic_number: u8) -> ReactionCoordinate {
    AttributedElement {
        component,
        atomic_number,
    }
}

fn unit_card(name: &str) -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse(&format!("card:test:l1:{name}@0.1.0")).unwrap(),
        digest: Digest32::of("test.card", name.as_bytes()),
    }
}

fn recipients(weights: &[i64]) -> Vec<RecipientWeight> {
    let of = |(ix, &weight)| RecipientWeight {
        component: ComponentIx(ix),
        weight: weight as u64,
    };
    (0..).zip(weights).map(of).collect()
}

/// These slots of a stream, and all the rest with the traces.
fn parts(
    stream: &StreamInventory,
    picked: impl Fn(ComponentIx) -> bool,
) -> (StreamInventory, StreamInventory) {
    let slots = |wanted: bool| {
        let all = stream.rows().keys().copied();
        all.filter(|ix| picked(*ix) == wanted).collect::<Vec<_>>()
    };
    let rest = stream.part(slots(false), stream.traces().keys().copied());
    (stream.part(slots(true), []), rest)
}

/// Who takes part in one turnover, and how many of them go in (negative) or come out.
type Equation = Vec<(ReactionCoordinate, i32)>;

/// What there is of everything that can react, counted beside the crate.
#[derive(Debug, Default, Eq, PartialEq)]
struct Stock(BTreeMap<ReactionCoordinate, i64>);

impl Stock {
    fn of(stream: &StreamInventory) -> Self {
        let mut stock = Self::default();
        for (&ix, row) in stream.rows() {
            match row {
                MaterialAmount::Species { umol, .. } => stock.add(Species(ix), *umol),
                MaterialAmount::Attributed { bulk_umol, .. } => {
                    for (z, umol) in BULK_ELEMENTS.into_iter().zip(bulk_umol) {
                        stock.add(atom(ix, z), *umol);
                    }
                }
            }
        }
        stock
    }

    fn add(&mut self, what: ReactionCoordinate, more: i64) {
        *self.0.entry(what).or_insert(0) += more;
        self.0
            .retain(|other, amount| *other != what || *amount != 0);
    }

    fn there(&self, what: ReactionCoordinate) -> i64 {
        self.0.get(&what).copied().unwrap_or(0)
    }

    /// How often this can happen, or its reverse.
    fn most(&self, equation: &Equation, reverse: bool) -> i64 {
        let used = equation.iter().filter(|part| (part.1 > 0) == reverse);
        let times = used.map(|&(what, count)| self.there(what) / i64::from(count.abs()));
        times.min().unwrap_or(0)
    }
}

enum Card {
    Molecules(StoichMatrix),
    Atoms(AttributedReactionCard),
}

/// Extents by the index of their reaction.
type Extents = Vec<(u32, ReactionExtent)>;

struct Reactor {
    unit: &'static str,
    equations: Vec<Equation>,
    card: Card,
}

impl Reactor {
    fn new(
        layout: &ComponentLayout,
        unit: &'static str,
        name: &str,
        equations: Vec<Equation>,
    ) -> Result<Self, Stopped> {
        let who: BTreeSet<_> = equations.iter().flatten().map(|part| part.0).collect();
        let coefficient = |equation: &Equation, what: ReactionCoordinate| {
            let part = equation.iter().find(|part| part.0 == what);
            part.map_or(0, |part| part.1)
        };
        let columns = (0..)
            .zip(&equations)
            .map(|(index, equation)| ReactionColumn {
                index,
                coefficients: who
                    .iter()
                    .map(|&what| coefficient(equation, what))
                    .collect(),
            });
        let columns = columns.collect();
        let molecules = who.iter().map(|what| match what {
            Species(ix) => Some(*ix),
            AttributedElement { .. } => None,
        });
        let card = if let Some(slots) = molecules.collect::<Option<Vec<_>>>() {
            StoichMatrix::admit_in_layout(unit_card(name), layout, &slots, columns)
                .map(Card::Molecules)
                .map_err(|e| stop(unit, e.refusal_code(), (e.subcase(), &e)))?
        } else {
            let who = who.into_iter().collect();
            AttributedReactionCard::admit_in_layout(unit_card(name), layout, who, columns)
                .map(Card::Atoms)
                .map_err(|e| stop(unit, e.refusal_code(), (e.subcase(), &e)))?
        };
        Ok(Self {
            unit,
            equations,
            card,
        })
    }

    fn reference(&self) -> &UnitCardRef {
        match &self.card {
            Card::Molecules(card) => card.card(),
            Card::Atoms(card) => card.card(),
        }
    }

    fn model<'a>(&'a self, extents: &'a [(u32, ReactionExtent)]) -> MolecularModel<'a> {
        match &self.card {
            Card::Molecules(matrix) => MolecularModel::Reactions { matrix, extents },
            Card::Atoms(card) => MolecularModel::AttributedReactions { card, extents },
        }
    }

    /// How far each reaction goes, one after the other from what is still there: a random part of the most that is possible, divided by its share. Zero
    /// stands for all of it, and a negative share may also go backwards. The shares repeat with the reactions.
    fn extents(&self, stock: &mut Stock, dice: &mut Dice, shares: &[i64]) -> Extents {
        let mut extents = Vec::with_capacity(self.equations.len());
        let reactions = (0..).zip(&self.equations).zip(shares.iter().cycle());
        for ((index, equation), &share) in reactions {
            let reverse = share < 0 && dice.below(2) == 0;
            let most = stock.most(equation, reverse);
            let turns = match share {
                0 => most,
                _ => dice.below(most / share.abs() + 1),
            };
            let turns = if reverse { -turns } else { turns };
            for &(what, count) in equation {
                stock.add(what, i64::from(count) * turns);
            }
            extents.push((index, ReactionExtent(turns)));
        }
        extents
    }

    fn apply(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        extents: &[(u32, ReactionExtent)],
    ) -> Result<StreamInventory, Stopped> {
        match &self.card {
            Card::Molecules(card) => card
                .apply_to_stream(layout, feed, extents)
                .map_err(|e| stop(self.unit, None, e)),
            Card::Atoms(card) => card
                .apply_to_stream(layout, feed, extents)
                .map_err(|e| stop(self.unit, e.refusal_code(), e)),
        }
    }
}

struct Refinery {
    pair: TbpBasisPair,
    weights: AtomicWeights,
    fault: Fault,
    ranges: [ComponentIx; 8],
    transfer: UnitCardRef,
    steam: Reactor,
    treating: Reactor,
    claus: Reactor,
    tail: Reactor,
    cracking: Reactor,
    burning: Reactor,
    opening: Reactor,
}

/// The stocks between two steps, and what the ledger says so far.
struct State {
    dice: Dice,
    step: i64,
    tank: (StreamInventory, OriginVec),
    amine: StreamInventory,
    recycle: StreamInventory,
    catalyst: StreamInventory,
    products: StreamInventory,
    /// All that came in less all that went out.
    net: ElementInventory,
    ledger: Digest32,
    audits: u64,
}

impl State {
    fn write(&mut self, what: Digest32) {
        let mut record = DigestEncoder::new("forl.test.bd-058.ledger.v1");
        record.field(self.ledger.as_bytes());
        record.field(what.as_bytes());
        self.ledger = record.digest();
    }
}

impl Refinery {
    fn new(train: usize, fault: Fault) -> Result<Self, Stopped> {
        let name = |of: &str| ReferenceKind::parse(of).unwrap();
        let source = |of: String| DependencyRef {
            kind: name("fixture-card"),
            digest: Digest32::of("fixture", of.as_bytes()),
        };
        let binding = |slot: TbpSpecies| {
            Some(TbpSpeciesBinding {
                token: SpeciesToken::parse(&format!("fixture.{slot:?}")).unwrap(),
                standard_state: name("fixture-state"),
            })
        };
        let lump = |slot: TbpLump| Some(source(format!("{slot:?}")));
        let pair = TbpBasisPair::refinery(&source("assay".into()), binding, lump).unwrap();
        let layout = pair.coarse();
        let weights = AtomicWeights::new(layout.digest(), &WEIGHTS).unwrap();
        let ranges = std::array::from_fn(|n| ComponentIx((8 * train + n) as u32 % NAMED));
        let [butenes, coke] = [TbpLump::C4Olefins, TbpLump::Coke].map(|lump| lump.slot(GRID));

        let hydrogens = if fault == Fault::TwoHydrogens { 2 } else { 3 };
        let reform = [
            (Methane, -1),
            (Water, -1),
            (CarbonMonoxide, 1),
            (Hydrogen, hydrogens),
        ];
        let shift = [
            (CarbonMonoxide, -1),
            (Water, -1),
            (CarbonDioxide, 1),
            (Hydrogen, 1),
        ];
        let furnace = [
            (HydrogenSulfide, -2),
            (Oxygen, -3),
            (SulfurDioxide, 2),
            (Water, 2),
        ];
        let converter = [
            (HydrogenSulfide, -2),
            (SulfurDioxide, -1),
            (ElementalSulfur, 3),
            (Water, 2),
        ];
        let reduce = [
            (SulfurDioxide, -1),
            (Hydrogen, -3),
            (HydrogenSulfide, 1),
            (Water, 2),
        ];
        let of = |parts: [(TbpSpecies, i32); 4]| parts.map(|(who, count)| (gas(who), count)).into();

        let treat = |oil: ComponentIx| -> [Equation; 5] {
            [
                vec![
                    (atom(oil, 16), -1),
                    (atom(oil, 1), 2),
                    (gas(Hydrogen), -2),
                    (gas(HydrogenSulfide), 1),
                ],
                vec![
                    (atom(oil, 7), -1),
                    (atom(oil, 1), 3),
                    (gas(Hydrogen), -3),
                    (gas(Ammonia), 1),
                ],
                vec![
                    (atom(oil, 8), -1),
                    (atom(oil, 1), 2),
                    (gas(Hydrogen), -2),
                    (gas(Water), 1),
                ],
                vec![(atom(oil, 6), -1), (gas(Hydrogen), -2), (gas(Methane), 1)],
                vec![(gas(Hydrogen), -1), (atom(oil, 1), 2)],
            ]
        };
        let crack = |oil: ComponentIx| -> [Equation; 11] {
            let to_coke = |z| vec![(atom(oil, z), -1), (atom(coke, z), 1)];
            [
                vec![(atom(oil, 6), -3), (atom(oil, 1), -6), (gas(Propene), 1)],
                vec![
                    (atom(oil, 6), -4),
                    (atom(oil, 1), -8),
                    (atom(butenes, 6), 4),
                    (atom(butenes, 1), 8),
                ],
                to_coke(6),
                to_coke(1),
                to_coke(16),
                to_coke(7),
                to_coke(28),
                to_coke(23),
                vec![
                    (atom(oil, 16), -1),
                    (atom(oil, 1), -2),
                    (gas(HydrogenSulfide), 1),
                ],
                vec![(atom(oil, 1), -2), (gas(Hydrogen), 1)],
                vec![(atom(oil, 8), -1), (atom(oil, 1), -2), (gas(Water), 1)],
            ]
        };
        let burnt = if fault == Fault::CokeIsAMolecule {
            Species(coke)
        } else {
            atom(coke, 6)
        };
        let burn = vec![
            vec![(burnt, -1), (gas(Oxygen), -1), (gas(CarbonDioxide), 1)],
            vec![(burnt, -2), (gas(Oxygen), -1), (gas(CarbonMonoxide), 2)],
            vec![(atom(coke, 1), -4), (gas(Oxygen), -1), (gas(Water), 2)],
            vec![
                (atom(coke, 16), -1),
                (gas(Oxygen), -1),
                (gas(SulfurDioxide), 1),
            ],
            vec![(atom(coke, 7), -2), (gas(Nitrogen), 1)],
        ];
        let open = vec![
            vec![
                (atom(butenes, 6), -2),
                (atom(butenes, 1), -4),
                (gas(Ethene), 1),
            ],
            vec![
                (atom(butenes, 6), -3),
                (atom(butenes, 1), -6),
                (gas(Propene), 1),
            ],
        ];
        Ok(Self {
            steam: Reactor::new(layout, "fixture/SM-1", "steam", vec![of(reform), of(shift)])?,
            treating: Reactor::new(
                layout,
                "fixture/HT-1",
                "treating",
                ranges.into_iter().flat_map(treat).collect(),
            )?,
            claus: Reactor::new(
                layout,
                "fixture/SR-1",
                "claus",
                vec![of(furnace), of(converter)],
            )?,
            tail: Reactor::new(layout, "fixture/TG-1", "tail", vec![of(reduce)])?,
            cracking: Reactor::new(
                layout,
                "fixture/RX-1",
                "cracking",
                ranges.into_iter().flat_map(crack).collect(),
            )?,
            burning: Reactor::new(layout, "fixture/RG-1", "burning", burn)?,
            opening: Reactor::new(layout, "fixture/OC-1", "opening", open)?,
            transfer: unit_card("transfer"),
            weights,
            fault,
            ranges,
            pair,
        })
    }

    fn layout(&self) -> &ComponentLayout {
        self.pair.coarse()
    }

    fn start(&self, train: usize) -> State {
        let empty = StreamInventory::new(self.layout(), [], []).unwrap();
        State {
            dice: Dice(0x0bd0_5800 + train as u64),
            step: 0,
            tank: (empty.clone(), OriginVec::default()),
            amine: empty.clone(),
            recycle: empty.clone(),
            catalyst: empty.clone(),
            products: empty,
            net: ElementInventory::default(),
            ledger: Digest32::of("test.train", &train.to_le_bytes()[..4]),
            audits: 0,
        }
    }

    fn molecules(&self, rows: &[(TbpSpecies, i64, i16)]) -> StreamInventory {
        let row = |&(species, umol, carry_nmol): &(TbpSpecies, i64, i16)| {
            (
                species.slot(GRID),
                MaterialAmount::Species { umol, carry_nmol },
            )
        };
        StreamInventory::new(self.layout(), rows.iter().map(row), []).unwrap()
    }

    fn air(&self, oxygen: i64, dice: &mut Dice) -> StreamInventory {
        self.molecules(&[(Oxygen, oxygen, 0), (Nitrogen, 4 * oxygen, dice.carry())])
    }

    fn mass_fg(&self, stream: &StreamInventory) -> i128 {
        let elements = stream.elements(self.layout()).unwrap();
        let fg = self.weights.mass_fg(&elements).unwrap();
        match self.fault {
            Fault::MassInMilligrams => fg / 1_000_000_000_000 * 1_000_000_000_000,
            _ => fg,
        }
    }

    fn mix(&self, streams: &[StreamInventory]) -> Result<StreamInventory, Stopped> {
        StreamInventory::mix(self.layout(), streams).map_err(|e| stop("mix", None, e))
    }

    /// Audit one unit over this step: every molecule, every atom of a cut or lump, ash, traces and the mass that follows from them.
    fn close(
        &self,
        state: &mut State,
        unit: &str,
        card: &UnitCardRef,
        materials: &StepMaterials<'_>,
        model: MolecularModel<'_>,
    ) -> Result<(), Stopped> {
        let id = UnitId::parse(unit).unwrap();
        let at = SimTimeNs(60_000_000_000 * state.step);
        let closed = audit_molecular_step(
            &id,
            at,
            card,
            self.layout(),
            &self.weights,
            materials,
            model,
        )
        .map_err(|e| stop(unit, e.refusal_code(), e))?;
        let mass = |streams: &[StreamInventory]| -> i128 {
            streams.iter().map(|stream| self.mass_fg(stream)).sum()
        };
        let residual = mass(materials.inflows) + mass(materials.holdup_before)
            - mass(materials.outflows)
            - mass(materials.holdup_after)
            - mass(materials.sinks);
        if residual != 0 {
            return Err(stop(unit, Some(101), format!("{residual} fg are gone")));
        }
        state.write(closed.digest);
        state.audits += 1;
        Ok(())
    }

    fn split(
        &self,
        state: &mut State,
        stream: &StreamInventory,
        weights: &[i64],
    ) -> Result<Vec<StreamInventory>, Stopped> {
        let split = stream
            .split(&IntegerApportioner, &recipients(weights))
            .map_err(|e| stop("split", None, e))?;
        state.write(ApportionmentReceipt::digest_all(&split.receipts));
        Ok(split.children.into_iter().map(|child| child.1).collect())
    }

    /// The most that a unit's inflows and stock allow, by dice, and its product. The test's own count of what is left agrees with it, and the molecules
    /// have a composition.
    fn react(
        &self,
        state: &mut State,
        reactor: &Reactor,
        shares: &[i64],
        materials: &[StreamInventory],
    ) -> Result<(StreamInventory, Extents), Stopped> {
        let feed = self.mix(materials)?;
        let mut stock = Stock::of(&feed);
        let extents = reactor.extents(&mut stock, &mut state.dice, shares);
        let product = reactor.apply(self.layout(), &feed, &extents)?;
        if Stock::of(&product) != stock {
            return Err(stop(reactor.unit, None, "the extents say something else"));
        }
        self.realizable(reactor.unit, &product)?;
        Ok((product, extents))
    }

    /// The molecules of a product are whole and there, and have the atoms that their formulas say.
    fn realizable(&self, unit: &str, product: &StreamInventory) -> Result<(), Stopped> {
        let (mut candidates, mut amounts) = (Vec::new(), Vec::new());
        let mut atoms = BTreeMap::new();
        for (&ix, row) in product.rows() {
            let MaterialAmount::Species { umol, .. } = row else {
                continue;
            };
            candidates.push(ix);
            amounts.push(*umol);
            for &(z, count) in TbpSpecies::ALL[(ix.0 - NAMED) as usize].formula() {
                *atoms.entry(z).or_insert(0) += i64::from(count) * umol;
            }
        }
        let atoms: Vec<_> = atoms.into_iter().collect();
        let target = MolecularTarget {
            candidates: &candidates,
            atoms: &atoms,
            bounds: &[],
        };
        let witness = RealizabilityWitness::Composition(&amounts);
        match RealizabilityCheck.verify(self.layout(), &target, witness) {
            Ok(Realizability::Realizable) => Ok(()),
            other => Err(stop(unit, Some(105), other)),
        }
    }

    /// A parcel of one crude: three of the train's boiling ranges, with their sub-accounts, some chlorine and mercury.
    fn parcel(&self, dice: &mut Dice, crude: u8) -> (StreamInventory, OriginVec) {
        let first = dice.below(8) as usize;
        let (mut rows, mut known) = (Vec::new(), Vec::new());
        for step in [0, 1, 3] {
            let ix = self.ranges[(first + step) % 8];
            let carbon = 1_000_000_000 + dice.below(2_000_000_000);
            let hydrogen = carbon / 1_000 * (1_200 + dice.below(901));
            let [sulfur, nitrogen, oxygen] = [40, 200, 300].map(|n| 2 + dice.below(carbon / n));
            let [nickel, vanadium, ash_ug] = [20_000, 60_000, 5_000].map(|n| dice.below(n));
            let bulk_umol = BULK_ELEMENTS.map(|z| match z {
                1 => hydrogen,
                6 => carbon,
                7 => nitrogen,
                8 => oxygen,
                16 => sulfur,
                23 => vanadium,
                _ => nickel,
            });
            rows.push((ix, MaterialAmount::Attributed { bulk_umol, ash_ug }));
            let accounts = [
                (CutAccount::RefractorySulfur, sulfur),
                (CutAccount::BasicNitrogen, nitrogen),
                (CutAccount::AromaticCarbon, carbon / 4),
                (CutAccount::OlefinicCarbon, carbon / 4),
                (CutAccount::NaphthenicCarbon, carbon / 4),
                (CutAccount::ParaffinicCarbon, carbon / 4),
                (CutAccount::ConradsonCarbon, 12 * carbon),
                (CutAccount::Asphaltenes, 12 * carbon),
                (CutAccount::Acid, oxygen / 2),
            ];
            let accounts = accounts.map(|(account, most)| (account, dice.below(most + 1)));
            known.push((ix, accounts, OxygenEvidence::Declared));
        }
        let chlorine = TraceAccount::OrganicChlorine(self.ranges[first]);
        let traces = [
            (chlorine, dice.below(5_000)),
            (TraceAccount::Mercury, dice.below(100)),
        ];
        let plain = StreamInventory::new(self.layout(), rows, traces).unwrap();
        let (stream, short) = plain
            .with_structure(self.layout(), &self.weights, known)
            .unwrap();
        assert!(short.is_empty());
        let origin = OriginId {
            source: Digest32::of("test.crude", &[crude]),
            card: Digest32::of("test.assay", &[crude]),
        };
        let elements = stream.elements(self.layout()).unwrap();
        let mass = self.weights.mass_fg(&elements).unwrap();
        (stream, OriginVec::single(origin, mass).unwrap())
    }

    /// Every child of a split keeps the bounds of its cuts: no more refractory sulfur than sulfur, and so on.
    fn bounded(&self, stream: &StreamInventory) -> Result<(), Stopped> {
        use CutAccount::*;
        for (&ix, row) in stream.rows() {
            let MaterialAmount::Attributed { bulk_umol, ash_ug } = row else {
                continue;
            };
            let forgotten = |account| stop("fixture/TK-1", None, ("forgotten", ix, account));
            let at = |account| {
                stream
                    .account(ix, account)
                    .ok_or_else(|| forgotten(account))
            };
            let of = |z: u8| WEIGHTS.iter().find(|row| row.0 == z).unwrap().1;
            let atoms = BULK_ELEMENTS.into_iter().zip(bulk_umol);
            let pg: i128 = atoms
                .map(|(z, umol)| i128::from(of(z)) * i128::from(*umol))
                .sum();
            let most_ug = pg / 1_000_000 + i128::from(*ash_ug);
            let kinds = at(AromaticCarbon)? + at(OlefinicCarbon)? + at(NaphthenicCarbon)?;
            let weighed = i128::from(at(ConradsonCarbon)?.max(at(Asphaltenes)?));
            let good = at(RefractorySulfur)? <= at(Sulfur)?
                && at(BasicNitrogen)? <= at(Nitrogen)?
                && kinds + at(ParaffinicCarbon)? <= at(Carbon)?
                && 2 * at(Acid)? <= at(Oxygen)?
                && weighed <= most_ug;
            if !good {
                return Err(stop("fixture/TK-1", None, ("a bound is broken", ix)));
            }
        }
        Ok(())
    }

    /// Down to the grid of 1 °C by any shape and back to 5 °C, and nothing has moved.
    fn there_and_back(&self, state: &mut State, stream: &StreamInventory) -> Result<(), Stopped> {
        let mut shapes = [[0; 5]; NAMED as usize];
        for range in self.ranges {
            let shape = &mut shapes[range.0 as usize];
            *shape = [0; 5].map(|_| state.dice.below(8) as u64);
            shape[state.dice.below(5) as usize] += 1;
        }
        let fine = stream
            .prolong_tbp(&self.pair, &shapes, &IntegerApportioner)
            .map_err(|e| stop("grids", None, e))?;
        let back = fine
            .inventory
            .restrict_tbp(&self.pair)
            .map_err(|e| stop("grids", None, e))?;
        if back != *stream {
            return Err(stop("grids", None, "the way back leads elsewhere"));
        }
        state.write(fine.inventory.digest());
        Ok(())
    }

    /// Crudes arrive in any order. What is in the tank does not depend on it, nor whose it is.
    fn feed_tank(&self, state: &mut State) -> Result<[StreamInventory; 2], Stopped> {
        let unit = "fixture/TK-1";
        let (tau, budget) = (
            TauRet::new(1, 100).unwrap(),
            OriginBudget { max_entries: 16 },
        );
        let parcels: Vec<_> = (0..5)
            .map(|crude| self.parcel(&mut state.dice, crude))
            .collect();
        let mut arrivals = parcels.clone();
        arrivals.push(state.tank.clone());
        let mut merged: Option<(StreamInventory, OriginVec)> = None;
        for _ in 0..2 {
            state.dice.shuffle(&mut arrivals);
            let streams: Vec<_> = arrivals.iter().map(|arrival| arrival.0.clone()).collect();
            let whose = arrivals.iter().map(|arrival| OriginInflow {
                origins: &arrival.1,
                residual_history: None,
            });
            let whose: Vec<_> = whose.collect();
            let mixed =
                OriginVec::mix_streams(self.layout(), &self.weights, &streams, &whose, tau, budget)
                    .map_err(|e| stop(unit, e.refusal_code(), e))?;
            if merged.as_ref().is_some_and(|before| *before != mixed) {
                return Err(stop(unit, None, "the order of arrival counts"));
            }
            merged = Some(mixed);
        }
        let (tank, origins) = merged.unwrap();
        let weights = [1_000, 1_000, 1_500].map(|n| 1 + state.dice.below(n));
        let whole = OriginInflow {
            origins: &origins,
            residual_history: None,
        };
        let split = whole
            .split_stream(
                &tank,
                self.layout(),
                &self.weights,
                &IntegerApportioner,
                &recipients(&weights),
                tau,
                budget,
            )
            .map_err(|e| stop(unit, None, e))?;
        state.write(ApportionmentReceipt::digest_all(&split.material_receipts));
        state.write(ApportionmentReceipt::digest_all(&split.origin_receipts));
        let Ok([oil, charge, left]) = <[_; 3]>::try_from(split.children) else {
            return Err(stop(unit, None, "three children"));
        };
        for child in [&oil, &charge, &left] {
            self.bounded(&child.1)?;
            state.write(child.2.digest());
        }
        self.there_and_back(state, &oil.1)?;
        let inflows: Vec<_> = parcels.into_iter().map(|parcel| parcel.0).collect();
        let (outflows, before) = ([oil.1, charge.1], [state.tank.0.clone()]);
        let materials = StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
            holdup_before: &before,
            holdup_after: std::slice::from_ref(&left.1),
            sinks: &[],
        };
        self.close(
            state,
            unit,
            &self.transfer,
            &materials,
            MolecularModel::Transfer,
        )?;
        state.tank = (left.1, left.2);
        self.world(state, &inflows, &[])?;
        Ok(outflows)
    }

    /// What crosses the fence.
    fn world(
        &self,
        state: &mut State,
        came: &[StreamInventory],
        went: &[StreamInventory],
    ) -> Result<(), Stopped> {
        for (streams, sign) in [(came, 1), (went, -1)] {
            for stream in streams {
                self.count(&mut state.net, stream, sign)?;
            }
        }
        Ok(())
    }

    fn count(
        &self,
        net: &mut ElementInventory,
        stream: &StreamInventory,
        sign: i128,
    ) -> Result<(), Stopped> {
        let elements = stream.elements(self.layout()).unwrap();
        let overflow = || stop("fence", Some(102), AuditError::Overflow);
        for (sum, more) in net.atoms_nmol.iter_mut().zip(elements.atoms_nmol) {
            *sum = sum.checked_add(sign * more).ok_or_else(overflow)?;
        }
        net.ash_ug = net
            .ash_ug
            .checked_add(sign * elements.ash_ug)
            .ok_or_else(overflow)?;
        Ok(())
    }

    /// Reforming with the shift behind it. It gives the hydrogen for the hydrotreater, and the rest.
    fn steam_reformer(&self, state: &mut State) -> Result<[StreamInventory; 2], Stopped> {
        let methane = 2_000_000_000 + state.dice.below(1_000_000_000);
        let carries = [state.dice.carry(), state.dice.carry()];
        let feed = [self.molecules(&[
            (Methane, methane, carries[0]),
            (Water, 3 * methane, carries[1]),
        ])];
        let (product, extents) = self.react(state, &self.steam, &[2, 2], &feed)?;
        let (hydrogen, rest) = parts(&product, |ix| ix == Hydrogen.slot(GRID));
        let outflows = [hydrogen, rest];
        let materials = StepMaterials {
            inflows: &feed,
            outflows: &outflows,
            ..StepMaterials::default()
        };
        let model = self.steam.model(&extents);
        self.close(
            state,
            self.steam.unit,
            self.steam.reference(),
            &materials,
            model,
        )?;
        self.world(state, &feed, &[])?;
        Ok(outflows)
    }

    fn hydrotreater(
        &self,
        state: &mut State,
        oil: StreamInventory,
        hydrogen: StreamInventory,
    ) -> Result<StreamInventory, Stopped> {
        let feed = [oil, hydrogen];
        let (product, extents) = self.react(state, &self.treating, &[1, 2, 2, 50, -10], &feed)?;
        let materials = StepMaterials {
            inflows: &feed,
            outflows: std::slice::from_ref(&product),
            ..StepMaterials::default()
        };
        let model = self.treating.model(&extents);
        self.close(
            state,
            self.treating.unit,
            self.treating.reference(),
            &materials,
            model,
        )?;
        Ok(product)
    }

    /// The amine holds hydrogen sulfide from step to step. It gives the oil, the gas, what slips through, and the acid gas.
    fn amine(
        &self,
        state: &mut State,
        treated: StreamInventory,
    ) -> Result<[StreamInventory; 4], Stopped> {
        let (inflows, before) = ([treated, state.recycle.clone()], [state.amine.clone()]);
        let all = self.mix(&[&inflows[..], &before].concat())?;
        let (sour, rest) = parts(&all, |ix| ix == HydrogenSulfide.slot(GRID));
        let (gases, oil) = parts(&rest, |ix| ix.0 >= NAMED);
        let weights = [10, 1_000, 300].map(|n| 1 + state.dice.below(n));
        let shared = self.split(state, &sour, &weights)?;
        let Ok([slip, acid, rich]) = <[_; 3]>::try_from(shared) else {
            return Err(stop("fixture/AM-1", None, "three children"));
        };
        let outflows = [oil, gases, slip, acid];
        let materials = StepMaterials {
            inflows: &inflows,
            outflows: &outflows,
            holdup_before: &before,
            holdup_after: std::slice::from_ref(&rich),
            sinks: &[],
        };
        let model = MolecularModel::Transfer;
        self.close(state, "fixture/AM-1", &self.transfer, &materials, model)?;
        state.amine = rich;
        Ok(outflows)
    }

    /// The Claus furnace and converter, and the unit behind them that sends the rest of the sulfur back to the amine.
    fn sulfur_plant(&self, state: &mut State, acid: StreamInventory) -> Result<(), Stopped> {
        let sulfide = Stock::of(&acid).there(gas(HydrogenSulfide));
        let oxygen = 1_000 + sulfide / 2 + state.dice.below(sulfide + 1);
        let feed = [acid, self.air(oxygen, &mut state.dice)];
        let (product, extents) = self.react(state, &self.claus, &[2, 1], &feed)?;
        let (sulfur, tail) = parts(&product, |ix| ix == ElementalSulfur.slot(GRID));
        let outflows = [sulfur, tail];
        let materials = StepMaterials {
            inflows: &feed,
            outflows: &outflows,
            ..StepMaterials::default()
        };
        let model = self.claus.model(&extents);
        self.close(
            state,
            self.claus.unit,
            self.claus.reference(),
            &materials,
            model,
        )?;
        self.world(state, &feed[1..], &outflows[..1])?;

        let [_, tail] = outflows;
        let dioxide = Stock::of(&tail).there(gas(SulfurDioxide));
        let hydrogen = 3 * dioxide + 1 + state.dice.below(1_000_000);
        let feed = [tail, self.molecules(&[(Hydrogen, hydrogen, 0)])];
        let (product, extents) = self.react(state, &self.tail, &[0], &feed)?;
        let (recycle, vent) = parts(&product, |ix| ix == HydrogenSulfide.slot(GRID));
        let outflows = [recycle, vent];
        let materials = StepMaterials {
            inflows: &feed,
            outflows: &outflows,
            ..StepMaterials::default()
        };
        let model = self.tail.model(&extents);
        self.close(
            state,
            self.tail.unit,
            self.tail.reference(),
            &materials,
            model,
        )?;
        self.world(state, &feed[1..], &outflows[1..])?;
        [state.recycle, _] = outflows;
        Ok(())
    }

    /// The riser, and the regenerator that burns its coke and keeps the metals until the catalyst is withdrawn. It gives what was cracked.
    fn cracker(
        &self,
        state: &mut State,
        charge: StreamInventory,
    ) -> Result<StreamInventory, Stopped> {
        let coke = TbpLump::Coke.slot(GRID);
        let shares = [10, 12, 20, 30, 3, 2, 0, 0, 3, 50, 2];
        let feed = [charge];
        let (product, extents) = self.react(state, &self.cracking, &shares, &feed)?;
        let (spent, cracked) = parts(&product, |ix| ix == coke);
        let outflows = [cracked, spent];
        let materials = StepMaterials {
            inflows: &feed,
            outflows: &outflows,
            ..StepMaterials::default()
        };
        let model = self.cracking.model(&extents);
        self.close(
            state,
            self.cracking.unit,
            self.cracking.reference(),
            &materials,
            model,
        )?;

        let [cracked, spent] = outflows;
        let before = [state.catalyst.clone()];
        let there = Stock::of(&self.mix(&[spent.clone(), before[0].clone()])?);
        let oxygen = 1_000
            + [6, 1, 16]
                .map(|z| there.there(atom(coke, z)))
                .iter()
                .sum::<i64>();
        let inflows = [spent, self.air(oxygen, &mut state.dice)];
        let all = [&inflows[..], &before].concat();
        let (product, extents) = self.react(state, &self.burning, &[1, 1, 1, 1, 1], &all)?;
        let (held, flue) = parts(&product, |ix| ix == coke);
        let shared = self.split(state, &held, &[9_990, 10])?;
        let Ok([catalyst, withdrawn]) = <[_; 2]>::try_from(shared) else {
            return Err(stop(self.burning.unit, None, "two children"));
        };
        let materials = StepMaterials {
            inflows: &inflows,
            outflows: std::slice::from_ref(&flue),
            holdup_before: &before,
            holdup_after: std::slice::from_ref(&catalyst),
            sinks: std::slice::from_ref(&withdrawn),
        };
        let model = self.burning.model(&extents);
        self.close(
            state,
            self.burning.unit,
            self.burning.reference(),
            &materials,
            model,
        )?;
        self.world(state, &inflows[1..], &[flue, withdrawn])?;
        state.catalyst = catalyst;
        Ok(cracked)
    }

    /// The butenes are a lump. They become ethene and propene with a composition as the proof, and by the card's extents as well.
    fn olefin_cracker(
        &self,
        state: &mut State,
        cracked: &StreamInventory,
    ) -> Result<[StreamInventory; 2], Stopped> {
        let unit = self.opening.unit;
        let lump = TbpLump::C4Olefins.slot(GRID);
        let candidates = [Ethene, Propene].map(|gas| gas.slot(GRID));
        let (butenes, rest) = parts(cracked, |ix| ix == lump);
        if self.fault == Fault::NoMixture {
            return Err(self.no_mixture(&butenes, lump, &candidates));
        }
        let fours = Stock::of(&butenes).there(atom(lump, 6)) / 4;
        let pairs = state.dice.below(2 * fours / 3 + 1);
        let amounts = [2 * fours - 3 * pairs, 2 * pairs];
        let extents = [
            (0, ReactionExtent(amounts[0])),
            (1, ReactionExtent(amounts[1])),
        ];
        let opened = self.opening.apply(self.layout(), &butenes, &extents)?;
        if fours > 0 {
            let witness = RealizabilityWitness::Composition(&amounts);
            let written = butenes
                .as_molecules(
                    self.layout(),
                    lump,
                    &candidates,
                    &[],
                    &RealizabilityCheck,
                    witness,
                )
                .map_err(|e| stop(unit, None, e))?;
            if written != opened {
                return Err(stop(unit, None, "the card and the composition differ"));
            }
        }
        self.realizable(unit, &opened)?;
        let materials = StepMaterials {
            inflows: std::slice::from_ref(&butenes),
            outflows: std::slice::from_ref(&opened),
            ..StepMaterials::default()
        };
        let model = self.opening.model(&extents);
        self.close(state, unit, self.opening.reference(), &materials, model)?;
        Ok([opened, rest])
    }

    /// One hydrogen too many. The solver proves that there is no mixture, and nothing is written.
    fn no_mixture(
        &self,
        butenes: &StreamInventory,
        lump: ComponentIx,
        candidates: &[ComponentIx],
    ) -> Stopped {
        let stock = Stock::of(butenes);
        let [carbon, hydrogen] = [6, 1].map(|z| stock.there(atom(lump, z)));
        let atoms = [(1, hydrogen + 1), (6, carbon)];
        let bulk_umol = BULK_ELEMENTS.map(|z| match z {
            1 => hydrogen + 1,
            6 => carbon,
            _ => 0,
        });
        let row = MaterialAmount::Attributed {
            bulk_umol,
            ash_ug: 0,
        };
        let stream = StreamInventory::new(self.layout(), [(lump, row)], []).unwrap();
        let target = MolecularTarget {
            candidates,
            atoms: &atoms,
            bounds: &[],
        };
        let solution = RealizabilityCheck.solve(self.layout(), &target, 0).unwrap();
        let MolecularSolution::Impossible(certificate) = solution else {
            panic!("{solution:?}");
        };
        let witness = certificate.witness();
        let error = stream
            .as_molecules(
                self.layout(),
                lump,
                candidates,
                &[],
                &RealizabilityCheck,
                witness,
            )
            .unwrap_err();
        let refusal = error.to_refusal().unwrap().unwrap();
        let code = Some(refusal.code().value());
        stop(self.opening.unit, code, refusal.subcase())
    }

    /// Everything that is to be sold meets here, in any order, and leaves in one to six shipments.
    fn product_tank(
        &self,
        state: &mut State,
        inflows: Vec<StreamInventory>,
    ) -> Result<(), Stopped> {
        let unit = "fixture/TK-2";
        let before = [state.products.clone()];
        let mut arrivals = [&inflows[..], &before].concat();
        let merged = self.mix(&arrivals)?;
        state.dice.shuffle(&mut arrivals);
        if self.mix(&arrivals)? != merged {
            return Err(stop(unit, None, "the order of arrival counts"));
        }
        let shipments = 1 + state.dice.below(6) as usize;
        let weights: Vec<_> = (0..=shipments)
            .map(|_| 1 + state.dice.below(1 << 30))
            .collect();
        let mut shared = self.split(state, &merged, &weights)?;
        let left = shared.split_off(shipments);
        let materials = StepMaterials {
            inflows: &inflows,
            outflows: &shared,
            holdup_before: &before,
            holdup_after: &left,
            sinks: &[],
        };
        self.close(
            state,
            unit,
            &self.transfer,
            &materials,
            MolecularModel::Transfer,
        )?;
        self.world(state, &[], &shared)?;
        state.products = left.into_iter().next().unwrap();
        Ok(())
    }

    fn step(&self, state: &mut State) -> Result<(), Stopped> {
        if state.step % 1_000 == 0 {
            match self.fault {
                Fault::FloatQuota => self.known_splits(&FloatQuota)?,
                _ => self.known_splits(&IntegerApportioner)?,
            }
        }
        let [oil, charge] = self.feed_tank(state)?;
        let [hydrogen, offgas] = self.steam_reformer(state)?;
        let treated = self.hydrotreater(state, oil, hydrogen)?;
        let [diesel, gases, slip, acid] = self.amine(state, treated)?;
        self.sulfur_plant(state, acid)?;
        let cracked = self.cracker(state, charge)?;
        let [olefins, rest] = self.olefin_cracker(state, &cracked)?;
        self.product_tank(state, vec![diesel, gases, slip, offgas, rest, olefins])?;

        // Over the whole fence and since the first step: what is not gone is in one of the five stocks.
        let mut left = state.net.clone();
        let stocks = [
            &state.tank.0,
            &state.amine,
            &state.recycle,
            &state.catalyst,
            &state.products,
        ];
        for stock in stocks {
            self.count(&mut left, stock, -1)?;
        }
        if left != ElementInventory::default() {
            return Err(stop("fence", Some(102), "something is gone or was made"));
        }
        state.step += 1;
        Ok(())
    }

    /// The known answers of §14.13 for a split, met by streams of methane on this layout.
    fn known_splits<A: ExactApportioner<Error: Debug>>(&self, kernel: &A) -> Result<(), Stopped> {
        let third = i64::MAX / 3;
        let known: [(i64, &[i64], &[i64]); 4] = [
            ((1 << 54) - 1, &[1, 1], &[1 << 53, (1 << 53) - 1]),
            (i64::MAX, &[1, 1, 1], &[third + 1, third, third]),
            (6, &[1, 1, 1, 1], &[2, 2, 1, 1]),
            (
                1_000_001,
                &[4_127, 3_311, 2_562],
                &[412_701, 331_100, 256_200],
            ),
        ];
        for (total, weights, expected) in known {
            let whole = self.molecules(&[(Methane, total, 0)]);
            let split = whole
                .split(kernel, &recipients(weights))
                .map_err(|e| stop("known split", None, e))?;
            for ((_, child), &umol) in split.children.iter().zip(expected) {
                if *child != self.molecules(&[(Methane, umol, 0)]) {
                    return Err(stop("known split", None, (total, child.rows())));
                }
            }
        }
        Ok(())
    }
}

/// The largest remainders of quotas in binary64.
struct FloatQuota;

impl ExactApportioner for FloatQuota {
    type Receipt = ();
    type Error = ();

    fn apportion(
        &self,
        _: Digest32,
        total: i128,
        recipients: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ()> {
        let sum: f64 = recipients.iter().map(|to| to.weight as f64).sum();
        let quota = |to: &RecipientWeight| total as f64 * (to.weight as f64 / sum);
        let quotas: Vec<_> = recipients.iter().map(quota).collect();
        let mut amounts: Box<[_]> = quotas.iter().map(|quota| quota.floor() as i128).collect();
        let left = total - amounts.iter().sum::<i128>();
        let mut order: Vec<_> = (0..quotas.len()).collect();
        order.sort_by(|&a, &b| quotas[b].fract().total_cmp(&quotas[a].fract()));
        for at in order.into_iter().take(left.max(0) as usize) {
            amounts[at] += 1;
        }
        Ok(ColumnSplit {
            amounts,
            receipt: (),
        })
    }
}

/// One train for so many steps: the end of its ledger and how many units were audited.
fn run(train: usize, fault: Fault, steps: i64) -> Result<(Digest32, u64), Stopped> {
    let refinery = Refinery::new(train, fault)?;
    let mut state = refinery.start(train);
    for _ in 0..steps {
        refinery.step(&mut state)?;
    }
    Ok((state.ledger, state.audits))
}

#[test]
fn a_hundred_thousand_steps_close_in_every_account() {
    let workers = 8;
    let mine = |first: usize| {
        let trains = (first..TRAINS).step_by(workers);
        let one = |train| match run(train, Fault::None, STEPS) {
            Ok(end) => (train, end),
            Err(stopped) => panic!("train {train}: {stopped:?}"),
        };
        trains.map(one).collect::<Vec<_>>()
    };
    let mut ends: Vec<_> = std::thread::scope(|scope| {
        let mine = &mine;
        let runs: Vec<_> = (0..workers)
            .map(|first| scope.spawn(move || mine(first)))
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().unwrap())
            .collect()
    });
    ends.sort_unstable_by_key(|end| end.0);
    let mut ledger = DigestEncoder::new("forl.test.bd-058.trains.v1");
    let mut audits = 0;
    for (_, (end, audited)) in &ends {
        ledger.field(end.as_bytes());
        audits += audited;
    }
    let ledger = ledger.digest().to_string();
    println!(
        r#"case {{"case": "ledger", "steps": 100000, "audits": {audits}, "digest": "{ledger}"}}"#
    );
    assert_eq!((ends.len() as i64 * STEPS, audits), (100_000, 1_000_000));
    // The same on every machine: nothing in it is a float.
    assert_eq!(ledger, LEDGER);
}

const LEDGER: &str = "82e190a14593f85c0bfb1731eab6e5b8310f4ac11249e13ff8a7efd61e7fd013";

#[test]
fn the_refinery_stops_at_every_planted_fault() {
    let (first, audits) = run(3, Fault::None, 20).unwrap();
    assert_eq!(audits, 200);
    assert_eq!(run(3, Fault::None, 20).unwrap().0, first);
    assert_ne!(run(4, Fault::None, 20).unwrap().0, first);
    for (fault, code, said) in [
        (Fault::MassInMilligrams, Some(101), "fg are gone"),
        (Fault::FloatQuota, None, "InvalidAllocation"),
        (
            Fault::TwoHydrogens,
            Some(102),
            "reaction_matrix_not_conserving",
        ),
        (Fault::CokeIsAMolecule, Some(917), "lump_bound_as_molecule"),
        (
            Fault::NoMixture,
            Some(105),
            "molecular_realizability_failed",
        ),
    ] {
        let stopped = run(3, fault, 20).expect_err("the fault goes unnoticed");
        assert_eq!(stopped.code, code, "{fault:?}: {stopped:?}");
        assert!(stopped.why.contains(said), "{fault:?}: {stopped:?}");
        let why = stopped.why.split([' ', '{']).next().unwrap();
        println!(
            r#"case {{"case": "{fault:?}", "stopped": "{why} {said}", "code": {}}}"#,
            code.unwrap_or(0)
        );
    }
}

/// 200,000 barrels a day at 135 kg with 12 % hydrogen. A tank that nobody empties is full after 2,868 days, and says so instead of going negative.
#[test]
fn a_tank_that_outgrows_its_column_is_refused() {
    let refinery = Refinery::new(0, Fault::None).unwrap();
    let day = 3_215_000_000_000_000;
    let bulk_umol = BULK_ELEMENTS.map(|z| if z == 1 { day } else { 0 });
    let oil = MaterialAmount::Attributed {
        bulk_umol,
        ash_ug: 0,
    };
    let row = [(refinery.ranges[0], oil)];
    let day_of_oil = StreamInventory::new(refinery.layout(), row, []).unwrap();
    let mut tank = StreamInventory::new(refinery.layout(), [], []).unwrap();
    let mut days = 0;
    let error = loop {
        match StreamInventory::mix(refinery.layout(), &[tank.clone(), day_of_oil.clone()]) {
            Ok(fuller) => (tank, days) = (fuller, days + 1),
            Err(error) => break error,
        }
    };
    assert_eq!(days, i64::MAX / day);
    assert_eq!(error, InventoryError::Overflow);
    assert_eq!(AuditError::Inventory(error).refusal_code(), Some(102));
}
