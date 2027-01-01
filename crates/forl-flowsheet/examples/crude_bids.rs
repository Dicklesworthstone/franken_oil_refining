//! Two competing spot cargo offers valued against forward product netbacks.
//! A light commitment runs in period one. The candidate can wait in its
//! own tank until period two, when the coker is down. All data are synthetic.
//!
//! numbers: invented
#[allow(dead_code)]
#[path = "crude_slate.rs"]
pub mod slate;
pub use slate::{assays, train};
#[allow(dead_code)]
#[path = "crude_slate/receiving.rs"]
pub mod receiving;

use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs};
use forl_flowsheet::slate::Resource::*;
use forl_flowsheet::slate::bid::{Freight, Terms};
use forl_flowsheet::slate::netback::{Channel, Netbacks, Sale, Sales, Vintage, Window};
use forl_flowsheet::slate::portfolio::Lot;
use forl_flowsheet::slate::procurement::{Cargo, Decision, Slot, evaluate};
use forl_tankage::TankError;
use receiving::{ReceivingError, segregated_at};

pub const TANK_FG: i128 = 2_200_000_000_000_000_000;
const HOUR_NS: i64 = 3_600_000_000_000;

fn pin(name: &str) -> Digest32 {
    Digest32::of("forl.example.crude-bids.v1", name.as_bytes())
}

pub fn forward(hour: i64) -> Netbacks {
    let window = Window {
        as_of: SimTimeNs(4),
        start: SimTimeNs(8 + hour * HOUR_NS),
        end: SimTimeNs(8 + (hour + 1) * HOUR_NS),
    };
    let strip = Vintage {
        source: pin(&format!("strip-{hour}")),
        known_at: SimTimeNs(3),
        start: window.start,
        end: window.end,
    };
    let programs = Vintage {
        source: pin("programs"),
        start: SimTimeNs(0),
        end: SimTimeNs(8 + 2 * HOUR_NS),
        ..strip
    };
    let sale = |name, forward| Sale {
        destination: pin(name),
        channel: Channel::NonObligated,
        forward,
        linehaul: 12_000,
        terminal: 3_000,
        loss: 1_000,
        quality: 2_000,
        credit: 1_000,
        programs: 1_000,
    };
    let sales = Sales {
        treated_oil: Sale {
            channel: Channel::Domestic { rvo: 40_000 },
            ..sale("treated", if hour == 0 { 860_000 } else { 840_000 })
        },
        downgraded_oil: Sale {
            channel: Channel::Export,
            ..sale("export", 420_000)
        },
        recovered_sulfur: sale("sulfur", 100_000),
        untreated_residue: sale("residue", 180_000),
        coke: sale("coke", 120_000),
        gas: sale("gas", 320_000),
        naphtha: sale("naphtha", 720_000),
        gas_oil: sale("gas-oil", 570_000),
    };
    Netbacks::new(window, strip, programs, sales, 10_000, 1_000).unwrap()
}

/// Admit the same lot separately in each timing counterfactual. No tank
/// receives both offers at once. A full tank is a physical exclusion.
/// Malformed data and inventory failures must interrupt the comparison.
fn landing(
    heel: &slate::Grade,
    offer: &slate::Grade,
    capacity: i128,
    curves: &[Netbacks; 2],
) -> Result<Option<(Digest32, i128)>, ReceivingError> {
    let mut witness = Encoder::new();
    let mut mass = None;
    for curve in curves {
        let receipt =
            match segregated_at(&heel.parcel, &offer.parcel, capacity, curve.window().start) {
                Ok(r) => r,
                Err(ReceivingError::Tank(TankError::MaximumMassExceeded { .. })) => {
                    return Ok(None);
                }
                Err(ReceivingError::Compatibility(
                    forl_assay::compat::CompatError::PathRefused(_)
                    | forl_assay::compat::CompatError::Unresolved(_),
                )) => return Ok(None),
                Err(other) => return Err(other),
            };
        if receipt.dispatch().is_none() || mass.is_some_and(|n| n != receipt.candidate_fg()) {
            return Err(ReceivingError::StockMismatch);
        }
        mass = Some(receipt.candidate_fg());
        witness.field(receipt.digest().as_bytes());
    }
    Ok(Some((
        Digest32::of("forl.slate.landings.v1", &witness.into_bytes()),
        mass.unwrap(),
    )))
}

/// Scenario density in kg/m³ matches the synthetic Wiehe card. One µbbl
/// contains 158.987294928 µL. Declare delivered volume to the nearest µbbl
/// before pricing. Per-barrel headroom itself is never rounded to a tick.
fn volume(mass_fg: i128, density: i128) -> i128 {
    let fg_per_micro_bbl = density * 158_987_294_928;
    (mass_fg + fg_per_micro_bbl / 2) / fg_per_micro_bbl
}

pub fn compare(
    first_hydrogen_nmol: i128,
    tank_limit_fg: i128,
    quotes: [i128; 2],
) -> Result<Decision, String> {
    let light = slate::grade(false);
    let heavy = slate::grade(true);
    let curves = [forward(0), forward(1)];
    let books =
        [&light, &heavy].map(|g| curves.each_ref().map(|strip| g.single_lot(strip).unwrap()));
    let fixed = Lot {
        id: pin("committed"),
        parcel: &light.parcel,
        book: &books[0][0],
    };
    let mut early = slate::study().limits().clone();
    early.capacity.insert(HydrogenNmol, first_hydrogen_nmol);
    early.capacity.insert(AmineNmol, 150_000_000);
    let mut late = early.clone();
    late.capacity.insert(CokerFeedFg, 0);
    late.capacity.insert(HydrogenNmol, 1_500_000_000);
    let slots = [
        Slot {
            netbacks: &curves[0],
            limits: early,
            committed: vec![fixed],
        },
        Slot {
            netbacks: &curves[1],
            limits: late,
            committed: vec![],
        },
    ];
    let mut offers = Vec::new();
    for (i, (name, g, density)) in [("light", &light, 810), ("heavy", &heavy, 940)]
        .into_iter()
        .enumerate()
    {
        let receipt = landing(&light, g, tank_limit_fg, &curves).map_err(|e| format!("{e:?}"))?;
        let terms = Terms {
            // A refused receipt has no delivered volume and is excluded before pricing.
            quantity_micro_bbl: receipt.map_or(0, |(_, fg)| volume(fg, density)),
            quote_micro_usd_per_bbl: quotes[i],
            freight: if i == 1 {
                Freight::Fob {
                    cost_micro_usd: 20_000,
                }
            } else {
                Freight::Delivered
            },
            risk_micro_usd: 1_000,
            tick_micro_usd_per_bbl: 10_000,
        };
        offers.push(Cargo {
            id: pin(name),
            parcel: &g.parcel,
            admission: receipt.map(|(digest, _)| digest),
            terms,
            books: books[i].iter().map(Some).collect(),
        });
    }
    evaluate(&slots, &offers, &mut train::Meter(100_000)).map_err(|e| format!("{e:?}"))
}

pub const QUOTES: [i128; 2] = [82_000_000, 75_000_000];

fn main() -> Result<(), String> {
    println!(
        "lane=synthetic gate_eligible=false validated=false money=microUSD prices=microUSD_per_bbl"
    );
    for (scenario, h2, tank) in [
        ("normal", 4_000_000_000, TANK_FG),
        ("hydrogen-limited", 3_000_000_000, TANK_FG),
        ("deferred", 1_500_000_000, TANK_FG),
        ("small-tank", 4_000_000_000, 2_000_000_000_000_000_000),
    ] {
        let result = compare(h2, tank, QUOTES)?;
        println!(
            "{scenario} base={} excluded={} resolved={:?}",
            result.base_micro_usd,
            result.excluded.len(),
            result.ranking.resolved
        );
        for (i, row) in result.alternatives.iter().enumerate() {
            let grade = if row.id == pin("light") {
                "light"
            } else {
                "heavy"
            };
            println!(
                "  {i} {grade} period={} blocked={:?} binding={:?} displaced={} incremental={}",
                row.period,
                row.blocked,
                row.change.binding,
                row.change.displaced_micro_usd,
                row.change.incremental_micro_usd
            );
            println!(
                "    quote={} break_even_ratio={:?} headroom_ratio={:?} resolving_tick={}",
                row.bid.terms().quote_micro_usd_per_bbl,
                row.bid.p_star_bounds()[0].as_ratio(),
                row.bid.headroom_bounds()[0].as_ratio(),
                result.ranking.price_to_micro_usd_per_bbl[i]
            );
        }
    }
    Ok(())
}
