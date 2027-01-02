//! The refinery on another crude than the one it was built for: mixtures of Leona and Merey (RC-33.84).
//!
//! Two mixtures stand beside `scripts/plant/crude_choice_reference.py`, which shares no code with FORL and searches the reformer's inlets on its own.
//! `examples/crude_choice.rs` runs every mixture at every setting of the month, and `scripts/e2e/rc_33_crude_choice.sh` judges its table.
//!
//! Lines that begin with `number` (place, name, unit, FORL, second calculation, allowed difference) or `verdict` go into the log of that script.

#[path = "../examples/crude_choice.rs"]
mod choice;
mod second;

use choice::{Built, Crew, MENU, Threads, rows, site};
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/crude_choice_reference.tsv");

static BUILT: LazyLock<Built> = LazyLock::new(|| Built::for_leona().expect("Leona"));

fn beside_the_second_calculation(merey: u32) {
    let (basis, site) = BUILT.takes(merey).expect("a mixture within its range");
    let whole = site::run_in(&basis, site::Hour::default(), &site).expect("it settles");
    let rows: Vec<[&str; 4]> = SECOND
        .lines()
        .filter_map(|line| line.strip_prefix(&format!("{merey}\t")))
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            cells.try_into().expect("four cells")
        })
        .collect();
    println!("\nmixture {merey}");
    second::compare(&basis, &whole, &rows);
}

#[test]
fn a_second_calculation_finds_the_same_with_a_fifth_of_merey() {
    beside_the_second_calculation(200);
}

#[test]
fn a_second_calculation_finds_the_same_with_a_third_of_merey() {
    beside_the_second_calculation(350);
}

/// Set for her own crude, the refinery is the one that was built.
#[test]
fn leona_finds_the_refinery_as_it_was() {
    let (_, site) = BUILT.takes(0).expect("Leona");
    assert_eq!(format!("{site:?}"), format!("{:?}", BUILT.site));
}

/// The catalyst and the heat before it belong to the refinery and not to its crude. The month in `crates/forl-world` wears the one and turns the other.
#[test]
fn a_worn_catalyst_and_a_colder_inlet_stay_in_the_refinery() {
    let (basis, usual) = BUILT.takes(0).expect("Leona");
    let ways = [(1.0, 0.0), (0.9, 0.0), (1.0, -4.0)];
    let left = Threads.each(&ways, |&(activity, warmer_k)| {
        let mut site = usual.clone();
        site.bed.activity *= activity;
        site.bed.inlet_k += warmer_k;
        let suited = site::suited(&basis, &site, BUILT.aromatics).expect("it is set");
        assert_eq!(suited.bed, site.bed);
        let rows = rows(&basis, &suited, MENU[0]).expect("it settles");
        let sulfur = rows.iter().find(|row| row.0 == "diesel_sulfur_out");
        sulfur.expect("a row").1
    });
    println!("told sulfur left as built, worn and colder: {left:?} ppmw");
    assert!(left[1] > left[0] && left[2] > left[0]);
}

/// Of the 808 mixtures and settings in steps of a hundredth, this is the one whose loop needs the most passes. A limit of 600 was tried, because no loop of
/// Leona's day needs more than 446. It cut off the slowest one of then, the splitter moved, and the reformate changed in its seventh digit without a word
/// (RC-33.87). Since the crude is washed the slowest is another one (BD-112.1).
#[test]
fn the_slowest_loop_that_settles_is_not_cut_off() {
    let (basis, usual) = BUILT.takes(320).expect("a mixture within its range");
    let whole = site::run_in(&basis, choice::hour([1000, 1030, 1000]), &usual).expect("settles");
    let passes = whole.rest.result.receipt.passes;
    println!("told the loop settles after {passes} passes");
    assert!(passes > 600);
    assert_eq!(whole.units.site.beside, usual.beside);
}

#[test]
fn a_fifth_of_merey_keeps_its_books_at_every_setting() {
    let (basis, site) = BUILT.takes(200).expect("a mixture within its range");
    let told = Threads.each(&MENU, |setting| (*setting, rows(&basis, &site, *setting)));
    let mut ran = 0;
    for (setting, found) in told {
        match found {
            Ok(rows) => {
                ran += 1;
                for name in ["atoms_lost", "heat_lost"] {
                    let row = rows.iter().find(|row| row.0 == name).expect("a row");
                    assert_eq!(row.1, 0.0, "{setting:?} {name}");
                }
            }
            Err((code, words)) => {
                println!("told {setting:?} refused {code:?} {words}");
                assert_eq!(code, Some(106), "{setting:?} {words}");
            }
        }
    }
    println!("told {ran} of {} settings settle", MENU.len());
    assert!(ran > 0);
}

/// Merey holds more residue than the plants' laws reach, and alone she has no butane for the tower to begin with.
#[test]
fn a_crude_beyond_the_range_is_refused_with_a_code() {
    for merey in [500, 1000] {
        let Err((code, words)) = BUILT.takes(merey) else {
            panic!("no refusal");
        };
        println!("\ntold {merey}: {code:?} {words}");
        assert!(code.is_some(), "{words}");
    }
}
