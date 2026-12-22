//! Charge the actual measured bottoms through the delayed coker (§17.5, §18.8).
//!
//! The sharp cut supplies atoms for one interval. CCR is a separate property
//! of that cut. Weighing the apportioned CHNS products sets both the saleable
//! masses and the coke handling load. Only CHNS is modeled.

use super::{
    CokeRateBasis, CokerElementsUmol, CokerError, CokerStepInput, CokerStepOutput,
    DelayedCokerL1Card,
};
use crate::slate::CrudeParcel;
use forl_stream::{AtomicWeights, ElementInventory, InventoryError};
use forl_types::{Digest32, Encoder, HostScope, SimDurationNs, TimeRefusal};

/// The entire bottoms parcel is charged over this physical interval.
/// Feed rate and element inventories cannot be independently overridden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CokerOperation {
    pub duration: SimDurationNs,
    pub ccr_wt_pct: f64,
    pub fot_k: f64,
    pub drum_pressure_barg: f64,
    pub recycle_frac: f64,
    pub drum_pairs: u8,
    pub fill_hours: i64,
}

#[derive(Debug, Eq, PartialEq)]
pub enum CokerParcelError {
    Time(TimeRefusal),
    MissingHydrocarbon,
    UnsupportedBottoms {
        oxygen_umol: i64,
        nickel_umol: i64,
        vanadium_umol: i64,
        ash_ug: i64,
        organic_chlorine_nmol: i64,
    },
    Inventory(InventoryError),
    Model(CokerError),
    Unbalanced,
    CokeCapacityExceeded {
        actual_fg: i128,
        maximum_fg: i128,
    },
}

impl CokerParcelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Time(_) => Some(TimeRefusal::CODE),
            Self::MissingHydrocarbon | Self::UnsupportedBottoms { .. } => Some(106),
            Self::Unbalanced | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::Inventory(_) => None,
            Self::Model(error) => error.refusal_code(),
            Self::CokeCapacityExceeded { .. } => Some(111),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Time(error) => Some(error.subcase()),
            _ => None,
        }
    }

    /// `forl-types` detects a time refusal; this crate only relays it.
    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Time(_) => TimeRefusal::RAISER,
            _ => "forl-unitops",
        }
    }
}

/// Immutable products tied to the assay, cut, operating point, coker
/// configuration and actual atomic weights.
#[derive(Clone, Debug, PartialEq)]
pub struct CokerParcelRun {
    parcel: Digest32,
    revision: Digest32,
    weights: Digest32,
    operation: CokerOperation,
    output: CokerStepOutput,
    feed_fg: i128,
    coke_fg: i128,
    gas_fg: i128,
    naphtha_fg: i128,
    gas_oil_fg: i128,
    digest: Digest32,
}

impl CokerParcelRun {
    pub fn parcel_digest(&self) -> Digest32 {
        self.parcel
    }
    pub fn revision_digest(&self) -> Digest32 {
        self.revision
    }
    pub fn weights_digest(&self) -> Digest32 {
        self.weights
    }
    pub fn operation(&self) -> CokerOperation {
        self.operation
    }
    pub fn output(&self) -> &CokerStepOutput {
        &self.output
    }
    pub fn feed_fg(&self) -> i128 {
        self.feed_fg
    }
    pub fn coke_fg(&self) -> i128 {
        self.coke_fg
    }
    pub fn gas_fg(&self) -> i128 {
        self.gas_fg
    }
    pub fn naphtha_fg(&self) -> i128 {
        self.naphtha_fg
    }
    pub fn gas_oil_fg(&self) -> i128 {
        self.gas_oil_fg
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn generation_scope(&self) -> HostScope {
        HostScope::OneHost
    }
}

fn mass_fg(weights: &AtomicWeights, stock: CokerElementsUmol) -> Result<i128, CokerParcelError> {
    let mut elements = ElementInventory::default();
    for (z, amount) in [(6, stock.c), (1, stock.h), (16, stock.s), (7, stock.n)] {
        if amount < 0 {
            return Err(CokerParcelError::Unbalanced);
        }
        elements.atoms_nmol[z] = amount
            .checked_mul(1000)
            .ok_or(CokerParcelError::Inventory(InventoryError::Overflow))?;
    }
    weights
        .mass_fg(&elements)
        .map_err(CokerParcelError::Inventory)
}

// floor(kg/s × ns × 10^9) in fg, capped at the largest representable mass.
// Multiplying the 53-bit significand by positive i64 nanoseconds fits u128.
// The final decimal factor can require 146 bits. Retain the low 64-bit word
// through the shift so a one-fg overload cannot disappear in f64 rounding.
fn handling_limit_fg(rate: f64, duration: SimDurationNs) -> i128 {
    debug_assert!(rate.is_finite() && rate > 0.0 && duration.0 > 0);
    let bits = rate.to_bits();
    let exponent = (bits >> 52) as i32;
    if exponent == 0 {
        return 0; // Even the largest interval times a subnormal rate is below 1 fg.
    }
    let mantissa = (1u64 << 52) | (bits & ((1u64 << 52) - 1));
    let product = u128::from(mantissa) * duration.0 as u128;
    let shift = 1075 - exponent;
    const SCALE: u128 = 1_000_000_000;
    const MASK: u128 = u64::MAX as u128;
    let capacity = if shift <= 0 {
        1u128
            .checked_shl((-shift) as u32)
            .and_then(|v| v.checked_mul(product))
            .and_then(|v| v.checked_mul(SCALE))
    } else {
        let low = (product & MASK) * SCALE;
        let high = (product >> 64) * SCALE + (low >> 64);
        if shift >= 64 {
            Some(high.checked_shr((shift - 64) as u32).unwrap_or(0))
        } else {
            high.checked_mul(1u128 << (64 - shift))
                .and_then(|v| v.checked_add((low & MASK) >> shift))
        }
    };
    capacity
        .and_then(|v| i128::try_from(v).ok())
        .unwrap_or(i128::MAX)
}

impl DelayedCokerL1Card {
    /// Charge all bottoms. The caller routes the separate overhead pool.
    /// Uncharacterized contaminants refuse before material is processed.
    pub fn process_bottoms(
        &self,
        parcel: &CrudeParcel,
        weights: &AtomicWeights,
        op: CokerOperation,
    ) -> Result<CokerParcelRun, CokerParcelError> {
        use CokerParcelError::*;
        if op.duration.0 <= 0 {
            return Err(Time(TimeRefusal::NonPositivePeriod));
        }
        let bottoms = parcel.bottoms();
        let [c, h, s, n, oxygen_umol, nickel_umol, vanadium_umol] = bottoms.bulk_umol;
        if [
            oxygen_umol,
            nickel_umol,
            vanadium_umol,
            bottoms.ash_ug,
            bottoms.organic_chlorine_nmol,
        ] != [0; 5]
        {
            return Err(UnsupportedBottoms {
                oxygen_umol,
                nickel_umol,
                vanadium_umol,
                ash_ug: bottoms.ash_ug,
                organic_chlorine_nmol: bottoms.organic_chlorine_nmol,
            });
        }
        if c <= 0 || h <= 0 {
            return Err(MissingHydrocarbon);
        }
        let feed = CokerElementsUmol {
            c: i128::from(c),
            h: i128::from(h),
            s: i128::from(s),
            n: i128::from(n),
        };
        let feed_fg = mass_fg(weights, feed)?;
        let step_seconds = op.duration.0 as f64 / 1e9;
        let rate = |fg: i128| (fg as f64 / 1e18) / step_seconds;
        let input = CokerStepInput {
            feed_kg_s: rate(feed_fg),
            ccr_wt_pct: op.ccr_wt_pct,
            fot_k: op.fot_k,
            drum_pressure_barg: op.drum_pressure_barg,
            recycle_frac: op.recycle_frac,
            drum_pairs: op.drum_pairs,
            fill_hours: op.fill_hours,
            step_seconds,
            feed_c_umol: feed.c,
            feed_h_umol: feed.h,
            feed_s_umol: feed.s,
            feed_n_umol: feed.n,
        };
        let mut output = self
            .project(&input, CokeRateBasis::WeighedParcel)
            .map_err(Model)?;
        if output.total_elements() != feed {
            return Err(Unbalanced);
        }
        let coke_fg = mass_fg(weights, output.coke_lump)?;
        let gas_fg = mass_fg(weights, output.gas)?;
        let naphtha_fg = mass_fg(weights, output.naphtha)?;
        let gas_oil_fg = mass_fg(weights, output.gas_oil)?;
        // Nonnegative, disjoint partitions of the checked feed inventory.
        if coke_fg + gas_fg + naphtha_fg + gas_oil_fg != feed_fg {
            return Err(Unbalanced);
        }
        let maximum_fg = handling_limit_fg(self.max_coke_handling_kg_s, op.duration);
        if coke_fg > maximum_fg {
            return Err(CokeCapacityExceeded {
                actual_fg: coke_fg,
                maximum_fg,
            });
        }
        output.coke_kg_s = rate(coke_fg);

        let mut identity = Encoder::new();
        identity.field(parcel.digest().as_bytes());
        identity.field(weights.digest().as_bytes());
        identity.field(output.card_id.as_bytes());
        identity.field(&op.duration.0.to_le_bytes());
        identity.field(&[op.drum_pairs]);
        identity.field(&op.fill_hours.to_le_bytes());
        let composition = self.coke_composition;
        for value in [
            op.ccr_wt_pct,
            op.fot_k,
            op.drum_pressure_barg,
            op.recycle_frac,
            composition.atomic_h_to_c,
            composition.sulfur_to_coke_frac,
            composition.nitrogen_to_coke_frac,
            composition.metals_and_ash_wt_frac,
            self.max_coke_handling_kg_s,
            self.max_furnace_duty_kw,
            self.furnace_duty_kj_per_kg,
        ] {
            identity.field(&value.to_bits().to_le_bytes());
        }
        for stock in [output.coke_lump, output.gas, output.naphtha, output.gas_oil] {
            for amount in [stock.c, stock.h, stock.s, stock.n] {
                identity.field(&amount.to_le_bytes());
            }
        }
        Ok(CokerParcelRun {
            parcel: parcel.digest(),
            revision: parcel.revision_digest(),
            weights: weights.digest(),
            operation: op,
            output,
            feed_fg,
            coke_fg,
            gas_fg,
            naphtha_fg,
            gas_oil_fg,
            digest: Digest32::of("forl.coker.parcel.provisional.v1", &identity.into_bytes()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_keeps_low_grains_on_long_intervals_and_extreme_binary_rates() {
        let duration = SimDurationNs(i64::MAX);
        let scaled = i128::from(duration.0) * 1_000_000_000;
        assert_eq!(handling_limit_fg(1.5, duration), scaled * 3 / 2);
        assert_eq!(handling_limit_fg(1.0 / 65536.0, duration), scaled / 65536);
        assert_eq!(handling_limit_fg(0.125, SimDurationNs(1)), 125_000_000);
        assert_eq!(handling_limit_fg(f64::from_bits(1), duration), 0);
        assert_eq!(handling_limit_fg(f64::MIN_POSITIVE, duration), 0);
        assert_eq!(handling_limit_fg(f64::MAX, duration), i128::MAX);
    }
}
