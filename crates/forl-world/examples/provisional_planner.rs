//! A planner for the made-up month (RC-10.1): from what the gauges said to a checked plan, and from the plan to moves.
//!
//! `provisional_planner run [DAYS] [SEVERITY]` plays DAYS (10) and prints one row for each midnight and one for each move. SEVERITY is
//! the unit's hidden setting, 0 to 1000. The planner's table is right for 0 and wrong for everything else.
//!
//! One manager answers for both seats and reads the planner's gauges. All that it knows is in its `Book`, which is written before the
//! season opens, and in the messages of the ports. At midnight it compares the gauges with what its plan led it to expect. If they
//! disagree, or the plan is used up or could not be played as it was written, it plans the next days again. A plan is played only if the
//! checker of `forl_opt` accepts it.
#[allow(dead_code)]
#[path = "provisional_season.rs"]
pub mod season;

use forl_gym_contract::canon::Opaque;
use forl_gym_contract::observation_types::{Digest32, Encoder, KnowledgeState, Rational, SeatId, SimTimeNs};
use forl_gym_contract::policy::{
    ActionKind, BoundedAction, CmpOp, Comparison, Guard, GuardAction, IrCost, PolicyIr, StandingOrder,
};
use forl_gym_contract::{
    ActorPort, ActuatorRef, AgentMove, BranchId, SeasonId, StandingOrderId, StandingOrderOp, WakeTrigger, WorldRunner,
};
use forl_opt::check::{Certificate, check};
use forl_opt::horizon::plan;
use forl_plan::Q;
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Yield, Yields};
use forl_world::provisional::{Opening, ProvisionalRunner, SeatPort, Verdict, WakeMessage, observation_token};
use season::{
    BUDGET, CARGOES, DAY_NS, FULL_RATE, HOUR_NS, Materials, Plant, Runner, Secret, USUAL_OIL, abstain, card, channel,
    channel_ref, fallback, limits, opening_of, planner, scheduler, throughput,
};
use std::collections::BTreeSet;

/// Days that a plan looks ahead. RC-32 chose this window.
pub const LOOK: usize = 5;
const PIVOTS: u64 = 100_000;
/// What a micromole of the oil weighs, in nanograms.
const OIL_NG: i128 = 338_013;
/// A scope of standing orders takes 128 actions, so the rate moves in steps: 41 rates in two modes.
const STEP: u64 = FULL_RATE / 20;
const TOP_RATE: u64 = 2 * FULL_RATE;
/// Parts of a unit of oil in which the table counts.
pub const PARTS: i128 = 10_000;

/// What tanks 1 to 4 hold: oil, hydrogen, product and residue, in milligrams.
pub type Stocks = [i128; 4];
const OIL: usize = 0;
const HYDROGEN: usize = 1;
const PRODUCT: usize = 2;
const RESIDUE: usize = 3;

/// What one part in `PARTS` of the oil stands for: the hydrogen that a run takes besides its oil, and what it gives.
#[derive(Clone, Copy, Debug)]
pub struct Mode {
    pub hydrogen: i128,
    pub product: i128,
    pub residue: i128,
}

/// Everything that the manager is told before the season opens. All of it is made up. A price counts hundredths of a cent for a kilogram.
#[derive(Clone, Debug)]
pub struct Book {
    /// What each tank holds at most.
    pub full: Stocks,
    /// How much of that a plan leaves free.
    pub spare: Stocks,
    pub table: [Mode; 2],
    /// Oil that the unit can take in a day.
    pub most_run: i128,
    /// Product and residue that can leave in a day.
    pub most_lifted: [i128; 2],
    /// The prices of each day, and at last those at which the season closes. They value the stock too.
    pub prices: Vec<Stocks>,
    /// The midnight at which a cargo lands, and the oil and the hydrogen in it.
    pub cargoes: Vec<(usize, [i128; 2])>,
    /// Days on which no barge comes.
    pub closed: BTreeSet<usize>,
    /// How many days a plan covers.
    pub look: usize,
    /// Into how many steps a plan cuts a day. At the start of each of them something can leave. With one, nothing is sold after midnight.
    pub steps: usize,
    /// What a plan gives for running, and for selling, a kilogram one step earlier, in hundredths of a cent. With nothing for it, a plan does not
    /// care on which of two equal days it runs. If it gives something for it, that is counted in what it is worth.
    pub haste: i128,
}

fn mass_of(umol: i128) -> i128 {
    umol * OIL_NG / 1_000_000
}

impl Book {
    /// The made-up month. The table was read off the plant itself, at severity 0.
    pub fn month(seed: u64) -> Self {
        let base = [4_600, 20_000, 6_400, 3_600];
        let mut prices = vec![base];
        for day in 1..=30_u64 {
            let mut today = prices[prices.len() - 1];
            for (stock, price) in today.iter_mut().enumerate() {
                let mut out = Encoder::new();
                [seed, day, stock as u64].iter().for_each(|n| out.field(&n.to_le_bytes()));
                let coin = Digest32::of("forl.provisional-planner.price.v1", &out.into_bytes()).as_bytes()[0] & 1;
                *price += base[stock] / 50 * if coin == 1 { 1 } else { -1 };
            }
            prices.push(today);
        }
        Self {
            full: [4_000_000, 1_000_000, 2_000_000, 1_200_000],
            // The unit slows down when tank 3 or 4 cannot take the feed of an hour (70 g). Its rate moves in steps, so a day may also bring
            // 20 g of oil more than the plan. In tank 1 that does no harm: what does not fit stays on the ship.
            spare: [0, 1_000, 90_000, 90_000],
            table: [
                Mode { hydrogen: 223, product: 7_603, residue: 2_500 },
                Mode { hydrogen: 223, product: 7_574, residue: 2_500 },
            ],
            most_run: mass_of(24 * i128::from(TOP_RATE)),
            most_lifted: [1_500_000, 500_000],
            prices,
            cargoes: (1..=CARGOES as usize).map(|k| (3 * k, [mass_of(USUAL_OIL.into()), 54_252])).collect(),
            closed: BTreeSet::new(),
            look: LOOK,
            steps: 1,
            haste: 0,
        }
    }

    /// What the manager is told besides in a month that announces prices and barges (RC-11.4). A plan looks as far as the announcements reach. A
    /// barge takes whatever is in a tank, and it comes back at noon, so 20 g of room in each are enough. And a ship brings anything from the least
    /// lot to the usual one, so a plan counts with the middle. The plant is the same, and so is the unit's table.
    pub fn told_ahead(mut self) -> Self {
        let middle = |usual: i128, [least, most]: [i64; 2]| usual * i128::from(least + most) / i128::from(2 * most);
        for (_, lot) in &mut self.cargoes {
            *lot = [middle(lot[0], season::OIL_LOTS), middle(lot[1], season::HYDROGEN_LOTS)];
        }
        (self.look, self.steps, self.haste) = (season::AHEAD, 2, 1);
        self.most_lifted = [self.full[PRODUCT], self.full[RESIDUE]];
        (self.spare[PRODUCT], self.spare[RESIDUE]) = (20_000, 20_000);
        self
    }

    /// Take in what a morning brings, and say whether any of it is news. Prices move by equal steps up and down, so today's is the best guess
    /// for every later day of which nothing is said.
    pub fn hear(&mut self, day: usize, today: Option<Stocks>, ahead: Option<&Outlook>) -> bool {
        let known = (self.prices.clone(), self.closed.clone());
        if let Some(today) = today.filter(|today| *today != self.prices[day]) {
            self.prices[day..].fill(today);
        }
        if let Some(ahead) = ahead {
            for (prices, &product) in self.prices[day..].iter_mut().zip(&ahead.product) {
                prices[PRODUCT] = product;
            }
            for (day, &comes) in (day..).zip(&ahead.barges) {
                if comes {
                    self.closed.remove(&day);
                } else {
                    self.closed.insert(day);
                }
            }
        }
        known != (self.prices.clone(), self.closed.clone())
    }

    /// Make the table wrong: it books so many parts of the oil as product that really are residue.
    pub fn book_too_much(&mut self, parts: i128) {
        for mode in &mut self.table {
            mode.product += parts;
            mode.residue -= parts;
        }
    }

    /// The next days as one problem. A day runs from midnight to midnight and uses only what was there when it began.
    ///
    /// Oil for which there is no room stays on the ship and is not paid for. The plan may leave as much as the next ship brings. It counts a
    /// little less for it than oil costs on any day that it looks at, so it leaves none for which there is room. Of hydrogen a whole month fits.
    pub fn problem(&self, today: usize, opening: Stocks) -> Horizon {
        let days = self.look.min((self.prices.len() - 1).saturating_sub(today));
        let part = |n| Q::new(n, PARTS).expect("a positive denominator");
        let run = |name: &str, mode: Mode| Activity {
            name: name.into(),
            feed: Some(OIL),
            besides: vec![(HYDROGEN, part(mode.hydrogen))],
            lead: 0,
            loads: vec![(0, Q::ONE)],
            yields: vec![
                Yield::exact(PRODUCT, part(mode.product)),
                Yield::exact(RESIDUE, part(mode.residue)),
                Yield { stock: None, ..Yield::exact(0, part(PARTS + mode.hydrogen - mode.product - mode.residue)) },
            ],
        };
        let lift = |name: &str, stock| Activity {
            name: name.into(),
            feed: Some(stock),
            besides: vec![],
            lead: 0,
            loads: vec![],
            yields: vec![],
        };
        let least = self.prices[today..=today + days].iter().map(|prices| prices[OIL]).min().expect("a day at least");
        let step = |(t, step): (usize, usize)| {
            // A cargo lands at the end of a day's last step.
            let landing = self.cargoes.iter().filter(|(midnight, _)| *midnight == t + 1 && step + 1 == self.steps);
            let early = ((today + days - t) * self.steps - step) as i128;
            let most = |k: usize| if self.closed.contains(&t) { 0 } else { self.most_lifted[k] };
            let sale = |k: usize| Offer { maximum: Some(most(k)), profit: self.prices[t][PRODUCT + k] + self.haste * early };
            let leave = Offer { maximum: Some(landing.clone().map(|(_, lot)| lot[0]).sum()), profit: least - 1 };
            let run = Offer { maximum: None, profit: self.haste * early };
            Day {
                limits: vec![self.most_run / self.steps as i128],
                arrivals: landing.flat_map(|(_, lot)| [(OIL, lot[0]), (HYDROGEN, lot[1])]).collect(),
                offers: vec![run, run, sale(0), sale(1), leave],
                marks: self.prices[t].to_vec(),
            }
        };
        Horizon {
            context: Digest32::of("forl.provisional-planner.problem.v1", &(today as u64).to_le_bytes()),
            units: vec!["unit".into()],
            stocks: ["oil", "hydrogen", "product", "residue"]
                .iter()
                .zip(self.full.iter().zip(self.spare))
                .zip(opening)
                // Where no barge comes today, what a tank holds stays in it, even if the plan would leave more room.
                .map(|((name, (full, spare)), held)| (name, full - spare, if self.closed.contains(&today) { held } else { 0 }))
                .map(|(name, most, held)| Stock { name: (*name).into(), minimum: 0, maximum: most.max(held) })
                .collect(),
            activities: vec![
                run("run-naphtha", self.table[0]),
                run("run-distillate", self.table[1]),
                lift("lift-product", PRODUCT),
                lift("lift-residue", RESIDUE),
                lift("leave-oil", OIL),
            ],
            days: (today..today + days).flat_map(|t| (0..self.steps).map(move |step| (t, step))).map(step).collect(),
            opening: opening.into(),
            closing: self.prices[today + days].into(),
            overnight: true,
        }
    }
}

/// What a tank's gauge reads at this very moment, in milligrams, and the reading by name. None if there is no reading. An older one is still
/// in the message then, and it is not taken for a new one.
pub fn gauge(seen: &WakeMessage, number: u8) -> Option<(i128, String)> {
    let (channel, value) = seen.observations.channels().iter().find(|(id, _)| *id == channel(number))?;
    if value.stamp.collected() != Some(seen.wake.at()) {
        return None;
    }
    let KnowledgeState::Known { value, .. } = &value.state else { return None };
    // Femtograms to milligrams, rounded down.
    let mass = value.num() / i128::try_from(value.den().get()).ok()? / 1_000_000_000_000;
    Some((mass, observation_token(seen.observations.citations().iter().find(|cite| cite.channel == *channel)?)))
}

/// All four gauges, if none of them is silent.
pub fn read(seen: &WakeMessage) -> Option<(Stocks, Vec<String>)> {
    let mut stocks = [0; 4];
    let mut cited = Vec::new();
    for (number, stock) in (1..).zip(&mut stocks) {
        let (mass, name) = gauge(seen, number)?;
        *stock = mass;
        cited.push(name);
    }
    Some((stocks, cited))
}

/// Today's prices, if the season tells them.
pub fn quoted(seen: &WakeMessage) -> Option<Stocks> {
    let mut prices = [0; 4];
    for (number, price) in (1..).zip(&mut prices) {
        let (_, value) = seen.observations.channels().iter().find(|(id, _)| *id == season::price_channel(number))?;
        let KnowledgeState::Known { value, .. } = &value.state else { return None };
        *price = value.num() / i128::try_from(value.den().get()).ok()?;
    }
    Some(prices)
}

/// What a seat is told in the morning about the days to come, today first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outlook {
    pub product: Vec<i128>,
    pub barges: Vec<bool>,
}

/// The outlook of this day, if the season gives one. A day beyond the end of the season is not told, and what an earlier morning said about
/// it does not count.
pub fn outlook(seen: &WakeMessage) -> Option<Outlook> {
    let midnight = seen.wake.at().0 / DAY_NS * DAY_NS;
    let told = |channel| {
        let (_, value) = seen.observations.channels().iter().find(|(id, _)| *id == channel)?;
        let KnowledgeState::Known { value: number, .. } = &value.state else { return None };
        value.stamp.collected().filter(|at| at.0 >= midnight)?;
        Some(number.num() / i128::try_from(number.den().get()).ok()?)
    };
    let product: Vec<_> = (0..=season::AHEAD).map_while(|days| told(season::product_ahead(days))).collect();
    let barges = (0..=season::AHEAD).map_while(|days| told(season::barges_ahead(days))).map(|barges| barges > 0).collect();
    (!product.is_empty()).then_some(Outlook { product, barges })
}

/// What a solver says. Nothing in it is trusted.
pub struct Proposal {
    pub days: usize,
    pub primal: Vec<Q>,
    pub dual: Vec<Q>,
}
pub type Solver = Box<dyn FnMut(&Horizon) -> Result<Proposal, String>>;

/// The exact solver. It looks fewer days ahead if its fractions overflow, and names the rows that rule out a plan if there is none.
pub fn exact() -> Solver {
    Box::new(|horizon| {
        let planned = plan(horizon, horizon.days.len(), PIVOTS).map_err(|refusal| format!("{refusal:?}"))?;
        match planned.plan {
            Some((window, best)) => {
                Ok(Proposal { days: window.days().len(), primal: best.primal().into(), dual: best.dual().into() })
            }
            None => Err(format!("no plan: {:?}", planned.attempts.last().map(|attempt| &attempt.failed))),
        }
    })
}

/// One day of a plan, in milligrams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Today {
    pub run: [i128; 2],
    pub lift: [i128; 2],
    /// Oil of the next ship for which there will be no room. Nobody has to order that.
    pub left: i128,
    /// What else leaves later in the day.
    pub more: [i128; 2],
}

/// A plan that the checker has accepted.
#[derive(Clone, Debug)]
pub struct Plan {
    pub digest: Digest32,
    pub from: usize,
    pub days: Vec<Today>,
    /// What another kilogram of product and of residue is worth to the plan at the end of each day.
    pub later: Vec<[i128; 2]>,
    pub certificate: Certificate,
}
impl Plan {
    /// Check a proposal against the problem as it is written here, and take it only if nothing better can exist.
    pub fn checked(horizon: &Horizon, from: usize, proposal: &Proposal) -> Result<Self, String> {
        let window = horizon
            .compile(0..proposal.days, None, horizon.marks(proposal.days), Yields::PLANNER)
            .map_err(|error| format!("{error:?}"))?;
        let certificate = check(window.problem(), &proposal.primal, &proposal.dual).map_err(|error| format!("{error:?}"))?;
        certificate.require_gap(Q::ZERO).map_err(|error| format!("{error:?}"))?;
        let day = |t| {
            let amounts: Vec<_> = window.moves(certificate.primal(), t).expect("a day of the window").iter().map(|q| q.floor()).collect();
            Today { run: [amounts[0], amounts[1]], lift: [amounts[2], amounts[3]], left: amounts[4], more: [0; 2] }
        };
        let mut out = Encoder::new();
        out.field(window.problem().digest().as_bytes());
        for q in certificate.primal() {
            out.field(&q.num().to_le_bytes());
            out.field(&q.den().to_le_bytes());
        }
        let later = |t| {
            let values = window.values(certificate.dual(), t).expect("a day of the window");
            [values[PRODUCT], values[RESIDUE]]
        };
        Ok(Self {
            digest: Digest32::of("forl.provisional-planner.plan.v1", &out.into_bytes()),
            from,
            days: (0..proposal.days).map(day).collect(),
            later: (0..proposal.days).map(later).collect(),
            certificate,
        })
    }
    /// The same plan by the day, if it was made in so many steps a day. A day that is not planned to its end is left out.
    pub fn by_day(mut self, steps: usize) -> Self {
        let day = |parts: &[Today]| Today {
            run: [0, 1].map(|mode| parts.iter().map(|part| part.run[mode]).sum()),
            lift: parts[0].lift,
            left: parts.iter().map(|part| part.left).sum(),
            more: [0, 1].map(|k| parts[1..].iter().map(|part| part.lift[k]).sum()),
        };
        self.days = self.days.chunks_exact(steps).map(day).collect();
        self.later = self.later.chunks_exact(steps).map(|parts| parts[steps - 1]).collect();
        self
    }
    pub fn today(&self, day: usize) -> Option<Today> {
        self.days.get(day.checked_sub(self.from)?).copied()
    }
    /// The start of its digest. Every order and card of the plan carries it.
    pub fn tag(&self) -> String {
        self.digest.as_bytes()[..5].iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

/// How the unit runs: naphtha (0) or distillate (1), and micromoles of oil in an hour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub mode: usize,
    pub rate: u64,
}
impl Recipe {
    fn action(self) -> BoundedAction {
        let bytes = [&[self.mode as u8][..], &self.rate.to_le_bytes()].concat();
        BoundedAction {
            kind: ActionKind::Recipe,
            actuator: ActuatorRef::parse("HCU-rate").unwrap(),
            body: Opaque { schema: "forl.provisional-season.recipe".into(), version: 1, bytes },
        }
    }
}

#[derive(Clone, Debug)]
struct Installed {
    id: StandingOrderId,
    expires: SimTimeNs,
    recipe: Recipe,
}

/// One midnight.
#[derive(Clone, Debug, Default)]
pub struct Midnight {
    pub day: usize,
    pub observations: Vec<String>,
    pub stocks: Stocks,
    /// What the last moves led it to expect, unless nobody knows.
    pub expected: Option<Stocks>,
    /// Seen less expected, added up since the plan was made.
    pub drift: Stocks,
    /// The first tank for which that is too much.
    pub contradicted: Option<usize>,
    /// The plan that is played today, and the days it covers.
    pub plan: Option<(String, usize)>,
    pub today: Option<Today>,
    pub made_today: bool,
    /// Money that the plan makes until its last midnight, stock included.
    pub worth: Option<i128>,
    /// Why there is no new plan, though one was wanted.
    pub rejected: Option<String>,
    /// Days of an older plan that will not be played.
    pub withdrawn: usize,
    pub notices: usize,
}

/// One move, and what the world said to it.
#[derive(Clone, Debug)]
pub struct Sent {
    pub day: usize,
    pub seat: SeatId,
    pub at: SimTimeNs,
    pub index: u32,
    pub what: String,
    /// The stock that a lift takes from, and the mass.
    pub lift: Option<(usize, i128)>,
    pub verdict: Option<Verdict>,
}

pub struct Manager {
    book: Book,
    solver: Solver,
    plan: Option<Plan>,
    order: Option<Installed>,
    asked: Option<Installed>,
    /// How the unit runs until the next order is heard.
    running: Recipe,
    /// Oil that the plan wanted to run and that the steps of the rate left over.
    owed: i128,
    expected: Option<(usize, Stocks)>,
    drift: Stocks,
    /// The plan wanted both modes on one day. An order runs one, so the rest of the plan no longer follows from what was played.
    split: bool,
    pub midnights: Vec<Midnight>,
    pub sent: Vec<Sent>,
}

impl Manager {
    pub fn new(book: &Book, solver: Solver) -> Self {
        // The season's opening rate and mode are public.
        let running = Recipe { mode: 0, rate: FULL_RATE };
        Self {
            book: book.clone(),
            solver,
            plan: None,
            order: None,
            asked: None,
            running,
            owed: 0,
            expected: None,
            drift: [0; 4],
            split: false,
            midnights: Vec::new(),
            sent: Vec::new(),
        }
    }

    /// Take in what became of the last moves.
    pub fn hear(&mut self, ports: &[SeatPort]) {
        for message in ports.iter().map(SeatPort::message) {
            for answer in &message.answers {
                // A move that its port refused was never sent on. The next one has its number, and this answer is about that one.
                let own = |sent: &&mut Sent| {
                    sent.verdict.is_none() && sent.seat == *message.wake.seat() && (sent.at, sent.index) == (answer.at, answer.index)
                };
                let Some(sent) = self.sent.iter_mut().find(own) else { continue };
                sent.verdict = Some(answer.verdict.clone());
                if sent.seat == planner()
                    && let Some(asked) = self.asked.take()
                    && matches!(answer.verdict, Verdict::Applied(_))
                {
                    self.running = asked.recipe;
                    self.order = Some(asked);
                }
            }
        }
    }

    /// Take in the answers, move, and let every seat without a move abstain.
    pub fn turn(&mut self, ports: &mut [SeatPort]) -> Result<(), String> {
        self.hear(ports);
        self.decide(ports);
        self.sell_more(ports);
        for port in ports.iter_mut().filter(|port| port.moves().is_empty()) {
            let seat = port.message().wake.seat().clone();
            port.apply_checked(&seat, abstain(None)).map_err(|refusal| refusal.to_string())?;
        }
        Ok(())
    }

    /// Answer a round. Between two midnights the standing order is enough.
    pub fn decide(&mut self, ports: &mut [SeatPort]) {
        let Some(desk) = ports.iter().find(|port| *port.message().wake.seat() == planner()) else { return };
        let at = desk.message().wake.at();
        if at.0 % DAY_NS != 0 {
            return;
        }
        let day = (at.0 / DAY_NS) as usize;
        let mut note = Midnight { day, notices: desk.message().notices.len(), ..Midnight::default() };
        if self.order.take_if(|order| order.expires <= at).is_some() {
            // Nobody renewed it, so the scope has fallen back. That changes the rate and not the mode.
            self.running.rate = FULL_RATE / 4;
        }
        let expected = self.expected.take().filter(|(midnight, _)| *midnight == day).map(|(_, expected)| expected);
        let Some((stocks, cited)) = read(desk.message()) else {
            // Nothing is sent on a guess. The standing order runs on, and the next reading brings a new plan.
            note.rejected = Some("a gauge is silent".into());
            note.withdrawn = self.left(day);
            self.plan = None;
            self.midnights.push(note);
            return;
        };
        (note.stocks, note.observations, note.expected) = (stocks, cited, expected);
        let news = self.book.hear(day, quoted(desk.message()), outlook(desk.message()).as_ref());
        let stocks = self.counted(day, stocks, expected);
        self.look(day, stocks, news, &mut note);
        let today = self.plan.as_ref().and_then(|plan| plan.today(day).map(|today| (plan.tag(), today)));
        self.split = false;
        if let Some((tag, today)) = today {
            note.today = Some(today);
            self.split = today.run[0] > 0 && today.run[1] > 0;
            let recipe = self.recipe(today, note.stocks[OIL]);
            let lift = [0, 1].map(|k| today.lift[k].min(note.stocks[PRODUCT + k]));
            self.expected = Some((day + 1, self.after(day, stocks, recipe, lift)));
            let what = format!("run {} at {}", ["naphtha", "distillate"][recipe.mode], recipe.rate);
            let mut moves = vec![(planner(), what, None, self.order(&tag, at, recipe))];
            for (k, mass) in lift.into_iter().enumerate().filter(|(_, mass)| *mass > 0) {
                let tank = [3, 4][k];
                let bytes = [&[tank][..], &(mass as u64).to_le_bytes()].concat();
                let cite = &note.observations[PRODUCT + k];
                let mut lift = card(scheduler(), at, "lift", bytes, &[cite]);
                lift.id = forl_gym_contract::CardId::parse(&format!("plan-{tag}-d{day:02}-tank-{tank}")).unwrap();
                moves.push((scheduler(), format!("lift {mass} mg from tank {tank}"), Some((PRODUCT + k, mass)), AgentMove::Decide(lift)));
            }
            for (seat, what, lift, mv) in moves {
                self.send(ports, day, &seat, what, lift, mv);
            }
        }
        self.midnights.push(note);
    }

    /// What a plan counts with. Ships come late, and nobody says by how much. If a cargo is due and most of it is missing, it lands today.
    fn counted(&self, day: usize, mut stocks: Stocks, expected: Option<Stocks>) -> Stocks {
        let due = self.book.cargoes.iter().filter(|(midnight, _)| *midnight == day);
        for (_, lot) in due {
            if expected.is_some_and(|expected| expected[OIL] - stocks[OIL] > lot[0] / 2) {
                stocks[OIL] = (stocks[OIL] + lot[0]).min(self.book.full[OIL]);
                stocks[HYDROGEN] += lot[1];
            }
        }
        stocks
    }

    /// If a barge comes back later in the day, sell what the plan sells then, and everything that is there if today's price beats what the plan
    /// expects of it from the next midnight on.
    fn sell_more(&mut self, ports: &mut [SeatPort]) {
        let Some(message) = ports.iter().map(SeatPort::message).find(|message| *message.wake.seat() == scheduler()) else { return };
        let at = message.wake.at();
        let day = (at.0 / DAY_NS) as usize;
        if self.book.steps == 1 || at.0 % DAY_NS == 0 || self.book.closed.contains(&day) {
            return;
        }
        let Some(plan) = &self.plan else { return };
        let Some((today, later)) = plan.today(day).zip(day.checked_sub(plan.from).and_then(|day| plan.later.get(day).copied())) else { return };
        let tag = plan.tag();
        let there = [3, 4].map(|tank| gauge(message, tank));
        for (k, (there, reading)) in there.into_iter().enumerate().filter_map(|(k, there)| Some((k, there?))) {
            let (stock, tank) = (PRODUCT + k, [3, 4][k]);
            let mass = if self.book.prices[day][stock] > later[k] { there } else { today.more[k].min(there) };
            if mass <= 0 {
                continue;
            }
            let bytes = [&[tank][..], &(mass as u64).to_le_bytes()].concat();
            let mut lift = card(scheduler(), at, "lift", bytes, &[&reading]);
            lift.id = forl_gym_contract::CardId::parse(&format!("plan-{tag}-d{day:02}-h{:02}-tank-{tank}", at.0 % DAY_NS / HOUR_NS)).unwrap();
            if let Some((_, expected)) = &mut self.expected {
                expected[stock] -= mass;
            }
            self.send(ports, day, &scheduler(), format!("lift {mass} mg from tank {tank}"), Some((stock, mass)), AgentMove::Decide(lift));
        }
    }

    /// Days of the plan that are not over at the start of this one.
    fn left(&self, day: usize) -> usize {
        self.plan.as_ref().map_or(0, |plan| (plan.from + plan.days.len()).saturating_sub(day))
    }

    /// Compare the gauges with what was expected. Plan again if they disagree, if there are new prices, or if the plan is used up or was
    /// not played as written.
    fn look(&mut self, day: usize, stocks: Stocks, news: bool, note: &mut Midnight) {
        for (k, expected) in note.expected.into_iter().flatten().enumerate() {
            self.drift[k] += stocks[k] - expected;
        }
        note.drift = self.drift;
        // Half a percent of the tank, on one day or in small steps since the plan was made.
        note.contradicted = (0..4).find(|&k| self.drift[k].abs() > self.book.full[k] / 200).map(|k| k + 1);
        let left = self.left(day);
        if (left == 0 || news || note.contradicted.is_some() || self.split) && day + 1 < self.book.prices.len() {
            let horizon = self.book.problem(day, stocks);
            match (self.solver)(&horizon).and_then(|proposal| Plan::checked(&horizon, day, &proposal)) {
                Ok(plan) => {
                    (self.plan, self.owed, self.drift) = (Some(plan.by_day(self.book.steps)), 0, [0; 4]);
                    (note.made_today, note.withdrawn) = (true, left);
                }
                Err(why) => note.rejected = Some(why),
            }
        }
        if let Some(plan) = self.plan.as_ref().filter(|plan| plan.today(day).is_some()) {
            note.plan = Some((plan.tag(), plan.days.len()));
            note.worth = Some(plan.certificate.money());
        }
    }

    /// The step of the rate that comes closest to the planned run, in the mode that has more of it. An order acts from the next full hour
    /// on, so the first hour of the day still runs as before, if there is oil.
    fn recipe(&mut self, today: Today, oil: i128) -> Recipe {
        let wanted = today.run[0] + today.run[1] + self.owed;
        let first = mass_of(self.running.rate.into()).min(oil);
        let step = mass_of(23 * i128::from(STEP));
        let steps = ((wanted - first).max(0) + step / 2) / step;
        let rate = (steps as u64 * STEP).min(TOP_RATE);
        self.owed = wanted - first - mass_of(23 * i128::from(rate));
        Recipe { mode: usize::from(today.run[1] > today.run[0]), rate }
    }

    /// The stocks at the next midnight, by the book's own table.
    fn after(&self, day: usize, stocks: Stocks, recipe: Recipe, lift: [i128; 2]) -> Stocks {
        let mut after = stocks;
        for (hours, recipe) in [(1, self.running), (23, recipe)] {
            let mode = self.book.table[recipe.mode];
            // The unit cannot run on what is not there.
            let oil = mass_of(hours * i128::from(recipe.rate)).min(after[OIL]).min(after[HYDROGEN] * PARTS / mode.hydrogen);
            after[OIL] -= oil;
            after[HYDROGEN] -= oil * mode.hydrogen / PARTS;
            after[PRODUCT] += oil * mode.product / PARTS;
            after[RESIDUE] += oil * mode.residue / PARTS;
        }
        for (_, lot) in self.book.cargoes.iter().filter(|(midnight, _)| *midnight == day + 1) {
            after[OIL] = (after[OIL] + lot[0]).min(self.book.full[OIL]);
            after[HYDROGEN] += lot[1];
        }
        after[PRODUCT] -= lift[0];
        after[RESIDUE] -= lift[1];
        after
    }

    /// "Run like this while the product tank has room." It lasts two days. If nobody renews it, the scope falls back to a quarter of
    /// the usual rate.
    fn order(&mut self, tag: &str, now: SimTimeNs, recipe: Recipe) -> AgentMove {
        let id = StandingOrderId::parse(&format!("plan-{tag}-d{:02}", now.0 / DAY_NS)).unwrap();
        let expires = SimTimeNs(now.0 + 2 * DAY_NS);
        let room = Comparison {
            terms: vec![(channel_ref(), Rational::from_int(1))],
            op: CmpOp::Le,
            rhs: Rational::from_int(self.book.full[PRODUCT] * 1_000_000_000_000),
        };
        let next = StandingOrder {
            id: id.clone(),
            seat: planner(),
            scope: throughput(),
            rule: PolicyIr {
                inputs: vec![channel_ref()],
                outputs: vec![ActuatorRef::parse("HCU-rate").unwrap()],
                rules: vec![GuardAction { guard: Guard { comparisons: vec![room] }, action: recipe.action() }],
                counters: Vec::new(),
            },
            limits: limits(),
            escalate_when: vec![WakeTrigger::OrderExpiring { order: id.clone() }],
            critical: Vec::new(),
            expires,
            renew_lead_ns: forl_clock::SimDurationNs(HOUR_NS),
            fallback: fallback(),
            cost_bound: IrCost(64),
        };
        self.asked = Some(Installed { id, expires, recipe });
        AgentMove::Order(match &self.order {
            Some(old) => StandingOrderOp::Replace { supersedes: old.id.clone(), next },
            None => StandingOrderOp::Install(next),
        })
    }

    fn send(&mut self, ports: &mut [SeatPort], day: usize, seat: &SeatId, what: String, lift: Option<(usize, i128)>, mv: AgentMove) {
        let Some(port) = ports.iter_mut().find(|port| port.message().wake.seat() == seat) else { return };
        let at = port.message().wake.at();
        let index = port.moves().len() as u32;
        let refused = port.apply_checked(seat, mv).err().map(|refusal| Verdict::Refused {
            code: refusal.code().value(),
            subcase: refusal.subcase().map(Into::into),
            reason: refusal.what().into(),
        });
        self.sent.push(Sent { day, seat: seat.clone(), at, index, what, lift, verdict: refused });
    }
}

/// The season as it opens, with the actions that a plan needs added to its scope.
pub fn opened<'a>(m: &'a Materials, secret: &Secret, id: &SeasonId) -> Option<Opening<'a, Plant<'a>>> {
    let mut opening = opening_of(m, id, secret)?;
    let rates = || (0..=TOP_RATE / STEP).map(|step| step * STEP);
    let recipes = [0, 1].into_iter().flat_map(|mode| rates().map(move |rate| Recipe { mode, rate }.action()));
    opening.scopes[0].scope.definition.actions.extend(recipes);
    Some(opening)
}

pub fn runner(m: &Materials, secret: Secret) -> Runner<'_> {
    ProvisionalRunner::new(move |id| opened(m, &secret, id))
}

/// Let the manager play until it has heard what became of the moves of the last day.
pub fn play(runner: &mut Runner<'_>, manager: &mut Manager, days: i64) -> Result<(), String> {
    play_watched(runner, manager, days, &mut |_| Ok(()))
}

/// The same, and show the runner at every midnight, before the manager moves.
pub fn play_watched(
    runner: &mut Runner<'_>,
    manager: &mut Manager,
    days: i64,
    watch: &mut dyn FnMut(&Runner<'_>) -> Result<(), String>,
) -> Result<(), String> {
    runner.open(&season::season(), BranchId(0)).map_err(|refusal| refusal.to_string())?;
    let mut midnight = 0;
    loop {
        let wakes = runner.advance_to_next_wake(&BUDGET).map_err(|refusal| refusal.to_string())?;
        if wakes.t.0 == midnight * DAY_NS {
            watch(runner)?;
            midnight += 1;
        }
        let mut ports = runner.ports().map_err(|refusal| refusal.to_string())?;
        if ports.is_empty() || wakes.t.0 >= days * DAY_NS {
            manager.hear(&ports);
            return Ok(());
        }
        manager.turn(&mut ports)?;
        runner.answer(ports).map_err(|refusal| refusal.to_string())?;
    }
}

fn verdict(sent: &Sent) -> (&'static str, String) {
    match &sent.verdict {
        None => ("unanswered", String::new()),
        Some(Verdict::Applied(_)) => ("applied", String::new()),
        Some(Verdict::LostTo(winner)) => ("lost", format!("to {} {}", winner.seat.as_str(), winner.index)),
        Some(Verdict::Refused { code, reason, .. }) => ("refused", format!("{code} {reason}")),
        Some(Verdict::TooLate) => ("too late", String::new()),
    }
}

#[allow(dead_code)]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("run") {
        return Err("usage: provisional_planner run [DAYS] [SEVERITY]".into());
    }
    let mut number = |usual: i64| args.next().map_or(Ok(usual), |text| text.parse().map_err(|_| format!("not a number: {text}")));
    let (days, severity) = (number(10)?, number(0)?);
    let (m, book) = (Materials::new(), Book::month(1));
    let mut manager = Manager::new(&book, exact());
    play(&mut runner(&m, Secret::usual().with("unit/severity-per-mille", severity)), &mut manager, days)?;
    println!("# file days.csv");
    println!("day,observations,oil_mg,hydrogen_mg,product_mg,residue_mg,expected_oil_mg,expected_hydrogen_mg,expected_product_mg,expected_residue_mg,drift_oil_mg,drift_hydrogen_mg,drift_product_mg,drift_residue_mg,contradicted_tank,plan,days_planned,planned_naphtha_run_mg,planned_distillate_run_mg,planned_product_lift_mg,planned_residue_lift_mg,certificate,made_today,withdrawn_days,order_notices");
    for note in &manager.midnights {
        let numbers = |stocks: Option<Stocks>| (0..4).map(|k| stocks.map_or(String::new(), |s| s[k].to_string())).collect::<Vec<_>>().join(",");
        let (plan, days) = note.plan.clone().map_or(("none".into(), String::new()), |(tag, days)| (tag, days.to_string()));
        let planned = |Today { run, lift, .. }| format!("{},{},{},{}", run[0], run[1], lift[0], lift[1]);
        let planned = note.today.map_or(",,,".into(), planned);
        let certificate = match (&note.rejected, note.made_today, note.worth) {
            (Some(why), ..) => format!("rejected: {}", why.replace(['"', ','], " ")),
            (None, true, Some(worth)) => format!("accepted: gap 0 at {worth}"),
            _ => "none asked".into(),
        };
        println!(
            "{},{},{},{},{},{},{plan},{days},{planned},{certificate},{},{},{}",
            note.day,
            note.observations.join(" "),
            numbers(Some(note.stocks)),
            numbers(note.expected),
            numbers(Some(note.drift)),
            note.contradicted.map_or(String::new(), |tank| tank.to_string()),
            note.made_today,
            note.withdrawn,
            note.notices,
        );
    }
    println!("# file moves.csv");
    println!("day,seat,index,move,verdict,reason");
    for sent in &manager.sent {
        let (verdict, reason) = verdict(sent);
        println!("{},{},{},{},{verdict},\"{reason}\"", sent.day, sent.seat.as_str(), sent.index, sent.what);
    }
    Ok(())
}
