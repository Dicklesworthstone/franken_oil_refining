//! First-order hydrodenitrogenation of a mixed oil and gas stream (§18.2).
//!
//! In a serial HDS → HDN train the HDS effluent is the complete HDN feed.
//! The second bed can spend only the hydrogen that actually remains. For each
//! µmol of organic N removed, the admitted column consumes h µmol H₂, produces
//! one µmol NH₃ and adds 2h − 3 µmol H atoms to that same oil cut. Dissolved
//! ammonia, salts and nitrogen in other species are never organic feed N.
//! No simultaneous HDS/HDN competition or ammonia phase split is inferred.

use crate::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKinetics, HydrogenSupplyStatus, HydrotreaterComponent,
    HydrotreaterConditions,
};
use crate::recovery::quantize_fraction;
use forl_balance::attributed_reaction::{
    AttributedReactionCard, AttributedReactionError, ReactionCoordinate,
};
use forl_balance::{
    ApportionmentError, ApportionmentReceipt, IntegerApportioner, ReactionColumn, ReactionExtent,
};
use forl_basis::ExactApportioner;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementInventory, InventoryError,
    MaterialAmount, RecipientWeight, StreamInventory, TraceAccount,
};
use forl_types::{Digest32, Encoder, UnitCardRef};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HdnStoichiometry {
    pub hydrogen: ComponentIx,
    pub ammonia: ComponentIx,
    /// Whole moles H₂ per mole N. This oil-hydrogenating model requires h ≥ 2.
    pub hydrogen_per_nitrogen: u16,
}

/// Explicit first-order rate parameters and closed validity bounds. Inlet
/// ppmw uses only the mass of components with the Oil role.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HdnKinetics {
    pub rate_at_reference: f64,
    pub activation_temperature_k: f64,
    pub reference_temperature_k: f64,
    pub reference_hydrogen_pressure_pa: f64,
    pub hydrogen_pressure_order: f64,
    pub lhsv_exponent: f64,
    pub temperature_k: [f64; 2],
    pub hydrogen_partial_pressure_pa: [f64; 2],
    pub lhsv_per_hour: [f64; 2],
    pub inlet_nitrogen_ppmw: [f64; 2],
}

impl HdnKinetics {
    // The first-order limit of the shared hydrotreater rate law is independent
    // of element identity. Bind the incoming nitrogen concentration and bounds
    // in ppmw, with no refractory-sulfur term or HDS coefficients.
    fn first_order(self) -> Result<HdsKinetics, HdnError> {
        HdsKinetics::new(
            HdsCoefficients {
                order: 1.0,
                rate_at_reference: self.rate_at_reference,
                activation_temperature_k: self.activation_temperature_k,
                reference_temperature_k: self.reference_temperature_k,
                reference_hydrogen_pressure_pa: self.reference_hydrogen_pressure_pa,
                hydrogen_pressure_order: self.hydrogen_pressure_order,
                lhsv_exponent: self.lhsv_exponent,
                refractory_inhibition: 0.0,
            },
            HdsDomain {
                temperature_k: self.temperature_k,
                hydrogen_partial_pressure_pa: self.hydrogen_partial_pressure_pa,
                lhsv_per_hour: self.lhsv_per_hour,
                inlet_sulfur_ppmw: self.inlet_nitrogen_ppmw,
            },
        )
        .map_err(|_| HdnError::InvalidCard)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum HdnError {
    InvalidCard,
    WrongGasSpecies(ComponentIx),
    DuplicateComponent(ComponentIx),
    UnknownComponent(ComponentIx),
    MissingComponent(ComponentIx),
    MolecularOil(ComponentIx),
    LayoutMismatch,
    OutsideDomain,
    ProductHydrogenCarbon(ComponentIx),
    Overflow,
    Reaction(AttributedReactionError),
    Inventory(InventoryError),
    Apportionment(ApportionmentError),
}

impl HdnError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Reaction(error) => error.refusal_code(),
            Self::Apportionment(_) => Some(ApportionmentError::CODE),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            Self::ProductHydrogenCarbon(_) => Some(105),
            Self::OutsideDomain | Self::MissingComponent(_) => Some(106),
            Self::LayoutMismatch | Self::Inventory(_) => None,
            _ => Some(902),
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reaction(error) => error.raised_by(),
            Self::Apportionment(_) => ApportionmentError::RAISED_BY,
            Self::Inventory(_) => "forl-stream",
            _ => "forl-unitops",
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reaction(error) => error.subcase(),
            Self::Apportionment(_) => Some(ApportionmentError::SUBCASE),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct HdnCard {
    components: BTreeMap<ComponentIx, HydrotreaterComponent>,
    stoichiometry: HdnStoichiometry,
    kinetics: HdnKinetics,
    first_order: HdsKinetics,
    product_hydrogen_to_carbon: [f64; 2],
    denominator: u64,
    reactions: AttributedReactionCard,
}

#[derive(Debug)]
pub struct HdnProducts {
    pub effluent: StreamInventory,
    /// Reaction index equals the affected oil cut's ComponentIx.
    pub reaction_extents: Vec<(u32, ReactionExtent)>,
    pub receipts: Vec<ApportionmentReceipt>,
    pub oil_mass_in_fg: i128,
    pub oil_mass_out_fg: i128,
    pub inlet_nitrogen_ppmw: f64,
    /// Remaining organic N on the actual post-reaction oil mass basis.
    pub product_nitrogen_ppmw: f64,
    pub hydrogen_status: HydrogenSupplyStatus,
    pub available_hydrogen_nmol: i128,
    /// None denotes zero hydrogen, when the positive-pressure law is skipped.
    pub kinetic_removal_fraction: Option<f64>,
    pub requested_nitrogen_removal_umol: Option<i128>,
    pub hydrogen_consumed_umol: i128,
    pub ammonia_produced_umol: i128,
}

impl HdnCard {
    /// Declare every oil and spectator component, excluding the two reacting
    /// gases. A product H/C band applies separately to each nonempty oil cut.
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        components: impl IntoIterator<Item = (ComponentIx, HydrotreaterComponent)>,
        stoichiometry: HdnStoichiometry,
        kinetics: HdnKinetics,
        product_hydrogen_to_carbon: [f64; 2],
        recovery_denominator: u64,
    ) -> Result<Self, HdnError> {
        use HdnError::*;
        use ReactionCoordinate::{AttributedElement, Species};
        let s = stoichiometry;
        if s.hydrogen_per_nitrogen < 2
            || s.hydrogen == s.ammonia
            || recovery_denominator == 0
            || !product_hydrogen_to_carbon
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.0)
            || product_hydrogen_to_carbon[0] > product_hydrogen_to_carbon[1]
        {
            return Err(InvalidCard);
        }
        let first_order = kinetics.first_order()?;
        for (ix, name, formula) in [
            (s.hydrogen, "H2", &[(1u8, 2u16)][..]),
            (s.ammonia, "NH3", &[(1u8, 3u16), (7, 1)][..]),
        ] {
            let gas = layout
                .bind_species(ix)
                .map_err(|error| Reaction(AttributedReactionError::LayoutBinding(error)))?;
            if gas.species.as_str() != name || gas.atoms.as_ref() != formula {
                return Err(WrongGasSpecies(ix));
            }
        }
        let mut roles = BTreeMap::new();
        let mut accounts = BTreeSet::from([Species(s.hydrogen), Species(s.ammonia)]);
        for (component, role) in components {
            if component == s.hydrogen || component == s.ammonia {
                return Err(InvalidCard);
            }
            if roles.insert(component, role).is_some() {
                return Err(DuplicateComponent(component));
            }
            let slot = layout
                .slots()
                .binary_search_by_key(&component, |entry| entry.0)
                .map_err(|_| UnknownComponent(component))?;
            if role == HydrotreaterComponent::Oil {
                if matches!(layout.slots()[slot].1, ComponentKind::DefinedSpecies { .. }) {
                    return Err(MolecularOil(component));
                }
                for atomic_number in [1, 7] {
                    accounts.insert(AttributedElement {
                        component,
                        atomic_number,
                    });
                }
            }
        }
        if accounts.len() == 2 {
            return Err(InvalidCard);
        }
        let coordinates: Vec<_> = accounts.into_iter().collect();
        let h = i32::from(s.hydrogen_per_nitrogen);
        let columns = roles
            .iter()
            .filter_map(|(&ix, &role)| (role == HydrotreaterComponent::Oil).then_some(ix))
            .map(|ix| ReactionColumn {
                index: ix.0,
                coefficients: coordinates
                    .iter()
                    .map(|&coordinate| match coordinate {
                        Species(gas) if gas == s.hydrogen => -h,
                        Species(gas) if gas == s.ammonia => 1,
                        AttributedElement {
                            component,
                            atomic_number: 7,
                        } if component == ix => -1,
                        AttributedElement {
                            component,
                            atomic_number: 1,
                        } if component == ix => 2 * h - 3,
                        _ => 0,
                    })
                    .collect(),
            })
            .collect();
        let reactions = AttributedReactionCard::admit_in_layout(card, layout, coordinates, columns)
            .map_err(Reaction)?;
        Ok(Self {
            components: roles,
            stoichiometry,
            kinetics,
            first_order,
            product_hydrogen_to_carbon,
            denominator: recovery_denominator,
            reactions,
        })
    }

    pub fn reactions(&self) -> &AttributedReactionCard {
        &self.reactions
    }

    pub fn components(&self) -> &BTreeMap<ComponentIx, HydrotreaterComponent> {
        &self.components
    }

    pub fn stoichiometry(&self) -> HdnStoichiometry {
        self.stoichiometry
    }

    pub fn configuration_digest(&self) -> Digest32 {
        let mut e = Encoder::new();
        e.field(self.reactions.layout_digest().as_bytes());
        e.field(&self.stoichiometry.hydrogen.0.to_le_bytes());
        e.field(&self.stoichiometry.ammonia.0.to_le_bytes());
        e.field(&self.stoichiometry.hydrogen_per_nitrogen.to_le_bytes());
        e.field(&(self.components.len() as u64).to_le_bytes());
        for (ix, role) in &self.components {
            e.field(&ix.0.to_le_bytes());
            e.field(&[match role {
                HydrotreaterComponent::Oil => 0,
                HydrotreaterComponent::Unreacted => 1,
            }]);
        }
        let k = self.kinetics;
        for value in [
            k.rate_at_reference,
            k.activation_temperature_k,
            k.reference_temperature_k,
            k.reference_hydrogen_pressure_pa,
            k.hydrogen_pressure_order,
            k.lhsv_exponent,
        ] {
            e.field(&value.to_bits().to_le_bytes());
        }
        for range in [
            k.temperature_k,
            k.hydrogen_partial_pressure_pa,
            k.lhsv_per_hour,
            k.inlet_nitrogen_ppmw,
            self.product_hydrogen_to_carbon,
        ] {
            for value in range {
                e.field(&value.to_bits().to_le_bytes());
            }
        }
        e.field(&self.denominator.to_le_bytes());
        Digest32::of("forl.hdn.configuration.provisional.v1", &e.into_bytes())
    }

    pub fn rebind(self, layout: &ComponentLayout, card: UnitCardRef) -> Result<Self, HdnError> {
        if layout.digest() != self.reactions.layout_digest() {
            return Err(HdnError::LayoutMismatch);
        }
        Self::new(
            card,
            layout,
            self.components,
            self.stoichiometry,
            self.kinetics,
            self.product_hydrogen_to_carbon,
            self.denominator,
        )
    }
}

impl HdnCard {
    /// Execute the kinetic request up to actual hydrogen capacity. The total
    /// nitrogen removal is rounded once across the whole oil pool, then spread
    /// over cuts by their organic N stocks. Lower ComponentIx wins a cut tie.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        weights: &AtomicWeights,
        conditions: HydrotreaterConditions,
    ) -> Result<HdnProducts, HdnError> {
        use HdnError::*;
        if layout.digest() != self.reactions.layout_digest()
            || feed.layout_digest() != layout.digest()
        {
            return Err(LayoutMismatch);
        }
        let s = self.stoichiometry;
        let bound_traces = feed.traces().keys().filter_map(|account| match account {
            TraceAccount::OrganicChlorine(ix) => Some(ix),
            _ => None,
        });
        for &ix in feed.rows().keys().chain(bound_traces) {
            if ix != s.hydrogen && ix != s.ammonia && !self.components.contains_key(&ix) {
                return Err(MissingComponent(ix));
            }
        }
        let available_hydrogen_nmol = match feed.rows().get(&s.hydrogen) {
            Some(MaterialAmount::Species { umol, carry_nmol }) => {
                i128::from(*umol) * 1000 + i128::from(*carry_nmol)
            }
            None => 0,
            _ => return Err(WrongGasSpecies(s.hydrogen)),
        };
        let mut cuts = Vec::new();
        let mut nitrogen_umol = 0i128;
        for (&component, &role) in &self.components {
            if role != HydrotreaterComponent::Oil {
                continue;
            }
            let amount = match feed.rows().get(&component) {
                Some(MaterialAmount::Attributed { bulk_umol, .. }) => bulk_umol[3],
                None => 0,
                _ => return Err(MolecularOil(component)),
            };
            nitrogen_umol = nitrogen_umol
                .checked_add(i128::from(amount))
                .ok_or(Overflow)?;
            cuts.push(RecipientWeight {
                component,
                weight: u64::try_from(amount).map_err(|_| Overflow)?,
            });
        }
        let oil_mass = |inventory: &StreamInventory| {
            cuts.iter().try_fold(0i128, |sum, cut| {
                let mass = inventory
                    .cut_mass_fg(layout, weights, cut.component)
                    .map_err(Inventory)?;
                sum.checked_add(mass).ok_or(Overflow)
            })
        };
        let ppmw = |amount: i128, oil_mass_fg: i128| -> Result<f64, HdnError> {
            if oil_mass_fg == 0 {
                return Ok(0.0);
            }
            let mut elements = ElementInventory::default();
            elements.atoms_nmol[7] = amount.checked_mul(1000).ok_or(Overflow)?;
            let mass = weights.mass_fg(&elements).map_err(Inventory)?;
            Ok((mass as f64 / oil_mass_fg as f64) * 1_000_000.0)
        };
        let oil_mass_in_fg = oil_mass(feed)?;
        let inlet_nitrogen_ppmw = ppmw(nitrogen_umol, oil_mass_in_fg)?;
        let kinetic_removal_fraction = if available_hydrogen_nmol == 0 {
            // The zero-supply branch has no kinetic pressure to extrapolate.
            let inside = |[low, high]: [f64; 2], v: f64| (low..=high).contains(&v);
            if conditions.hydrogen_partial_pressure_pa != 0.0
                || !inside(self.kinetics.temperature_k, conditions.temperature_k)
                || !inside(self.kinetics.lhsv_per_hour, conditions.lhsv_per_hour)
                || !inside(self.kinetics.inlet_nitrogen_ppmw, inlet_nitrogen_ppmw)
                || !inside([0.0, 1.0], conditions.activity)
            {
                return Err(OutsideDomain);
            }
            None
        } else {
            let result = self
                .first_order
                .evaluate(inlet_nitrogen_ppmw, 0.0, conditions)
                .map_err(|_| OutsideDomain)?;
            Some(result.removed_fraction)
        };

        let column = |tag: &[u8]| {
            let mut e = Encoder::new();
            e.field(self.reactions.digest().as_bytes());
            e.field(self.configuration_digest().as_bytes());
            e.field(tag);
            Digest32::of("forl.hdn.apportionment.provisional.v1", &e.into_bytes())
        };
        let mut receipts = Vec::with_capacity(2);
        let requested_nitrogen_removal_umol = if let Some(fraction) = kinetic_removal_fraction {
            let parts = quantize_fraction(fraction, self.denominator);
            // At a half-micromole tie the retained account wins.
            let split = IntegerApportioner
                .apportion(
                    column(b"requested"),
                    nitrogen_umol,
                    &[
                        RecipientWeight {
                            component: ComponentIx(0),
                            weight: self.denominator - parts,
                        },
                        RecipientWeight {
                            component: ComponentIx(1),
                            weight: parts,
                        },
                    ],
                )
                .map_err(Apportionment)?;
            receipts.push(split.receipt);
            Some(split.amounts[1])
        } else {
            None
        };
        let h = i128::from(s.hydrogen_per_nitrogen);
        let capacity = available_hydrogen_nmol / 1000 / h;
        let (hydrogen_status, removed) = match requested_nitrogen_removal_umol {
            None => (HydrogenSupplyStatus::NoHydrogen, 0),
            Some(n) if n > capacity => (HydrogenSupplyStatus::Limited, capacity),
            Some(n) => (HydrogenSupplyStatus::Sufficient, n),
        };
        let allocation = IntegerApportioner
            .apportion(column(b"executed"), removed, &cuts)
            .map_err(Apportionment)?;
        receipts.push(allocation.receipt);
        let mut reaction_extents = Vec::with_capacity(cuts.len());
        for (cut, &amount) in cuts.iter().zip(allocation.amounts.iter()) {
            let extent = i64::try_from(amount).map_err(|_| Overflow)?;
            reaction_extents.push((cut.component.0, ReactionExtent(extent)));
        }
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &reaction_extents)
            .map_err(Reaction)?;
        for cut in &cuts {
            if let Some(MaterialAmount::Attributed { bulk_umol, .. }) =
                effluent.rows().get(&cut.component)
            {
                let [low, high] = self.product_hydrogen_to_carbon;
                let [carbon, hydrogen, ..] = *bulk_umol;
                if carbon == 0 {
                    if bulk_umol.iter().any(|&value| value != 0) {
                        return Err(ProductHydrogenCarbon(cut.component));
                    }
                } else if !(low..=high).contains(&(hydrogen as f64 / carbon as f64)) {
                    return Err(ProductHydrogenCarbon(cut.component));
                }
            }
        }
        let oil_mass_out_fg = oil_mass(&effluent)?;
        let product_nitrogen_ppmw = ppmw(nitrogen_umol - removed, oil_mass_out_fg)?;
        Ok(HdnProducts {
            effluent,
            reaction_extents,
            receipts,
            oil_mass_in_fg,
            oil_mass_out_fg,
            inlet_nitrogen_ppmw,
            product_nitrogen_ppmw,
            hydrogen_status,
            available_hydrogen_nmol,
            kinetic_removal_fraction,
            requested_nitrogen_removal_umol,
            hydrogen_consumed_umol: removed.checked_mul(h).ok_or(Overflow)?,
            ammonia_produced_umol: removed,
        })
    }
}
