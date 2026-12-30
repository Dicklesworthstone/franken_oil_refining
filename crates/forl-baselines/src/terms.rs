//! What a player may know of a plant: its terms, what an hour makes, and what the gauges say in the morning.
//!
//! A plant has `N` stocks. Stock 0 is the feed that ships bring, and the others are products that leave over a jetty. Masses are femtograms where
//! they are measured and kilograms where they are planned. Money is cents for a ton.

use std::fmt::{Debug, Display};

/// The place of the feed among the stocks.
pub const FEED: usize = 0;
pub const FG_IN_A_KG: i128 = 1_000_000_000_000_000_000;

/// A way to run the plant. The order breaks ties.
pub trait Setting: Copy + Ord + Debug + Display {
    /// How it runs if nobody says anything.
    const USUAL: Self;
    /// The same flows with the treater's inlet so many kelvins over the usual one.
    #[must_use]
    fn heated(self, kelvins: i8) -> Self;
    /// Those kelvins.
    fn inlet(self) -> i8;
}

/// Ships that bring feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ships {
    /// What one brings, in hours of the usual feed.
    pub hours: u32,
    /// The day of the first one, and the days from one to the next.
    pub first: usize,
    pub every: usize,
    /// How late one may be, hours.
    pub late_hours: u32,
}

/// The treater, whose catalyst nobody tells the player about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Treater {
    /// What the product may hold of the unwanted element, and how little of it means that the inlet is hotter than it need be. Whole ppm.
    pub allowed_ppm: i128,
    pub much_less_ppm: i128,
    /// How far from the usual inlet anybody may go, K.
    pub most_kelvins: i8,
    /// Another inlet at which the book has the plant too, K over the usual one. It tells how much each kelvin does.
    pub also_known_at: i8,
}

/// The rules and sizes of a plant that every player is told.
#[derive(Clone, Debug)]
pub struct Terms<const N: usize> {
    pub names: [&'static str; N],
    /// What a ton costs in a middling month.
    pub usual_cents: [i128; N],
    /// The feed of an hour, whatever the setting.
    pub feed_fg: u128,
    /// What the jetty loads of each product in a day.
    pub jetty_fg: [u128; N],
    /// What each tank holds at most, and the same in hours of what the usual setting makes of it.
    pub room_fg: [u128; N],
    pub room_hours: [u32; N],
    /// What stands in each tank when a month begins.
    pub opening_fg: [u128; N],
    pub ships: Ships,
    pub treater: Treater,
    /// How much of a price's distance from the usual one is left a day later, in thousandths, as earlier months taught.
    pub left: i128,
}

/// What an hour under a setting makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Makes<const N: usize> {
    /// Of each product. The feed's place holds nothing.
    pub fg: [u128; N],
    /// What the treated product holds of the unwanted element.
    pub ppm: f64,
}

/// A plant as its players know it.
pub trait Site<const N: usize> {
    type Setting: Setting;
    fn terms(&self) -> &Terms<N>;
    /// What an hour makes, or in words why the plant does not run like that.
    ///
    /// # Errors
    /// The plant's own refusal.
    fn makes(&self, setting: Self::Setting) -> Result<Makes<N>, String>;
    /// What the catalyst loses in an hour at this inlet, cents beyond an hour at the usual one.
    fn wear_cents(&self, inlet: i8) -> i64;
}

/// What the player reads in the morning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Morning<S, const N: usize> {
    pub day: usize,
    /// Kilograms.
    pub tanks: [i128; N],
    /// Cents for a ton.
    pub prices: [i128; N],
    /// Hours that the plant ran since the morning before.
    pub ran: i128,
    /// How it is set.
    pub set: S,
    /// What the lab found in the treated product that was made since the morning before, whole ppm.
    pub sulfur: Option<i128>,
    /// What of yesterday's moves was refused, in words.
    pub refused: Vec<String>,
}

/// What a player may ask for in the morning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move<S> {
    Run(S),
    /// So many tons, or what the tank holds if that is less.
    Sell {
        stock: u8,
        tons: u32,
    },
}

/// The days to come, for a player that cheats and for the ceiling: each morning's prices, cents for a ton, and the day on which each ship lands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Future<const N: usize> {
    pub prices: Vec<[i64; N]>,
    pub lands: Vec<usize>,
}

impl<const N: usize> Future<N> {
    /// Prices at which the month's last stocks count: those of the last morning.
    #[must_use]
    pub fn closing(&self) -> Option<[i128; N]> {
        self.prices.last().map(|day| day.map(i128::from))
    }
}

/// So many hours of a day under one setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ran<S> {
    pub day: usize,
    pub setting: S,
    /// Hours that it ran, of the hours that it could have.
    pub hours: u32,
    pub of: u32,
}

/// What a month's books say, whoever played it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Books<S, const N: usize> {
    /// Cents.
    pub earned: i128,
    pub opened_fg: [u128; N],
    pub ran: Vec<Ran<S>>,
    /// Day, product and mass of every load.
    pub sold: Vec<(usize, usize, u128)>,
    /// Day of every ship, and the hours of feed that it could land.
    pub landed: Vec<(usize, u32)>,
}

pub(crate) fn up_to_a_kg(fg: u128) -> i128 {
    i128::try_from(fg.div_ceil(FG_IN_A_KG as u128)).expect("tanks are not that large")
}
