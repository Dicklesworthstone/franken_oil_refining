//! A thousand random runs over four tanks, with every remembered digest hashed again (RC-18.5, RC-18.3).
//!
//! After each move every tank is compared with an inventory built afresh from its rows. Test builds also carry debug
//! assertions, so each `digest()` below hashes the inventories, contents, tanks and farm it reads again and panics on a difference.
mod support;

use forl_balance::IntegerApportioner;
use forl_stream::{ComponentIx, MaterialAmount, StreamInventory, TraceAccount};
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginPolicy, ReceiptInput, SegregationRegistry, TankAvailability,
    TankAvailabilityTransition, TankContents, TankFarm, TankSeed, TankService, TankSpec,
};
use forl_types::{Digest32, ReferenceKind, SimTimeNs};
use support::{Fixture, RESIDUE, WATER, class, tank};

/// SplitMix64: a fixed seed gives the same runs on every machine.
struct Random(u64);
impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn stock(&mut self, f: &Fixture) -> StreamInventory {
        let water = MaterialAmount::Species {
            umol: 1 + self.below(40) as i64,
            carry_nmol: self.below(1999) as i16 - 999,
        };
        let residue = MaterialAmount::Attributed {
            bulk_umol: std::array::from_fn(|k| if k < 5 { self.below(60) as i64 } else { 0 }),
            ash_ug: self.below(9) as i64,
        };
        let rows: [(ComponentIx, _); 2] = [(WATER, water), (RESIDUE, residue)];
        let traces = [
            (TraceAccount::OrganicChlorine(RESIDUE), self.below(4) as i64),
            (TraceAccount::MagnesiumChloride, self.below(3) as i64),
        ];
        StreamInventory::new(&f.layout, rows, traces).unwrap()
    }
}

fn farm<'a>(f: &'a Fixture, random: &mut Random) -> TankFarm<'a> {
    // Small enough that many moves are refused for want of room.
    let envelope = MassEnvelope {
        heel_fg: 0,
        minimum_stock_fg: 50_000_000_000,
        maximum_fg: 6_000_000_000_000,
    };
    let seeds = (1..=4)
        .map(|number| TankSeed {
            spec: TankSpec {
                id: tank(number),
                service: TankService::Intermediate,
                segregation: class("clean"),
                envelope,
            },
            contents: TankContents::plain(random.stock(f)),
        })
        .collect();
    let registry =
        SegregationRegistry::new(vec![class("clean")], vec![(class("clean"), class("clean"))])
            .unwrap();
    let policy = OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 16,
    };
    TankFarm::new(&f.layout, &f.weights, registry, policy, seeds).unwrap()
}

/// One random receipt, withdrawal, transfer, release or change of service. Returns whether the farm took it.
fn random_move(farm: &mut TankFarm<'_>, f: &Fixture, random: &mut Random, at: SimTimeNs) -> bool {
    let source = tank(1 + random.below(4) as u8);
    let fraction = DrawFraction::new(1 + random.below(4), random.below(5)).unwrap();
    match random.below(5) {
        3 => {
            let specification = Digest32::of("test.rc-18.3", b"specification");
            farm.release(
                &source,
                specification,
                1 + u128::from(random.below(1 << 42)),
            )
            .is_ok()
        }
        4 => {
            let down = random.below(3) == 0;
            let change = TankAvailabilityTransition {
                tank: source,
                expected_farm: farm.digest(),
                at,
                availability: if down {
                    TankAvailability::OutOfService
                } else {
                    TankAvailability::InService
                },
                decision: Digest32::of("test.rc-18.3", b"decision"),
            };
            let receipt = farm.transition_availability(change);
            receipt.is_ok_and(|receipt| receipt.after_farm_digest() == farm.digest())
        }
        0 => {
            let input = ReceiptInput {
                id: ReferenceKind::parse("delivery").unwrap(),
                segregation: class("clean"),
                contents: TankContents::plain(random.stock(f)),
            };
            let receipt = farm.receive(&source, at, vec![input]);
            receipt.is_ok_and(|receipt| receipt.after_farm_digest() == farm.digest())
        }
        1 => {
            let drawn = farm.withdraw(&source, at, fraction, &IntegerApportioner);
            drawn.is_ok_and(|drawn| {
                assert_fresh(f, drawn.contents.inventory());
                drawn.receipt.after_farm_digest() == farm.digest()
            })
        }
        _ => {
            let to = tank(1 + random.below(4) as u8);
            let moved = farm.transfer(&source, &to, at, fraction, &IntegerApportioner);
            moved.is_ok_and(|moved| moved.receipt.after_farm_digest() == farm.digest())
        }
    }
}

/// The remembered digest equals that of an inventory built afresh from the same rows.
fn assert_fresh(f: &Fixture, stock: &StreamInventory) {
    let rows = stock.rows().iter().map(|(&ix, &row)| (ix, row));
    let traces = stock
        .traces()
        .iter()
        .map(|(&account, &nmol)| (account, nmol));
    let rebuilt = StreamInventory::new(&f.layout, rows, traces).unwrap();
    assert_eq!(stock.digest(), rebuilt.digest());
}

#[test]
fn a_thousand_random_runs_never_find_a_stale_digest() {
    let f = Fixture::new();
    let (mut taken, mut refused, mut undone) = (0, 0, 0);
    for seed in 0..1000 {
        let mut random = Random(seed);
        let mut farm = farm(&f, &mut random);
        for step in 0..12 {
            let at = SimTimeNs(step);
            let before = farm.clone();
            let opening = before.digest();
            if random_move(&mut farm, &f, &mut random, at) {
                taken += 1;
                if random.below(4) == 0 {
                    // Roll back to the clone, whose tanks were digested before the move.
                    farm = before;
                    assert_eq!(farm.digest(), opening);
                    undone += 1;
                }
            } else {
                assert_eq!(farm.digest(), opening);
                refused += 1;
            }
            for tank in farm.tanks().values() {
                assert_fresh(&f, tank.inventory());
            }
        }
    }
    println!("taken {taken}, refused {refused}, undone {undone}");
    // The runs mean something only if they did all three.
    assert!(taken > 3000 && refused > 1000 && undone > 500);
}
