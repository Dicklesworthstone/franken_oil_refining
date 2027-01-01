//! One of the refinery's two sulfur trains stops (BD-111): how far the crude has to come down until the other makes sulfur of all hydrogen sulfide again.
//!
//! Until then a flare burns what the train cannot take. The rule for flares lets that go on for a short time only (40 CFR 60.103a(c)(1)), so afterwards the sulfur
//! that one train can make holds back the crude. Less crude than the crude tower can take stops the refinery: `site::weeping`.
//!
//! - **How large the trains are.** Nobody prints that of an invented refinery. Both have the same size, and in the usual hour they are as full as the sulfur plants of
//!   all refineries of the United States together were in 2018: 8.38 million tonnes of sulfur in plants for 41,419 short tons a day, 61%.
//! - **How the rest follows.** The towers' flows go with the crude. The reactors stand, and the reformer's inlets are set again, so that its liquid holds as much
//!   aromatics as before (`site::run_suited`).
//! - **A real case.** When one sulfur unit of Total's refinery in Port Arthur was shut in November 2018, production was cut by 40% of capacity (Reuters). Its three
//!   units' sizes are not public, so nothing can be held against that number but its kind.
//!
//! numbers: published (`sulfur-plants/us-2018` in tests/fixtures/plant/figures.tsv), invented (two trains of one size)

use super::choice::{Built, Refusal, Row, refusal, rows_of};
use super::site::refinery::plant::plant;
use super::site::refinery::{Basis, Site};
use super::site::{self, Hour};

/// numbers: invented
pub const TRAINS: usize = 2;
/// Tonnes in a short ton, and days in 2018.
/// numbers: exact
const SHORT_TON: f64 = 0.907_184_74;
const DAYS: f64 = 365.0;
/// Of sulfur dioxide for one of sulfur, by weight.
/// numbers: exact
const DIOXIDE: f64 = 64.058 / 32.06;
/// Sulfur dioxide from a flare within 24 hours, kg, above which the rule asks for the cause. numbers: published (40 CFR 60.103a(c)(1))
pub const FLARED_KG: f64 = 227.0;
/// How near the sulfur has to come to what the trains can make, as a share of it, and in how many hours.
/// numbers: solver
const APART: f64 = 1e-3;
const HOURS: usize = 8;

/// How full the sulfur plants of all refineries of the United States were in 2018.
pub fn usual_load() -> f64 {
    let of = |quantity: &str| plant("sulfur-plants/us-2018", quantity);
    of("recovered") * 1e3 / (of("capacity") * SHORT_TON * DAYS)
}

/// An hour that settled.
#[derive(Clone)]
pub struct Made {
    pub hour: Hour,
    /// The refinery with the reformer's inlets of that hour.
    pub site: Site,
    pub rows: Vec<Row>,
}

impl Made {
    pub fn of(&self, name: &str) -> f64 {
        let row = self.rows.iter().find(|row| row.0 == name);
        row.expect("every hour has this row").1
    }

    /// Tonnes of liquid sulfur in the hour.
    pub fn sulfur_t(&self) -> f64 {
        self.of("sulfur_made")
    }
}

/// The refinery with fewer sulfur trains.
pub struct Trip {
    /// Tonnes of sulfur that one train can make in an hour.
    pub train_t: f64,
    pub running: usize,
    /// With all trains, and with those that run.
    pub before: Made,
    pub after: Made,
}

impl Trip {
    /// Kilograms of sulfur dioxide that a flare would send up in an hour if the crude did not come down.
    pub fn flared_kg_h(&self) -> f64 {
        let over = self.before.sulfur_t() - self.train_t * self.running as f64;
        1e3 * DIOXIDE * over.max(0.0)
    }

    /// Minutes until the rule asks for the cause. `None`: nothing is flared.
    pub fn minutes(&self) -> Option<f64> {
        let flared = self.flared_kg_h();
        (flared > 0.0).then(|| 60.0 * FLARED_KG / flared)
    }
}

fn made(basis: &Basis, built: &Site, aromatics: f64, hour: Hour) -> Result<Made, Refusal> {
    let whole = site::run_suited(basis, built, aromatics, hour).map_err(refusal)?;
    let rows = rows_of(basis, &whole)?;
    let site = whole.units.site;
    Ok(Made { hour, site, rows })
}

/// `running` of the trains go on, and the crude comes down as far as it has to. Crude that is less than the crude tower can take is refused as that tower
/// refuses it, and a refinery without any sulfur train has no answer.
pub fn trip(built: &Built, merey_thousandths: u32, running: usize) -> Result<Trip, Refusal> {
    if running == 0 {
        return Err((
            None,
            "without a sulfur train nothing takes the hydrogen sulfide".into(),
        ));
    }
    // The trains were built for Leona.
    let leona = made(
        &site::basis(),
        &built.site,
        built.aromatics,
        Hour::default(),
    )?;
    let train_t = leona.sulfur_t() / (TRAINS as f64 * usual_load());
    let (basis, site) = built.takes(merey_thousandths)?;
    let before = match merey_thousandths {
        0 => leona,
        _ => made(&basis, &site, built.aromatics, Hour::default())?,
    };
    let most_t = train_t * running as f64;
    let mut after = before.clone();
    for _ in 0..HOURS {
        // What the trains make may lie a little under what they can, and never above it.
        let spare = (most_t - after.sulfur_t()) / most_t;
        if spare >= 0.0 && (after.hour.crude == 1.0 || spare <= APART) {
            return Ok(Trip {
                train_t,
                running,
                before,
                after,
            });
        }
        let crude = after.hour.crude * (most_t / after.sulfur_t()) * (1.0 - APART / 2.0);
        let hour = Hour {
            crude: crude.min(1.0),
            ..Hour::default()
        };
        after = made(&basis, &after.site, built.aromatics, hour)?;
    }
    Err((
        None,
        format!("no crude rate fills {running} of {TRAINS} sulfur trains"),
    ))
}
