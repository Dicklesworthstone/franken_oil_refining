//! What a certificate does to the month's diesel (RC-43, a first use of `forl-tankage`'s quality release at the refinery).
//!
//! The month sells diesel out of one large tank as soon as it is made. Here the same diesel runs into tanks that hold a day of it each, hour by hour. A tank is
//! closed when another hour of the most that this month makes would not fit. Then it is sampled, the laboratory answers later, and only then it may be released.
//! A sale waits until released tanks cover it, and a tank can be filled again when it is empty. While the refinery stands, a tank that is not full stays open. The month does not change by this: its manager knows nothing of certificates and has sold
//! already. So the question is how many tanks it takes until the refinery never finds all of them in use.
//!
//! Every hour that runs in and every cargo that is loaded stands in `forl-tankage`'s movement ledger, each cargo with a ticket, and the books follow that ledger:
//! `tickets.rs`.
//!
//! Each sample also says how much more sulfur the limit allowed, and how much of the cracker's cycle oils, which the month sells as heavy oil, that room
//! would have taken. That looks at sulfur alone. Whether such a diesel burns well enough is another question, and nothing here answers it.
//!
//! The release is modelled: the decision stands for the person who has to take it, and `forl-tankage` authorizes no product by it.

use super::hours::{HOUR_NS, Hour, SULFUR_PPM, Works};
use super::managers::Played;
use super::plant::{DAY_NS, FG_PER_TON, FIRST_HOURS, Outside, STOCKS, makes_fg};
use super::tickets::{self, Cargo, Desk, why};
use forl_balance::IntegerApportioner;
use forl_flowsheet::network::ProcessStream;
use forl_ledger::Journal;
use forl_tankage::{
    Digest32, DrawFraction, ElementMassFractionLimit, ElementQualitySpec, MassEnvelope,
    MovementLedger, OriginPolicy, PendingQualitySample, ReferenceKind, SegClassId,
    SegregationRegistry, SimTimeNs, StreamInventory, TankContents, TankFarm, TankId, TankSeed,
    TankService, TankSpec,
};
use forl_types::PassportId;
use std::collections::VecDeque;

pub const DIESEL: usize = 4;
const HEAVY_OIL: usize = 6;
const SULFUR: u8 = 16;
/// Hours of the usual refinery's diesel that a tank has room for. What the month opens with fills two.
const TANK_HOURS: u32 = 24;
/// Nobody asks for more tanks than this.
const MOST: u32 = 40;
const FG_IN_A_MG: u128 = 1_000_000_000_000;
/// Every draw is cut to the milligram, so a few of them may be missing from a load or stay behind in a tank. Below a gram nobody waits for them, and the tank is empty.
pub const COVERED_FG: u128 = 1_000 * FG_IN_A_MG;
const TON: u128 = FG_PER_TON as u128;
/// What one tank held when it was closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub closed: u32,
    pub mass_fg: u128,
    pub sulfur_fg: u128,
    /// Cycle oils that the refinery made in the same hours, whole tons.
    pub made_t: u128,
    /// Whole tons of them that the limit would have let into the tank, never more than were made.
    pub fits_t: u128,
    /// What those would have brought more as diesel than as heavy oil at the prices of the last morning before, cents.
    pub worth: i128,
}

impl Batch {
    pub fn sulfur_ppm(&self) -> f64 {
        1e6 * self.sulfur_fg as f64 / self.mass_fg as f64
    }
}

/// A sale of the month, and when released tanks covered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Load {
    pub asked: u32,
    pub mass_fg: u128,
    pub at_once_fg: u128,
    /// What nothing had covered when the month ended.
    pub left_fg: u128,
    /// The hour in which its last ton was covered. A load that is still waiting when the replay ends has waited until then.
    pub last: u32,
}

/// The month's diesel under certificates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certified {
    pub batches: Vec<Batch>,
    pub loads: Vec<Load>,
    pub tanks: u32,
    /// The hour from which on no tank was free for what the refinery made. The replay ends there.
    pub full: Option<u32>,
    pub opened_fg: u128,
    pub made_fg: u128,
    /// What the tanks held when the replay ended.
    pub held_fg: u128,
    /// Each hour that ran into a tank and each cargo that left one.
    pub moves: MovementLedger,
    /// What these were worth.
    pub books: Journal,
}

/// The month's limit, as `forl-tankage` checks it: exact masses, sulfur over everything in the tank.
pub fn limit() -> ElementQualitySpec {
    ElementQualitySpec::new(vec![ElementMassFractionLimit {
        passport: PassportId::parse("PP-SITE-000001-MIX-1-sulfur").expect("a passport's name"),
        element: SULFUR,
        maximum_numerator: SULFUR_PPM as u64,
        maximum_denominator: 1_000_000,
    }])
    .expect("one limit")
}

pub fn tank(number: usize) -> TankId {
    TankId::parse(&format!("refinery-month/TK-4{}", number + 1)).expect("a tank's name")
}

fn oils() -> SegClassId {
    SegClassId::parse("diesel").expect("a class's name")
}

/// Tanks that hold these stocks and have room for so much each.
pub fn farm(works: &Works, stocks: Vec<StreamInventory>, room_fg: u128) -> TankFarm<'_> {
    let seeds = stocks.into_iter().enumerate();
    let seeds = seeds.map(|(number, stock)| TankSeed {
        spec: TankSpec {
            id: tank(number),
            service: TankService::Product,
            segregation: oils(),
            envelope: MassEnvelope {
                heel_fg: 0,
                minimum_stock_fg: 0,
                maximum_fg: room_fg,
            },
        },
        contents: TankContents::plain(stock),
    });
    TankFarm::new(
        works.layout(),
        &works.basis.weights,
        SegregationRegistry::new(vec![oils()], vec![(oils(), oils())]).expect("one class"),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        seeds.collect(),
    )
    .expect("tanks with room for their stocks")
}

/// `taken` of `held`, to the milligram like the month's own sales.
fn part(taken: u128, held: u128) -> Result<DrawFraction, String> {
    if taken >= held {
        return DrawFraction::new(1, 0).map_err(why);
    }
    let mg = |fg: u128| u64::try_from(fg / FG_IN_A_MG).map_err(why);
    DrawFraction::new(mg(taken)?, mg(held - taken)?).map_err(why)
}

/// Whether a tank of diesel still keeps the limit with so many tons of another oil in it. The oil is poured in and the tank is sampled.
pub fn takes(
    works: &Works,
    diesel: &StreamInventory,
    oil: &StreamInventory,
    tons: u128,
) -> Result<bool, String> {
    let has = works.mass_fg(oil);
    if tons * TON > has {
        return Err(format!("there are no {tons} t of it"));
    }
    let room = works.mass_fg(diesel) + has;
    let mut farm = farm(works, vec![diesel.clone(), oil.clone()], room);
    if tons > 0 {
        let fraction = part(tons * TON, has)?;
        let now = SimTimeNs(0);
        farm.transfer(&tank(1), &tank(0), now, fraction, &IntegerApportioner)
            .map_err(why)?;
    }
    let name = ReferenceKind::parse("trial").map_err(why)?;
    let now = SimTimeNs(0);
    let sample = farm.sample_modeled_quality(&tank(0), now, now, name, &limit());
    let sample = sample.map_err(why)?.complete(now).map_err(why)?;
    Ok(sample.report().passed())
}

/// Sulfur and everything together, fg.
fn weighed(works: &Works, stock: &StreamInventory) -> Result<[u128; 2], String> {
    let report = limit().evaluate(works.layout(), &works.basis.weights, stock);
    let report = report.map_err(why)?;
    Ok([report.checks()[0].element_mass_fg, report.total_mass_fg()])
}

/// The most whole tons of an oil that a tank of diesel takes, by sulfur alone. A guess from the masses is tried in the tank, and so is one ton more.
pub fn fits_t(
    works: &Works,
    diesel: &StreamInventory,
    oil: &StreamInventory,
) -> Result<u128, String> {
    let has_t = works.mass_fg(oil) / TON;
    let [diesel_s, diesel_fg] = weighed(works, diesel)?.map(|fg| fg as f64);
    let [oil_s, oil_fg] = weighed(works, oil)?.map(|fg| fg as f64);
    let limit = SULFUR_PPM / 1e6;
    let over = oil_s / oil_fg - limit;
    let guess = if over > 0.0 {
        ((limit * diesel_fg - diesel_s) / over / TON as f64).max(0.0) as u128
    } else {
        has_t
    };
    let mut tons = guess.min(has_t);
    while tons > 0 && !takes(works, diesel, oil, tons)? {
        tons -= 1;
    }
    while tons < has_t && takes(works, diesel, oil, tons + 1)? {
        tons += 1;
    }
    Ok(tons)
}

enum State {
    Empty,
    Filling,
    Waiting(Box<PendingQualitySample>),
    Released,
}

/// The same with as few tanks as keep the refinery running to the month's end. The laboratory takes `lab` hours.
pub fn needed(
    works: &Works,
    played: &Played,
    outside: &Outside,
    lab: u32,
) -> Result<Certified, String> {
    for tanks in FIRST_HOURS.div_ceil(TANK_HOURS)..=MOST {
        let certified = certify(works, played, outside, lab, tanks)?;
        if certified.full.is_none() {
            return Ok(certified);
        }
    }
    Err(format!("{MOST} tanks are too few"))
}

/// What a manager sold and ran, with its diesel under certificates in so many tanks.
pub fn certify(
    works: &Works,
    played: &Played,
    outside: &Outside,
    lab: u32,
    tanks: u32,
) -> Result<Certified, String> {
    let usual = works.usual();
    let of_hours = |hours: u32| {
        let stock = works.times(diesel(&usual).ok_or("no usual diesel")?, hours);
        Ok::<_, String>(stock.map_err(why)?.inventory)
    };
    let nothing = of_hours(0)?;
    let stocks = (0..tanks).map(|number| {
        of_hours(
            FIRST_HOURS
                .saturating_sub(number * TANK_HOURS)
                .min(TANK_HOURS),
        )
    });
    let stocks = stocks.collect::<Result<Vec<_>, _>>()?;
    let room_fg = makes_fg(works, &usual, DIESEL) * u128::from(TANK_HOURS);
    let spec = limit();
    // A trace that stays behind in an emptied tank takes no room from the next batch.
    let mut farm = farm(works, stocks, room_fg + COVERED_FG);
    // A ton in a tank counts what the month's own books count for it.
    let price = outside.closing()[DIESEL];
    let opening = farm.tanks().iter();
    let opening = opening.map(|(id, tank)| (id.clone(), price, tank.mass_fg()));
    let mut desk = Desk::new()?;
    let mut out = Certified {
        batches: Vec::new(),
        loads: Vec::new(),
        tanks,
        full: None,
        opened_fg: 0,
        made_fg: 0,
        held_fg: 0,
        moves: tickets::ledger(tanks, &oils())?,
        books: Journal::open(opening).map_err(why)?,
    };
    let mut states = Vec::new();
    // Released tanks in the order in which they are emptied, each with its certificate.
    let mut ready = VecDeque::new();
    for number in 0..tanks as usize {
        let holds = farm.tank(&tank(number)).expect("a tank").mass_fg();
        out.opened_fg += holds;
        states.push(if holds == 0 {
            State::Empty
        } else {
            // What the month opens with has been tested.
            let name = format!("opening-{number}");
            let sample = sample(&farm, number, 0, 0, &name, &spec)?;
            release(&mut farm, &sample, 0, &spec)?;
            ready.push_back((number, sample.id().clone()));
            State::Released
        });
    }
    let hours = ((outside.prices.len() - 1) as i64 * DAY_NS / HOUR_NS) as u32;
    let mut runs = vec![None; hours as usize];
    for ran in &played.ran {
        let from = (ran.from.0 / HOUR_NS) as usize;
        runs[from..from + ran.hours as usize].fill(Some(ran.setting));
    }
    // The most diesel that an hour of this month makes. A tank is closed as soon as that much would not fit.
    let mut most_fg = 0;
    for ran in &played.ran {
        let hour = works.at(ran.setting).map_err(|error| error.to_string())?;
        most_fg = most_fg.max(diesel(&hour).map_or(0, |made| works.mass_fg(&made.inventory)));
    }
    // Cycle oils that were made while the open tank was filled.
    let mut cycle = nothing.clone();
    let close =
        |farm: &TankFarm<'_>, state: &mut State, cycle: &mut StreamInventory, number, at| {
            let name = format!("batch-{number}-{at}");
            let sample = sample(farm, number, at, at + lab, &name, &spec)?;
            *state = State::Waiting(Box::new(sample));
            let held = farm.tank(&tank(number)).expect("a tank").inventory();
            let made = std::mem::replace(cycle, nothing.clone());
            batch(works, outside, held, &made, at)
        };
    let mut waits: VecDeque<usize> = VecDeque::new();
    for at in 0..=hours {
        let run = at.checked_sub(1).and_then(|hour| runs[hour as usize]);
        let hour = run.map(|setting| works.at(setting)).transpose();
        let hour = hour.map_err(|error| error.to_string())?;
        if let Some((hour, made)) = hour.as_ref().and_then(|h| Some((h, diesel(h)?))) {
            let mass = works.mass_fg(&made.inventory);
            let open = states.iter().position(|s| matches!(s, State::Filling));
            let empty = || states.iter().position(|s| matches!(s, State::Empty));
            let Some(number) = open.or_else(empty) else {
                out.full = Some(at - 1);
                break;
            };
            states[number] = State::Filling;
            let contents = TankContents::plain(made.inventory.clone());
            tickets::runs_in(&mut out.moves, &mut farm, number, at, oils(), contents)?;
            out.made_fg += mass;
            let poured = hour.leaves.iter().find(|(name, _)| *name == "cycle oils");
            let (_, poured) = poured.ok_or("no cycle oils leave")?;
            cycle = StreamInventory::mix(works.layout(), &[cycle, poured.inventory.clone()])
                .map_err(why)?;
            let next = farm.tank(&tank(number)).expect("a tank").mass_fg() + most_fg;
            if next >= room_fg + COVERED_FG {
                let batch = close(&farm, &mut states[number], &mut cycle, number, at)?;
                out.batches.push(batch);
            }
        }
        for (number, state) in states.iter_mut().enumerate() {
            let State::Waiting(pending) = state else {
                continue;
            };
            if pending.available_at() <= time(at) {
                release(&mut farm, pending, at, &spec)?;
                ready.push_back((number, pending.id().clone()));
                *state = State::Released;
            }
        }
        for sold in &played.sold {
            if usize::from(sold.stock) == DIESEL && sold.at == time(at) {
                waits.push_back(out.loads.len());
                out.loads.push(Load {
                    asked: at,
                    mass_fg: sold.mass_fg,
                    at_once_fg: 0,
                    left_fg: sold.mass_fg,
                    last: at,
                });
            }
        }
        while let (Some(&sale), Some((number, certificate))) = (waits.front(), ready.front()) {
            let (number, load) = (*number, &mut out.loads[sale]);
            let held = farm.tank(&tank(number)).expect("a tank").mass_fg();
            if load.left_fg >= COVERED_FG {
                let morning = (i64::from(load.asked) * HOUR_NS / DAY_NS) as usize;
                let cargo = Cargo {
                    sale,
                    price: outside.prices[morning][DIESEL],
                    certificate: certificate.as_str(),
                    released: spec.digest(),
                    fraction: part(load.left_fg, held)?,
                };
                let drawn = desk.loads(&mut out.moves, &mut farm, number, at, &cargo)?;
                load.left_fg = load.left_fg.saturating_sub(drawn);
                load.last = at;
                if load.asked == at {
                    load.at_once_fg += drawn.min(load.mass_fg);
                }
            }
            if load.left_fg < COVERED_FG {
                waits.pop_front();
            }
            if farm.tank(&tank(number)).expect("a tank").mass_fg() < COVERED_FG {
                ready.pop_front();
                states[number] = State::Empty;
            }
        }
    }
    let end = out.full.unwrap_or(hours);
    let left = out
        .loads
        .iter_mut()
        .filter(|load| load.left_fg >= COVERED_FG);
    left.for_each(|load| load.last = end);
    // What stands in the open tank at the end is weighed too, so the batches are all that was made.
    let open = states
        .iter()
        .position(|state| matches!(state, State::Filling));
    if let Some(number) = open {
        let batch = close(&farm, &mut states[number], &mut cycle, number, end)?;
        out.batches.push(batch);
    }
    out.held_fg = farm.tanks().values().map(|tank| tank.mass_fg()).sum();
    desk.closes(&out.moves, &mut out.books)?;
    Ok(out)
}

fn time(hour: u32) -> SimTimeNs {
    SimTimeNs(i64::from(hour) * HOUR_NS)
}

/// The diesel of an hour, if it keeps the limit.
fn diesel(hour: &Hour) -> Option<&ProcessStream> {
    let mut leaves = hour.leaves.iter();
    let diesel = leaves.find(|(name, _)| STOCKS[DIESEL].from.contains(name));
    diesel.map(|(_, stream)| stream)
}

fn sample(
    farm: &TankFarm<'_>,
    number: usize,
    at: u32,
    answer: u32,
    name: &str,
    spec: &ElementQualitySpec,
) -> Result<PendingQualitySample, String> {
    let name = ReferenceKind::parse(name).map_err(why)?;
    farm.sample_modeled_quality(&tank(number), time(at), time(answer), name, spec)
        .map_err(why)
}

/// The laboratory has answered, and the whole tank is released.
fn release(
    farm: &mut TankFarm<'_>,
    pending: &PendingQualitySample,
    at: u32,
    spec: &ElementQualitySpec,
) -> Result<(), String> {
    let result = pending.complete(time(at)).map_err(why)?;
    let holds = farm.tank(pending.tank()).expect("a tank").mass_fg();
    let decision = Digest32::of(
        "forl.refinery-month.certificate.v1",
        result.digest().as_bytes(),
    );
    farm.release_modeled_quality(&result, time(at), spec, holds, decision)
        .map(|_| ())
        .map_err(why)
}

fn batch(
    works: &Works,
    outside: &Outside,
    held: &StreamInventory,
    cycle: &StreamInventory,
    closed: u32,
) -> Result<Batch, String> {
    let [sulfur_fg, mass_fg] = weighed(works, held)?;
    let fits_t = fits_t(works, held, cycle)?;
    // The month's last morning is the last but one that `Outside` knows.
    let morning = (i64::from(closed) * HOUR_NS / DAY_NS) as usize;
    let prices = outside.prices[morning.min(outside.prices.len() - 2)];
    let more = i128::from(prices[DIESEL] - prices[HEAVY_OIL]).max(0);
    Ok(Batch {
        closed,
        mass_fg,
        sulfur_fg,
        made_t: works.mass_fg(cycle) / TON,
        fits_t,
        worth: fits_t as i128 * more,
    })
}

fn tons(fg: u128) -> String {
    format!("{:.1}", fg as f64 / TON as f64)
}

/// What a month says: first its tanks and sales, then what it gave away. `at_once` is the same month with a laboratory that takes no time.
pub fn told(
    month: u64,
    manager: &str,
    lab: u32,
    certified: &Certified,
    at_once: &Certified,
) -> [String; 2] {
    let sum = |of: fn(&Load) -> u128| certified.loads.iter().map(of).sum::<u128>();
    let late = certified.loads.iter().map(|load| load.last - load.asked);
    let batches = &certified.batches;
    let made: u128 = batches.iter().map(|batch| batch.mass_fg).sum();
    let sulfur: u128 = batches.iter().map(|batch| batch.sulfur_fg).sum();
    let allowed = SULFUR_PPM / 1e6 * made as f64;
    let sales = [
        format!("\"tank_holds_hours\":{TANK_HOURS},\"lab_hours\":{lab}"),
        format!(
            "\"tanks_needed\":{},\"tanks_needed_without_the_wait\":{}",
            certified.tanks, at_once.tanks
        ),
        format!("\"sold_t\":{}", tons(sum(|load| load.mass_fg))),
        format!(
            "\"covered_at_once_t\":{}",
            tons(sum(|load| load.at_once_fg))
        ),
        format!(
            "\"not_covered_at_the_end_t\":{}",
            tons(sum(|load| load.left_fg))
        ),
        format!("\"longest_wait_hours\":{}", late.max().unwrap_or(0)),
    ];
    let gave = [
        format!("\"diesel_made_t\":{}", tons(made)),
        format!(
            "\"sulfur_ppm\":{:.1},\"limit_ppm\":{SULFUR_PPM}",
            1e6 * sulfur as f64 / made.max(1) as f64
        ),
        format!(
            "\"sulfur_given_away_kg\":{:.1}",
            (allowed - sulfur as f64) / TON as f64 * 1e3
        ),
        format!(
            "\"cycle_oils_made_t\":{}",
            batches.iter().map(|batch| batch.made_t).sum::<u128>()
        ),
        format!(
            "\"cycle_oils_that_fit_t\":{}",
            batches.iter().map(|batch| batch.fits_t).sum::<u128>()
        ),
        format!(
            "\"worth_usd\":{}",
            batches.iter().map(|batch| batch.worth).sum::<i128>() / 100
        ),
    ];
    [sales, gave].map(|parts| {
        format!(
            "{{\"month\":{month},\"manager\":\"{manager}\",{}}}",
            parts.join(",")
        )
    })
}
