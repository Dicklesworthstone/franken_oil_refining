//! What a barrel of Merey is worth to the refinery beside one of Leona, at real prices (`crates/forl-archetype/src/worth.rs`, RC-61), and which setting
//! of the crude tower earns the most at them (RC-66).
//!
//! The market's own gap between two classes of crude was foretold with these numbers and missed: `evidence/RC-61/NOTES.md`. The last test here holds that miss.
//!
//! numbers: published (tests/fixtures/eia_refiner_prices)

use forl_archetype::Crew;
use forl_archetype::choice::{Built, MENU, rows};
use forl_archetype::worth::{Beside, LEONA, MEREY, Month, SOLD, Settings, YEARS, Yields, months};
use threads::Threads;

#[path = "../../forl-cli/src/refinery/threads.rs"]
mod threads;

/// The forecast as it was stamped, `year month crude discount`.
const STAMPED: &str = include_str!("../../../evidence/RC-61/forecast.tsv");

/// The refinery beside itself with 200 and with 100 thousandths of Merey. The three hours run at once.
fn besides() -> [Beside; 2] {
    let built = Built::for_leona().unwrap();
    let ran = Threads.each(&[0, 200, 100], |&merey| {
        let (basis, site) = built.takes(merey).unwrap();
        Yields::of(&rows(&basis, &site, MENU[0]).unwrap())
    });
    [(1, 0.2), (2, 0.1)].map(|(mixture, share)| Beside {
        usual: ran[0],
        mixed: ran[mixture],
        share,
    })
}

/// January 1983 by hand: a gallon of propane at 47.0 cents, gasoline at 88.5, jet fuel at 91.8, No. 2 fuel oil at 85.7 and residual fuel oil at 57.0, times 42.
#[test]
fn a_month_has_the_survey_s_prices_and_a_month_without_one_is_left_out() {
    let all = months(YEARS[0], YEARS[1]);
    assert_eq!(all.len(), 466);
    let first = all[0];
    assert_eq!((first.year, first.month), (1983, 1));
    assert_eq!((first.crude, first.heavier), (26.22, 23.20));
    let dollars = [19.74, 37.17, 38.556, 35.994, 37.17, 23.94];
    for (sold, dollars) in first.sold.iter().zip(dollars) {
        assert!((sold - dollars).abs() < 1e-9, "{sold} and {dollars}");
    }
    let last = all[465];
    assert_eq!((last.year, last.month), (2022, 3));
    assert_eq!((last.crude, last.heavier), (97.95, 99.40));
    assert_eq!(months(1900, 1983), months(1983, 1983));
    assert!(months(2023, 2030).is_empty());
}

/// Half of the mixture is the second crude. A ton of it makes one barrel of diesel more and one of heavy oil less than a ton of the first.
#[test]
fn a_barrel_may_cost_what_its_products_bring_more() {
    let place = |name| SOLD.iter().position(|sold| sold.name == name).unwrap();
    let mut usual = Yields([1.0; SOLD.len()]);
    let beside = |mixed| Beside {
        usual,
        mixed,
        share: 0.5,
    };
    let mut mixed = usual;
    mixed.0[place("diesel")] += 0.5;
    mixed.0[place("heavy oil")] -= 0.5;
    let mut month = Month {
        year: 2000,
        month: 1,
        crude: 30.0,
        heavier: 0.0,
        sold: [40.0; SOLD.len()],
    };
    // Every product costs the same, so a ton of either is worth the same.
    let same = 30.0 * MEREY / LEONA;
    assert!((beside(mixed).may_cost(&month).0 - same).abs() < 1e-9);
    // Ten dollars more for the diesel. A barrel of Merey weighs 0.968 · 999.04 · 0.158987294928 = 153.751 kg.
    month.sold[place("diesel")] = 50.0;
    let more = beside(mixed).may_cost(&month).0 - same;
    assert!((more - 10.0 * 0.153_751).abs() < 1e-5, "{more}");
    // A crude like the first is worth the first, whatever things cost.
    usual.0[place("LPG")] = 3.0;
    let own = Beside {
        usual,
        mixed: usual,
        share: 0.2,
    };
    assert!((own.may_cost(&month).0 - same).abs() < 1e-9);
}

/// The second setting makes 0.2 barrels of diesel more and 0.1 of heavy oil less from a ton. At 50 and 20 dollars that brings 8 dollars, at 10 and 60 it
/// loses 4. A barrel of Leona weighs 0.910 · 999.04 · 0.158987294928 = 144.5395 kg, so it is 1.156316 dollars more and 0.578158 less.
#[test]
fn the_setting_that_earns_the_most_is_found_by_hand() {
    let place = |name| SOLD.iter().position(|sold| sold.name == name).unwrap();
    let (diesel, heavy) = (place("diesel"), place("heavy oil"));
    let mut other = Yields([1.0; SOLD.len()]);
    other.0[diesel] += 0.2;
    other.0[heavy] -= 0.1;
    let at = |share| Settings {
        yields: vec![Yields([1.0; SOLD.len()]), other],
        share,
    };
    let month = |of_diesel, of_heavy| {
        let mut sold = [40.0; SOLD.len()];
        (sold[diesel], sold[heavy]) = (of_diesel, of_heavy);
        Month {
            year: 2000,
            month: 1,
            crude: 30.0,
            heavier: 30.0,
            sold,
        }
    };
    let near = |found: f64, hand: f64| assert!((found - hand).abs() < 1e-6, "{found} and {hand}");
    let both = at(0.0).over(&[month(50.0, 20.0), month(10.0, 60.0)]);
    assert_eq!((both.months, both.best()), (2, 1));
    assert_eq!((both.more[0], &both.won), (0.0, &vec![1, 1]));
    near(both.more[1], (1.156_316 - 0.578_158) / 2.0);
    near(both.knowing, 1.156_316 / 2.0);
    // The second month alone is the usual setting's.
    let second = at(0.0).over(&[month(10.0, 60.0)]);
    assert_eq!((second.best(), second.knowing), (0, 0.0));
    near(second.more[1], -0.578_158);
    // Where every barrel costs the same, a tenth of a barrel more is worth a tenth of the price.
    let same = at(0.0).over(&[month(40.0, 40.0)]);
    near(same.more[1], 0.1 * 40.0 * 0.144_539_5);
    // Half of the weight is Merey, 153.751 kg a barrel: a barrel of both weighs 149.003 kg.
    let mixed = at(0.5).over(&[month(50.0, 20.0)]);
    near(mixed.more[1] / 8.0, 0.149_003_5);
    // Nothing better than the usual setting: it stays.
    let alone = Settings {
        yields: vec![other, other],
        share: 0.0,
    };
    assert_eq!(alone.over(&[month(50.0, 20.0)]).won, [1, 0]);
    assert_eq!(alone.over(&[]).best(), 0);
}

/// The eight settings on Leona in every month of ten years, once by the library and once from the rows and the survey's file alone.
#[test]
fn a_second_calculation_finds_the_same_winner_in_every_month() {
    const PRICES: &str = include_str!("../../../tests/fixtures/eia_refiner_prices/prices.tsv");
    // Stream, series and grams in a barrel, written down again from the survey's classes and table MM-1.
    let sold = [
        ("LPG", "propane", 80_600.0),
        ("cracked_LPG", "propane", 80_600.0),
        ("light_naphtha", "gasoline", 116_800.0),
        ("cracked_gasoline", "gasoline", 116_800.0),
        ("light_reformate", "gasoline", 116_800.0),
        ("heavy_reformate", "gasoline", 116_800.0),
        ("kerosene", "jet", 129_400.0),
        ("diesel", "fuel-oil-no-2", 134_200.0),
        ("coker_naphtha", "gasoline", 115_800.0),
        ("coker_gas_oil", "residual-over-1-sulfur", 152_800.0),
        ("cycle_oils", "residual-over-1-sulfur", 152_800.0),
    ];
    let built = Built::for_leona().unwrap();
    let (basis, site) = built.takes(0).unwrap();
    let hours = Threads.each(&MENU, |&setting| rows(&basis, &site, setting).unwrap());
    let settings = Settings {
        yields: hours.iter().map(|rows| Yields::of(rows)).collect(),
        share: 0.0,
    };
    let gallon = |series: &str, year: u16, month: u8| -> f64 {
        let start = format!("{series}\t{year}\t");
        let line = PRICES.lines().find(|line| line.starts_with(&start));
        let cell = line.unwrap().split('\t').nth(usize::from(month) + 1);
        cell.unwrap().parse().unwrap()
    };
    let (mut won, mut apart) = ([0; MENU.len()], 0.0_f64);
    let all = months(2012, 2021);
    for month in &all {
        // Tons an hour times barrels a ton times dollars, over the hour's crude: 637.5 t in barrels of 144.5395 kg.
        let brings = hours.iter().map(|rows| {
            let of = |(name, series, grams): &(&str, &str, f64)| {
                let name = format!("product.{name}");
                let tons = rows.iter().find(|row| row.0 == name).unwrap().1;
                tons * 1e6 / grams * 42.0 * gallon(series, month.year, month.month)
            };
            let dollars: f64 = sold.iter().map(of).sum();
            dollars / (637.5 / (0.910 * 999.04 * 0.158_987_294_928 / 1e3))
        });
        let brings: Vec<f64> = brings.collect();
        let found = settings.over(std::slice::from_ref(month));
        let mut best = 0;
        for (place, brought) in brings.iter().enumerate() {
            apart = apart.max((found.more[place] - (brought - brings[0])).abs());
            if *brought > brings[best] {
                best = place;
            }
        }
        assert_eq!(found.best(), best, "{}-{}", month.year, month.month);
        won[best] += 1;
    }
    let ten = settings.over(&all);
    println!(
        "told won {won:?} of {} months, apart at most {apart:.1e}",
        all.len()
    );
    println!("told more {:?}, knowing {}", ten.more, ten.knowing);
    assert_eq!(ten.won, won);
    assert!(apart < 1e-9, "{apart}");
    assert!(ten.more.iter().all(|more| *more <= ten.knowing));
}

/// The forecast came from plain Python. FORL has to say the same, whatever share of Merey it takes, and the miss stays what it was.
#[test]
fn the_stamped_forecast_comes_out_again_and_the_market_does_not_follow_it() {
    let beside = besides();
    let all = months(YEARS[0], YEARS[1]);
    let discount = |of: &Beside, month: &Month| month.crude - of.may_cost(month).0;
    let mut lines = STAMPED.lines().skip(1);
    let mut apart = [0.0_f64; 2];
    let (mut said, mut paid) = (0.0, 0.0);
    for month in &all {
        let line = lines.next().unwrap().split('\t').collect::<Vec<_>>();
        assert_eq!(line[0], month.year.to_string());
        assert_eq!(line[1], month.month.to_string());
        let stamped: f64 = line[3].parse().unwrap();
        for (apart, beside) in apart.iter_mut().zip(&beside) {
            *apart = apart.max((discount(beside, month) - stamped).abs());
        }
        said += stamped / all.len() as f64;
        paid += (month.crude - month.heavier) / all.len() as f64;
    }
    assert_eq!(lines.next(), None);
    println!(
        "told apart at most {apart:?} dollars, FORL says {said:.3} and the market paid {paid:.3}"
    );
    assert!(apart[0] < 2e-3 && apart[1] < 5e-2, "{apart:?}");
    assert!((said - 2.521).abs() < 1e-3, "{said}");
    assert!((paid + 0.376).abs() < 1e-3, "{paid}");
}
