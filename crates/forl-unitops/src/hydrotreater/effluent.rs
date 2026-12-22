//! Effluent cooler integrity operating window for a physical water wash
//! (§18.2, §21.7). The wet-gas indicator is mol% NH₃ × mol% H₂S. The
//! downstream gas is screened; the inlet shows the untreated exposure.
//!
//! This development screen is neither an electrolyte calculation nor a damage
//! rate. A paired mole counts one NH₃ and one H₂S potentially available in
//! the rich liquid. No salt is created, no corrosion curve is supplied and
//! no equipment life or mechanical integrity signoff follows from the result.

use crate::sws::SwsSpecies;
use forl_basis::LayoutError;
use forl_stream::{ComponentIx, ComponentLayout, MaterialAmount, StreamInventory};
use forl_types::{Digest32, Encoder};
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// Exact inclusive maximum in the units of the monitored variable. A
/// diagnostic breach is reported; a critical breach refuses the proposed move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowLimit {
    pub numerator: u32,
    pub denominator: u32,
    pub critical: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GasExposure {
    pub total_nmol: u128,
    pub ammonia_nmol: u128,
    pub hydrogen_sulfide_nmol: u128,
    /// Empty gas has no mole percentages. These displays do not decide the limit.
    pub ammonia_mol_percent: Option<f64>,
    pub hydrogen_sulfide_mol_percent: Option<f64>,
    pub kp_mol_percent_squared: Option<f64>,
    pub exceeded: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WashReport {
    pub before: GasExposure,
    pub after: GasExposure,
    pub gas_limit: WindowLimit,
    pub injected_water_nmol: u128,
    /// Measured rich-liquid water, including any condensed inlet water.
    pub water_nmol: u128,
    pub captured_ammonia_nmol: u128,
    pub captured_hydrogen_sulfide_nmol: u128,
    pub paired_nmol: u128,
    /// min(NH₃, H₂S) / H₂O in the rich liquid. Undefined for an empty outlet.
    pub paired_per_water: Option<f64>,
    pub liquid_limit: Option<WindowLimit>,
    pub liquid_exceeded: bool,
}

#[derive(Debug, PartialEq)]
pub enum EffluentError {
    InvalidLimit,
    Binding(LayoutError),
    WrongSpecies(ComponentIx),
    DuplicateSpecies(ComponentIx),
    MissingGas(ComponentIx),
    LayoutMismatch,
    TraceInventory,
    UnexpectedComponent(ComponentIx),
    ImpureWashWater(ComponentIx),
    MissingLiquidWater,
    Unbalanced {
        component: ComponentIx,
        inlet_nmol: u128,
        outlet_nmol: u128,
    },
    Overflow,
    /// Includes both readings even when more than one window was exceeded.
    Critical(Box<WashReport>),
}

impl EffluentError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Critical(_) => Some(110),
            Self::Unbalanced { .. } | Self::Overflow => Some(102),
            Self::Binding(error) => error.refusal_code(),
            Self::InvalidLimit
            | Self::WrongSpecies(_)
            | Self::DuplicateSpecies(_)
            | Self::MissingGas(_) => Some(902),
            _ => Some(106),
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Binding(_) => "forl-basis",
            _ => "forl-unitops",
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Binding(error) => error.subcase(),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct EffluentWindow {
    layout: Digest32,
    species: SwsSpecies,
    gases: BTreeSet<ComponentIx>,
    gas_limit: WindowLimit,
    liquid_limit: Option<WindowLimit>,
}

// Compare a/b > c/d without forming the two products. Each inversion
// reverses order. The positive denominators decrease by Euclidean division.
fn above(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> bool {
    let mut direction = Ordering::Greater;
    loop {
        let order = (a / b).cmp(&(c / d));
        if order != Ordering::Equal {
            return order == direction;
        }
        let (r, s) = (a % b, c % d);
        if r == 0 || s == 0 {
            return r.cmp(&s) == direction;
        }
        (a, b, c, d) = (b, r, d, s);
        direction = direction.reverse();
    }
}

// Every accepted account is a defined species and the inventory admission
// invariant gives 0 ≤ 1000·umol + carry < 2^73.
fn amount(stream: &StreamInventory, ix: ComponentIx) -> Result<u128, EffluentError> {
    match stream.rows().get(&ix) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            u128::try_from(1000 * i128::from(*umol) + i128::from(*carry_nmol))
                .map_err(|_| EffluentError::Overflow)
        }
        _ => Err(EffluentError::UnexpectedComponent(ix)),
    }
}

impl EffluentWindow {
    /// The gas roster contains both reacting species and all diluents, including
    /// water when water vapor is admitted. The optional second limit is in
    /// paired moles per mole of liquid water. No default thresholds are inferred.
    pub fn new(
        layout: &ComponentLayout,
        species: SwsSpecies,
        gas_roster: impl IntoIterator<Item = ComponentIx>,
        gas_limit: WindowLimit,
        liquid_limit: Option<WindowLimit>,
    ) -> Result<Self, EffluentError> {
        use EffluentError::*;
        // x + y ≤ 100 mol% implies x·y ≤ 2,500 (mol%)².
        if gas_limit.denominator == 0
            || u64::from(gas_limit.numerator) > 2500 * u64::from(gas_limit.denominator)
            || liquid_limit.is_some_and(|limit| limit.denominator == 0)
        {
            return Err(InvalidLimit);
        }
        for (ix, name, formula) in [
            (species.water, "H2O", &[(1u8, 2u16), (8, 1)][..]),
            (species.ammonia, "NH3", &[(1u8, 3u16), (7, 1)][..]),
            (species.hydrogen_sulfide, "H2S", &[(1u8, 2u16), (16, 1)][..]),
        ] {
            let column = layout.bind_species(ix).map_err(Binding)?;
            if column.species.as_str() != name || column.atoms.as_ref() != formula {
                return Err(WrongSpecies(ix));
            }
        }
        let mut gases = BTreeSet::new();
        let mut names = BTreeSet::new();
        for ix in gas_roster {
            let name = layout.bind_species(ix).map_err(Binding)?.species;
            if (name.as_str() == "H2O" && ix != species.water)
                || !names.insert(name)
                || !gases.insert(ix)
            {
                return Err(DuplicateSpecies(ix));
            }
        }
        for ix in [species.ammonia, species.hydrogen_sulfide] {
            if !gases.contains(&ix) {
                return Err(MissingGas(ix));
            }
        }
        Ok(Self {
            layout: layout.digest(),
            species,
            gases,
            gas_limit,
            liquid_limit,
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }

    pub fn digest(&self) -> Digest32 {
        let mut id = Encoder::new();
        id.field(self.layout.as_bytes());
        for component in [
            self.species.water,
            self.species.hydrogen_sulfide,
            self.species.ammonia,
        ] {
            id.field(&component.0.to_le_bytes());
        }
        id.field(&(self.gases.len() as u64).to_le_bytes());
        for component in &self.gases {
            id.field(&component.0.to_le_bytes());
        }
        for limit in [Some(self.gas_limit), self.liquid_limit]
            .into_iter()
            .flatten()
        {
            id.field(&limit.numerator.to_le_bytes());
            id.field(&limit.denominator.to_le_bytes());
            id.field(&[u8::from(limit.critical)]);
        }
        Digest32::of("forl.hydrotreater.effluent-window.v1", &id.into_bytes())
    }

    fn exposure(&self, gas: &StreamInventory) -> Result<GasExposure, EffluentError> {
        let mut total = 0u128;
        for &ix in gas.rows().keys() {
            if !self.gases.contains(&ix) {
                return Err(EffluentError::UnexpectedComponent(ix));
            }
            total = total
                .checked_add(amount(gas, ix)?)
                .ok_or(EffluentError::Overflow)?;
        }
        let nh3 = amount(gas, self.species.ammonia)?;
        let h2s = amount(gas, self.species.hydrogen_sulfide)?;
        let percent = |n: u128| (total > 0).then(|| 100.0 * n as f64 / total as f64);
        let ammonia = percent(nh3);
        let sulfide = percent(h2s);
        // 10,000·D·NH₃ / total > N·total / H₂S. One nmol can change the
        // outcome even when the two displayed values are the same binary64.
        let exceeded = nh3 > 0
            && h2s > 0
            && above(
                10_000 * u128::from(self.gas_limit.denominator) * nh3,
                total,
                u128::from(self.gas_limit.numerator)
                    .checked_mul(total)
                    .ok_or(EffluentError::Overflow)?,
                h2s,
            );
        Ok(GasExposure {
            total_nmol: total,
            ammonia_nmol: nh3,
            hydrogen_sulfide_nmol: h2s,
            ammonia_mol_percent: ammonia,
            hydrogen_sulfide_mol_percent: sulfide,
            kp_mol_percent_squared: ammonia.zip(sulfide).map(|(x, y)| x * y),
            exceeded,
        })
    }

    /// Evaluate actual nonreactive wash ports on one interval. Pure wash
    /// makeup may be empty. Every molecule must be accounted for, including
    /// diluents absorbed by the water. A dry bypass leaves the gas test active.
    pub fn evaluate(
        &self,
        before_gas: &StreamInventory,
        wash_water: &StreamInventory,
        after_gas: &StreamInventory,
        rich_liquid: &StreamInventory,
    ) -> Result<WashReport, EffluentError> {
        use EffluentError::*;
        let water = self.species.water;
        for stream in [before_gas, wash_water, after_gas, rich_liquid] {
            if stream.layout_digest() != self.layout {
                return Err(LayoutMismatch);
            }
            if !stream.traces().is_empty() {
                return Err(TraceInventory);
            }
        }
        for &ix in wash_water.rows().keys() {
            if ix != water {
                return Err(ImpureWashWater(ix));
            }
        }
        for &ix in rich_liquid.rows().keys() {
            if ix != water && !self.gases.contains(&ix) {
                return Err(UnexpectedComponent(ix));
            }
        }
        let before = self.exposure(before_gas)?;
        let after = self.exposure(after_gas)?;
        for ix in self
            .gases
            .iter()
            .copied()
            .filter(|ix| *ix != water)
            .chain([water])
        {
            let inlet_nmol = amount(before_gas, ix)? + amount(wash_water, ix)?;
            let outlet_nmol = amount(after_gas, ix)? + amount(rich_liquid, ix)?;
            if inlet_nmol != outlet_nmol {
                return Err(Unbalanced {
                    component: ix,
                    inlet_nmol,
                    outlet_nmol,
                });
            }
        }
        let water_nmol = amount(rich_liquid, water)?;
        if water_nmol == 0 && !rich_liquid.rows().is_empty() {
            return Err(MissingLiquidWater);
        }
        let captured_ammonia_nmol = amount(rich_liquid, self.species.ammonia)?;
        let captured_hydrogen_sulfide_nmol = amount(rich_liquid, self.species.hydrogen_sulfide)?;
        let paired_nmol = captured_ammonia_nmol.min(captured_hydrogen_sulfide_nmol);
        let liquid_exceeded = self.liquid_limit.is_some_and(|limit| {
            paired_nmol * u128::from(limit.denominator) > water_nmol * u128::from(limit.numerator)
        });
        let report = WashReport {
            before,
            after,
            gas_limit: self.gas_limit,
            injected_water_nmol: amount(wash_water, water)?,
            water_nmol,
            captured_ammonia_nmol,
            captured_hydrogen_sulfide_nmol,
            paired_nmol,
            paired_per_water: (water_nmol > 0).then(|| paired_nmol as f64 / water_nmol as f64),
            liquid_limit: self.liquid_limit,
            liquid_exceeded,
        };
        if (after.exceeded && self.gas_limit.critical)
            || (liquid_exceeded && self.liquid_limit.is_some_and(|limit| limit.critical))
        {
            return Err(Critical(Box::new(report)));
        }
        Ok(report)
    }
}
