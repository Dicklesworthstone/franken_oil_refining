//! Characterized pressure-swing adsorption for hydrogen (§18.3, BD-117.1).
//!
//! Every admitted gas has its own product-recovery surface on the same pressure
//! and requested-purity grid. The requested purity selects a cycle; it never
//! manufactures a product composition. The actual integer product must meet
//! that purity after the existing exact apportioner has routed every species.

use crate::cdu::{CutCard, CutError, Draw, FeedAccount};
use crate::network::limits::{LimitUse, Origin};
use forl_balance::{ApportionmentError, ApportionmentReceipt};
use forl_stream::{
    ComponentIx, ComponentLayout, InventoryError, MaterialAmount, SplitError, StreamInventory,
};
use forl_types::{Digest32, Encoder};
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// An exact minimum hydrogen mole fraction, reduced to canonical integers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsaPurity {
    numerator: u64,
    denominator: u64,
}

impl PsaPurity {
    pub fn new(numerator: u64, denominator: u64) -> Result<Self, PsaError> {
        if numerator == 0 || numerator > denominator {
            return Err(PsaError::InvalidPurity);
        }
        let divisor = gcd(numerator, denominator);
        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    pub fn numerator(self) -> u64 {
        self.numerator
    }
    pub fn denominator(self) -> u64 {
        self.denominator
    }
    pub fn fraction(self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }

    pub fn accepts(self, hydrogen_nmol: u128, total_nmol: u128) -> bool {
        total_nmol > 0
            && hydrogen_nmol <= total_nmol
            && ratio_cmp(
                hydrogen_nmol,
                total_nmol,
                u128::from(self.numerator),
                u128::from(self.denominator),
            ) != Ordering::Less
    }
}

impl PartialOrd for PsaPurity {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PsaPurity {
    fn cmp(&self, other: &Self) -> Ordering {
        (u128::from(self.numerator) * u128::from(other.denominator))
            .cmp(&(u128::from(other.numerator) * u128::from(self.denominator)))
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Compare positive-denominator ratios without multiplying arbitrarily large
// inventories by the specification denominator. Continued-fraction inversion
// reverses the order at every step and terminates by Euclid's algorithm.
fn ratio_cmp(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut reverse = false;
    loop {
        let order = (a / b).cmp(&(c / d));
        if order != Ordering::Equal {
            return if reverse { order.reverse() } else { order };
        }
        let (r, s) = (a % b, c % d);
        if r == 0 || s == 0 {
            let order = r.cmp(&s);
            return if reverse { order.reverse() } else { order };
        }
        (a, b, c, d) = (b, r, d, s);
        reverse = !reverse;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PsaConditions {
    pub feed_pressure_pa: f64,
    pub requested_purity: PsaPurity,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PsaError {
    InvalidPurity,
    InvalidCurve,
    InvalidHydrogenBinding(ComponentIx),
    InvalidSpeciesBinding(ComponentIx),
    DuplicateSpecies(ComponentIx),
    MissingSpecies(ComponentIx),
    FeedContainsTraces,
    PressureOutsideDomain,
    PurityOutsideEnvelope,
    CapacityExceeded {
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    /// Exact routing weights have the existing apportioner's bounded u64 domain.
    GrainDomainExceeded(ComponentIx),
    EmptyHydrogenProduct,
    UnattainablePurity {
        hydrogen_nmol: u128,
        total_nmol: u128,
        requested: PsaPurity,
    },
    Inventory(InventoryError),
    Route(CutError),
}

impl PsaError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidPurity
            | Self::InvalidCurve
            | Self::InvalidHydrogenBinding(_)
            | Self::InvalidSpeciesBinding(_)
            | Self::DuplicateSpecies(_) => Some(902),
            Self::MissingSpecies(_) | Self::FeedContainsTraces | Self::PressureOutsideDomain => {
                Some(106)
            }
            Self::PurityOutsideEnvelope | Self::UnattainablePurity { .. } => Some(110),
            Self::CapacityExceeded { .. } => Some(111),
            Self::GrainDomainExceeded(_)
            | Self::Inventory(InventoryError::Overflow)
            | Self::Route(CutError::Inventory(InventoryError::Overflow))
            | Self::Route(CutError::Split(
                SplitError::Apportionment(_) | SplitError::Overflow | SplitError::InvalidAllocation,
            )) => Some(102),
            Self::EmptyHydrogenProduct => Some(108),
            _ => None,
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Route(CutError::Split(SplitError::Apportionment(_))) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Route(CutError::Split(SplitError::Apportionment(_))) => "forl-balance",
            Self::Inventory(_) | Self::Route(CutError::Inventory(_) | CutError::Split(_)) => {
                "forl-stream"
            }
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for PsaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for PsaError {}

/// Pressure-major grid: row p contains all purity knots in increasing order.
/// Hydrogen recovery may increase with pressure and decrease with purity.
/// Bilinear interpolation, rounded downward on each axis, is confined to the
/// characterized rectangle; no extrapolation or curve fitting occurs here.
#[derive(Clone, Debug)]
pub struct PsaRecoveryCurve {
    pressure_knots_pa: Vec<f64>,
    purity_knots: Vec<PsaPurity>,
    hydrogen_recovery_parts: Vec<u64>,
    denominator: u64,
}

impl PsaRecoveryCurve {
    pub fn new(
        pressure_knots_pa: Vec<f64>,
        purity_knots: Vec<PsaPurity>,
        hydrogen_recovery_parts: Vec<u64>,
        denominator: u64,
    ) -> Result<Self, PsaError> {
        if pressure_knots_pa.len() < 2
            || purity_knots.len() < 2
            || denominator == 0
            || pressure_knots_pa
                .iter()
                .any(|p| !p.is_finite() || *p <= 0.0)
            || pressure_knots_pa.windows(2).any(|p| p[0] >= p[1])
            || purity_knots
                .windows(2)
                .any(|p| p[0] >= p[1] || p[0].fraction() >= p[1].fraction())
            || pressure_knots_pa.len().checked_mul(purity_knots.len())
                != Some(hydrogen_recovery_parts.len())
            || hydrogen_recovery_parts.iter().any(|v| *v > denominator)
        {
            return Err(PsaError::InvalidCurve);
        }
        let result = Self {
            pressure_knots_pa,
            purity_knots,
            hydrogen_recovery_parts,
            denominator,
        };
        if !result.monotone(&result.hydrogen_recovery_parts, true) {
            return Err(PsaError::InvalidCurve);
        }
        Ok(result)
    }

    pub fn grid_len(&self) -> usize {
        self.hydrogen_recovery_parts.len()
    }
    pub fn denominator(&self) -> u64 {
        self.denominator
    }

    fn monotone(&self, row: &[u64], hydrogen: bool) -> bool {
        let q = self.purity_knots.len();
        row.len() == self.grid_len()
            && row.iter().all(|v| *v <= self.denominator)
            && row
                .chunks_exact(q)
                .all(|values| values.windows(2).all(|v| v[0] >= v[1]))
            && (1..self.pressure_knots_pa.len()).all(|p| {
                (0..q).all(|j| {
                    let (before, after) = (row[(p - 1) * q + j], row[p * q + j]);
                    if hydrogen {
                        before <= after
                    } else {
                        before >= after
                    }
                })
            })
    }

    fn location(&self, conditions: PsaConditions) -> Result<(usize, usize, f64, f64), PsaError> {
        let pressure = conditions.feed_pressure_pa;
        if !pressure.is_finite()
            || pressure < self.pressure_knots_pa[0]
            || pressure > *self.pressure_knots_pa.last().unwrap()
        {
            return Err(PsaError::PressureOutsideDomain);
        }
        let purity = conditions.requested_purity;
        if purity < self.purity_knots[0] || purity > *self.purity_knots.last().unwrap() {
            return Err(PsaError::PurityOutsideEnvelope);
        }
        let p = self
            .pressure_knots_pa
            .partition_point(|value| *value < pressure)
            .saturating_sub(1)
            .min(self.pressure_knots_pa.len() - 2);
        let q = self
            .purity_knots
            .partition_point(|value| *value < purity)
            .saturating_sub(1)
            .min(self.purity_knots.len() - 2);
        let x = (pressure - self.pressure_knots_pa[p])
            / (self.pressure_knots_pa[p + 1] - self.pressure_knots_pa[p]);
        let y = (purity.fraction() - self.purity_knots[q].fraction())
            / (self.purity_knots[q + 1].fraction() - self.purity_knots[q].fraction());
        Ok((p, q, x, y))
    }

    fn parts(&self, row: &[u64], location: (usize, usize, f64, f64)) -> u64 {
        let (p, q, x, y) = location;
        let n = self.purity_knots.len();
        // Preserve exact card knots, even u64 values not representable in f64.
        // Directed rounding on each axis keeps recovery below its surface.
        let lerp = |a: u64, b: u64, t: f64| {
            if t == 0.0 {
                a
            } else if t == 1.0 {
                b
            } else if a >= b {
                a - scaled_integer(a - b, t, true)
            } else {
                a + scaled_integer(b - a, t, false)
            }
        };
        let low = lerp(row[p * n + q], row[p * n + q + 1], y);
        let high = lerp(row[(p + 1) * n + q], row[(p + 1) * n + q + 1], y);
        lerp(low, high, x)
    }
}

// Exact directed rounding of a binary64 fraction times u64, without a floating
// product losing integer bits. Every intermediate product fits 117 bits.
fn scaled_integer(total: u64, fraction: f64, up: bool) -> u64 {
    if fraction <= 0.0 || total == 0 {
        return 0;
    }
    if fraction >= 1.0 {
        return total;
    }
    let bits = fraction.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as u32;
    if exponent == 0 {
        return u64::from(up);
    }
    let shift = 1075 - exponent;
    if shift >= 128 {
        return u64::from(up);
    }
    let significand = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let product = u128::from(significand) * u128::from(total);
    let remainder = product & ((1u128 << shift) - 1);
    ((product >> shift) + u128::from(up && remainder != 0)) as u64
}

#[derive(Clone, Debug)]
pub struct PsaCard {
    layout: Digest32,
    hydrogen: ComponentIx,
    curve: PsaRecoveryCurve,
    impurity_product_parts: BTreeMap<ComponentIx, Vec<u64>>,
    maximum_feed_nmol: Option<u128>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsaRecovery {
    pub component: ComponentIx,
    pub product_parts: u64,
    pub denominator: u64,
}

#[derive(Debug)]
pub struct PsaProducts {
    pub product: StreamInventory,
    pub tail_gas: StreamInventory,
    pub feed_total_nmol: u128,
    pub product_hydrogen_nmol: u128,
    pub product_total_nmol: u128,
    pub recoveries: Vec<PsaRecovery>,
    pub receipts: Vec<ApportionmentReceipt>,
}

impl PsaProducts {
    /// Zero feed has no measured product purity, rather than a fictitious 100%.
    pub fn product_purity(&self) -> Option<f64> {
        (self.product_total_nmol > 0)
            .then(|| self.product_hydrogen_nmol as f64 / self.product_total_nmol as f64)
    }
}

impl PsaCard {
    /// Every impurity supplies a row on the curve's shared grid. Its product
    /// slip must not increase with pressure or tighter purity. Constant rows
    /// are explicit. Traces and uncharacterized gases refuse on use.
    pub fn new(
        layout: &ComponentLayout,
        hydrogen: ComponentIx,
        curve: PsaRecoveryCurve,
        impurity_product_parts: impl IntoIterator<Item = (ComponentIx, Vec<u64>)>,
        maximum_feed_nmol: Option<u128>,
    ) -> Result<Self, PsaError> {
        let formula = layout
            .bind_species(hydrogen)
            .map_err(|_| PsaError::InvalidHydrogenBinding(hydrogen))?;
        if formula.atoms.as_ref() != [(1, 2)] {
            return Err(PsaError::InvalidHydrogenBinding(hydrogen));
        }
        let mut impurities = BTreeMap::new();
        for (component, parts) in impurity_product_parts {
            if component == hydrogen || layout.bind_species(component).is_err() {
                return Err(PsaError::InvalidSpeciesBinding(component));
            }
            if !curve.monotone(&parts, false) {
                return Err(PsaError::InvalidCurve);
            }
            if impurities.insert(component, parts).is_some() {
                return Err(PsaError::DuplicateSpecies(component));
            }
        }
        Ok(Self {
            layout: layout.digest(),
            hydrogen,
            curve,
            impurity_product_parts: impurities,
            maximum_feed_nmol,
        })
    }

    pub fn layout_digest(&self) -> Digest32 {
        self.layout
    }
    pub fn hydrogen(&self) -> ComponentIx {
        self.hydrogen
    }

    /// How near these conditions and this feed come to the ends of the card.
    pub fn limits(&self, conditions: PsaConditions, feed_total_nmol: u128) -> Vec<LimitUse> {
        let (pressure, purity) = (&self.curve.pressure_knots_pa, &self.curve.purity_knots);
        let mut all = vec![
            LimitUse::of_model(
                "feed-pressure",
                "feed (Pa)",
                conditions.feed_pressure_pa,
                [pressure[0], pressure[pressure.len() - 1]],
            ),
            LimitUse::of_model(
                "product-purity",
                "hydrogen in the product (mol/mol)",
                conditions.requested_purity.fraction(),
                [purity[0], purity[purity.len() - 1]].map(|share| share.fraction()),
            ),
        ];
        all.extend(self.maximum_feed_nmol.map(|most| {
            LimitUse::new(
                Origin::Physical,
                "feed-capacity",
                "feed of the interval (nmol)",
                feed_total_nmol as f64,
                [0.0, most as f64],
            )
        }));
        all
    }

    pub fn configuration_digest(&self) -> Digest32 {
        let mut body = Encoder::new();
        body.field(self.layout.as_bytes());
        body.field(&self.hydrogen.0.to_le_bytes());
        body.field(&(self.curve.pressure_knots_pa.len() as u64).to_le_bytes());
        for pressure in &self.curve.pressure_knots_pa {
            body.field(&pressure.to_bits().to_le_bytes());
        }
        body.field(&(self.curve.purity_knots.len() as u64).to_le_bytes());
        for purity in &self.curve.purity_knots {
            body.field(&purity.numerator.to_le_bytes());
            body.field(&purity.denominator.to_le_bytes());
        }
        body.field(&self.curve.denominator.to_le_bytes());
        for parts in &self.curve.hydrogen_recovery_parts {
            body.field(&parts.to_le_bytes());
        }
        body.field(&(self.impurity_product_parts.len() as u64).to_le_bytes());
        for (component, row) in &self.impurity_product_parts {
            body.field(&component.0.to_le_bytes());
            for parts in row {
                body.field(&parts.to_le_bytes());
            }
        }
        body.field(&[u8::from(self.maximum_feed_nmol.is_some())]);
        if let Some(maximum) = self.maximum_feed_nmol {
            body.field(&maximum.to_le_bytes());
        }
        Digest32::of(
            "forl.psa-characterization.provisional.v1",
            &body.into_bytes(),
        )
    }

    pub fn recoveries(&self, conditions: PsaConditions) -> Result<Vec<PsaRecovery>, PsaError> {
        let location = self.curve.location(conditions)?;
        let mut rows: BTreeMap<_, _> = self
            .impurity_product_parts
            .iter()
            .map(|(&component, row)| (component, self.curve.parts(row, location)))
            .collect();
        rows.insert(
            self.hydrogen,
            self.curve
                .parts(&self.curve.hydrogen_recovery_parts, location),
        );
        Ok(rows
            .into_iter()
            .map(|(component, product_parts)| PsaRecovery {
                component,
                product_parts,
                denominator: self.curve.denominator,
            })
            .collect())
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        conditions: PsaConditions,
    ) -> Result<PsaProducts, PsaError> {
        use PsaError::*;
        if layout.digest() != self.layout || feed.layout_digest() != self.layout {
            return Err(Inventory(InventoryError::LayoutMismatch));
        }
        if !feed.traces().is_empty() {
            return Err(FeedContainsTraces);
        }
        let recoveries = self.recoveries(conditions)?;
        let table: BTreeMap<_, _> = recoveries
            .iter()
            .map(|r| (r.component, r.product_parts))
            .collect();
        let mut feed_total_nmol = 0u128;
        let mut routes = Vec::new();
        for (&component, &amount) in feed.rows() {
            let &parts = table.get(&component).ok_or(MissingSpecies(component))?;
            let MaterialAmount::Species { umol, carry_nmol } = amount else {
                return Err(InvalidSpeciesBinding(component));
            };
            let nmol = species_nmol(amount, component)?;
            feed_total_nmol = feed_total_nmol
                .checked_add(nmol)
                .ok_or(Inventory(InventoryError::Overflow))?;
            let (product_weight, tail_weight) = if component == self.hydrogen {
                // Project recovery downward at native feed grain. The existing
                // apportioner then executes those exact integer quantities, so
                // rounding never exceeds the characterized H2 recovery cap.
                let grains = if carry_nmol == 0 { umol as u128 } else { nmol };
                let grains = u64::try_from(grains).map_err(|_| GrainDomainExceeded(component))?;
                let recovered = (u128::from(grains) * u128::from(parts)
                    / u128::from(self.curve.denominator)) as u64;
                let divisor = gcd(recovered, grains - recovered).max(1);
                if grains == 0 {
                    (0, 1)
                } else {
                    (recovered / divisor, (grains - recovered) / divisor)
                }
            } else {
                (parts, self.curve.denominator - parts)
            };
            let mut route = [0; 7];
            route[Draw::OffGas as usize] = product_weight;
            route[Draw::AtmosphericResidue as usize] = tail_weight;
            routes.push((FeedAccount::Component(component), route));
        }
        if let Some(maximum_nmol) = self.maximum_feed_nmol
            && feed_total_nmol > maximum_nmol
        {
            return Err(CapacityExceeded {
                actual_nmol: feed_total_nmol,
                maximum_nmol,
            });
        }
        let split = CutCard::new(layout, routes)
            .map_err(Route)?
            .run(layout, feed)
            .map_err(Route)?;
        let [product, _, _, _, _, tail_gas, _] = split.streams;
        let mut product_total_nmol = 0u128;
        let mut product_hydrogen_nmol = 0;
        for (&component, &amount) in product.rows() {
            let nmol = species_nmol(amount, component)?;
            product_total_nmol = product_total_nmol
                .checked_add(nmol)
                .ok_or(Inventory(InventoryError::Overflow))?;
            if component == self.hydrogen {
                product_hydrogen_nmol = nmol;
            }
        }
        if feed_total_nmol > 0 {
            if product_hydrogen_nmol == 0 {
                return Err(EmptyHydrogenProduct);
            }
            if !conditions
                .requested_purity
                .accepts(product_hydrogen_nmol, product_total_nmol)
            {
                return Err(UnattainablePurity {
                    hydrogen_nmol: product_hydrogen_nmol,
                    total_nmol: product_total_nmol,
                    requested: conditions.requested_purity,
                });
            }
        }
        Ok(PsaProducts {
            product,
            tail_gas,
            feed_total_nmol,
            product_hydrogen_nmol,
            product_total_nmol,
            recoveries,
            receipts: split.receipts,
        })
    }
}

fn species_nmol(amount: MaterialAmount, component: ComponentIx) -> Result<u128, PsaError> {
    let MaterialAmount::Species { umol, carry_nmol } = amount else {
        return Err(PsaError::InvalidSpeciesBinding(component));
    };
    u128::try_from(i128::from(umol) * 1000 + i128::from(carry_nmol))
        .map_err(|_| PsaError::Inventory(InventoryError::InvalidAmount(component)))
}
