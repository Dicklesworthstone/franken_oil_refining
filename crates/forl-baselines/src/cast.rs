//! Players without a memory: four rules, and one that draws lots.
//!
//! Three are casts of the plan's §36.3. [`Rule::Idle`] is BL-NULL, the floor: it holds what runs and trades nothing. [`Rule::Usual`] stands for BL-SQ, a
//! refinery that runs as usual and sells what it makes. [`Random`] is BL-RAND. "Any move at random" means nothing where moves are tons and flows, so it
//! draws from a [`Measure`]: a finite list that whoever compares with it has written down first.

use crate::terms::{FG_IN_A_KG, Morning, Move, Setting, Site};
use forl_plan::{Digest32, Encoder};

/// A rule that looks only at this morning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Changes nothing and sells nothing. The tanks fill and the plant stands.
    Idle,
    /// The usual setting, and every morning it sells what the jetty takes.
    Usual,
    /// Each morning the setting whose hour is worth most at the morning's prices. It sells like the usual one.
    Follows,
    /// The same settings. It keeps what is cheaper than in a middling month, as long as the tank has room for two more days.
    Waits,
}

impl Rule {
    /// The morning's moves.
    pub fn acts<P: Site<N>, const N: usize>(
        self,
        site: &P,
        menu: &[P::Setting],
        seen: &Morning<P::Setting, N>,
    ) -> Vec<Move<P::Setting>> {
        if self == Self::Idle {
            return Vec::new();
        }
        let terms = site.terms();
        // What the usual hour makes, for the one rule that asks how much room is left.
        let usual = match self {
            Self::Waits => site.makes(P::Setting::USUAL).ok(),
            _ => None,
        };
        let mut moves = Vec::new();
        if self != Self::Usual {
            moves.extend(dearest(site, menu, &seen.prices).map(Move::Run));
        }
        moves.extend(sells_all(site, seen).into_iter().filter(|sale| {
            let (Move::Sell { stock, .. }, Some(usual)) = (sale, &usual) else {
                return true;
            };
            let stock = usize::from(*stock);
            let hour_kg = usual.fg[stock] as i128 / FG_IN_A_KG;
            let free = hour_kg * i128::from(terms.room_hours[stock]) - seen.tanks[stock];
            let cheap = seen.prices[stock] < terms.usual_cents[stock];
            !(cheap && free > 48 * hour_kg)
        }));
        moves
    }
}

/// Everything that the tanks hold, up to what the jetty loads in a day.
pub fn sells_all<P: Site<N>, const N: usize>(
    site: &P,
    seen: &Morning<P::Setting, N>,
) -> Vec<Move<P::Setting>> {
    let sale = |stock: usize| Move::Sell {
        stock: stock as u8,
        tons: loads(site, seen, stock, 10),
    };
    (1..N).map(sale).collect()
}

/// So many tenths of what the jetty loads in a day, in tons, or a ton more than the tank holds if that is less.
fn loads<P: Site<N>, const N: usize>(
    site: &P,
    seen: &Morning<P::Setting, N>,
    stock: usize,
    tenths: u8,
) -> u32 {
    let jetty = site.terms().jetty_fg[stock] as i128 / FG_IN_A_KG / 1000;
    let most = jetty * i128::from(tenths) / 10;
    (seen.tanks[stock] / 1000 + 1).min(most) as u32
}

/// What an hour under a setting is worth at these prices, in cents. The feed is the same in all.
pub fn worth<P: Site<N>, const N: usize>(
    site: &P,
    setting: P::Setting,
    prices: &[i128; N],
) -> Option<i128> {
    let hour = site.makes(setting).ok()?;
    let made = (1..N).map(|stock| hour.fg[stock] as i128 * prices[stock]);
    Some(made.sum::<i128>() / FG_IN_A_KG / 1000)
}

/// Of two settings that are worth the same, the first.
fn dearest<P: Site<N>, const N: usize>(
    site: &P,
    menu: &[P::Setting],
    prices: &[i128; N],
) -> Option<P::Setting> {
    let last = menu.iter().rev();
    last.max_by_key(|setting| worth(site, **setting, prices))
        .copied()
}

/// The moves that lots are drawn from. A morning's lot is one of these settings, and for each product one of these parts of what the jetty loads. All
/// combinations are equally likely.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measure<S> {
    pub settings: Vec<S>,
    pub tenths: Vec<u8>,
}

/// BL-RAND. The same seed draws the same lots, whatever the month does.
pub struct Random<'a, P: Site<N>, const N: usize> {
    site: &'a P,
    measure: &'a Measure<P::Setting>,
    seed: u64,
}

impl<'a, P: Site<N>, const N: usize> Random<'a, P, N> {
    /// # Errors
    /// Without a finite list of moves that the plant can do there is nothing to draw from.
    pub fn new(site: &'a P, measure: &'a Measure<P::Setting>, seed: u64) -> Result<Self, String> {
        if measure.settings.is_empty() || measure.tenths.is_empty() {
            return Err(
                "nothing to draw from: a list of settings and one of tenths, please".into(),
            );
        }
        if let Some(tenths) = measure.tenths.iter().find(|tenths| **tenths > 10) {
            return Err(format!("{tenths} tenths are more than the jetty loads"));
        }
        for setting in &measure.settings {
            site.makes(*setting)
                .map_err(|why| format!("{setting} cannot be drawn: {why}"))?;
        }
        Ok(Self {
            site,
            measure,
            seed,
        })
    }

    /// The morning's moves.
    pub fn acts(&self, seen: &Morning<P::Setting, N>) -> Vec<Move<P::Setting>> {
        let day = seen.day as u64;
        let setting = self.lot(day, 0, self.measure.settings.len());
        let mut moves = vec![Move::Run(self.measure.settings[setting])];
        for stock in 1..N {
            let tenths =
                self.measure.tenths[self.lot(day, stock as u64, self.measure.tenths.len())];
            let tons = loads(self.site, seen, stock, tenths);
            if tons > 0 {
                moves.push(Move::Sell {
                    stock: stock as u8,
                    tons,
                });
            }
        }
        moves
    }

    /// One of so many, each as likely as the others. A number from the uneven rest at the top of the range is drawn again.
    fn lot(&self, day: u64, place: u64, of: usize) -> usize {
        let of = of as u64;
        let even = u64::MAX - u64::MAX % of;
        (0_u64..)
            .find_map(|again| {
                let mut words = Encoder::new();
                for word in [self.seed, day, place, again] {
                    words.field(&word.to_le_bytes());
                }
                let drawn = Digest32::of("forl.baselines.lot.v1", &words.into_bytes());
                let (first, _) = drawn.as_bytes().split_first_chunk::<8>()?;
                let number = u64::from_le_bytes(*first);
                (number < even).then_some((number % of) as usize)
            })
            .unwrap_or(0)
    }
}
