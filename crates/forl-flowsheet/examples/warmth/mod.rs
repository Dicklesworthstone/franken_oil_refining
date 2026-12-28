//! Who warms the feeds of two columns and the gas before the pressure-swing unit of `crude_refinery.rs` (RC-33.89). Until then nobody did.
//!
//! ```text
//! heavy reformate ─► the stabilizer's feed, its cold end
//! diesel ──────────► the rest of it ─► the dehexanizer's feed
//! kerosene ────────► the gas before the pressure-swing unit
//! ```
//!
//! - **This arrangement is FORL's own, and no plant has it.** The four exchangers stand where they stand in every hour. For each of the three the coolest
//!   stream was taken that can give all of it in the usual hour, and for the stabilizer's cold end the one whose heat nobody else can use.
//! - **What the hot streams give** only their coolers took before. The heavy reformate comes from the foot of the splitter, diesel and kerosene from the
//!   crude's preheat train. None gives more than takes it down to [`COOLED_K`].
//! - **How near they come.** Hot and cold pass each other in counterflow, [`APPROACH_K`] apart at both ends and at nineteen places between them, because a
//!   feed that begins to boil takes most of its heat at the hot end.
//! - **What is left** steam gives, from the lowest main that is hot enough. [`Warmth::rest`] says how much that is.
//!
//! How large the exchangers are, what they lose and what they do to the pressure is missing.
//!
//! numbers: invented (how near the streams come)

use super::preheat::{self, Leaves, ORDER, Preheat};
use super::refinery::joints::COOLED_K;
use super::{Whole, own_gas::HOUR_S};
use forl_flowsheet::light_column::Trays;
use forl_flowsheet::light_column::kernel::ColumnRun;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use forl_flowsheet::network::moist_air::root;

/// Hot and cold come no nearer than this, K. It is as much as steam stands above its reboiler here.
/// numbers: invented
pub const APPROACH_K: f64 = 15.0;
/// Where the two temperatures are compared: both ends and nineteen places between them, by heat.
/// numbers: solver
const PLACES: u32 = 20;
/// Room at both ends of a search, K.
/// numbers: solver
const ROOM_K: f64 = 0.01;

/// Who gives, and who takes.
pub const EXCHANGERS: [[&str; 2]; 4] = [
    ["heavy_reformate", "STABILIZER/feed"],
    ["diesel", "STABILIZER/feed"],
    ["diesel", "DEHEXANIZER/feed"],
    ["kerosene", "PSA/gas"],
];
/// Whom steam helps when they cannot give enough.
pub const TAKERS: [&str; 3] = ["STABILIZER/feed", "DEHEXANIZER/feed", "PSA/gas"];

/// What one exchanger does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passed {
    pub heat_w: f64,
    /// How warm the giver comes and leaves, K.
    pub hot_k: [f64; 2],
    /// How warm the taker comes and leaves, K.
    pub cold_k: [f64; 2],
    /// Where they come nearest, K.
    pub closest_k: f64,
}

/// All that is warmed in one hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warmth {
    /// In the order of [`EXCHANGERS`].
    pub passed: [Passed; 4],
    /// What steam has to give to each of [`TAKERS`], W, and how warm that one gets, K.
    pub rest: [(f64, f64); 3],
}

impl Warmth {
    /// What a stream gives, W. Its cooler has that much less to do.
    pub fn given_w(&self, giver: &str) -> f64 {
        let each = EXCHANGERS.iter().zip(&self.passed);
        let each = each.filter(|(names, _)| names[0] == giver);
        each.map(|(_, passed)| passed.heat_w).sum()
    }
}

/// A stream's temperature after so many watts have come to it or left it.
type Curve<'a> = Box<dyn Fn(f64) -> Result<f64, GasError> + 'a>;

/// How near the two come when so much passes.
fn closest_k(hot: &Curve<'_>, cold: &Curve<'_>, heat_w: f64) -> Result<f64, GasError> {
    let mut least = f64::INFINITY;
    for place in 0..=PLACES {
        let share = f64::from(place) / f64::from(PLACES);
        let gap = hot((1.0 - share) * heat_w)? - cold(share * heat_w)?;
        // A gap that is no number is no gap.
        if gap.is_nan() || gap < least {
            least = gap;
        }
    }
    Ok(least)
}

/// As much of `most_w` as passes with [`APPROACH_K`] between the two.
fn meet(hot: &Curve<'_>, cold: &Curve<'_>, most_w: f64) -> Result<Passed, GasError> {
    let short = |share: f64| Ok(APPROACH_K - closest_k(hot, cold, share * most_w)?);
    let share = if short(1.0)? <= 0.0 {
        1.0
    } else if short(0.0)? >= 0.0 {
        0.0
    } else {
        // The more passes, the nearer they come.
        root([0.0, 1.0], short)?
    };
    let heat_w = share * most_w;
    Ok(Passed {
        heat_w,
        hot_k: [hot(0.0)?, hot(heat_w)?],
        cold_k: [cold(0.0)?, cold(heat_w)?],
        closest_k: closest_k(hot, cold, heat_w)?,
    })
}

/// The feed of a column on its way from where it comes to its tray.
struct Feed {
    oils: Hydrocarbons,
    shares: Vec<f64>,
    pascal: f64,
    mol_s: f64,
    /// What a mole holds when it comes, J.
    comes_j_mol: f64,
    /// How warm it comes and how warm it goes to its tray, K.
    between_k: [f64; 2],
    heat_w: f64,
}

impl Feed {
    fn new(run: &ColumnRun, trays: &Trays) -> Result<Self, GasError> {
        let names: Vec<&str> = run.names.iter().map(String::as_str).collect();
        let oils = Hydrocarbons::new(&names)?;
        let settled = &run.settled;
        let parts = settled.distillate_mol_s.iter().zip(&settled.bottoms_mol_s);
        let shares: Vec<f64> = parts.map(|(up, down)| up + down).collect();
        // The kernel counts moles in an hour.
        let mol: f64 = shares.iter().sum();
        let pascal = settled.pascal[trays.count - trays.feed];
        let comes_j_mol = settled.feed.j_mol - run.warming_j / mol;
        let comes = oils.with_heat(comes_j_mol, pascal, &shares)?;
        Ok(Self {
            oils,
            shares,
            pascal,
            mol_s: mol / HOUR_S,
            comes_j_mol,
            between_k: [comes.kelvin, settled.feed.kelvin],
            heat_w: run.warming_j / HOUR_S,
        })
    }

    /// From where it has taken so much already.
    fn from(&self, taken_w: f64) -> Curve<'_> {
        Box::new(move |heat_w| {
            let wanted = self.comes_j_mol + (taken_w + heat_w) / self.mol_s;
            let [low, high] = self.between_k;
            root([low - ROOM_K, high + ROOM_K], |kelvin| {
                Ok(self.oils.split(kelvin, self.pascal, &self.shares)?.j_mol - wanted)
            })
        })
    }
}

/// `columns`: the dehexanizer, the stabilizer and the splitter as they ran in this hour.
pub fn run(
    whole: &Whole<'_>,
    train: &Preheat,
    columns: [&ColumnRun; 3],
) -> Result<Warmth, GasError> {
    let [dehexanizer, stabilizer, splitter] = columns;
    let [first, second] = &whole.units.columns;
    let light = Feed::new(dehexanizer, &whole.front.dehexanizer.inner().duty().trays)?;
    let reformate = Feed::new(stabilizer, &first.inner().duty().trays)?;

    // The splitter's foot, liquid down to its cooler's end.
    let names: Vec<&str> = splitter.names.iter().map(String::as_str).collect();
    let oils = Hydrocarbons::new(&names)?;
    let settled = &splitter.settled;
    let last = settled.kelvin.len() - 1;
    let (foot_k, foot_pa) = (settled.kelvin[last], settled.pascal[last]);
    debug_assert!(foot_pa >= second.inner().duty().trays.top_pa);
    let moles = &settled.bottoms_mol_s;
    let foot_w = |kelvin: f64| -> Result<f64, GasError> {
        let mol_s = moles.iter().sum::<f64>() / HOUR_S;
        Ok(mol_s * oils.phase(kelvin, foot_pa, moles, Side::Liquid)?.j_mol)
    };
    let full_w = foot_w(foot_k)?;
    let heavy: Curve<'_> = Box::new(|heat_w| {
        root([COOLED_K - ROOM_K, foot_k + ROOM_K], |kelvin| {
            Ok(foot_w(kelvin)? - (full_w - heat_w))
        })
    });
    // The network's books know a lump's isomers as one fixed mixture, so what the cooler takes there differs by a kilowatt from what the column's foot holds.
    let cooler_w = -(whole.rest.unit("HEAVYCOOLER").heat_into_unit_j as f64) / HOUR_S;
    let heavy_w = cooler_w.min(full_w - foot_w(COOLED_K)?);

    // Two products of the crude tower behind the preheat train: how warm they are, and what their coolers take.
    let oil = |name: &str, side: usize| {
        let place = ORDER
            .iter()
            .position(|one| (one.0, one.1) == ("TOWER", name))
            .expect("an exchanger of the train");
        let from_k = train.warmed.exchangers[place].hot_out_k;
        let (stream, _, _) = preheat::hot(whole, "TOWER", Leaves::Side(side));
        let holds = stream.joule_h(from_k);
        let most_w = (holds - stream.joule_h(COOLED_K)) / HOUR_S;
        let after = move |heat_w: f64| -> Result<f64, GasError> {
            Ok(stream.kelvin(holds - heat_w * HOUR_S))
        };
        (after, most_w)
    };
    let (kerosene, kerosene_w) = oil("kerosene", 0);
    let (diesel, diesel_w) = oil("diesel", 2);

    let one = meet(&heavy, &reformate.from(0.0), heavy_w.min(reformate.heat_w))?;
    let left_w = reformate.heat_w - one.heat_w;
    let hot: Curve<'_> = Box::new(diesel);
    let two = meet(&hot, &reformate.from(one.heat_w), left_w.min(diesel_w))?;
    let left_w = left_w - two.heat_w;
    let hot: Curve<'_> = Box::new(move |heat_w| diesel(two.heat_w + heat_w));
    let most_w = light.heat_w.min(diesel_w - two.heat_w);
    let three = meet(&hot, &light.from(0.0), most_w)?;

    // The gas comes as cold as the last drum. Between its ends its temperature follows its heat, 28 K without a dew point.
    let gas_w = whole.rest.unit("PSA").heat_into_unit_j as f64 / HOUR_S;
    let cold_k = super::refinery::reformer_drums()[2].kelvin;
    let hot: Curve<'_> = Box::new(kerosene);
    let gas: Curve<'_> = Box::new(|heat_w| Ok(cold_k + (COOLED_K - cold_k) * (heat_w / gas_w)));
    let four = meet(&hot, &gas, gas_w.min(kerosene_w))?;
    Ok(Warmth {
        passed: [one, two, three, four],
        rest: [
            (left_w, reformate.between_k[1]),
            (light.heat_w - three.heat_w, light.between_k[1]),
            (gas_w - four.heat_w, COOLED_K),
        ],
    })
}
