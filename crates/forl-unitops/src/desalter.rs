//! L1 desalter material kernel (§16.3, BD-112.1; DESIGN [U]).
//!
//! The wash variable is kg of admitted pure H₂O per kg of whole crude feed,
//! including the crude's original water, salts and solids. This card uses a
//! declared mass basis. Temperature, mixing and compatibility corrections are
//! supplied as evaluated inputs within the card domain.
use crate::cdu::{CutCard, CutError, Draw, FeedAccount, Recoveries};
use crate::recovery::quantize_fraction;
use forl_balance::ApportionmentReceipt;
use forl_qty::det;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, InventoryError, StreamInventory,
    TraceAccount,
};
use forl_types::Digest32;
use std::collections::{BTreeMap, BTreeSet};

/// Every active material component requires a declared route. Organic chlorine
/// bound to a pseudocomponent requires that component to be Oil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesalterComponent {
    Oil,
    /// Only a defined species with the exact H₂O formula may use this route.
    Water,
    /// An explicitly characterized non-oil solid or other brine-bound component.
    Brine,
}

/// Characterized routes for free traces other than the salt-removal accounts.
/// Oil and Water follow their respective carry fractions. Organic chlorine
/// cannot be supplied here: CutCard binds it to its oil component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesalterTraceRoute {
    Oil,
    Water,
    DesaltedCrude,
    Brine,
}

/// Closed, finite bounds. Correction factors are dimensionless and nonnegative;
/// the last two rows must also stay within [0, 1]. All rows are validated at load.
#[derive(Clone, Copy, Debug)]
pub struct DesalterDomain {
    pub wash_mass_ratio: [f64; 2],
    pub temperature_factor: [f64; 2],
    pub mixing_factor: [f64; 2],
    pub compatibility_factor: [f64; 2],
    pub water_carryover: [f64; 2],
    pub oil_undercarry: [f64; 2],
}

impl DesalterDomain {
    fn valid(self) -> bool {
        [
            self.wash_mass_ratio,
            self.temperature_factor,
            self.mixing_factor,
            self.compatibility_factor,
            self.water_carryover,
            self.oil_undercarry,
        ]
        .iter()
        .all(|r| r[0].is_finite() && r[1].is_finite() && 0.0 <= r[0] && r[0] <= r[1])
            && self.water_carryover[1] <= 1.0
            && self.oil_undercarry[1] <= 1.0
    }

    fn admits(self, c: DesalterConditions) -> bool {
        [
            (self.temperature_factor, c.temperature_factor),
            (self.mixing_factor, c.mixing_factor),
            (self.compatibility_factor, c.compatibility_factor),
            (self.water_carryover, c.water_carryover),
            (self.oil_undercarry, c.oil_undercarry),
        ]
        .iter()
        .all(|&(bounds, value)| inside(bounds, value))
    }
}

fn inside(bounds: [f64; 2], value: f64) -> bool {
    value.is_finite() && bounds[0] <= value && value <= bounds[1]
}

#[derive(Clone, Copy, Debug)]
pub struct DesalterConditions {
    pub temperature_factor: f64,
    pub mixing_factor: f64,
    pub compatibility_factor: f64,
    /// Fraction of all mixed H₂O routed to the desalted-crude outlet.
    pub water_carryover: f64,
    /// Fraction of each oil component and its bound organic Cl routed to brine.
    pub oil_undercarry: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DesalterEvaluation {
    pub wash_mass_ratio: f64,
    pub raw_salt_efficiency: f64,
    pub salt_efficiency: f64,
    pub efficiency_clipped: bool,
    /// A coarse denominator may need a further downward adjustment to keep the
    /// exact recovery weight at or below 99/100. Material still rounds by grain.
    pub recovery_cap_applied: bool,
    pub salt_to_brine_parts: u64,
    pub water_to_crude_parts: u64,
    pub oil_to_brine_parts: u64,
    pub total_parts: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DesalterError {
    InvalidCard,
    UnknownComponent(ComponentIx),
    DuplicateComponent(ComponentIx),
    NotWater(ComponentIx),
    MissingComponent(ComponentIx),
    OrganicChlorineNotOil(ComponentIx),
    InvalidAqueousSalt(TraceAccount),
    ConflictingTraceRoute(TraceAccount),
    MissingTraceRoute(TraceAccount),
    InvalidWashFeed,
    WashWithoutCrude,
    OutsideDomain,
    SaltRemovalWithoutWater,
    NumericalRange,
    Inventory(InventoryError),
    Route(CutError),
}

impl DesalterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard
            | Self::NotWater(_)
            | Self::InvalidAqueousSalt(_)
            | Self::ConflictingTraceRoute(_) => Some(902),
            Self::OutsideDomain | Self::NumericalRange => Some(106),
            Self::Route(CutError::Split(forl_stream::SplitError::Apportionment(_))) => {
                Some(forl_balance::ApportionmentError::CODE)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DesalterCard {
    layout: Digest32,
    components: BTreeMap<ComponentIx, DesalterComponent>,
    aqueous_salts: BTreeSet<TraceAccount>,
    free_traces: BTreeMap<TraceAccount, DesalterTraceRoute>,
    maximum_efficiency: f64,
    wash_coefficient: f64,
    denominator: u64,
    domain: DesalterDomain,
}

#[derive(Debug)]
pub struct DesalterProducts {
    pub desalted_crude: StreamInventory,
    pub brine: StreamInventory,
    /// None only when both admitted feeds have zero material. No 0/0 wash ratio
    /// or fictitious separation performance is reported for a no-flow interval.
    pub point: Option<DesalterEvaluation>,
    pub receipts: Vec<ApportionmentReceipt>,
}

fn aqueous_salt(account: TraceAccount) -> bool {
    matches!(
        account,
        TraceAccount::SodiumChloride
            | TraceAccount::MagnesiumChloride
            | TraceAccount::CalciumChloride
            | TraceAccount::SodiumHydroxide
            | TraceAccount::MagnesiumHydroxide
            | TraceAccount::CalciumHydroxide
            | TraceAccount::AmmoniumChloride
    )
}

// Reuse the existing exact two-port cut kernel. The oil outlet precedes brine
// in canonical recipient order and therefore wins an exact allocation tie.
fn recoveries(crude_parts: u64, denominator: u64) -> Recoveries {
    let mut out = [0; 7];
    out[Draw::AtmosphericResidue as usize] = crude_parts;
    out[Draw::SourWater as usize] = denominator - crude_parts;
    out
}

impl DesalterCard {
    /// NaCl, MgCl₂ and CaCl₂ always use the salt-removal law. The caller can
    /// explicitly characterize other SaltBlock salts as aqueous. Every other
    /// free trace requires a route; no independent organic-Cl route is accepted.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        components: impl IntoIterator<Item = (ComponentIx, DesalterComponent)>,
        additional_aqueous_salts: impl IntoIterator<Item = TraceAccount>,
        free_traces: impl IntoIterator<Item = (TraceAccount, DesalterTraceRoute)>,
        maximum_efficiency: f64,
        wash_coefficient: f64,
        denominator: u64,
        domain: DesalterDomain,
    ) -> Result<Self, DesalterError> {
        use DesalterError::*;
        if !(0.0..=1.0).contains(&maximum_efficiency)
            || !wash_coefficient.is_finite()
            || wash_coefficient < 0.0
            || denominator == 0
            || !domain.valid()
        {
            return Err(InvalidCard);
        }
        let mut bound = BTreeMap::new();
        for (ix, route) in components {
            let i = layout
                .slots()
                .binary_search_by_key(&ix, |s| s.0)
                .map_err(|_| UnknownComponent(ix))?;
            if route == DesalterComponent::Water {
                match &layout.slots()[i].1 {
                    ComponentKind::DefinedSpecies { atoms, .. }
                        if atoms.as_ref() == [(1, 2), (8, 1)] => {}
                    _ => return Err(NotWater(ix)),
                }
            }
            if bound.insert(ix, route).is_some() {
                return Err(DuplicateComponent(ix));
            }
        }
        let mut aqueous_salts = BTreeSet::from([
            TraceAccount::SodiumChloride,
            TraceAccount::MagnesiumChloride,
            TraceAccount::CalciumChloride,
        ]);
        for salt in additional_aqueous_salts {
            if !aqueous_salt(salt) {
                return Err(InvalidAqueousSalt(salt));
            }
            aqueous_salts.insert(salt);
        }
        let mut trace_routes = BTreeMap::new();
        for (trace, route) in free_traces {
            if matches!(trace, TraceAccount::OrganicChlorine(_))
                || aqueous_salts.contains(&trace)
                || trace_routes.insert(trace, route).is_some()
            {
                return Err(ConflictingTraceRoute(trace));
            }
        }
        Ok(Self {
            layout: layout.digest(),
            components: bound,
            aqueous_salts,
            free_traces: trace_routes,
            maximum_efficiency,
            wash_coefficient,
            denominator,
            domain,
        })
    }

    fn evaluate(
        &self,
        wash_mass_ratio: f64,
        c: DesalterConditions,
    ) -> Result<DesalterEvaluation, DesalterError> {
        if !inside(self.domain.wash_mass_ratio, wash_mass_ratio) || !self.domain.admits(c) {
            return Err(DesalterError::OutsideDomain);
        }
        let attenuation = self.wash_coefficient * wash_mass_ratio;
        let wash_response = if attenuation.is_infinite() {
            1.0
        } else {
            -det::expm1(-attenuation)
        };
        let factors = [
            self.maximum_efficiency,
            wash_response,
            c.temperature_factor,
            c.mixing_factor,
            c.compatibility_factor,
        ];
        let raw = if factors.contains(&0.0) {
            0.0
        } else {
            factors.into_iter().product::<f64>()
        };
        if !raw.is_finite() {
            return Err(DesalterError::NumericalRange);
        }
        let efficiency = raw.min(0.99); // numbers: invented
        let rounded = quantize_fraction(efficiency, self.denominator);
        // Keep the cap exact even for u64::MAX and denominators not divisible
        // by 100; rounding 0.99 to an integer weight must not produce 1.0.
        let cap = (u128::from(self.denominator) * 99 / 100) as u64;
        Ok(DesalterEvaluation {
            wash_mass_ratio,
            raw_salt_efficiency: raw,
            salt_efficiency: efficiency,
            efficiency_clipped: raw > 0.99, // numbers: invented
            recovery_cap_applied: rounded > cap,
            salt_to_brine_parts: rounded.min(cap),
            water_to_crude_parts: quantize_fraction(c.water_carryover, self.denominator),
            oil_to_brine_parts: quantize_fraction(c.oil_undercarry, self.denominator),
            total_parts: self.denominator,
        })
    }

    pub fn run(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        crude: &StreamInventory,
        wash: &StreamInventory,
        conditions: DesalterConditions,
    ) -> Result<DesalterProducts, DesalterError> {
        use DesalterError::*;
        if self.layout != layout.digest()
            || crude.layout_digest() != self.layout
            || wash.layout_digest() != self.layout
        {
            return Err(Inventory(InventoryError::LayoutMismatch));
        }
        if !self.domain.admits(conditions) {
            return Err(OutsideDomain);
        }
        if !wash.traces().is_empty()
            || wash
                .rows()
                .keys()
                .any(|ix| self.components.get(ix) != Some(&DesalterComponent::Water))
        {
            return Err(InvalidWashFeed);
        }
        let mass = |feed: &StreamInventory| {
            weights
                .mass_fg(&feed.elements(layout).map_err(Inventory)?)
                .map_err(Inventory)
        };
        let crude_mass = mass(crude)?;
        let wash_mass = mass(wash)?;
        if crude_mass == 0 {
            if wash_mass != 0 {
                return Err(WashWithoutCrude);
            }
            let empty = StreamInventory::new(layout, [], []).map_err(Inventory)?;
            return Ok(DesalterProducts {
                desalted_crude: empty.clone(),
                brine: empty,
                point: None,
                receipts: Vec::new(),
            });
        }
        let point = self.evaluate(wash_mass as f64 / crude_mass as f64, conditions)?;
        let mixed =
            StreamInventory::mix(layout, &[crude.clone(), wash.clone()]).map_err(Inventory)?;
        let mut active: BTreeSet<_> = mixed.rows().keys().copied().collect();
        for &trace in mixed.traces().keys() {
            if let TraceAccount::OrganicChlorine(ix) = trace {
                if *self.components.get(&ix).ok_or(MissingComponent(ix))? != DesalterComponent::Oil
                {
                    return Err(OrganicChlorineNotOil(ix));
                }
                active.insert(ix);
            }
        }
        let oil = recoveries(
            self.denominator - point.oil_to_brine_parts,
            self.denominator,
        );
        let water = recoveries(point.water_to_crude_parts, self.denominator);
        let salt = recoveries(
            self.denominator - point.salt_to_brine_parts,
            self.denominator,
        );
        let mut routes = Vec::new();
        let mut has_water = false;
        for ix in active {
            let shares = match self.components.get(&ix).ok_or(MissingComponent(ix))? {
                DesalterComponent::Oil => oil,
                DesalterComponent::Water => {
                    has_water = true;
                    water
                }
                DesalterComponent::Brine => Draw::SourWater.exclusive(),
            };
            routes.push((FeedAccount::Component(ix), shares));
        }
        if point.salt_efficiency > 0.0 && !has_water {
            return Err(SaltRemovalWithoutWater);
        }
        for &trace in mixed.traces().keys() {
            if matches!(trace, TraceAccount::OrganicChlorine(_)) {
                continue;
            }
            let shares = if self.aqueous_salts.contains(&trace) {
                salt
            } else {
                match self
                    .free_traces
                    .get(&trace)
                    .ok_or(MissingTraceRoute(trace))?
                {
                    DesalterTraceRoute::Oil => oil,
                    DesalterTraceRoute::Water => water,
                    DesalterTraceRoute::DesaltedCrude => Draw::AtmosphericResidue.exclusive(),
                    DesalterTraceRoute::Brine => Draw::SourWater.exclusive(),
                }
            };
            routes.push((FeedAccount::FreeTrace(trace), shares));
        }
        let products = CutCard::new(layout, routes)
            .map_err(Route)?
            .run(layout, &mixed)
            .map_err(Route)?;
        let [_, _, _, _, _, desalted_crude, brine] = products.streams;
        Ok(DesalterProducts {
            desalted_crude,
            brine,
            point: Some(point),
            receipts: products.receipts,
        })
    }
}
