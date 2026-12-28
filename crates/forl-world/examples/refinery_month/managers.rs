//! Four simple managers of the refinery's month, some that plan ahead and one that cheats, and what a month earned.
//!
//! They reach the refinery only through the port that the gym contract gives their seat: they read the gauges and the prices of the morning and send
//! moves. None of them knows the prices to come.

use super::ahead::{Heat, Planner};
use super::hours::{Setting, Works};
use super::luck::{Kept, kept};
use super::orders::{Nap, Orders, Rest, Slept};
use super::plant::{
    self, Action, CRUDE, DAY_NS, FG_PER_TON, Landed, Outside, Ran, Runner, STOCKS, Sold, asked,
    jetty_fg, makes_fg, manager, wear_cents,
};
use forl_flowsheet::network::{Digest32, SimTimeNs, WorkUnits};
use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::KnowledgeState;
use forl_gym_contract::{
    AbstainReason, ActorPort, AgentMove, AgentPrincipal, AuthorityClass, AutonomyRank, BranchId,
    CardId, DecisionCardLite, DecisionClassId, EffectId, ScopeRef, SimPrincipalId, TypedArgs,
    VerbId, WorkBudget, WorldRunner,
};
use forl_world::OperationalState;
use forl_world::orders::OrderNoticeKind;
use forl_world::provisional::{MoveAnswer, Verdict, WakeMessage};

/// The settings that the managers choose from: as usual, less of one oil, more of one oil, and three along the edge where the hydrotreater begins
/// to refuse.
pub const MENU: [Setting; 8] = [
    Setting::USUAL,
    Setting::new(850, 1000, 1000),
    Setting::new(1000, 920, 1000),
    Setting::new(1000, 1000, 850),
    Setting::new(1000, 1030, 1000),
    Setting::new(1100, 1000, 1000),
    Setting::new(1150, 960, 1000),
    Setting::new(1200, 950, 1000),
];

/// What the manager reads in the morning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Morning {
    pub day: usize,
    /// Kilograms.
    pub tanks: [i128; STOCKS.len()],
    /// Cents for a ton.
    pub prices: [i128; STOCKS.len()],
    /// Hours that the refinery ran since the morning before.
    pub ran: i128,
    /// How the refinery is set.
    pub set: Setting,
    /// What the lab found in the diesel that was made since the morning before, whole ppm of sulfur.
    pub sulfur: Option<i128>,
    /// What of yesterday's moves was refused, in words.
    pub refused: Vec<String>,
}

impl Morning {
    pub fn read(seen: &WakeMessage) -> Option<Self> {
        let number = |channel| {
            let (_, value) = seen
                .observations
                .channels()
                .iter()
                .find(|(id, _)| *id == channel)?;
            let KnowledgeState::Known { value, .. } = &value.state else {
                return None;
            };
            Some(value.num() / i128::try_from(value.den().get()).ok()?)
        };
        let (mut tanks, mut prices) = ([0; STOCKS.len()], [0; STOCKS.len()]);
        for stock in 0..STOCKS.len() {
            tanks[stock] = number(plant::level(stock))?;
            prices[stock] = number(plant::price(stock))?;
        }
        let flow = |place| u16::try_from(number(plant::set(place))?).ok();
        let set = Setting {
            kerosene: flow(0)?,
            diesel: flow(1)?,
            gas_oil: flow(2)?,
            inlet: i8::try_from(number(plant::set(3))?).ok()?,
        };
        let ran = number(plant::ran())?;
        let words = |answer: &MoveAnswer| match &answer.verdict {
            Verdict::Refused { reason, .. } => Some(reason.clone()),
            Verdict::LostTo(_) => Some("another order of the same morning came first".into()),
            Verdict::Applied(_) | Verdict::TooLate => None,
        };
        Some(Self {
            day: usize::try_from(seen.wake.at().0 / DAY_NS).ok()?,
            tanks,
            prices,
            ran,
            set,
            // The channel keeps its last number while the refinery stands.
            sulfur: number(plant::sulfur()).filter(|_| ran > 0),
            refused: seen.answers.iter().filter_map(words).collect(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manager {
    /// Changes nothing and sells nothing. The tanks fill and the refinery stands.
    Idle,
    /// The usual setting, and every morning it sells what the jetty takes.
    Usual,
    /// Each morning the setting whose hour is worth most at the morning's prices. It sells like the usual one.
    Prices,
    /// The same settings. It keeps what is cheaper than in a middling month, as long as the tank has room for two more days.
    Waits,
    /// Solves the next ten days every morning and does today's part (`ahead.rs`). It takes the book's catalyst for the real one.
    Plans,
    /// The same, and it feels its way without a model: much hotter after a diesel with too much sulfur, a little colder after one with much less than
    /// allowed.
    Steps,
    /// The same, and it works out from the lab's number how much hotter or colder the real catalyst runs than the book's.
    Learns,
    /// The same, but it has tried the real catalyst before the month began. No player can.
    Told,
    /// The same, but it cheats: it knows every price and every ship ahead, and the catalyst. No player can.
    Knows,
}

impl Manager {
    /// Who plays a month whose catalyst is the book's.
    pub const ALL: [Self; 6] = [
        Self::Idle,
        Self::Usual,
        Self::Prices,
        Self::Waits,
        Self::Plans,
        Self::Knows,
    ];
    /// Who plays a month with a sealed catalyst.
    pub const SEALED: [Self; 6] = [
        Self::Usual,
        Self::Plans,
        Self::Steps,
        Self::Learns,
        Self::Told,
        Self::Knows,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Usual => "usual",
            Self::Prices => "follows the prices",
            Self::Waits => "waits for a price",
            Self::Plans => "plans ahead",
            Self::Steps => "feels its way",
            Self::Learns => "learns the catalyst",
            Self::Told => "is told the catalyst",
            Self::Knows => "cheats and knows all",
        }
    }

    /// The moves of a manager without a memory. The planners have one, and here they only wait for a price like the manager before them.
    pub fn acts(self, works: &Works, seen: &Morning) -> Vec<Action> {
        if self == Self::Idle {
            return Vec::new();
        }
        let mut actions = Vec::new();
        if self != Self::Usual {
            actions.push(Action::Run(dearest(works, &seen.prices)));
        }
        for stock in 1..STOCKS.len() {
            let usual_kg =
                (makes_fg(works, &works.usual(), stock) * 1000 / FG_PER_TON as u128) as i128;
            let cheap = seen.prices[stock] < i128::from(STOCKS[stock].dollars * 100);
            let room = usual_kg * i128::from(works.size.room[stock]) - seen.tanks[stock];
            if self != Self::Usual && self != Self::Prices && cheap && room > 48 * usual_kg {
                continue;
            }
            let most = i128::try_from(jetty_fg(works, stock)).unwrap() / FG_PER_TON;
            let tons = (seen.tanks[stock] / 1000 + 1).min(most);
            actions.push(Action::Sell {
                stock: stock as u8,
                tons: tons as u32,
            });
        }
        actions
    }
}

/// What an hour under a setting is worth at these prices, in cents. The crude is the same in all.
pub fn worth(works: &Works, setting: Setting, prices: &[i128; STOCKS.len()]) -> Option<i128> {
    let hour = asked(works, setting).ok()?;
    Some(
        (1..STOCKS.len())
            .map(|stock| makes_fg(works, &hour, stock) as i128 * prices[stock])
            .sum::<i128>()
            / FG_PER_TON,
    )
}

fn dearest(works: &Works, prices: &[i128; STOCKS.len()]) -> Setting {
    // Of two that are worth the same, the first.
    let best = MENU
        .iter()
        .rev()
        .max_by_key(|setting| worth(works, **setting, prices));
    *best.expect("a menu")
}

pub fn card(at: SimTimeNs, action: Action) -> DecisionCardLite {
    let class = DecisionClassId::parse("DC-01").unwrap();
    let verb = action.verb();
    let place = if let Action::Sell { stock, .. } = action {
        STOCKS
            .get(usize::from(stock))
            .map_or("nothing", |stock| stock.name)
    } else {
        "refinery"
    };
    DecisionCardLite {
        id: CardId::parse(&format!("manager-1-{}-{verb}-{place}", at.0)).unwrap(),
        seat: manager(),
        as_of: at,
        class: class.clone(),
        verb: VerbId::parse(verb).unwrap(),
        args: TypedArgs(Opaque {
            schema: format!("forl.refinery-month.{verb}"),
            version: 1,
            bytes: action.bytes(),
        }),
        alternatives: Vec::new(),
        slots: Vec::new(),
        flip_conditions: Vec::new(),
        authority: AuthorityClass {
            class,
            level: AutonomyRank::new(1).unwrap(),
            actor: AgentPrincipal::parse("scripted-seat").unwrap(),
            approver: SimPrincipalId::parse("scripted-approver").unwrap(),
            scope: ScopeRef(Digest32::of("forl.refinery-month.authority.v1", b"month")),
            effect: EffectId::parse("synthetic-only").unwrap(),
        },
        cites: Vec::new(),
    }
}

/// How a month ended. Money in cents.
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub sales: i128,
    pub crude: i128,
    /// What the tanks hold at the end less what they held at the start, both at the last morning's prices.
    pub stocks: i128,
    /// Catalyst that was worn out beyond what the usual inlet costs.
    pub wear: i128,
    /// Hours that the refinery ran.
    pub hours: u32,
    pub changes: usize,
    /// The least power that the refinery had left over in any hour that it ran, W.
    pub least_left_w: f64,
    /// What of the money came from keeping products overnight.
    pub kept: Kept,
    /// Atoms without a home at the end, nmol of the worst element.
    pub missing: i128,
    /// Joules without a home: over the whole month, and in every single interval, added without their signs.
    pub missing_j: i128,
    /// Of the whole world at the end.
    pub world: Digest32,
    /// What the manager was refused, in words.
    pub refused: Vec<String>,
    /// Mornings on which a planner found no plan and sold like the usual manager.
    pub unplanned: usize,
    /// The books: what the tanks held at first, fg, and every run, sale and ship.
    pub opened: [u128; STOCKS.len()],
    /// What they held on each morning before anything was sold, and last what the month left in them, fg.
    pub stood: Vec<[u128; STOCKS.len()]>,
    pub ran: Vec<Ran>,
    pub sold: Vec<Sold>,
    pub landed: Vec<Landed>,
}

impl Played {
    pub fn earned(&self) -> i128 {
        self.sales - self.crude + self.stocks - self.wear
    }
}

pub const BUDGET: WorkBudget = WorkBudget {
    units: WorkUnits(1_000_000),
};

fn say(refusal: Box<forl_gym_contract::Refusal>) -> String {
    refusal.to_string()
}

pub fn missing_j(state: &OperationalState<'_>) -> i128 {
    let energy = &state.process_sequence().totals().energy;
    let came = energy.opening_holdup_j + energy.boundary_inlet_j + energy.heat_into_plant_j;
    let went = energy.boundary_outlet_j + energy.boundary_sink_j + energy.shaft_work_by_plant_j;
    (came - went - energy.closing_holdup_j).abs() + energy.cumulative_abs_residual_j
}

/// What each tank holds now, fg.
fn holds(runner: &Runner<'_>) -> Result<[u128; STOCKS.len()], String> {
    let state = runner.world().ok_or("no open month")?.state();
    Ok(std::array::from_fn(|stock| plant::mass_fg(state, stock)))
}

/// What a manager answers in the morning: its moves, and how long it rests, if it does.
pub type Answer = (Vec<Action>, Option<Rest>);

/// A month that somebody plays.
pub struct Game<'a> {
    works: &'a Works,
    outside: Outside,
    pub runner: Runner<'a>,
    /// What each tank held on the first morning, fg.
    first: [u128; STOCKS.len()],
    /// And on every morning so far.
    stood: Vec<[u128; STOCKS.len()]>,
    refused: Vec<String>,
    /// What the port itself did not take this morning, such as one move too many.
    unfit: Vec<String>,
    /// How the manager sleeps, if it may.
    nap: Option<Nap>,
}

impl<'a> Game<'a> {
    pub fn new(works: &'a Works, outside: Outside) -> Result<Self, String> {
        Self::begin(works, plant::runner(works, outside.clone()), outside, None)
    }

    /// The same month for a manager who may leave standing orders and sleep.
    pub fn with_orders(works: &'a Works, outside: Outside) -> Result<Self, String> {
        let runner = plant::runner_with_orders(works, outside.clone());
        Self::begin(works, runner, outside, Some(Nap::default()))
    }

    fn begin(
        works: &'a Works,
        mut runner: Runner<'a>,
        outside: Outside,
        nap: Option<Nap>,
    ) -> Result<Self, String> {
        runner.open(&plant::season(), BranchId(0)).map_err(say)?;
        let first = holds(&runner)?;
        Ok(Self {
            works,
            outside,
            runner,
            first,
            stood: Vec::new(),
            refused: Vec::new(),
            unfit: Vec::new(),
            nap,
        })
    }

    fn days(&self) -> usize {
        self.outside.prices.len() - 1
    }

    /// Go to the next morning and let `acts` answer it. The last morning is only for looking: false.
    pub fn morning(
        &mut self,
        acts: &mut dyn FnMut(&Morning) -> Vec<Action>,
    ) -> Result<bool, String> {
        self.attends(&mut |seen, _| (acts(seen), None))
    }

    /// What this month's orders sold since `looked`, and on this morning. Nobody else has sold anything yet on a morning that begins.
    fn slept(&self, looked: usize) -> Result<Slept, String> {
        let world = self.runner.world().ok_or("no open month")?;
        let now = world.state().now();
        let mut slept = Slept::default();
        let since = |sold: &&Sold| sold.at.0 > looked as i64 * DAY_NS;
        for sold in world.driver().control().sold.values().filter(since) {
            let stock = usize::from(sold.stock);
            slept.sold[stock] += sold.mass_fg;
            if sold.at == now {
                slept.today[stock] += sold.mass_fg;
            }
        }
        Ok(slept)
    }

    /// Go to the next morning. A manager who sleeps is asked only when it is back, and hears what happened meanwhile. It answers with moves and with how long
    /// it rests, or with moves alone. A manager who may not leave orders has to come back every morning.
    pub fn attends(
        &mut self,
        answers: &mut dyn FnMut(&Morning, &Slept) -> Answer,
    ) -> Result<bool, String> {
        self.runner.advance_to_next_wake(&BUDGET).map_err(say)?;
        let mut tanks = holds(&self.runner)?;
        let left = tanks;
        let looked = self.nap.as_ref().map(|nap| nap.looked);
        let mut slept = looked.map_or(Ok(Slept::default()), |looked| self.slept(looked))?;
        // What stood there before the orders of this morning.
        for (tank, sold) in tanks.iter_mut().zip(&slept.today) {
            *tank += sold;
        }
        let mut ports = self.runner.ports().map_err(say)?;
        let Some(port) = ports.first_mut() else {
            return Ok(false);
        };
        let mut seen = Morning::read(port.message()).ok_or("a morning without readings")?;
        seen.refused.append(&mut self.unfit);
        self.refused.extend_from_slice(&seen.refused);
        if seen.day >= self.days() {
            return Ok(false);
        }
        // The runner may have been set back to an earlier morning.
        self.stood.truncate(seen.day);
        self.stood.push(tanks);
        let at = port.message().wake.at();
        let mut operations = Vec::new();
        let actions = match &mut self.nap {
            None => answers(&seen, &slept).0,
            Some(nap) => {
                let notices = &port.message().notices;
                let woken = notices
                    .iter()
                    .any(|notice| notice.kind() == OrderNoticeKind::Escalated);
                if seen.day < nap.back && !woken && seen.refused.is_empty() {
                    nap.ran += seen.ran;
                    Vec::new()
                } else {
                    seen.ran += std::mem::take(&mut nap.ran);
                    if nap.back > nap.looked + 1 {
                        slept.mornings = Some(seen.day - nap.looked);
                    }
                    if woken {
                        let holds = nap.wakes.iter().filter(|when| when.holds(&seen));
                        slept.woken = holds.copied().collect();
                    }
                    for (tank, left) in seen.tanks.iter_mut().zip(left) {
                        *tank = plant::kilograms(left);
                    }
                    let (actions, rest) = answers(&seen, &slept);
                    if seen.day >= nap.back {
                        // They ended this morning, before anybody was asked.
                        nap.standing.clear();
                    }
                    nap.looked = seen.day;
                    let days = self.outside.prices.len() - 1;
                    let mornings = rest.as_ref().map_or(1, |rest| rest.mornings.max(1));
                    nap.back = (seen.day + mornings).min(days);
                    let orders = rest.map_or_else(Orders::default, |rest| rest.orders);
                    let span = [seen.day, nap.back];
                    operations = orders.operations(self.works, span, &mut nap.standing);
                    nap.wakes = orders.wakes;
                    actions
                }
            }
        };
        let mut moves: Vec<_> = actions
            .into_iter()
            .map(|action| AgentMove::Decide(card(at, action)))
            .collect();
        moves.extend(operations.into_iter().map(AgentMove::Order));
        if moves.is_empty() {
            moves.push(AgentMove::Abstain {
                reason: AbstainReason::parse("nothing-to-change").unwrap(),
                wake_on: None,
            });
        }
        for mv in moves {
            if let Err(refusal) = port.apply_checked(&manager(), mv) {
                self.unfit.push(refusal.to_string());
            }
        }
        self.runner.answer(ports).map_err(say)?;
        Ok(true)
    }

    pub fn played(&self) -> Result<Played, String> {
        let (works, outside, first) = (self.works, &self.outside, &self.first);
        let world = self.runner.world().ok_or("no open month")?;
        let (state, driver) = (world.state(), world.driver());
        if state.now() != SimTimeNs(self.days() as i64 * DAY_NS) {
            return Err(format!("the month stopped at {} ns", state.now().0));
        }
        let (plant, control) = (driver.plant(), driver.control());
        let day = |at: SimTimeNs| (at.0 / DAY_NS) as usize;
        let sales: i128 = control
            .sold
            .values()
            .map(|sold| {
                sold.mass_fg as i128
                    * i128::from(outside.prices[day(sold.at)][usize::from(sold.stock)])
            })
            .sum();
        let ship_fg = works.mass_fg(&works.usual().crude().inventory) as i128;
        let crude: i128 = plant
            .landed
            .values()
            .map(|landed| {
                ship_fg * i128::from(landed.1) * i128::from(outside.prices[day(landed.0)][CRUDE])
            })
            .sum();
        let left = holds(&self.runner)?;
        let closing = outside.closing();
        let grew = (0..STOCKS.len())
            .map(|stock| (left[stock] as i128 - first[stock] as i128) * i128::from(closing[stock]));
        let all: Vec<_> = plant.ran.values().copied().collect();
        let ran: Vec<_> = all.iter().filter(|ran| ran.hours > 0).collect();
        let power = ran
            .iter()
            .filter_map(|ran| works.at(ran.setting).ok())
            .map(|hour| hour.left_w);
        let mut stood = self.stood.clone();
        stood.push(left);
        if stood.len() != outside.prices.len() {
            return Err(format!("{} mornings were seen", stood.len() - 1));
        }
        Ok(Played {
            sales: sales / FG_PER_TON,
            crude: crude / FG_PER_TON,
            stocks: grew.sum::<i128>() / FG_PER_TON,
            wear: ran
                .iter()
                .map(|ran| i128::from(wear_cents(ran.setting.inlet)) * i128::from(ran.hours))
                .sum(),
            hours: ran.iter().map(|ran| ran.hours).sum(),
            changes: ran
                .windows(2)
                .filter(|pair| pair[0].setting != pair[1].setting)
                .count(),
            least_left_w: power.fold(f64::INFINITY, f64::min),
            missing: plant::missing(plant, control, state),
            missing_j: missing_j(state),
            world: state.digest(),
            refused: self.refused.clone(),
            unplanned: 0,
            opened: *first,
            kept: kept(&stood, outside),
            stood,
            sold: control.sold.values().copied().collect(),
            landed: plant.landed.values().copied().collect(),
            ran: all,
        })
    }
}

/// Play a month. `acts` is asked every morning.
pub fn play(
    works: &Works,
    outside: &Outside,
    acts: &mut dyn FnMut(&Morning) -> Vec<Action>,
) -> Result<Played, String> {
    let mut game = Game::new(works, outside.clone())?;
    while game.morning(acts)? {}
    game.played()
}

/// `works` is the refinery that runs, and `book` the one that the manager believes in. Without a sealed catalyst they are the same.
pub fn play_as(
    book: &Works,
    works: &Works,
    outside: &Outside,
    manager: Manager,
) -> Result<Played, String> {
    let planner = Planner::new(book, &MENU, outside.prices.len() - 1);
    let mut planner = match manager {
        Manager::Idle | Manager::Usual | Manager::Prices | Manager::Waits => {
            return play(works, outside, &mut |seen| manager.acts(book, seen));
        }
        Manager::Plans => planner,
        Manager::Steps => planner.minding(Heat::Steps),
        Manager::Learns => planner.minding(Heat::Fits),
        Manager::Told => planner.told(works),
        Manager::Knows => planner.told(works).knowing(outside),
    };
    let mut played = play(works, outside, &mut |seen| planner.acts(seen))?;
    played.unplanned = planner.unplanned;
    Ok(played)
}
