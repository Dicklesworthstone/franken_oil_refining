//! The gas plant of the refinery from crude: what the cracker and the coker make of gas, and the cracker's gasoline, parted into dry gas, LPG and gasoline
//! (RC-33.68).
//!
//! ```text
//!                               ┌────────────── gas, washed with cycle oil ◄── absorber ◄──┬── finished gasoline
//! cracker gas, coker gas ─► drum ─► gas ───────────────────────────────────────►│          └── raw gasoline
//!                               └─► liquid ─► desorber ─► stabilizer ─► LPG
//!                                                            └─► gasoline ─► out, and round to the absorber
//! ```
//!
//! - **Towers, pressures and limits** are those of the plant in China that `tests/gas_plant.rs` judges (Sun and others 2023). FORL missed its temperatures by
//!   24 K and its products by 1.5 t/h of 154. As much oil washes each kilogram of gas as there.
//! - **What the oils are made of** no part of FORL knows: the cracker gives elements and a weight. So they boil like the gasoline and the light cycle oil of
//!   the American plant whose dry gas and LPG FORL's cracker copies (Pashikanti 2011). Its cycle oils' heavier part boils higher than that.
//! - **The curves** were measured by D-86, and the API's procedure of 1994 makes them true boiling points. Behind 90% it would put the gasoline's end at
//!   478 °C, so there the curve runs on as steeply as it was measured. FORL's cracker counts butane as a gas, and so nothing in its gasoline boils below
//!   isopentane: what the curve has there boils with it.
//! - **Leaving the coker's gas to the cracker's gas plant** is the arrangement of ENAP's refinery at Bío Bío, where a gas plant of this kind takes in both.
//! - **Not here:** the compressor, water, the amine units that take the hydrogen sulfide out, and a fractionator that takes the wash oil back.

use super::refinery::{Basis, H2, H2S, joints, plant};
use super::{ZERO_K, behind, lump};
use forl_assay::d86::D86VolumeTemperaturesF;
use forl_flowsheet::gas_plant::kernel::{Duty, GasPlantKernel, WashDuty};
use forl_flowsheet::gas_plant::{Absorber, Desorber, Stabilizer};
use forl_flowsheet::network::ComponentIx;
use forl_flowsheet::network::petroleum;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::oils::Oil;
use forl_thermo_bridge::naphtha::Lump;

const CASE: &str = "gas-plant/sun-2023";
/// The cracker whose products FORL's cracker copies.
const OILS: &str = "cracker/pashikanti";
/// Volume percent of the measured curves, as the procedure wants them.
const SHARES: [u32; 7] = [0, 10, 30, 50, 70, 90, 100];
/// Where isopentane boils, by the CRC Handbook (`critical_points.tsv`).
const ISOPENTANE_K: f64 = 301.03;
/// Width of a cut, K: the gasoline's as in the test that judges the plant. FrankenSim's equation takes 64 substances, and with the wider cuts of the cycle
/// oil there are 46.
const WIDTH_K: [f64; 2] = [12.0, 24.0];

fn of(quantity: &str) -> f64 {
    plant::plant(CASE, quantity)
}

/// True boiling points of an oil, as (part of its volume, °C).
fn boils(oil: &str) -> Vec<[f64; 2]> {
    let measured = SHARES.map(|share| plant::plant(OILS, &format!("{oil}_d86_{share}")));
    let fahrenheit = measured.map(|celsius| 1.8 * celsius + 32.0);
    let known = D86VolumeTemperaturesF::new(fahrenheit).and_then(D86VolumeTemperaturesF::to_tbp);
    let known = known.expect("curves within the procedure's gaps");
    let mut celsius = known.tbp_fahrenheit().map(|f| (f - 32.0) / 1.8);
    celsius[6] = celsius[5] + measured[6] - measured[5];
    let shares = SHARES.map(|share| f64::from(share) / 100.0);
    shares
        .into_iter()
        .zip(celsius)
        .map(|(s, c)| [s, c])
        .collect()
}

/// The same curve, with the part that boils before isopentane's cut ends in that cut.
fn from_isopentane(curve: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let half = WIDTH_K[0] / 2.0;
    let [starts, ends] = [-half, half].map(|by| ISOPENTANE_K - ZERO_K + by);
    let here = curve.windows(2).find(|w| ends < w[1][1]);
    let [[low, from], [high, to]] = here.map(|w| [w[0], w[1]]).expect("a gasoline");
    let part = low + (high - low) * (ends - from) / (to - from);
    let above = curve.iter().filter(|point| point[1] > ends);
    let mut all = vec![[0.0, starts], [part, ends]];
    all.extend(above.copied());
    all
}

/// The raw gasoline and the oil that washes, in cuts.
pub fn oils() -> Result<[Oil; 2], ModelError> {
    let oil = |component, label: &str, name: &str, curve: &[[f64; 2]], width| {
        let gravity = plant::plant(OILS, &format!("{name}_gravity"));
        let (cuts, mass) = petroleum::cuts(label, curve, gravity, width)?;
        Ok::<Oil, ModelError>((component, cuts, mass))
    };
    let [light, heavy] = ["naphtha", "light_cycle_oil"].map(boils);
    let light = from_isopentane(&light);
    Ok([
        oil(behind(3), "gasoline", "naphtha", &light, WIDTH_K[0])?,
        oil(
            behind(4),
            "cycle oil",
            "light_cycle_oil",
            &heavy,
            WIDTH_K[1],
        )?,
    ])
}

/// The gases that the cracker and the coker make, each by the one substance that it is.
pub fn gases() -> Vec<(ComponentIx, Vec<(&'static str, f64)>)> {
    let paraffin = |n| lump(Lump::Paraffin(n));
    let other = |n| behind(super::OILS_BEHIND + n);
    let all = [
        (H2, "hydrogen"),
        (paraffin(1), "methane"),
        (paraffin(2), "ethane"),
        (paraffin(3), "propane"),
        (paraffin(4), "n-butane"),
        (paraffin(5), "n-pentane"),
        (paraffin(6), "n-hexane"),
        (H2S, "hydrogen sulfide"),
        (other(0), "propylene"),
        (other(1), "ethylene"),
        (other(2), "isobutane"),
        (other(3), "isobutene"),
        (other(4), "cis-2-butene"),
        (other(5), "trans-2-butene"),
        (other(6), "1-pentene"),
    ];
    all.map(|(ix, name)| (ix, vec![(name, 1.0)])).to_vec()
}

/// The plant in China's towers. The stages of the side coolers and the drum's temperature are not printed: they are those of the stamped forecast.
pub fn duty() -> Duty {
    let part = |quantity: &str| of(quantity) / 100.0;
    let stages = |tower: &str| of(&format!("{tower}_stages")) as usize;
    let pascal = |tower: &str| 1e6 * of(&format!("{tower}_pressure"));
    let kelvin = |quantity: &str| of(quantity) + ZERO_K;
    let back = kelvin("stabilized_gasoline_cooled");
    let flow = |stream: &str| of(&format!("industrial_{stream}"));
    // What the wash oil took up came with the gas.
    let gas = flow("dry_gas") + flow("rich_oil") - flow("lean_oil");
    Duty {
        gasoline_k: kelvin("naphtha_temperature"),
        drum_k: 40.0 + ZERO_K,
        drum_pa: pascal("absorber"),
        absorber: Absorber {
            stages: stages("absorber"),
            pascal: pascal("absorber"),
            gasoline_stage: of("absorber_feed_stage_naphtha") as usize,
            returns_k: back,
            left: part("absorber_middle_limit"),
            coolers: vec![(7, back), (13, back)],
        },
        desorber: Desorber {
            stages: stages("desorber"),
            pascal: pascal("desorber"),
            left: part("desorber_light_limit"),
        },
        stabilizer: Stabilizer {
            stages: stages("stabilizer"),
            pascal: pascal("stabilizer"),
            feed_stage: of("stabilizer_feed_stage") as usize,
            over: part("stabilizer_heavy_limit"),
            left: part("stabilizer_middle_limit"),
        },
        wash: WashDuty {
            stages: stages("reabsorber"),
            pascal: pascal("reabsorber"),
            oil_k: kelvin("lean_oil_temperature"),
            oil_kg_kg: flow("lean_oil") / gas,
        },
    }
}

/// Two gases come: the cracker's and the coker's.
pub fn kernel(basis: &Basis) -> Result<GasPlantKernel<'_>, ModelError> {
    GasPlantKernel::new(
        &basis.unit("card:gasplant:l2:absorber-desorber-stabilizer@1.0.0"),
        &basis.layout,
        2,
        duty(),
        &gases(),
        oils()?,
        joints::COOLED_K,
        &basis.weights,
        &basis.caloric,
    )
}
