//! What a flare has to keep so that it burns what it gets (plan §19.5; BD-118.1).
//!
//! Steam at the tip draws in air and keeps the flame from smoking. Too much of it thins the gas until part of it leaves unburned. The rule for refineries
//! (40 CFR 63.670) therefore asks how much heat a cubic foot still holds once the steam is mixed in, and judges each quarter of an hour by itself. It also limits
//! how fast the gas may leave, for how long a flame may smoke, and wants a pilot flame at all times.
//!
//! The rule counts in British thermal units, in cubic feet at 68 °F and one atmosphere, and in feet. So does this module, and each name says its unit. The limits
//! themselves are data that the caller brings along (`forl_rulebook::flares`). One that is missing, or a pilot that nobody watches, makes a verdict
//! [`Verdict::Unknown`], which is not [`Verdict::Kept`].
//!
//! How much of the gas burns is not calculated here. Marathon's flare in Detroit was measured in 2010, and its own gas burned to 96.7% or more in every run that
//! kept the limit and to 95.2% or less in every run that did not. Gas rich in propylene burned to 91.5% only although it kept it (`tests/bd_118_1.rs`).
//!
//! Left out: flares that open stage by stage under pressure, which have rules of their own, and the way of counting that looks one block back (63.670(m)(2)).

use crate::network::limits::{LimitUse, Origin};
use forl_qty::det;
use forl_stream::{ComponentIx, MaterialAmount, StreamInventory};
use std::collections::BTreeMap;

/// Cubic feet of a pound-mole of gas. numbers: published (40 CFR 63.670(i)(2))
pub const SCF_LB_MOL: f64 = 385.3;
/// Grams in a pound. numbers: exact
const POUND_G: f64 = 453.592_37;
/// Minutes that are judged together.
pub const BLOCK: usize = 15;
/// Seconds in them. numbers: exact
const BLOCK_S: f64 = 900.0;
/// Two hours, in which a flame may smoke for a few minutes.
const SMOKE_WINDOW: usize = 120;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FlareError {
    /// 902: a heating value, a tip or a flow that is no such number.
    Invalid(&'static str),
    /// 106: nobody said what this component gives when it burns.
    NoHeatingValue(ComponentIx),
}

impl FlareError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Invalid(_) => Some(902),
            Self::NoHeatingValue(_) => Some(106),
        }
    }
}

impl std::fmt::Display for FlareError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(what) => write!(f, "{what} is no number that a flare can have"),
            Self::NoHeatingValue(ix) => write!(f, "no heating value is known for {ix:?}"),
        }
    }
}

impl std::error::Error for FlareError {}

fn amount(what: &'static str, value: f64) -> Result<f64, FlareError> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(FlareError::Invalid(what))
    }
}

/// What a cubic foot of each component gives when it burns, Btu/scf, its water leaving as vapor. A gas that does not burn stands here with zero.
#[derive(Clone, Debug, PartialEq)]
pub struct HeatingValues(BTreeMap<ComponentIx, f64>);

impl HeatingValues {
    pub fn new(values: impl IntoIterator<Item = (ComponentIx, f64)>) -> Result<Self, FlareError> {
        let checked = values.into_iter();
        let checked = checked.map(|(ix, btu)| Ok((ix, amount("a heating value", btu)?)));
        checked.collect::<Result<_, _>>().map(Self)
    }
}

/// Some gas, and the heat that it gives when it burns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gas {
    pub scf: f64,
    pub btu: f64,
}

impl Gas {
    /// # Errors
    ///
    /// [`FlareError::NoHeatingValue`] for a component that `values` does not name, and for an oil that has no molecules.
    pub fn of(stream: &StreamInventory, values: &HeatingValues) -> Result<Self, FlareError> {
        let mut all = Self::default();
        for (ix, amount) in stream.rows().iter() {
            let (Some(btu), MaterialAmount::Species { umol, carry_nmol }) =
                (values.0.get(ix), amount)
            else {
                return Err(FlareError::NoHeatingValue(*ix));
            };
            let mol = *umol as f64 * 1e-6 + f64::from(*carry_nmol) * 1e-9;
            let scf = mol / POUND_G * SCF_LB_MOL;
            all.scf += scf;
            all.btu += scf * btu;
        }
        Ok(all)
    }

    /// Heat in a cubic foot. `None`: there is no gas.
    pub fn btu_scf(&self) -> Option<f64> {
        (self.scf > 0.0).then(|| self.btu / self.scf)
    }

    /// So many times as much of the same gas.
    pub fn times(self, share: f64) -> Self {
        Self {
            scf: self.scf * share,
            btu: self.btu * share,
        }
    }

    /// The most steam, scf, that still leaves `limit` Btu in a cubic foot. Zero if the gas alone has less.
    pub fn most_steam_scf(&self, limit: f64) -> f64 {
        (self.btu / limit - self.scf).max(0.0)
    }

    /// The gas of `btu_scf` that has to be burned along, scf, so that a cubic foot with so much steam in it keeps `limit`. `None` if that gas has too little heat.
    pub fn supplement_scf(&self, steam_scf: f64, btu_scf: f64, limit: f64) -> Option<f64> {
        let short = limit * (self.scf + steam_scf) - self.btu;
        match short > 0.0 {
            false => Some(0.0),
            true => (btu_scf > limit).then(|| short / (btu_scf - limit)),
        }
    }
}

impl std::ops::Add for Gas {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            scf: self.scf + other.scf,
            btu: self.btu + other.btu,
        }
    }
}

/// What happened in one minute. Pilot gas is not part of the vent gas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Minute {
    pub vent: Gas,
    pub steam_scf: f64,
    /// Air that is mixed in before the flame, and air that is blown around it.
    pub premixed_air_scf: f64,
    pub perimeter_air_scf: f64,
    /// Did a pilot flame burn, and was smoke to be seen? `None`: nobody looked.
    pub pilot: Option<bool>,
    pub smoke: Option<bool>,
}

/// The rule's numbers. `None`: nobody said which one holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limits {
    /// The least heat in a cubic foot of gas with steam and premixed air, Btu/scf.
    pub zone_btu_scf: Option<f64>,
    /// The least heat for a square foot where air is blown around the flame, Btu/ft².
    pub dilution_btu_ft2: Option<f64>,
    /// Below the first velocity any gas may leave, ft/s. Up to the second one it takes a gas with enough heat.
    pub tip_ft_s: Option<[f64; 2]>,
    /// Minutes of smoke in any two hours.
    pub smoke_minutes: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flare {
    tip_ft2: f64,
    smokeless_scf_min: Option<f64>,
    limits: Limits,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    /// The rule asks nothing here, for the reason given.
    NotAsked(&'static str),
    /// What is missing before anybody can say.
    Unknown(&'static str),
    Kept(LimitUse),
    Broken(LimitUse),
}

impl Verdict {
    fn on(limit: LimitUse) -> Self {
        if limit.holds() {
            Self::Kept(limit)
        } else {
            Self::Broken(limit)
        }
    }

    pub fn limit(&self) -> Option<&LimitUse> {
        match self {
            Self::Kept(limit) | Self::Broken(limit) => Some(limit),
            _ => None,
        }
    }
}

/// The verdicts on one quarter of an hour.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// Heat in the mixed gas, heat around it, velocity, minutes without a pilot flame, minutes of smoke.
    pub zone: Verdict,
    pub dilution: Verdict,
    pub tip: Verdict,
    pub pilot: Verdict,
    pub smoke: Verdict,
}

impl Block {
    pub fn verdicts(&self) -> [&Verdict; 5] {
        [
            &self.zone,
            &self.dilution,
            &self.tip,
            &self.pilot,
            &self.smoke,
        ]
    }

    /// For the report of the unit: a name, a value and a range for each limit that was looked at.
    pub fn limits(&self) -> impl Iterator<Item = &LimitUse> {
        self.verdicts().into_iter().filter_map(Verdict::limit)
    }
}

fn permit(name: &'static str, variable: &'static str, value: f64, range: [f64; 2]) -> LimitUse {
    LimitUse::new(Origin::Permit, name, variable, value, range)
}

/// The fastest that a gas with so much heat may leave, ft/s. numbers: published (40 CFR 63.670(d)(2): both constants)
pub fn fastest_ft_s(btu_scf: f64, [slow, fast]: [f64; 2]) -> f64 {
    let law = det::exp(std::f64::consts::LN_10 * (btu_scf + 1_212.0) / 850.0);
    law.min(fast).max(slow)
}

impl Flare {
    /// `tip_ft2` is the area through which gas leaves. Above `smokeless_scf_min` the flare is not built to burn without smoke, and neither its velocity nor its smoke
    /// is asked for.
    pub fn new(
        tip_ft2: f64,
        smokeless_scf_min: Option<f64>,
        limits: Limits,
    ) -> Result<Self, FlareError> {
        if amount("the area of the tip", tip_ft2)? == 0.0 {
            return Err(FlareError::Invalid("the area of the tip"));
        }
        if let Some(most) = smokeless_scf_min {
            amount("the smokeless capacity", most)?;
        }
        Ok(Self {
            tip_ft2,
            smokeless_scf_min,
            limits,
        })
    }

    /// The diameter of a round hole as large as the tip's.
    pub fn diameter_ft(&self) -> f64 {
        2.0 * (self.tip_ft2 / std::f64::consts::PI).sqrt()
    }

    /// The quarters of an hour from midnight on. `minutes` begins at midnight, and a last quarter that is not complete is not judged.
    pub fn judge(&self, minutes: &[Minute]) -> Result<Vec<Block>, FlareError> {
        for one in minutes {
            for flow in [
                one.vent.scf,
                one.vent.btu,
                one.steam_scf,
                one.premixed_air_scf,
                one.perimeter_air_scf,
            ] {
                amount("a flow", flow)?;
            }
        }
        // How long the gas flowed without a break, by minute.
        let mut flowing = vec![0; minutes.len()];
        let mut start = 0;
        for run in minutes.chunk_by(|a, b| (a.vent.scf > 0.0) == (b.vent.scf > 0.0)) {
            let end = start + run.len();
            if run[0].vent.scf > 0.0 {
                flowing[start..end].fill(run.len());
            }
            start = end;
        }
        let blocks = minutes.len() / BLOCK;
        Ok((0..blocks)
            .map(|block| self.block(minutes, &flowing, block * BLOCK))
            .collect())
    }

    fn block(&self, minutes: &[Minute], flowing: &[usize], start: usize) -> Block {
        let of = &minutes[start..start + BLOCK];
        let sum = |flow: fn(&Minute) -> f64| of.iter().map(flow).sum::<f64>();
        let vent = of.iter().fold(Gas::default(), |sum, one| sum + one.vent);
        let Some(btu_scf) = vent.btu_scf() else {
            let none = || Verdict::NotAsked("no gas came");
            return Block {
                zone: none(),
                dilution: none(),
                tip: none(),
                pilot: none(),
                smoke: none(),
            };
        };
        let long = flowing[start..start + BLOCK]
            .iter()
            .any(|run| *run >= BLOCK);
        let smokeless = self.smokeless_scf_min.map(|most| most * BLOCK as f64);
        let smokeless = smokeless.map(|most| vent.scf < most);
        let mixed = vent.scf + sum(|one| one.steam_scf) + sum(|one| one.premixed_air_scf);
        let around = sum(|one| one.perimeter_air_scf);
        let asked = |limit: Option<f64>, name, unit, value: f64| match limit {
            _ if !long => Verdict::NotAsked("the gas came for less than 15 minutes"),
            None => Verdict::Unknown("no limit is given"),
            Some(least) => Verdict::on(permit(name, unit, value, [least, f64::INFINITY])),
        };
        Block {
            zone: asked(
                self.limits.zone_btu_scf,
                "nhv-cz",
                "heat in a cubic foot of the gas with its steam and air (Btu/scf)",
                vent.btu / mixed,
            ),
            dilution: if around == 0.0 {
                Verdict::NotAsked("no air is blown around the flame")
            } else {
                asked(
                    self.limits.dilution_btu_ft2,
                    "nhv-dil",
                    "heat in the gas with all air for the tip's width (Btu/ft²)",
                    vent.btu * self.diameter_ft() / (mixed + around),
                )
            },
            tip: match (self.limits.tip_ft_s, smokeless) {
                _ if !long => Verdict::NotAsked("the gas came for less than 15 minutes"),
                (_, Some(false)) => Verdict::NotAsked("more gas than can burn without smoke"),
                (None, _) => Verdict::Unknown("no limit is given"),
                (Some(limits), _) => {
                    let verdict = Verdict::on(permit(
                        "tip-velocity",
                        "velocity at the tip (ft/s)",
                        vent.scf / (self.tip_ft2 * BLOCK_S),
                        // The velocity has to stay below the limit, and a range holds its ends.
                        [0.0, fastest_ft_s(btu_scf, limits).next_down()],
                    ));
                    // A velocity below the limit is right whether the rule asks for it or not.
                    match (verdict, smokeless) {
                        (Verdict::Broken(_), None) => {
                            Verdict::Unknown("how much gas can burn without smoke")
                        }
                        (verdict, _) => verdict,
                    }
                }
            },
            pilot: self.pilot(of),
            smoke: self.smoke(minutes, start, smokeless),
        }
    }

    /// A quarter of an hour in which one minute passes without a pilot flame, while gas comes, breaks the rule.
    fn pilot(&self, of: &[Minute]) -> Verdict {
        let mut out = 0.0;
        let mut unseen = false;
        for one in of.iter().filter(|one| one.vent.scf > 0.0) {
            match one.pilot {
                Some(true) => {}
                Some(false) => out += 1.0,
                None => unseen = true,
            }
        }
        if out == 0.0 && unseen {
            return Verdict::Unknown("whether a pilot flame burned");
        }
        let unit = "minutes without a pilot flame";
        Verdict::on(permit("pilot-out", unit, out, [0.0, 0.0]))
    }

    /// The most minutes of smoke in the two hours before any minute of this quarter.
    fn smoke(&self, minutes: &[Minute], start: usize, smokeless: Option<bool>) -> Verdict {
        let (most, smokeless) = match (self.limits.smoke_minutes, smokeless) {
            (_, Some(false)) => {
                return Verdict::NotAsked("more gas than can burn without smoke");
            }
            (None, _) => return Verdict::Unknown("no limit is given"),
            (_, None) => return Verdict::Unknown("how much gas can burn without smoke"),
            (Some(most), Some(true)) => (most, self.smokeless_scf_min),
        };
        let asked = |one: &&Minute| one.vent.scf > 0.0 && Some(one.vent.scf) < smokeless;
        let seen = |last: usize| {
            let from = (last + 1).saturating_sub(SMOKE_WINDOW);
            let window = minutes[from..=last].iter().filter(asked);
            window.fold((0.0, false), |(smoke, unseen), one| match one.smoke {
                Some(true) => (smoke + 1.0, unseen),
                Some(false) => (smoke, unseen),
                None => (smoke, true),
            })
        };
        let all = (start..start + BLOCK).map(seen);
        let (smoke, unseen) = all.fold((0.0_f64, false), |a, b| (a.0.max(b.0), a.1 || b.1));
        if smoke <= most && unseen {
            return Verdict::Unknown("whether the flame smoked");
        }
        let unit = "minutes of smoke in two hours";
        Verdict::on(permit("visible-emissions", unit, smoke, [0.0, most]))
    }
}
