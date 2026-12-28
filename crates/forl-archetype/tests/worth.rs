//! What a barrel of Merey is worth to the refinery beside one of Leona, at real prices (`crates/forl-archetype/src/worth.rs`, RC-61).
//!
//! The market's own gap between two classes of crude was foretold with these numbers and missed: `evidence/RC-61/NOTES.md`. The last test here holds that miss.
//!
//! numbers: published (tests/fixtures/eia_refiner_prices)

use forl_archetype::Crew;
use forl_archetype::choice::{Built, MENU, rows};
use forl_archetype::worth::{Beside, LEONA, MEREY, Month, SOLD, YEARS, Yields, months};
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
