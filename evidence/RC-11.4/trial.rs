//! What the planner of RC-11.4 earns if one part of what it learned is taken away. All of them hear the prices and barges ahead and count on late
//! ships. To run it, put it beside provisional_card.rs as an example and give it: FIRST-MONTH MONTHS WORKERS 1.
#[allow(dead_code)]
#[path = "provisional_card.rs"]
mod page;

use forl_plan::Q;
use page::casts::money::desk::season::Materials;
use page::casts::money::desk::{Book, Manager, exact};
use page::casts::{Cast, Kind, Luck, blind_book, each, outside_of, play, play_by};
use page::ceiling::{ceiling_of, cents};

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).map(|text| text.parse().unwrap()).collect();
    let (from, count, workers, kind) = (args[0], args[1], args[2] as usize, if args[3] == 1 { Kind::Weekly } else { Kind::Plain });
    let m = Materials::new();
    type Change = (&'static str, fn(&mut Book));
    let changes: Vec<Change> = vec![
        ("as it plays", |_| {}),
        ("RC-11.3's settings", |book| *book = blind_book()),
        ("no reward for haste", |book| book.haste = 0),
        ("whole days, no noon sale", |book| book.steps = 1),
        ("counts on the largest ship", |book| book.cargoes = blind_book().cargoes),
        ("leaves 90 g of room", |book| book.spare = blind_book().spare),
        ("a barge takes 1.5 kg", |book| book.most_lifted = blind_book().most_lifted),
        ("plans five days ahead", |book| book.look = blind_book().look),
    ];
    let seeds: Vec<_> = (from..from + count).collect();
    let rows = each(&seeds, workers, |&seed| {
        let month = outside_of(kind, &Luck::Addressed(seed), 30);
        let of = |cast| cents(play(&m, seed, cast, &month, 30).unwrap().earned);
        let mut row = vec![of(Cast::Idle), of(Cast::Rule), cents(ceiling_of(&m, seed, &month, 30).unwrap_or(Q::ZERO))];
        for (_, change) in &changes {
            let mut book = blind_book().told_ahead();
            change(&mut book);
            let mut manager = Manager::new(&book, exact());
            let (played, _) = play_by(&m, seed, "tries", &month, 30, &mut |ports| manager.turn(ports)).unwrap();
            let without = manager.midnights.iter().filter(|night| night.rejected.is_some()).count();
            row.push(cents(played.earned));
            row.push(without as f64);
        }
        row
    });
    let mean = |k: usize| rows.iter().map(|row| row[k]).sum::<f64>() / rows.len() as f64;
    let share = |k: usize| 100.0 * (mean(k) - mean(0)) / (mean(2) - mean(0));
    println!("{count} months from {from}: idle {:.2}, rule {:.2} ({:.1}%), ceiling {:.2}", mean(0), mean(1), share(1), mean(2));
    for (k, (name, _)) in changes.iter().enumerate() {
        let (at, apart) = (3 + 2 * k, |row: &Vec<f64>| row[3 + 2 * k] - row[1]);
        let centre = rows.iter().map(apart).sum::<f64>() / rows.len() as f64;
        let spread = (rows.iter().map(|row| (apart(row) - centre).powi(2)).sum::<f64>() / (rows.len() as f64 - 1.0) / rows.len() as f64).sqrt();
        println!("{name:<28}{:>9.2} ({:.1}%)  less rule {centre:+.2} ± {spread:.2}, mornings without a new plan {:.2}", mean(at), share(at), mean(at + 1));
    }
}
