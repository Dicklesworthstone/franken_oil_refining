//! The crude tower Salahaldin 1 at Baiji as Mohammed, Abdulla and Hussein (2024) print it: 333 m³/h of three Iraqi crudes on 31 trays.
//!
//! Temperatures, flows and steam come from the plant's control room, the shares of the three crudes from the authors' own trial, and the
//! crudes' curves from what they entered in their simulator. What the print leaves open was settled on the bead (RC-33.25) before the first
//! calculation: Ajeel's laboratory stopped at 300 °C, so its rest boils like Kirkuk's; what boils below 0 °C goes with the lowest cut; and a
//! printed volume becomes a mass with the density that the tower finds for that very stream.
#![allow(dead_code)]

use super::plant::{Figure, figures, plant};
use forl_unitops::crude::CrudeError;
use forl_unitops::crude::cuts::{Cuts, heat, hot_density, molar_mass, vapor_pressure};
use forl_unitops::crude::tower::{Fractionated, Pumparound, Side, Tower};

const CASE: &str = "crude-column/baiji";
const SIMULATED: &str = "crude-column/baiji-simulated";
const ZERO_K: f64 = 273.15;
const WATER_KG_M3: f64 = 999.019;
pub const CUT_K: f64 = 15.0;
/// The trays whose temperatures the control room shows: the top, both draws and the bottom.
pub const TRAYS: [usize; 4] = [1, 3, 22, 31];
/// Of the first refinery's tower, the trays with the same tasks.
const TWINS: [&str; 4] = [
    "tray_1_temperature",
    "tray_4_temperature",
    "gas_oil_temperature",
    "tray_42_temperature",
];
const SIDES: [(&str, usize, usize); 2] = [("kerosene", 3, 2), ("gas_oil", 22, 21)];
const PUMPS: [(&str, usize, usize); 2] = [("top", 3, 1), ("middle", 14, 11)];

type Curve = Vec<[f64; 2]>;

/// What was tried after the tower had been judged, one change at a time.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub width_k: f64,
    /// Shares of the crude's volume: Ajeel, Basrah, Kirkuk.
    pub blend: [f64; 3],
    pub one_factor: bool,
    pub hot_volumes: bool,
    /// m³/h of gas oil that go back to tray 21. The print names them and no temperature.
    pub gas_oil_back: f64,
    pub kerosene_steam_kg_h: f64,
    pub efficiency: f64,
    pub warmer_k: f64,
}

pub fn as_printed() -> Setup {
    Setup {
        width_k: CUT_K,
        blend: ["ajeel", "basrah", "kirkuk"].map(|name| plant(CASE, &format!("{name}_share"))),
        one_factor: false,
        hot_volumes: false,
        gas_oil_back: 0.0,
        kerosene_steam_kg_h: 0.0,
        efficiency: 1.0,
        warmer_k: 0.0,
    }
}

/// The other two keep their proportion.
fn with_basrah(share: f64) -> Setup {
    let base = as_printed();
    let rest = (1.0 - share) / (1.0 - base.blend[1]);
    Setup {
        blend: [base.blend[0] * rest, share, base.blend[2] * rest],
        ..base
    }
}

/// Named as in `crude_second_reference.tsv`.
pub fn variants() -> [(&'static str, Setup); 9] {
    let base = as_printed();
    let steam = plant(CASE, "gas_oil_steam");
    [
        (
            "one factor per crude",
            Setup {
                one_factor: true,
                ..base
            },
        ),
        ("basrah 0.4", with_basrah(0.4)),
        ("basrah 0.6", with_basrah(0.6)),
        (
            "pumparounds measured hot",
            Setup {
                hot_volumes: true,
                ..base
            },
        ),
        (
            "10 m3/h of gas oil to tray 21",
            Setup {
                gas_oil_back: plant(CASE, "gas_oil_back"),
                ..base
            },
        ),
        (
            "steam to the kerosene",
            Setup {
                kerosene_steam_kg_h: steam,
                ..base
            },
        ),
        (
            "efficiency 0.7",
            Setup {
                efficiency: 0.7,
                ..base
            },
        ),
        (
            "feed 10 K cooler",
            Setup {
                warmer_k: -10.0,
                ..base
            },
        ),
        (
            "feed 10 K hotter",
            Setup {
                warmer_k: 10.0,
                ..base
            },
        ),
    ]
}

fn points(case: &str, read: fn(&Figure) -> Option<[f64; 2]>) -> Curve {
    let case = format!("{CASE}-{case}");
    figures()
        .iter()
        .filter(|f| f.case == case)
        .filter_map(read)
        .collect()
}

/// °C and the share of the volume that boils below, for Ajeel, Basrah and Kirkuk.
pub fn curves() -> [Curve; 3] {
    let by_share = |name| {
        points(name, |f| {
            let percent = f.quantity.strip_prefix("boils_")?;
            let percent: f64 = percent.strip_suffix("_percent")?.parse().ok()?;
            Some([f.value(), percent / 100.0])
        })
    };
    let (basrah, kirkuk) = (by_share("basrah"), by_share("kirkuk"));
    let mut ajeel = vec![[plant(&format!("{CASE}-ajeel"), "first_boils"), 0.0]];
    ajeel.extend(points("ajeel", |f| {
        let celsius = f.quantity.strip_prefix("at_")?.strip_suffix("_degC")?;
        Some([celsius.parse().ok()?, f.value() / 100.0])
    }));
    let [end, over] = ajeel[ajeel.len() - 1];
    let there = below(&kirkuk, end);
    let rest = kirkuk.iter().filter(|p| p[0] > end);
    ajeel.extend(rest.map(|p| [p[0], over + (1.0 - over) * (p[1] - there) / (1.0 - there)]));
    [ajeel, basrah, kirkuk]
}

fn below(curve: &[[f64; 2]], celsius: f64) -> f64 {
    if celsius <= curve[0][0] {
        return if celsius < curve[0][0] {
            0.0
        } else {
            curve[0][1]
        };
    }
    let i = curve
        .partition_point(|p| p[0] <= celsius)
        .clamp(1, curve.len() - 1);
    let ([c0, s0], [c1, s1]) = (curve[i - 1], curve[i]);
    (s0 + (s1 - s0) * (celsius - c0) / (c1 - c0)).min(s1)
}

/// The three crudes in cuts, blended: kg/h and kg/m³ of each cut.
pub fn crude(setup: &Setup) -> Cuts {
    let volume = plant(CASE, "crude_volume");
    let (mut kg_h, mut m3_h) = (Vec::new(), Vec::new());
    let mut cuts = None;
    for ((name, curve), share) in ["ajeel", "basrah", "kirkuk"]
        .iter()
        .zip(curves())
        .zip(setup.blend)
    {
        // `Cuts` wants a curve that starts at 0 °C and never stands still.
        let mut from_zero = vec![[0.0, 0.0]];
        let first = below(&curve, setup.width_k);
        if first > 0.0 {
            from_zero.push([setup.width_k, first]);
        }
        from_zero.extend(
            curve
                .iter()
                .filter(|p| p[0] > setup.width_k)
                .map(|p| [p[0], p[1].max(1e-13)]),
        );
        let density = plant(&format!("{CASE}-{name}"), "density");
        // As if the curve were by mass: only how the gravities stand to each other is used. So they may be 2% low here. As they are, Basrah's
        // heaviest cut would be refused: its gravity is 1.0444 and the limit 1.044. In the blend it is lighter.
        let alike =
            Cuts::new(&from_zero, 1.0, 1.0 / (0.98 * density), setup.width_k).expect("a crude");
        let relative: Vec<f64> = if setup.one_factor {
            alike.boiling_k.iter().map(|b| (1.8 * b).cbrt()).collect()
        } else {
            alike.gravity.clone()
        };
        let mean: f64 = alike.kg_h.iter().zip(&relative).map(|(v, g)| v * g).sum();
        kg_h.resize(relative.len(), 0.0);
        m3_h.resize(relative.len(), 0.0);
        for (i, (v, g)) in alike.kg_h.iter().zip(&relative).enumerate() {
            m3_h[i] += share * volume * v;
            kg_h[i] += share * volume * v * density * g / mean;
        }
        cuts = Some(alike);
    }
    let mut cuts = cuts.expect("three crudes");
    cuts.gravity = kg_h
        .iter()
        .zip(&m3_h)
        .map(|(kg, m3)| kg / m3 / WATER_KG_M3)
        .collect();
    cuts.kg_kmol = cuts
        .boiling_k
        .iter()
        .zip(&cuts.gravity)
        .map(|(&b, &g)| molar_mass(b, g))
        .collect();
    cuts.kg_h = kg_h;
    cuts.watson = f64::NAN;
    cuts
}

/// kg/m³ at 60 °F.
pub fn density(cuts: &Cuts, kg: &[f64]) -> f64 {
    let m3: f64 = kg.iter().zip(&cuts.gravity).map(|(m, g)| m / g).sum();
    total(kg) / m3 * WATER_KG_M3
}

pub fn total(kg: &[f64]) -> f64 {
    kg.iter().sum()
}

/// The tower with first guesses of all masses and heats. [`run`] corrects them.
fn first(setup: &Setup) -> Tower {
    let of = |quantity: &str| plant(CASE, quantity);
    let mut tower = Tower {
        trays: of("trays") as usize,
        feed_tray: of("feed_tray") as usize,
        feed_k: of("feed_temperature") + ZERO_K + setup.warmer_k,
        top_pa: plant(SIMULATED, "top_pressure") * 1e3,
        bottom_pa: of("bottom_pressure") * 1e3,
        condenser_k: of("condenser_temperature") + ZERO_K,
        distillate_kg_h: of("light_volume") * 740.0,
        steam_kg_h: of("steam"),
        steam_k: of("steam_temperature") + ZERO_K,
        feed_steam_kg_h: 0.0,
        sides: SIDES
            .iter()
            .zip([800.0, 860.0])
            .zip([setup.kerosene_steam_kg_h, of("gas_oil_steam")])
            .map(|((&(name, tray, vapor_to), kg_m3), steam_kg_h)| Side {
                tray,
                vapor_to,
                stripper_trays: 6,
                steam_kg_h,
                product_kg_h: of(&format!("{name}_volume")) * kg_m3,
            })
            .collect(),
        pumparounds: PUMPS
            .iter()
            .map(|&(name, tray, back_to)| Pumparound {
                tray,
                back_to,
                cooling_k: 60.0,
                heat_j_h: of(&format!("{name}_pumparound_volume")) * 800.0 * 2_400.0 * 60.0,
            })
            .collect(),
        efficiency: setup.efficiency,
    };
    if setup.gas_oil_back > 0.0 {
        tower.pumparounds.push(Pumparound {
            tray: 22,
            back_to: 21,
            cooling_k: 60.0,
            heat_j_h: setup.gas_oil_back * 800.0 * 2_400.0 * 60.0,
        });
    }
    tower
}

/// Until every product and pumparound has its printed volume and every pumparound its printed temperature of return, to `close`.
pub fn run(setup: &Setup, close: f64) -> Result<(Cuts, Tower, Fractionated), CrudeError> {
    let of = |quantity: &str| plant(CASE, quantity);
    let (cuts, mut tower) = (crude(setup), first(setup));
    let returned = [
        (
            of("top_pumparound_volume"),
            of("top_pumparound_return") + ZERO_K,
        ),
        (
            of("middle_pumparound_volume"),
            of("middle_pumparound_return") + ZERO_K,
        ),
        // The gas oil's own reflux: no temperature is printed, so it takes that of the pumparound above.
        (setup.gas_oil_back, of("middle_pumparound_return") + ZERO_K),
    ];
    let volumes = [of("kerosene_volume"), of("gas_oil_volume")];
    for _ in 0..60 {
        let found = tower.fractionate(&cuts)?;
        let mut worst: f64 = 0.0;
        let mut set = |old: &mut f64, new: f64, part: f64| {
            worst = worst.max((new / *old - 1.0).abs());
            *old += part * (new - *old);
        };
        let light = of("light_volume") * density(&cuts, &found.distillate.cuts);
        set(&mut tower.distillate_kg_h, light, 1.0);
        for ((side, made), volume) in tower.sides.iter_mut().zip(&found.sides).zip(volumes) {
            set(
                &mut side.product_kg_h,
                volume * density(&cuts, &made.cuts),
                1.0,
            );
        }
        for (pump, (volume, back_k)) in tower.pumparounds.iter_mut().zip(returned) {
            let from = &found.stages[pump.tray];
            let mut kg_m3 = density(&cuts, &from.liquid);
            if setup.hot_volumes {
                kg_m3 = hot_density(from.kelvin, kg_m3);
            }
            let given: f64 = from
                .liquid
                .iter()
                .zip(&cuts.gravity)
                .map(|(kg, &g)| kg * (heat(from.kelvin, g).liquid - heat(back_k, g).liquid))
                .sum();
            set(
                &mut pump.heat_j_h,
                volume * kg_m3 * given / total(&from.liquid),
                0.7,
            );
            set(&mut pump.cooling_k, from.kelvin - back_k, 1.0);
        }
        if worst < close {
            return Ok((cuts, tower, found));
        }
    }
    panic!("the printed volumes do not settle");
}

/// °C on the four trays.
pub fn read(found: &Fractionated) -> [f64; 4] {
    TRAYS.map(|k| found.stages[k].kelvin - ZERO_K)
}

pub fn measured() -> [f64; 4] {
    TRAYS.map(|k| plant(CASE, &format!("tray_{k}_temperature")))
}

/// What the authors' simulation gives.
pub fn authors() -> [f64; 4] {
    TRAYS.map(|k| plant(SIMULATED, &format!("tray_{k}_temperature")))
}

/// The first refinery's temperatures, tray by task.
pub fn copy() -> [f64; 4] {
    TWINS.map(|name| plant("crude-column/radu", name))
}

/// What one would say without a tower: a draw is as hot as the crude boils, at the tower's pressure, once all lighter products are over.
/// The other trays lie on straight lines between the draws, the condenser and the feed.
pub fn guess() -> [f64; 4] {
    let of = |quantity: &str| plant(CASE, quantity);
    let (setup, curves) = (as_printed(), curves());
    let over = |celsius: f64| -> f64 {
        let parts = curves.iter().zip(setup.blend);
        parts
            .map(|(curve, part)| part * below(curve, celsius))
            .sum()
    };
    let half = |mut low: f64, mut high: f64, too_low: &dyn Fn(f64) -> bool| {
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if too_low(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    };
    let tower = first(&setup);
    let mut line = vec![(0, tower.condenser_k - ZERO_K)];
    let mut share = 0.0;
    for (lighter, (_, tray, _)) in ["light_volume", "kerosene_volume"].iter().zip(SIDES) {
        share += of(lighter) / of("crude_volume");
        let boiling_k = half(0.0, 900.0, &|c| over(c) < share) + ZERO_K;
        let pascal = tower.top_pa
            + (tower.bottom_pa - tower.top_pa) * (tray - 1) as f64 / (tower.trays - 1) as f64;
        let kelvin = half(250.0, 900.0, &|k| vapor_pressure(k, boiling_k).0 < pascal);
        line.push((tray, kelvin - ZERO_K));
    }
    let feed_c = tower.feed_k - ZERO_K;
    line.extend([(tower.feed_tray, feed_c), (tower.trays, feed_c)]);
    TRAYS.map(|k| {
        let i = line.partition_point(|p| p.0 <= k).clamp(1, line.len() - 1);
        let ((t0, c0), (t1, c1)) = (line[i - 1], line[i]);
        c0 + (c1 - c0) * (k - t0) as f64 / (t1 - t0) as f64
    })
}

/// Root of the mean squared miss, K.
pub fn miss(found: [f64; 4]) -> f64 {
    let seen = measured();
    let sum: f64 = (0..4).map(|i| (found[i] - seen[i]).powi(2)).sum();
    (sum / 4.0).sqrt()
}
