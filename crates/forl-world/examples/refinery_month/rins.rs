//! What the renewable fuel law costs a month (RC-46, a first use of BD-139's `forl-rulebook`): the RINs that its gasoline owes if it is sold in the
//! United States, and how much more a buyer there has to pay than one abroad.
//!
//! The percentages are the law's. The prices of the RINs are made up, like all prices of the month, and the month has no date, so whoever asks names the year.

use super::hours::Works;
use super::managers::Played;
use super::outside::quoted;
use super::plant::{FG_PER_TON, STOCKS, makes_fg};
use forl_rulebook::Edition;
use forl_rulebook::rfs::{
    BARREL, CATEGORIES, Cheapest, MOTOR_DIESEL_SULFUR_PPM, PARTS, Prices, Standards, cheapest,
    obligation, standards,
};
use forl_types::UtcInstant;

/// Femtograms in a barrel: 0.1181 t of conventional regular summer gasoline and 0.1342 t of No. 2 distillate, from table MM-1 to 40 CFR part 98, subpart MM.
const BARREL_FG: [u128; 2] = [118_100_000_000_000_000_000, 134_200_000_000_000_000_000];

/// The plan's made-up card of section 30.4: $3.00, $1.95, $1.95 and $1.79.
pub const CARD: Prices = Prices {
    d3: 30_000,
    d4: 19_500,
    d5: 19_500,
    d6: 17_900,
    d7: None,
};

const SULFUR: usize = 16;

/// What was made for a while.
#[derive(Clone, Copy)]
pub struct Made {
    pub gasoline_fg: u128,
    pub gasoline_sulfur_nmol: i128,
    pub diesel_fg: u128,
    pub diesel_sulfur_ppm: f64,
}

/// What a month owes.
pub struct Owed {
    /// Gasoline, and diesel that is clean enough for engines, fg.
    pub made_fg: [u128; 2],
    /// Sulfur in the gasoline, ppm by weight.
    pub gasoline_sulfur_ppm: f64,
    /// Both fuels in whole gallons, together.
    pub gallons: u64,
    pub cheapest: Cheapest,
}

/// Which of the fuels owe, fg. Diesel that is too sour for engines goes abroad or is designated as heating oil. That is this month's assumption, and either of them owes
/// nothing.
pub fn owing<'a>(made: impl IntoIterator<Item = &'a Made>) -> [u128; 2] {
    made.into_iter().fold([0; 2], |[gasoline, diesel], one| {
        let motor = one.diesel_sulfur_ppm <= MOTOR_DIESEL_SULFUR_PPM;
        [
            gasoline + one.gasoline_fg,
            diesel + if motor { one.diesel_fg } else { 0 },
        ]
    })
}

pub fn gallons(made_fg: [u128; 2]) -> u64 {
    let each = made_fg.into_iter().zip(BARREL_FG);
    let each = each.map(|(fg, barrel)| fg * BARREL as u128 / barrel);
    each.sum::<u128>() as u64
}

/// The standards for the gallons of a year, by all that the rulebook knows of them.
pub fn law(year: u64) -> Result<Edition<u16, Standards>, String> {
    let short = u16::try_from(year).map_err(|error| format!("{year}: {error}"))?;
    let last = UtcInstant(i64::MAX);
    let book = standards();
    let edition = book.at(&short, last, last).map_err(|why| why.to_string())?;
    Ok(edition.clone())
}

/// What a played month owes under a year's law.
pub fn month(
    works: &Works,
    played: &Played,
    law: &Edition<u16, Standards>,
) -> Result<Owed, String> {
    let stock = |name| STOCKS.iter().position(|stock| stock.name == name);
    let gasoline = stock("gasoline").ok_or("no tank for gasoline")?;
    let diesel = stock("diesel").ok_or("no tank for diesel")?;
    let made = played.ran.iter().map(|ran| {
        let hour = works.at(ran.setting).map_err(|why| why.to_string())?;
        let made = |stock| makes_fg(works, &hour, stock) * u128::from(ran.hours);
        let runs_in = hour.leaves.iter();
        let runs_in = runs_in.filter(|(name, _)| STOCKS[gasoline].from.contains(name));
        let sulfur = runs_in.map(|(name, stream)| {
            let elements = stream.inventory.elements(works.layout());
            let elements = elements.map_err(|why| format!("{name}: {why:?}"))?;
            Ok(elements.atoms_nmol[SULFUR])
        });
        Ok(Made {
            gasoline_fg: made(gasoline),
            gasoline_sulfur_nmol: sulfur.sum::<Result<i128, String>>()? * i128::from(ran.hours),
            diesel_fg: made(diesel),
            diesel_sulfur_ppm: hour.sulfur_ppm,
        })
    });
    let made = made.collect::<Result<Vec<_>, String>>()?;
    let made_fg = owing(&made);
    let sulfur: i128 = made.iter().map(|one| one.gasoline_sulfur_nmol).sum();
    // 32.06 g in a mole. A month in which nothing ran has no gasoline, and no sulfur in it.
    let gasoline_sulfur_ppm = match made_fg[0] {
        0 => 0.0,
        fg => sulfur as f64 * 32.06e12 / fg as f64,
    };
    Ok(Owed {
        made_fg,
        gasoline_sulfur_ppm,
        gallons: gallons(made_fg),
        cheapest: cheapest(law.value, CARD).map_err(|why| why.to_string())?,
    })
}

/// How many dollars more a ton of gasoline has to bring where it owes than where it does not.
pub fn usd_a_ton(cheapest: &Cheapest) -> f64 {
    let barrels = FG_PER_TON as f64 / BARREL_FG[0] as f64;
    cheapest.micro_usd_a_barrel() as f64 / 1e6 * barrels
}

pub fn told(month: u64, manager: &str, law: &Edition<u16, Standards>, owed: &Owed) -> String {
    let tons = owed.made_fg.map(|fg| fg as f64 / FG_PER_TON as f64);
    let parts = obligation(law.value, owed.gallons, [0; 4]);
    let rins = CATEGORIES
        .iter()
        .zip(parts)
        .map(|(name, parts)| format!("{}:{:.1}", quoted(name), parts as f64 / PARTS as f64));
    let bought = owed.cheapest.buys.iter().map(|(code, rins)| {
        let rins = f64::from(*rins) * owed.gallons as f64 / PARTS as f64;
        format!("[\"{code:?}\",{rins:.1}]")
    });
    let cents = owed.cheapest.cents(owed.gallons);
    format!(
        "{{\"month\":{month},\"rins\":{},\"year\":{},\"rule\":{},\"gasoline_t\":{:.1},\"gasoline_sulfur_ppm\":{:.0},\"motor_diesel_t\":{:.1},\"gallons\":{},\
         \"owes\":{{{}}},\"buys\":[{}],\"cost_usd\":{}.{:02},\"usd_a_barrel\":{:.6},\"home_must_pay_more_usd_a_ton\":{:.2}}}",
        quoted(manager),
        law.param,
        quoted(law.source),
        tons[0],
        owed.gasoline_sulfur_ppm,
        tons[1],
        owed.gallons,
        rins.collect::<Vec<_>>().join(","),
        bought.collect::<Vec<_>>().join(","),
        cents / 100,
        cents % 100,
        owed.cheapest.micro_usd_a_barrel() as f64 / 1e6,
        usd_a_ton(&owed.cheapest)
    )
}
