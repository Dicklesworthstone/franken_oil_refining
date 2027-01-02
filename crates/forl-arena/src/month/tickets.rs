//! The papers of the month's diesel (BD-123.2, BD-125). Each hour that runs into a tank and each cargo that leaves one stands once in `forl-tankage`'s movement
//! ledger, and the books of `forl-ledger` follow that ledger and nothing else.
//!
//! - **What stays inside** has no ticket: an hour of the refinery runs from it into a tank, at the tank's own price.
//! - **What a sale takes** goes over the rack, and there the buyer owns it. It has a ticket, the certificate of its tank and the ten numbers of a custody
//!   transfer. A sale that several tanks cover has a ticket for each of them, and the price of the morning on which it was made.
//! - **The meter is modelled.** It reads exactly what passed. The tank knows the mass to the femtogram, and the volume follows from it: by the density of the
//!   oil that the hydrotreater's paper treated, which gives FORL's diesel its heat too, by the temperature at which the refinery's books take in their products,
//!   and by the public equation for fuel oils. That equation is no licensed table, so no volume here has custody grade, and every ticket says so.
//! - **Nobody approves a ticket here.** The record behind a ticket's approval is the manager's sale in the month, and not the act of a person.

use super::certify::{Certified, DIESEL, tank as rack_tank};
use super::hours::HOUR_NS;
use super::ledger::{dollars, paid};
use super::outside::quoted;
use super::plant::{FG_PER_TON, unit};
use super::site::ZERO_K;
use super::site::refinery::{joints::COOLED_K, plant::plant};
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_claim::{ClaimId, EvidenceLane, SubjectWorld, Vouch};
use forl_ledger::Journal;
use forl_qty::{
    Amount, BasisVolumeAmount, CustodyStatus, Ideality, MassMedium, MeasureUnitId, NoBasis,
    Observed, ObservedTemp, Quantity, Rational, ReportingConvention, RoundingMode, RoundingPoint,
    RoundingRule, StandardRef, StdTemp, TableScope, VCF_INPUTS, ValidRange, ValidityBox, VcfForm,
    VcfMethod, VcfRuleCard, VcfRuleId, VolumeBasis, VolumeStage, to_gov, to_gsv,
};
use forl_tankage::{
    Account, CUSTODY_ACT, CertificateId, Correction, Custody, CustodyMeasurement, Digest32,
    Divider, Draw, DrawFraction, Executor, Gauged, HumanActId, HumanActRef, LedgerMovementEvent,
    Lineup, LineupId, MovementId, MovementLedger, NodeRef, Order, PartyId, QuadTemporalStamp,
    ReceiptInput, ReferenceKind, SegClassId, SimTimeNs, TankContents, TankFarm, TicketId,
    TitlePointId, ValuationPolicyRef, Witness,
};
use forl_types::{AxisStamp, RightsLabel, TimeAxis, WorldId};
use std::collections::BTreeMap;
use std::fmt::Debug;

/// Where trucks are loaded.
const RACK: &str = "diesel-rack";
/// The refinery, and whoever buys.
const PARTIES: [&str; 2] = ["PTY-000001", "PTY-000002"];
/// The world in which all this happens.
const WORLD: &str = "refinery-month";
/// Cubic meters in a barrel. numbers: exact
const M3_IN_A_BBL: f64 = 0.158_987_294_928;
const FG_IN_A_KG: f64 = 1e18;
const BBL: f64 = 1e6;
const BY: Divider<'static, IntegerApportioner> = Divider {
    allocator: &IntegerApportioner,
    digest: ApportionmentReceipt::digest_all,
};
/// Nothing of it goes on a real ticket.
const INSIDE: ReportingConvention = ReportingConvention::Internal;

pub fn why(error: impl Debug) -> String {
    format!("{error:?}")
}

/// The meter at the rack, which knows one record.
struct Meter(Digest32);

impl Vouch for Meter {
    fn has_record(&self, record: Digest32, subject: &str) -> bool {
        record == self.0 && subject == RACK
    }

    fn issued(&self, _: ClaimId) -> bool {
        false
    }
}

/// A part of a sale that one tank covers.
pub struct Cargo<'a> {
    /// Which of the month's sales it is.
    pub sale: usize,
    /// Cents for a ton.
    pub price: i64,
    /// The sample by which its tank was released.
    pub certificate: &'a str,
    /// The specification of that release.
    pub released: Digest32,
    pub fraction: DrawFraction,
}

/// Writes the tickets, and knows what was paid for each.
pub struct Desk {
    card: VcfRuleCard,
    /// Standard volume in observed volume.
    factor: Rational,
    prices: BTreeMap<TicketId, i64>,
}

/// kg/m³ of the diesel, taken as at 60 °F. The paper measured the oil before it was treated, and names no temperature.
pub fn density() -> f64 {
    1e3 * plant("hydrotreater/bandar-abbas", "density")
}

fn rounding(at: RoundingPoint) -> RoundingRule {
    RoundingRule {
        mode: RoundingMode::HalfEven,
        // A hundredth of a barrel.
        granularity_minor: 10_000,
        at,
    }
}

/// The public equation for fuel oils from −10 to 37.1 °API, without pressure.
fn card() -> Result<VcfRuleCard, String> {
    let ends = [(0.0, 150.0), (839.0, 1_075.0), (0.0, 0.0)];
    let ranges = VCF_INPUTS.into_iter().zip(ends);
    let ranges = ranges.map(|((input, unit), (from, to))| ValidRange::new(input, unit, from, to));
    let ranges = ranges.collect::<Result<Vec<_>, _>>().map_err(why)?;
    VcfRuleCard::new(
        VcfRuleId::parse("vcf:open:fuel-oil").map_err(why)?,
        VcfMethod::PublicEquation {
            form: VcfForm::fuel_oil(0.0),
        },
        StdTemp::Std60F,
        ValidityBox::new(ranges).map_err(why)?,
        rounding(RoundingPoint::Report),
        StandardRef::new("FORL's research report R6", "2026", "§8.4").map_err(why)?,
        RightsLabel::default(),
    )
    .map_err(why)
}

/// A volume of diesel as the meter reads it.
fn gauged(micro_bbl: i128) -> Result<Gauged, String> {
    let t_obs = ObservedTemp::from_celsius(COOLED_K - ZERO_K).map_err(why)?;
    let basis = VolumeBasis::new(VolumeStage::Tov { t_obs }, Ideality::Measured);
    let unit = MeasureUnitId::parse("kg/m3").map_err(why)?;
    Ok(Gauged {
        tov: BasisVolumeAmount::new(micro_bbl, basis),
        // No atom of water is in the month's diesel, and nothing that settles.
        free_water: Amount::new(0),
        density_60: Quantity::new(density(), unit, NoBasis).map_err(why)?,
        gauge_psi: 0.0,
        shell: Rational::from_int(1),
        sediment_and_water: Rational::from_int(0),
    })
}

fn stamp(from: u32, to: u32) -> Result<QuadTemporalStamp<SimTimeNs>, String> {
    let world = TimeAxis::Sim(WorldId::parse(WORLD).map_err(why)?);
    let [from, to] = [from, to].map(time);
    QuadTemporalStamp::new(world, (from, to), None, to, to, None).map_err(why)
}

fn time(hour: u32) -> SimTimeNs {
    SimTimeNs(i64::from(hour) * HOUR_NS)
}

fn order(id: &str, lineup: &str, hours: [u32; 2]) -> Result<Order, String> {
    Ok(Order {
        id: MovementId::parse(id).map_err(why)?,
        lineup: LineupId::parse(lineup).map_err(why)?,
        executed_by: Executor::ReferenceCast,
        stamp: stamp(hours[0], hours[1])?,
    })
}

fn refinery() -> NodeRef {
    NodeRef::UnitPort {
        unit: unit(),
        port: DIESEL as u16,
    }
}

fn rack() -> Result<NodeRef, String> {
    Ok(NodeRef::Rack(ReferenceKind::parse(RACK).map_err(why)?))
}

/// A ledger with two ways for each tank: from the refinery into it, and from it to the rack.
pub fn ledger(tanks: u32, class: &SegClassId) -> Result<MovementLedger, String> {
    let mut lineups = BTreeMap::new();
    for number in 0..tanks as usize {
        let tank = NodeRef::Tank(rack_tank(number));
        for (name, from, to) in [
            (format!("rundown-{number}"), refinery(), tank.clone()),
            (format!("load-{number}"), tank, rack()?),
        ] {
            let class = class.clone();
            let name = LineupId::parse(&name).map_err(why)?;
            lineups.insert(name, Lineup { from, to, class });
        }
    }
    Ok(MovementLedger::new(lineups))
}

/// An hour's diesel runs into a tank. The hour ends at `at`.
pub fn runs_in(
    moves: &mut MovementLedger,
    farm: &mut TankFarm<'_>,
    number: usize,
    at: u32,
    class: SegClassId,
    made: TankContents,
) -> Result<(), String> {
    let hours = [at - 1, at];
    let order = order(
        &format!("rundown/{at}"),
        &format!("rundown-{number}"),
        hours,
    )?;
    let arrives = ReceiptInput {
        id: ReferenceKind::parse("rundown").map_err(why)?,
        segregation: class,
        contents: made,
    };
    let price = ValuationPolicyRef::parse("closing-price").map_err(why)?;
    let (from, account) = (refinery(), Account::Internal(price));
    moves
        .fill(farm, order, from, &rack_tank(number), arrives, account)
        .map_err(why)
}

impl Desk {
    pub fn new() -> Result<Self, String> {
        let card = card()?;
        // The factor hangs on temperature and density alone, so any volume shows it.
        let any = gauged(1_000_000_000)?;
        let seen = Observed {
            gov: to_gov(&any.tov, any.free_water).map_err(why)?,
            density_60: any.density_60,
            gauge_psi: any.gauge_psi,
            shell: any.shell,
        };
        let standard = to_gsv(&seen, &INSIDE, TableScope::Fixture, &card, None);
        Ok(Self {
            factor: standard.map_err(why)?.factor(),
            card,
            prices: BTreeMap::new(),
        })
    }

    /// What the meter would have read of so much diesel, and what follows from it.
    fn measured(
        &self,
        mass_fg: u128,
        record: Digest32,
        at: u32,
    ) -> Result<CustodyMeasurement, String> {
        let factor = self.factor.num() as f64 / self.factor.den().get() as f64;
        let bbl = mass_fg as f64 / FG_IN_A_KG / density() / M3_IN_A_BBL / factor;
        let correction = Correction {
            open: &self.card,
            licensed: None,
            scope: TableScope::Fixture,
            convention: &INSIDE,
            // By convention: what air and the scale's weights weigh.
            air: MassMedium::InAir {
                rho_air_kg_m3: 1.2,
                rho_weights_kg_m3: 8_000.0,
            },
        };
        let witness = Witness {
            subject: RACK,
            world: &SubjectWorld::Synthetic(WORLD.to_owned()),
            lane: EvidenceLane::SyntheticTruth,
            record,
            authority: "a modelled meter",
            time: &AxisStamp::Sim(stamp(at, at)?),
            vouch: &Meter(record),
        };
        let read = gauged((bbl * BBL).round() as i128)?;
        CustodyMeasurement::of(&read, &correction, &witness).map_err(why)
    }

    /// Loads a cargo at the rack and writes its ticket. Gives the mass that left.
    pub fn loads(
        &mut self,
        moves: &mut MovementLedger,
        farm: &mut TankFarm<'_>,
        number: usize,
        at: u32,
        cargo: &Cargo<'_>,
    ) -> Result<u128, String> {
        let tank = rack_tank(number);
        // The ticket says what passed, so the cargo is loaded in a copy of the farm first.
        let passed = farm
            .clone()
            .withdraw_covered(
                &tank,
                time(at),
                cargo.fraction,
                cargo.released,
                &IntegerApportioner,
            )
            .map_err(why)?;
        let mass_fg = passed.receipt.moved_mass_fg();
        let count = self.prices.len() + 1;
        let sale = format!("sale {} cargo {count} tank {tank} fg {mass_fg}", cargo.sale);
        let record = Digest32::of("forl.refinery-month.sale.v1", sale.as_bytes());
        let ticket = TicketId::parse(&format!("month-{count}")).map_err(why)?;
        let [seller, buyer] = PARTIES.map(|party| PartyId::parse(party).map_err(why));
        let papers = Custody {
            ticket: ticket.clone(),
            measured: self.measured(mass_fg, record, at)?,
            title_from: seller?,
            title_to: buyer?,
            title_point: TitlePointId::parse(RACK).map_err(why)?,
            coa: Some(CertificateId::parse(cargo.certificate).map_err(why)?),
            approval: HumanActRef {
                act: HumanActId::parse(CUSTODY_ACT).map_err(why)?,
                record,
            },
        };
        let order = order(
            &format!("cargo/{count}"),
            &format!("load-{number}"),
            [at; 2],
        )?;
        let draw = Draw {
            fraction: cargo.fraction,
            by: BY,
            released: Some(cargo.released),
        };
        let account = Account::Custody(Box::new(papers));
        moves
            .draw(farm, order, &tank, rack()?, &draw, account)
            .map_err(why)?;
        self.prices.insert(ticket, cargo.price);
        Ok(mass_fg)
    }

    /// The books take in what the ledger has and they have not.
    pub fn closes(&self, moves: &MovementLedger, books: &mut Journal) -> Result<(), String> {
        books
            .follow(moves, |event, mass_fg| {
                let cents = self.prices.get(&event.custody.ticket)?;
                Some(paid(mass_fg, *cents))
            })
            .map(|_| ())
            .map_err(why)
    }
}

/// What the tickets of a month add up to, beside what left the tanks, and what the books make of them.
pub fn told(month: u64, manager: &str, certified: &Certified) -> String {
    let entries = certified.moves.entries();
    let tickets = entries.iter().filter_map(|entry| match entry.event() {
        LedgerMovementEvent::Custody(event) => {
            Some((&event.custody.measured, entry.movement().mass_fg))
        }
        LedgerMovementEvent::Internal(_) => None,
    });
    let (mut count, mut graded) = (0, 0);
    let (mut mass_fg, mut micro_bbl, mut air_kg) = (0, 0, 0.0);
    for (measured, left_fg) in tickets {
        count += 1;
        graded += u32::from(matches!(
            measured.grade(),
            CustodyStatus::CustodyGrade { .. }
        ));
        mass_fg += left_fg;
        micro_bbl += measured.nsv().body().value.amount.value();
        air_kg += measured.mass_in_air().body().value.value();
    }
    let cash = certified.books.balance(&forl_ledger::Account::Cash).minor;
    let parts = [
        format!("\"movements\":{},\"tickets\":{count}", entries.len()),
        format!("\"tickets_of_custody_grade\":{graded}"),
        format!("\"net_standard_bbl\":{:.2}", micro_bbl as f64 / BBL),
        format!("\"weighed_in_air_t\":{:.1}", air_kg / 1e3),
        format!(
            "\"left_the_tanks_t\":{:.1}",
            mass_fg as f64 / FG_PER_TON as f64
        ),
        format!("\"paid_usd\":{}", dollars(cash)),
        format!("\"books_earned_usd\":{}", dollars(certified.books.earned())),
        format!(
            "\"movement_ledger\":\"{}\",\"books\":\"{}\"",
            certified.moves.head(),
            certified.books.head()
        ),
    ];
    let manager = quoted(manager);
    format!(
        "{{\"month\":{month},\"manager\":{manager},{}}}",
        parts.join(",")
    )
}
