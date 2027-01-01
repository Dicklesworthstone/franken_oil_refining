//! A farm of four tanks with its lineups, its papers and its random days, for the tests of both ledgers: BD-123.2 here and BD-125 in `forl-ledger`. The oil,
//! the prices and the people are made up. Whoever includes it includes `support/mod.rs` as `support` and `forl-qty`'s as `volumes` beside it.

use super::support::{Fixture, RESIDUE, WATER, class, origin, tank};
use super::volumes::{TICKET, open, over};
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_claim::{ClaimId, EvidenceLane, SubjectWorld, Vouch};
use forl_qty::{
    Amount, BasisVolumeAmount, Ideality, Licensed, MassMedium, MeasureUnitId, NoBasis,
    ObservedTemp, Quantity, Rational, ReportingConvention, StdTemp, TableScope, VolumeBasis,
    VolumeStage,
};
use forl_stream::origin::OriginVec;
use forl_stream::{MaterialAmount, StreamInventory, TraceAccount};
use forl_tankage::*;
use forl_types::{AxisStamp, PassportId, TimeAxis, WorldId};
use std::collections::BTreeMap;

pub const BBL: i128 = 1_000_000;
pub const INSIDE: ReportingConvention = ReportingConvention::Internal;
pub const FOR_A_TICKET: ReportingConvention =
    ReportingConvention::CustodyTicket { rounding: TICKET };
pub const BY: Divider<'static, IntegerApportioner> = Divider {
    allocator: &IntegerApportioner,
    digest: ApportionmentReceipt::digest_all,
};

/// Knows one sheet of one subject.
pub struct Sheet;
pub const SUBJECT: &str = "fixture/BERTH-1";

pub fn sheet() -> Digest32 {
    Digest32::of("bd-123-2-fixture", b"gauge sheet")
}

impl Vouch for Sheet {
    fn has_record(&self, record: Digest32, subject: &str) -> bool {
        record == sheet() && subject == SUBJECT
    }
    fn issued(&self, _: ClaimId) -> bool {
        false
    }
}

pub fn stamp(from: i64, to: i64) -> QuadTemporalStamp<SimTimeNs> {
    let world = TimeAxis::Sim(WorldId::parse("bd-123-2").unwrap());
    let to = SimTimeNs(to);
    QuadTemporalStamp::new(world, (SimTimeNs(from), to), None, to, to, None).unwrap()
}

pub fn gauged(
    tov: i128,
    fahrenheit: f64,
    free_water: i128,
    sediment_and_water: Rational,
) -> Gauged {
    let t_obs = ObservedTemp::from_fahrenheit(fahrenheit).unwrap();
    let basis = VolumeBasis::new(VolumeStage::Tov { t_obs }, Ideality::Measured);
    let unit = MeasureUnitId::parse("kg/m3").unwrap();
    Gauged {
        tov: BasisVolumeAmount::new(tov * BBL, basis),
        free_water: Amount::new(free_water * BBL),
        density_60: Quantity::new(850.0, unit, NoBasis).unwrap(),
        gauge_psi: 0.0,
        shell: Rational::from_int(1),
        sediment_and_water,
    }
}

/// The cargo of section 20.5: 100,000 bbl at 80 °F, 200 of them water, and 0.5 % of sediment and water in the oil.
pub fn cargo() -> Gauged {
    gauged(100_000, 80.0, 200, over(5, 1_000))
}

pub fn measured(
    gauged: &Gauged,
    convention: &ReportingConvention,
    licensed: Option<Licensed<'_>>,
    record: Digest32,
) -> Result<CustodyMeasurement, MeasurementError> {
    let correction = Correction {
        open: &open(StdTemp::Std60F),
        licensed,
        scope: TableScope::Fixture,
        convention,
        air: MassMedium::InAir {
            rho_air_kg_m3: 1.2,
            rho_weights_kg_m3: 8_000.0,
        },
    };
    let witness = Witness {
        subject: SUBJECT,
        world: &SubjectWorld::Synthetic("bd-123-2".into()),
        lane: EvidenceLane::SyntheticTruth,
        record,
        authority: "the gauger",
        time: &AxisStamp::Sim(stamp(0, 1)),
        vouch: &Sheet,
    };
    CustodyMeasurement::of(gauged, &correction, &witness)
}

pub fn inside(gauged: &Gauged) -> CustodyMeasurement {
    measured(gauged, &INSIDE, None, sheet()).unwrap()
}

pub fn named(name: &str) -> ReferenceKind {
    ReferenceKind::parse(name).unwrap()
}

pub fn port(unit: &str, port: u16) -> NodeRef {
    NodeRef::UnitPort {
        unit: UnitId::parse(&format!("fixture/{unit}-1")).unwrap(),
        port,
    }
}

pub fn at(number: u8) -> NodeRef {
    NodeRef::Tank(tank(number))
}

pub fn line() -> NodeRef {
    NodeRef::Line(named("line-1"))
}

pub fn rack() -> NodeRef {
    NodeRef::Rack(named("rack-1"))
}

pub fn berth() -> NodeRef {
    NodeRef::Berth(named("berth-1"))
}

/// Crude comes into tank 1 and goes to the crude unit, or out again over the berth. What the unit makes goes to 2, from there to 4, and 2 and 4 are blended
/// in 3, which loads trucks. The last three lineups lead oil where it may not go.
pub const LINEUPS: [(&str, &str); 12] = [
    ("crude-in", "crude"),
    ("crude-out", "crude"),
    ("charge", "crude"),
    ("rundown", "clean"),
    ("store", "clean"),
    ("blend-2", "clean"),
    ("blend-4", "clean"),
    ("load", "clean"),
    ("load-4", "clean"),
    ("crude-astray", "crude"),
    ("rundown-through-crude", "crude"),
    ("crude-out-through-clean", "clean"),
];

pub fn ends(lineup: &str) -> (NodeRef, NodeRef) {
    match lineup {
        "crude-in" => (line(), at(1)),
        "crude-out" | "crude-out-through-clean" => (at(1), berth()),
        "charge" => (at(1), port("CDU", 0)),
        "rundown" | "rundown-through-crude" => (port("CDU", 1), at(2)),
        "store" => (at(2), at(4)),
        "blend-2" => (at(2), at(3)),
        "blend-4" => (at(4), at(3)),
        "load" => (at(3), rack()),
        "load-4" => (at(4), rack()),
        "crude-astray" => (at(1), at(2)),
        other => panic!("no lineup {other}"),
    }
}

pub fn ledger() -> MovementLedger {
    let lineups = LINEUPS.map(|(name, oil)| {
        let (from, to) = ends(name);
        let class = class(oil);
        (LineupId::parse(name).unwrap(), Lineup { from, to, class })
    });
    MovementLedger::new(BTreeMap::from(lineups))
}

pub const MOST: u128 = 6_000_000_000_000;

pub fn farm(f: &Fixture) -> TankFarm<'_> {
    let services = [
        (1, TankService::Crude, "crude"),
        (2, TankService::Intermediate, "clean"),
        (3, TankService::Blend, "clean"),
        (4, TankService::Product, "clean"),
    ];
    let seeds = services.map(|(number, service, oil)| TankSeed {
        spec: TankSpec {
            id: tank(number),
            service,
            segregation: class(oil),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: MOST,
            },
        },
        contents: if service == TankService::Crude {
            crude(f, [200, 40, 3], 1)
        } else {
            TankContents::plain(oil_of(f, [60, 12, 1]))
        },
    });
    let classes = ["crude", "clean"].map(class);
    let routes = classes.clone().map(|one| (one.clone(), one));
    TankFarm::new(
        &f.layout,
        &f.weights,
        SegregationRegistry::new(classes.to_vec(), routes.to_vec()).unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 16,
        },
        seeds.into(),
    )
    .unwrap()
}

/// Carbon, hydrogen and sulfur, with a little water.
pub fn oil_of(f: &Fixture, [carbon, hydrogen, sulfur]: [i64; 3]) -> StreamInventory {
    let residue = MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, sulfur, 0, 0, 0, 0],
        ash_ug: sulfur,
    };
    let water = MaterialAmount::Species {
        umol: sulfur,
        carry_nmol: 300,
    };
    let salt = [(TraceAccount::MagnesiumChloride, sulfur)];
    StreamInventory::new(&f.layout, [(WATER, water), (RESIDUE, residue)], salt).unwrap()
}

pub fn mass_fg(f: &Fixture, oil: &StreamInventory) -> i128 {
    let elements = oil.elements(&f.layout).unwrap();
    f.weights.mass_fg(&elements).unwrap()
}

/// Crude says from which cargo it came.
pub fn crude(f: &Fixture, atoms: [i64; 3], cargo: u8) -> TankContents {
    let oil = oil_of(f, atoms);
    let origins = OriginVec::single(origin(cargo), mass_fg(f, &oil)).unwrap();
    TankContents::tracked(oil, origins)
}

pub fn order(id: &str, lineup: &str, hour: i64) -> Order {
    Order {
        id: MovementId::parse(id).unwrap(),
        lineup: LineupId::parse(lineup).unwrap(),
        executed_by: Executor::Schedule,
        stamp: stamp(hour - 1, hour),
    }
}

pub fn papers(id: &str, coa: bool) -> Custody {
    let party = |name| PartyId::parse(name).unwrap();
    Custody {
        ticket: TicketId::parse(&format!("TKT-{id}")).unwrap(),
        measured: inside(&cargo()),
        title_from: party("PTY-000001"),
        title_to: party("PTY-000002"),
        title_point: TitlePointId::parse("flange").unwrap(),
        coa: coa.then(|| CertificateId::parse("COA-1").unwrap()),
        approval: HumanActRef {
            act: HumanActId::parse(CUSTODY_ACT).unwrap(),
            record: Digest32::of("bd-123-2-fixture", id.as_bytes()),
        },
    }
}

pub fn custody(id: &str, coa: bool) -> Account {
    Account::Custody(Box::new(papers(id, coa)))
}

pub fn price() -> ValuationPolicyRef {
    ValuationPolicyRef::parse("standard-cost").unwrap()
}

pub fn incoming(id: &str, oil: &str, contents: TankContents) -> ReceiptInput {
    ReceiptInput {
        id: named(id),
        segregation: class(oil),
        contents,
    }
}

pub fn part(withdraw: u64, retain: u64) -> Draw<'static, IntegerApportioner> {
    Draw {
        fraction: DrawFraction::new(withdraw, retain).unwrap(),
        by: BY,
        released: None,
    }
}

/// Any oil passes.
pub fn lenient() -> ElementQualitySpec {
    sulfur_at_most(1, 1)
}

pub fn sulfur_at_most(maximum_numerator: u64, maximum_denominator: u64) -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-BLEND-1-sulfur").unwrap(),
        element: 16,
        maximum_numerator,
        maximum_denominator,
    }])
    .unwrap()
}

/// SplitMix64: a fixed seed gives the same days on every machine.
pub struct Random(pub u64);
impl Random {
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }
    pub fn atoms(&mut self) -> [i64; 3] {
        [
            1 + self.below(90) as i64,
            self.below(30) as i64,
            self.below(4) as i64,
        ]
    }
}

/// What the test itself knows of an accepted move: its number, and the kind of its event or none for custody.
pub type Known = (String, Option<InternalMoveKind>);

/// One move of a random kind. Gives what the ledger has to have written down, or nothing if the move was refused.
pub fn one_move(
    f: &Fixture,
    random: &mut Random,
    (farm, ledger): (&mut TankFarm<'_>, &mut MovementLedger),
    hour: i64,
) -> Vec<Known> {
    use InternalMoveKind::{BlendDraw as Blended, TankToTank, UnitCharge, UnitRundown};
    let id = format!("mov/{hour}");
    let order = |lineup| order(&id, lineup, hour);
    let some = part(random.below(4), 1 + random.below(4));
    let known = |kind| vec![(id.clone(), kind)];
    let done = match random.below(7) {
        0 => {
            let cargo = crude(f, random.atoms(), 1 + random.below(9) as u8);
            let input = incoming(&format!("cargo-{hour}"), "crude", cargo);
            let papers = custody(&format!("C{hour}"), false);
            let done = ledger.fill(farm, order("crude-in"), line(), &tank(1), input, papers);
            done.map(|()| known(None)).ok()
        }
        1 => {
            let to = port("CDU", 0);
            let price = Account::Internal(price());
            let done = ledger.draw(farm, order("charge"), &tank(1), to, &some, price);
            done.map(|_| known(Some(UnitCharge))).ok()
        }
        2 => {
            let oil = TankContents::plain(oil_of(f, random.atoms()));
            let input = incoming(&format!("run-{hour}"), "clean", oil);
            let price = Account::Internal(price());
            let from = port("CDU", 1);
            let done = ledger.fill(farm, order("rundown"), from, &tank(2), input, price);
            done.map(|()| known(Some(UnitRundown))).ok()
        }
        3 => {
            let ends = [&tank(2), &tank(4)];
            let done = ledger.transfer(farm, order("store"), ends, some.fraction, &BY, price());
            done.map(|_| known(Some(TankToTank))).ok()
        }
        4 => {
            let draw = |source| BlendDraw {
                source: tank(source),
                fraction: some.fraction,
            };
            let second = format!("{id}/b");
            let draws = vec![
                (self::order(&second, "blend-4", hour), draw(4)),
                (order("blend-2"), draw(2)),
            ];
            // A tenth of sulfur at most, which some of the blends have not.
            let limit = sulfur_at_most(1, 10);
            let done = ledger.blend(farm, draws, &tank(3), &limit, &BY, &price());
            let both = vec![(second, Some(Blended)), (id.clone(), Some(Blended))];
            done.map(|_| both).ok()
        }
        5 => {
            // Every other truck comes without its certificate.
            let coa = random.below(2) == 0;
            let papers = custody(&format!("L{hour}"), coa);
            let done = ledger.draw(farm, order("load"), &tank(3), rack(), &some, papers);
            assert!(done.is_err() || coa, "a product left without a certificate");
            done.map(|_| known(None)).ok()
        }
        _ => {
            let papers = custody(&format!("B{hour}"), false);
            let done = ledger.draw(farm, order("crude-out"), &tank(1), berth(), &some, papers);
            done.map(|_| known(None)).ok()
        }
    };
    done.unwrap_or_default()
}

/// A day with one move of each kind.
pub fn day(f: &Fixture) -> (TankFarm<'_>, MovementLedger) {
    let (mut farm, mut ledger) = (farm(f), ledger());
    let (l, at) = (&mut ledger, &mut farm);
    let inside = || Account::Internal(price());
    let cargo = incoming("cargo-1", "crude", crude(f, [80, 20, 2], 2));
    let o = order("m/1", "crude-in", 1);
    l.fill(at, o, line(), &tank(1), cargo, custody("1", false))
        .unwrap();
    let o = order("m/2", "charge", 2);
    l.draw(at, o, &tank(1), port("CDU", 0), &part(1, 3), inside())
        .unwrap();
    let made = TankContents::plain(oil_of(f, [50, 30, 1]));
    let made = incoming("run-1", "clean", made);
    let o = order("m/3", "rundown", 3);
    l.fill(at, o, port("CDU", 1), &tank(2), made, inside())
        .unwrap();
    let o = order("m/4", "store", 4);
    let third = part(1, 2).fraction;
    l.transfer(at, o, [&tank(2), &tank(4)], third, &BY, price())
        .unwrap();
    let draws = [("m/5", "blend-2", 2), ("m/6", "blend-4", 4)].map(|(id, lineup, source)| {
        let source = tank(source);
        let fraction = third;
        (order(id, lineup, 5), BlendDraw { source, fraction })
    });
    l.blend(at, draws.into(), &tank(3), &lenient(), &BY, &price())
        .unwrap();
    let o = order("m/7", "load", 6);
    l.draw(at, o, &tank(3), rack(), &part(1, 1), custody("2", true))
        .unwrap();
    (farm, ledger)
}
