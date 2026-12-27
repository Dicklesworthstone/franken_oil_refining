//! What of a month's money was luck (RC-41, a first part of NS-05; formulas 37.4a and 37.4b of the plan).
//!
//! A product that stands in a tank overnight is worth more or less in the morning. Whoever makes the prices knows what it expected of that morning
//! (`Outside::foreseen`), so the change has two parts: what it expected, and the rest, which nobody could know. Whoever does not know the prices ahead
//! wins as much as it loses by the rest, whatever it keeps and for whatever reason. A player for whom that is not so has seen a price too early.

use super::managers::Played;
use super::outside::quoted;
use super::plant::{CRUDE, FG_PER_TON, Outside, STEPS, STOCKS};

/// Of so many players who know nothing ahead one at most is called a knower.
const RARE: f64 = 1000.0;
/// Dollars a month. The bar is lowest for a player whose luck spreads by about four times as much. Another number would move the bar and leave it true, as
/// long as it is fixed before the play.
const KNOWN: f64 = 150_000.0;

/// What the tanks brought from morning to morning, cents. Crude is no part of it, because nobody sells any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kept {
    /// What it was expected to bring. After the last sales every product counts at its usual price, and that was known.
    pub held: i128,
    /// And what came beyond that, for better or worse.
    pub luck: i128,
}

/// `stood` has what each tank held on every morning before anything was sold, and last what the month left in it, fg.
pub fn kept(stood: &[[u128; STOCKS.len()]], outside: &Outside) -> Kept {
    let (prices, foreseen) = (&outside.prices, &outside.foreseen);
    let days = prices.len() - 1;
    let (mut held, mut luck) = (0, 0);
    for (stock, sort) in STOCKS.iter().enumerate().filter(|(at, _)| *at != CRUDE) {
        for day in 1..days {
            let mass = stood[day][stock] as i128;
            held += mass * i128::from(foreseen[day][stock] - prices[day - 1][stock]);
            luck += mass * i128::from(prices[day][stock] - foreseen[day][stock]);
        }
        let left = stood[days][stock] as i128;
        held += left * i128::from(sort.dollars * 100 - prices[days - 1][stock]);
    }
    Kept {
        held: held / FG_PER_TON,
        luck: luck / FG_PER_TON,
    }
}

/// The luck of a player beside somebody who knows nothing ahead, over as many months as were added.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Luck {
    pub months: f64,
    /// Dollars.
    pub more: f64,
    /// Its variance if the player knows nothing ahead: the dice of the prices are known, so it does not have to be guessed from a few months.
    pub variance: f64,
}

impl Luck {
    pub fn add(&mut self, player: &Played, beside: &Played, outside: &Outside) {
        let luck = |played: &Played| kept(&played.stood, outside).luck;
        self.months += 1.0;
        self.more += (luck(player) - luck(beside)) as f64 / 100.0;
        // An even throw from -n to n has the variance n(n + 1)/3. One step of a price is a thousandth of the usual one.
        let [all, own] = STEPS.map(|n| (n * (n + 1)) as f64 / 3.0);
        for day in 1..outside.prices.len() - 1 {
            let mut sum = 0.0;
            for (stock, sort) in STOCKS.iter().enumerate().filter(|(at, _)| *at != CRUDE) {
                let more = player.stood[day][stock] as f64 - beside.stood[day][stock] as f64;
                let step = more / FG_PER_TON as f64 * sort.dollars as f64 / 1000.0;
                self.variance += own * step * step;
                sum += step;
            }
            self.variance += all * sum * sum;
        }
    }

    /// The most that chance gives a player in 999 of 1,000 such sets, dollars, also one that watches its luck and stops when it stands highest.
    ///
    /// A throw U that is even from -n to n has E exp(aU) <= exp(a²v/2), v being its variance. So with the luck S and its variance V so far, exp(aS - a²V/2)
    /// does not grow on the mean, whatever the tanks hold and why. No more does its mixture over a normal a of variance 1/R, which is
    /// sqrt(R/(R+V)) exp(S²/(2(R+V))). So its chance of ever passing 1,000 is one in 1,000 at most (Ville's inequality).
    pub fn by_chance(&self) -> f64 {
        let known = KNOWN * KNOWN * self.months;
        let rare = 2.0 * RARE.ln() + (1.0 + self.variance / known).ln();
        ((self.variance + known) * rare).sqrt()
    }

    pub fn says(&self) -> &'static str {
        if self.more > self.by_chance() {
            "knew prices ahead"
        } else {
            "may be chance"
        }
    }

    /// One line, by month.
    pub fn told(&self, name: &str) -> String {
        format!(
            "{{\"luck\":{},\"more_luck_usd\":{:.0},\"by_chance_usd\":{:.0},\"says\":\"{}\"}}",
            quoted(name),
            self.more / self.months,
            self.by_chance() / self.months,
            self.says()
        )
    }
}
