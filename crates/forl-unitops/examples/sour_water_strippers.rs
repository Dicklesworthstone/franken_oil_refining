//! Working sour water strippers, tray by tray: what each left in its water and what the model says, one JSON object a line.
//!
//! The towers are those of the American Petroleum Institute's survey of 1972 and the one of Al-Dhafiri and Reddy. One number is
//! fitted, the share of the way to equilibrium that a gas gets on a tray. A tower is judged with the middle one of the others.
//!
//! - `survey`: how many towers there are, the middle efficiency, and which towers are left out and why
//! - `stripper`: one quantity of one tower, `measured` and `computed`, with `set_or_checked`
//! - `column`: what the column solver was given and what it left, for another solver to repeat
//!
//! numbers: published (tests/fixtures/plant; those that the prints leave out are invented, in tests/survey/mod.rs)
#[path = "../tests/plant/mod.rs"]
mod plant;
#[path = "../tests/survey/mod.rs"]
mod survey;

use forl_unitops::sws::column::Heat;
use survey::{Judged, Survey, Tower, al_dhafiri};

const LEFT: [&str; 2] = ["ammonia left, ppm", "hydrogen sulfide left, ppm"];

/// Every name here is plain text without quotes or backslashes.
fn quantity(stripper: &str, kind: &str, quantity: &str, measured: f64, computed: f64, how: &str) {
    println!(
        "{{\"stripper\":\"{stripper}\",\"kind\":\"{kind}\",\"quantity\":\"{quantity}\",\"measured\":{measured},\
         \"computed\":{computed},\"set_or_checked\":\"{how}\"}}"
    );
}

fn column(tower: &Tower, efficiency: f64, left: [f64; 2]) {
    let s = &tower.stripper;
    let (steam, duty) = match tower.heat {
        Heat::Steam { kg, enthalpy_j_kg } => (format!("[{kg},{enthalpy_j_kg}]"), "null".to_owned()),
        Heat::Reboiler(joule) => ("null".to_owned(), joule.to_string()),
    };
    let condenser = s.condenser_k.map_or("null".to_owned(), |k| k.to_string());
    println!(
        "{{\"column\":\"{}\",\"trays\":{},\"above\":{},\"efficiency\":{efficiency},\"bottom\":{},\"top\":{},\"condenser\":{condenser},\
         \"gases\":{:?},\"base\":{},\"feed_k\":{},\"steam\":{steam},\"duty\":{duty},\"left\":{left:?}}}",
        tower.name,
        s.trays,
        s.trays_above_feed,
        s.bottom_pa,
        s.top_pa,
        tower.feed.water.gases,
        tower.feed.water.base,
        tower.feed.kelvin,
    );
}

fn judged(kind: &str, j: &Judged) {
    let name = &j.tower.name;
    for gas in 0..2 {
        quantity(
            name,
            kind,
            LEFT[gas],
            j.tower.left[gas],
            j.computed[gas],
            "checked",
        );
    }
    column(&j.tower, j.efficiency, j.computed);
}

fn main() {
    let survey = Survey::new();
    println!(
        "{{\"survey\":\"1972\",\"open\":{},\"refluxed\":{},\"efficiency\":{},\"left_out\":{:?}}}",
        survey.open.len(),
        survey.refluxed.len(),
        survey.efficiency,
        survey.left_out
    );
    for (tower, own) in &survey.own {
        // Its own efficiency takes part in the middle one that judges the others.
        let left = tower.leaves(*own).expect("its own efficiency");
        quantity(&tower.name, "open", LEFT[0], tower.left[0], left[0], "set");
    }
    for j in &survey.open {
        judged("open", j);
    }
    for j in &survey.refluxed {
        judged("refluxed", j);
    }
    // The print of 1987 leaves out temperatures, pressure and the kind of heating: the lowest and the highest result count. At some
    // corners the reflux holds more gas than the law covers.
    let mut corners = al_dhafiri();
    let every = corners.len();
    let mut left = Vec::new();
    corners.retain(|tower| {
        tower
            .leaves(survey.efficiency)
            .map(|l| left.push(l))
            .is_ok()
    });
    println!(
        "{{\"survey\":\"1987\",\"corners\":{every},\"refused\":{}}}",
        every - corners.len()
    );
    for gas in 0..2 {
        let of =
            |pick: fn(f64, f64) -> f64, start: f64| left.iter().map(|l| l[gas]).fold(start, pick);
        for (end, value) in [
            ("lowest", of(f64::min, f64::INFINITY)),
            ("highest", of(f64::max, 0.0)),
        ] {
            let name = format!("Al-Dhafiri, {end}");
            quantity(
                &name,
                "1987",
                LEFT[gas],
                corners[0].left[gas],
                value,
                "checked",
            );
        }
    }
    for (tower, left) in corners.iter().zip(left) {
        column(tower, survey.efficiency, left);
    }
}
