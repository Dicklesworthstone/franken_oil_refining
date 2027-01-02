//! A crude as a refinery takes it: cuts that boil one after another, what each of them holds, and the boiling curve. Two crudes in one tank make a third.
//!
//! **Mixing is ideal.** Weights add up, and so do volumes and everything the cuts hold. Real crudes shrink a little when they mix, and heavy ones can drop
//! asphaltenes in light ones. Neither is known here: [`crate::compat`] screens for the second.
//! Twelve measured blends missed this rule by more than was allowed (`tests/crude_blends.rs`), so nothing measured supports it yet.

use crate::viscosity;
use std::cmp::Ordering;

/// What is known of what a heavy cut holds, in the order of [`Cut::holds`].
pub const HELD: [&str; 6] = [
    "hydrogen",
    "sulfur",
    "nitrogen",
    "vanadium",
    "carbon_residue",
    "nickel",
];
/// Where the viscosities of a cut are known, °C: 140 and 210 °F, at which assays measure heavy oils. The order is that of [`Cut::runs`].
pub const RUNS_C: [f64; 2] = [60.0, 178.0 / 1.8];
/// Shares may miss one by the last digits of a sum. So may a curve its end, the weights their whole, and a cut the end of its neighbor in °C.
const ROUNDING: f64 = 1e-9;

/// What boils between two temperatures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub from_c: f64,
    pub to_c: f64,
    /// In 100 of the crude. Nothing, where a crude holds none of what others do.
    pub weight: f64,
    pub gravity: f64,
    /// In 100 of the cut: [`HELD`]. All zero where nobody measured any.
    pub holds: [f64; HELD.len()],
    /// Paraffins, naphthenes and aromatics in 100 of a naphtha.
    pub groups: Option<[f64; 3]>,
    /// How thick the cut runs at [`RUNS_C`], mm²/s. Nothing where nobody measured it.
    pub runs: [Option<f64>; RUNS_C.len()],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crude {
    name: String,
    gravity: f64,
    cuts: Vec<Cut>,
    curve: Vec<[f64; 2]>,
    sodium_ppm: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CrudeError {
    /// Not finite, or not above zero where it has to be.
    OutsideRange,
    /// Cuts that do not follow one another, or a curve that does not rise from nothing to the whole.
    Unordered,
    /// The cuts do not add up to 100.
    NotWhole { weight: f64 },
    /// Shares below zero, or that do not add up to one.
    Shares,
    /// Crudes that were cut at other temperatures, or of which other things are known, cannot be mixed cut by cut. Tells the first such cut.
    Unlike { cut: usize },
}

impl CrudeError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Unordered | Self::NotWhole { .. } | Self::Unlike { .. } => Some(105),
            Self::OutsideRange | Self::Shares => None,
        }
    }
}

impl std::fmt::Display for CrudeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CrudeError {}

impl Cut {
    fn check(&self) -> Result<(), CrudeError> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let not_below = |value: f64| value.is_finite() && value >= 0.0;
        let good = self.from_c.is_finite()
            && self.to_c.is_finite()
            && not_below(self.weight)
            && positive(self.gravity)
            && self.holds.into_iter().all(not_below)
            && self.groups.into_iter().flatten().all(not_below)
            && self
                .runs
                .into_iter()
                .flatten()
                .all(|cst| viscosity::index(cst).is_ok());
        if !good {
            Err(CrudeError::OutsideRange)
        } else if self.from_c < self.to_c {
            Ok(())
        } else {
            Err(CrudeError::Unordered)
        }
    }
}

impl Crude {
    /// `gravity`: the whole crude's, as it was measured. `curve`: °C and the share of the weight that boils below, from nothing to the whole.
    pub fn new(
        name: impl Into<String>,
        gravity: f64,
        cuts: Vec<Cut>,
        curve: Vec<[f64; 2]>,
    ) -> Result<Self, CrudeError> {
        cuts.iter().try_for_each(Cut::check)?;
        let numbers = curve.iter().flatten().chain([&gravity]);
        if !numbers.into_iter().all(|value| value.is_finite()) || gravity <= 0.0 {
            return Err(CrudeError::OutsideRange);
        }
        let follow = cuts
            .windows(2)
            .all(|two| two[0].to_c <= two[1].from_c + ROUNDING);
        let rises = curve
            .windows(2)
            .all(|two| two[0][0] < two[1][0] && two[0][1] <= two[1][1]);
        let whole = curve.len() > 1
            && curve[0][1] == 0.0
            && (curve[curve.len() - 1][1] - 1.0).abs() <= ROUNDING;
        if cuts.is_empty() || !(follow && rises && whole) {
            return Err(CrudeError::Unordered);
        }
        let weight: f64 = cuts.iter().map(|cut| cut.weight).sum();
        if (weight / 100.0 - 1.0).abs() > ROUNDING {
            return Err(CrudeError::NotWhole { weight });
        }
        Ok(Self {
            name: name.into(),
            gravity,
            cuts,
            curve,
            sodium_ppm: None,
        })
    }

    /// Sodium in a million parts of the whole crude, by weight. It comes with the water of the field, and nearly all of it is salt.
    pub fn with_sodium(self, ppm: f64) -> Result<Self, CrudeError> {
        if !(0.0..1e6).contains(&ppm) {
            return Err(CrudeError::OutsideRange);
        }
        Ok(Self {
            sodium_ppm: Some(ppm),
            ..self
        })
    }

    /// Nothing where nobody measured it, in one crude of a mixture or in the whole.
    pub fn sodium_ppm(&self) -> Option<f64> {
        self.sodium_ppm
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The whole crude's, as measured. In a mixture the volumes add up.
    pub fn gravity(&self) -> f64 {
        self.gravity
    }

    pub fn cuts(&self) -> &[Cut] {
        &self.cuts
    }

    pub fn curve(&self) -> &[[f64; 2]] {
        &self.curve
    }

    /// The share of the crude's weight that has boiled at a temperature, in a straight line between the points of the curve.
    pub fn boiled(&self, at_c: f64) -> f64 {
        let last = self.curve.len() - 1;
        let i = self
            .curve
            .partition_point(|point| point[0] <= at_c)
            .clamp(1, last);
        let [[from, low], [to, high]] = [self.curve[i - 1], self.curve[i]];
        low + (high - low) * (at_c - from) / (to - from)
    }

    /// A mixture by weight. A crude with the share of one comes out as it was, to the last digit.
    pub fn mixed(name: impl Into<String>, parts: &[(&Crude, f64)]) -> Result<Self, CrudeError> {
        let shares: f64 = parts.iter().map(|part| part.1).sum();
        if !(parts.iter().all(|part| part.1 >= 0.0) && (shares - 1.0).abs() <= ROUNDING) {
            return Err(CrudeError::Shares);
        }
        let there: Vec<_> = parts.iter().copied().filter(|part| part.1 > 0.0).collect();
        let first = there[0].0;
        if there.len() == 1 {
            return Ok(first.clone());
        }
        let cuts = (0..first.cuts.len())
            .map(|i| mixed_cut(i, &there))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some((other, _)) = there.iter().find(|(c, _)| c.cuts.len() != cuts.len()) {
            let cut = other.cuts.len().min(cuts.len());
            return Err(CrudeError::Unlike { cut });
        }
        let volume: f64 = there.iter().map(|(crude, s)| s / crude.gravity).sum();
        let sodium = there.iter().map(|(crude, s)| Some(s * crude.sodium_ppm?));
        Ok(Self {
            sodium_ppm: sodium.sum(),
            ..Self::new(name, 1.0 / volume, cuts, mixed_curve(&there))?
        })
    }
}

/// One cut of all crudes together. Only the ends of the last ones may differ, because no assay measures where a crude ends.
fn mixed_cut(i: usize, parts: &[(&Crude, f64)]) -> Result<Cut, CrudeError> {
    let unlike = CrudeError::Unlike { cut: i };
    let mut cuts = Vec::with_capacity(parts.len());
    for (crude, share) in parts {
        let cut = crude.cuts.get(i).ok_or(unlike)?;
        cuts.push((*cut, share * cut.weight, i + 1 == crude.cuts.len()));
    }
    let (first, _, ends) = cuts[0];
    let same = |(cut, _, last): &(Cut, f64, bool)| {
        cut.from_c == first.from_c
            && *last == ends
            && (cut.to_c == first.to_c || ends)
            && cut.groups.is_some() == first.groups.is_some()
    };
    if !cuts.iter().all(same) {
        return Err(unlike);
    }
    let weight: f64 = cuts.iter().map(|(_, weight, _)| weight).sum();
    if weight == 0.0 {
        return Ok(first);
    }
    let volume: f64 = cuts.iter().map(|(cut, w, _)| w / cut.gravity).sum();
    // A mixture runs as its parts do, if all of them were measured.
    let runs = |at: usize| {
        let there = cuts.iter().filter(|(_, weight, _)| *weight > 0.0);
        let parts: Option<Vec<_>> = there
            .map(|(cut, weight, _)| cut.runs[at].map(|cst| [*weight, cst]))
            .collect();
        parts
            .map(|parts| viscosity::mixed(&parts).map_err(|_| CrudeError::OutsideRange))
            .transpose()
    };
    let runs = [runs(0)?, runs(1)?];
    let by_weight = |of: &dyn Fn(&Cut) -> f64| {
        let held: f64 = cuts.iter().map(|(cut, w, _)| w * of(cut)).sum();
        held / weight
    };
    Ok(Cut {
        from_c: first.from_c,
        to_c: cuts
            .iter()
            .map(|(cut, ..)| cut.to_c)
            .fold(first.to_c, f64::max),
        weight,
        gravity: weight / volume,
        holds: std::array::from_fn(|what| by_weight(&|cut| cut.holds[what])),
        groups: first.groups.map(|_| {
            std::array::from_fn(|group| by_weight(&|cut| cut.groups.map_or(0.0, |g| g[group])))
        }),
        runs,
    })
}

/// Of each temperature that one of the curves knows, what has boiled of all.
fn mixed_curve(parts: &[(&Crude, f64)]) -> Vec<[f64; 2]> {
    let mut at: Vec<f64> = parts
        .iter()
        .flat_map(|(crude, _)| crude.curve.iter().map(|point| point[0]))
        .collect();
    at.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    at.dedup();
    let mut under = 0.0;
    let boiled = |c: f64| {
        let each = |(crude, share): &(&Crude, f64)| share * crude.boiled(c).clamp(0.0, 1.0);
        // The last digit of a sum may fall where nothing boils.
        under = parts.iter().map(each).sum::<f64>().clamp(under, 1.0);
        [c, under]
    };
    at.into_iter().map(boiled).collect()
}
