//! A bounded L1 hydrodesulfurization reactor on actual attributed oil inventory.
//!
//! One characterized lumped-sulfur law supplies the conversion target. The
//! balance layer admits and executes the corresponding exact HDS columns: oil
//! sulfur becomes H₂S, the specified H₂ is consumed, and its remaining hydrogen
//! enters the same oil cut. Carbon is never a closure slack. This initial slice
//! passes other elements, ash, salts and traces through unchanged; it does not
//! imply HDN, aromatic saturation or separator characterization. The optional
//! catalyst module supplies time-dependent activity and WABT targeting.

pub mod bed;
mod card;
pub mod catalyst;
pub mod effluent;
mod hydrogen;
mod kinetics;
pub use card::{HdsStoichiometry, HydrotreaterCard, HydrotreaterComponent};
pub use hydrogen::{HydrogenPolicy, HydrogenSupplyReport, HydrogenSupplyStatus};
pub use kinetics::{
    HdsCoefficients, HdsDomain, HdsKineticError, HdsKineticEvaluation, HdsKinetics,
    HydrotreaterConditions,
};

use crate::recovery::quantize_fraction;
use forl_balance::attributed_reaction::AttributedReactionError;
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner, ReactionExtent};
use forl_basis::{StructuralInventory, StructuralMapError};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, ElementInventory, InventoryError,
    MaterialAmount, RecipientWeight, StreamInventory, TraceAccount,
};
use forl_types::{Digest32, Encoder};
use std::collections::BTreeMap;

/// Characterized refractory sulfur, in µmol S atoms. It is a subaccount of
/// physical oil sulfur, not an extra material stock. Admission binds the data
/// to an exact material digest; using it on a different feed requires explicit
/// re-admission after carrying or mixing its subaccounts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefractorySulfur {
    layout: Digest32,
    material: Digest32,
    amounts_umol: BTreeMap<ComponentIx, i64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum HydrotreaterError {
    InvalidCard,
    UnknownComponent(ComponentIx),
    DuplicateComponent(ComponentIx),
    MolecularOil(ComponentIx),
    WrongGasSpecies(ComponentIx),
    MissingComponent(ComponentIx),
    MissingRefractorySulfur(ComponentIx),
    UnexpectedRefractorySulfur(ComponentIx),
    InvalidRefractorySulfur(ComponentIx),
    StaleRefractorySulfur,
    LayoutMismatch,
    ProductHydrogenCarbon(ComponentIx),
    NumericalRange,
    Overflow,
    Kinetics(HdsKineticError),
    Inventory(InventoryError),
    Apportionment(ApportionmentError),
    Structural(StructuralMapError<ApportionmentError>),
    Reaction(AttributedReactionError),
}

impl HydrotreaterError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidCard | Self::WrongGasSpecies(_) => Some(902),
            Self::MolecularOil(_) => Some(902),
            Self::ProductHydrogenCarbon(_) => Some(105),
            Self::NumericalRange
            | Self::Kinetics(HdsKineticError::OutsideDomain | HdsKineticError::NumericalRange) => {
                Some(106)
            }
            Self::Kinetics(HdsKineticError::InvalidCard) => Some(902),
            Self::Apportionment(_) | Self::Structural(StructuralMapError::Apportionment(_)) => {
                Some(ApportionmentError::CODE)
            }
            Self::Structural(_) | Self::InvalidRefractorySulfur(_) => Some(104),
            Self::Reaction(error) => error.refusal_code(),
            Self::Overflow | Self::Inventory(InventoryError::Overflow) => Some(102),
            _ => None,
        }
    }

    /// Lower-layer reaction and apportionment refusals keep their subcases.
    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Reaction(error) => error.subcase(),
            Self::Apportionment(_) | Self::Structural(StructuralMapError::Apportionment(_)) => {
                Some(ApportionmentError::SUBCASE)
            }
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Reaction(error) => error.raised_by(),
            Self::Apportionment(_) | Self::Structural(StructuralMapError::Apportionment(_)) => {
                ApportionmentError::RAISED_BY
            }
            Self::Structural(_) => "forl-basis",
            Self::Inventory(_) => "forl-stream",
            _ => "forl-unitops",
        }
    }
}

fn kind(layout: &ComponentLayout, ix: ComponentIx) -> Result<&ComponentKind, HydrotreaterError> {
    layout
        .slots()
        .binary_search_by_key(&ix, |(component, _)| *component)
        .map(|position| &layout.slots()[position].1)
        .map_err(|_| HydrotreaterError::UnknownComponent(ix))
}

fn sulfur_umol(feed: &StreamInventory, ix: ComponentIx) -> i64 {
    match feed.rows().get(&ix) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => bulk_umol[2],
        _ => 0,
    }
}

impl RefractorySulfur {
    /// Zero entries are kept: a characterized zero is distinguishable from
    /// missing refractory data. The reactor requires one entry per oil cut.
    pub fn new(
        layout: &ComponentLayout,
        material: &StreamInventory,
        amounts_umol: impl IntoIterator<Item = (ComponentIx, i64)>,
    ) -> Result<Self, HydrotreaterError> {
        if material.layout_digest() != layout.digest() {
            return Err(HydrotreaterError::LayoutMismatch);
        }
        let mut amounts = BTreeMap::new();
        for (ix, amount) in amounts_umol {
            if matches!(kind(layout, ix)?, ComponentKind::DefinedSpecies { .. }) {
                return Err(HydrotreaterError::MolecularOil(ix));
            }
            if amount < 0 || amount > sulfur_umol(material, ix) {
                return Err(HydrotreaterError::InvalidRefractorySulfur(ix));
            }
            if amounts.insert(ix, amount).is_some() {
                return Err(HydrotreaterError::DuplicateComponent(ix));
            }
        }
        Ok(Self {
            layout: layout.digest(),
            material: material.digest(),
            amounts_umol: amounts,
        })
    }

    pub fn amounts_umol(&self) -> &BTreeMap<ComponentIx, i64> {
        &self.amounts_umol
    }

    pub fn material_digest(&self) -> Digest32 {
        self.material
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdsCutExtent {
    pub component: ComponentIx,
    /// Kinetic request after the original sulfur/refractory grain settling.
    /// Zero in the explicit no-hydrogen branch, where kinetics are not evaluated.
    pub requested_sulfur_removed: ReactionExtent,
    pub sulfur_removed: ReactionExtent,
    pub refractory_removed_umol: i64,
    pub sulfur_retained_umol: i64,
    pub refractory_retained_umol: i64,
}

#[derive(Debug)]
pub struct HydrotreaterProducts {
    /// Complete reactor effluent, including unused H₂ and produced H₂S. A
    /// separately characterized separator can consume this inventory.
    pub effluent: StreamInventory,
    pub refractory: RefractorySulfur,
    pub kinetics: HdsKineticEvaluation,
    /// Requested and executed hydrogen accounting. NoHydrogen explicitly marks
    /// the identity kinetic placeholder as unevaluated, not an extrapolation.
    pub hydrogen_supply: HydrogenSupplyReport,
    pub extents: Vec<HdsCutExtent>,
    /// These exact totals derive from the same extents used by the material
    /// reaction executor; they are not independently rounded flow estimates.
    pub hydrogen_consumed_umol: i128,
    pub hydrogen_sulfide_produced_umol: i128,
    pub oil_mass_in_fg: i128,
    pub oil_mass_out_fg: i128,
    /// Actual sulfur on retained oil's mass basis, after hydrogen uptake and
    /// H₂S departure. This differs from the kinetic inlet-mass convention.
    pub product_sulfur_ppmw: f64,
    /// Requested grain-settled remaining sulfur minus kinetic remaining sulfur,
    /// both in ppmw on inlet oil mass. Supply limitation is reported separately.
    pub sulfur_quantization_residual_ppmw: f64,
    /// Additional retained sulfur caused by the hydrogen allocation, in ppmw
    /// on inlet oil mass. Zero when the kinetic request is fully supplied.
    pub sulfur_supply_shortfall_ppmw: f64,
    /// Actual integer sulfur removal divided by incoming oil sulfur.
    pub achieved_removed_fraction: f64,
    /// The kinetic request's weights, not the achieved supply-limited removal.
    pub removal_parts: u64,
    pub total_parts: u64,
    pub receipts: Vec<ApportionmentReceipt>,
}

impl HydrotreaterCard {
    /// React one complete inlet inventory. The caller may mix oil, make-up H₂
    /// and wash water first with StreamInventory::mix. Insufficient actual H₂
    /// refuses the requested conversion atomically; it never silently reduces
    /// conversion or manufactures the missing hydrogen.
    pub fn run(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        refractory: &RefractorySulfur,
        weights: &AtomicWeights,
        conditions: HydrotreaterConditions,
    ) -> Result<HydrotreaterProducts, HydrotreaterError> {
        self.run_with_hydrogen_policy(
            layout,
            feed,
            refractory,
            weights,
            conditions,
            HydrogenPolicy::RequireKineticConversion,
        )
    }

    /// Execute a declared response to scarce hydrogen. LimitToAvailable keeps
    /// the kinetic request as evidence and lowers only the actually executed
    /// integer extents; it never creates hydrogen or hides unmet conversion.
    /// With zero actual H2, that policy accepts an explicit zero partial
    /// pressure as a no-reaction branch after checking all other card domains.
    /// Positive pressures outside the kinetic domain continue to refuse.
    #[allow(clippy::too_many_arguments)]
    pub fn run_with_hydrogen_policy(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        refractory: &RefractorySulfur,
        weights: &AtomicWeights,
        conditions: HydrotreaterConditions,
        hydrogen_policy: HydrogenPolicy,
    ) -> Result<HydrotreaterProducts, HydrotreaterError> {
        self.react(
            layout,
            feed,
            refractory,
            weights,
            hydrogen_policy,
            |sulfur_ppmw, refractory_share, no_hydrogen| {
                if no_hydrogen {
                    self.kinetics
                        .without_hydrogen(sulfur_ppmw, refractory_share, conditions)
                } else {
                    self.kinetics
                        .evaluate(sulfur_ppmw, refractory_share, conditions)
                }
            },
        )
    }

    /// The same ledger with the sulfur that an adiabatic bed leaves, in place of the law at one temperature. The bed knows no
    /// refractory sulfur and needs all the hydrogen that its conversion takes.
    pub fn run_bed(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        weights: &AtomicWeights,
        inlet: HydrotreaterConditions,
        warming_k: f64,
        steps: u32,
    ) -> Result<HydrotreaterProducts, HydrotreaterError> {
        let oil = self.components.iter();
        let refractory = RefractorySulfur::new(
            layout,
            feed,
            oil.filter(|(_, role)| **role == HydrotreaterComponent::Oil)
                .map(|(&ix, _)| (ix, 0)),
        )?;
        let bed = bed::AdiabaticBed {
            kinetics: self.kinetics,
            warming_k,
        };
        self.react(
            layout,
            feed,
            &refractory,
            weights,
            HydrogenPolicy::RequireKineticConversion,
            |inlet_sulfur_ppmw, refractory_share, _| {
                let stations = bed.run(inlet_sulfur_ppmw, inlet, steps)?;
                let outlet_sulfur_ppmw = stations[stations.len() - 1].sulfur_ppmw;
                Ok(HdsKineticEvaluation {
                    inlet_sulfur_ppmw,
                    outlet_sulfur_ppmw,
                    removed_fraction: 1.0 - outlet_sulfur_ppmw / inlet_sulfur_ppmw,
                    refractory_share,
                    log_exposure: None,
                })
            },
        )
    }

    /// `kinetics` is asked with the sulfur on the oil in ppmw, the refractory share of it and whether hydrogen is absent.
    fn react(
        &self,
        layout: &ComponentLayout,
        feed: &StreamInventory,
        refractory: &RefractorySulfur,
        weights: &AtomicWeights,
        hydrogen_policy: HydrogenPolicy,
        kinetics: impl FnOnce(f64, f64, bool) -> Result<HdsKineticEvaluation, HdsKineticError>,
    ) -> Result<HydrotreaterProducts, HydrotreaterError> {
        use HydrotreaterError::*;
        if self.layout != layout.digest() || feed.layout_digest() != self.layout {
            return Err(LayoutMismatch);
        }
        if refractory.layout != self.layout || refractory.material != feed.digest() {
            return Err(StaleRefractorySulfur);
        }
        for &ix in feed
            .rows()
            .keys()
            .chain(feed.traces().keys().filter_map(|account| {
                if let TraceAccount::OrganicChlorine(ix) = account {
                    Some(ix)
                } else {
                    None
                }
            }))
        {
            if ix != self.stoichiometry.hydrogen
                && ix != self.stoichiometry.hydrogen_sulfide
                && !self.components.contains_key(&ix)
            {
                return Err(MissingComponent(ix));
            }
        }
        for &ix in refractory.amounts_umol.keys() {
            if self.components.get(&ix) != Some(&HydrotreaterComponent::Oil) {
                return Err(UnexpectedRefractorySulfur(ix));
            }
        }
        let oil: Vec<_> = self
            .components
            .iter()
            .filter_map(|(&ix, role)| (*role == HydrotreaterComponent::Oil).then_some(ix))
            .collect();
        let cut_masses = feed.cut_masses_fg(layout, weights).map_err(Inventory)?;
        let mut oil_mass_in_fg = 0i128;
        let mut total_sulfur = 0i128;
        let mut total_refractory = 0i128;
        for &ix in &oil {
            let sulfur = sulfur_umol(feed, ix);
            let hard_s = refractory
                .amounts_umol
                .get(&ix)
                .copied()
                .ok_or(MissingRefractorySulfur(ix))?;
            if hard_s < 0 || hard_s > sulfur {
                return Err(InvalidRefractorySulfur(ix));
            }
            total_sulfur = total_sulfur
                .checked_add(i128::from(sulfur))
                .ok_or(Overflow)?;
            total_refractory = total_refractory
                .checked_add(i128::from(hard_s))
                .ok_or(Overflow)?;
            oil_mass_in_fg = oil_mass_in_fg
                .checked_add(cut_masses.get(&ix).copied().unwrap_or_default())
                .ok_or(Overflow)?;
        }
        let sulfur_mass = |umol: i128| -> Result<i128, HydrotreaterError> {
            let mut elements = ElementInventory::default();
            elements.atoms_nmol[16] = umol.checked_mul(1000).ok_or(Overflow)?;
            weights.mass_fg(&elements).map_err(Inventory)
        };
        let ppmw = |sulfur_mass_fg: i128, oil_mass_fg: i128| {
            if oil_mass_fg == 0 {
                0.0
            } else {
                (sulfur_mass_fg as f64 / oil_mass_fg as f64) * 1_000_000.0
            }
        };
        let inlet_sulfur_ppmw = ppmw(sulfur_mass(total_sulfur)?, oil_mass_in_fg);
        let refractory_share = if total_sulfur == 0 {
            0.0
        } else {
            total_refractory as f64 / total_sulfur as f64
        };
        let available_hydrogen_nmol = hydrogen::available_nmol(feed, self.stoichiometry.hydrogen)?;
        let no_hydrogen =
            hydrogen_policy == HydrogenPolicy::LimitToAvailable && available_hydrogen_nmol == 0;
        let kinetics =
            kinetics(inlet_sulfur_ppmw, refractory_share, no_hydrogen).map_err(Kinetics)?;
        let removal_parts = quantize_fraction(kinetics.removed_fraction, self.denominator);
        let recipients = [
            RecipientWeight {
                component: ComponentIx(0),
                weight: self.denominator - removal_parts,
            },
            RecipientWeight {
                component: ComponentIx(1),
                weight: removal_parts,
            },
        ];
        let mut extents = Vec::with_capacity(oil.len());
        let mut receipts = Vec::with_capacity(oil.len() * 2);
        let mut requested_sulfur_removed = 0i128;
        for &ix in &oil {
            let sulfur = sulfur_umol(feed, ix);
            let hard_s = refractory.amounts_umol[&ix];
            let column = |tag: &[u8]| {
                let mut record = Encoder::new();
                record.field(self.layout.as_bytes());
                record.field(&self.reactions.card().encode());
                record.field(&ix.0.to_le_bytes());
                record.field(tag);
                Digest32::of("forl.hds-sulfur-split.provisional.v1", &record.into_bytes())
            };
            let split = StructuralInventory {
                total: sulfur,
                subaccounts: [hard_s],
            }
            .prolong(
                &IntegerApportioner,
                [column(b"refractory")],
                column(b"ordinary"),
                &recipients,
            )
            .map_err(Structural)?;
            let retained = split.children[0].1;
            let removed = split.children[1].1;
            let extent = ReactionExtent(removed.total);
            requested_sulfur_removed = requested_sulfur_removed
                .checked_add(i128::from(removed.total))
                .ok_or(Overflow)?;
            extents.push(HdsCutExtent {
                component: ix,
                requested_sulfur_removed: extent,
                sulfur_removed: extent,
                refractory_removed_umol: removed.subaccounts[0],
                sulfur_retained_umol: retained.total,
                refractory_retained_umol: retained.subaccounts[0],
            });
            receipts.extend(split.receipts);
        }
        let hydrogen_supply = hydrogen::allocate(
            self,
            hydrogen_policy,
            available_hydrogen_nmol,
            no_hydrogen,
            requested_sulfur_removed,
            &mut extents,
            &mut receipts,
        )?;
        let sulfur_removed =
            hydrogen_supply.consumed_umol / i128::from(self.stoichiometry.hydrogen_per_sulfur);
        let reaction_extents: Vec<_> = extents
            .iter()
            .map(|cut| (cut.component.0, cut.sulfur_removed))
            .collect();
        let remaining_refractory: BTreeMap<_, _> = extents
            .iter()
            .map(|cut| (cut.component, cut.refractory_retained_umol))
            .collect();
        let effluent = self
            .reactions
            .apply_to_stream(layout, feed, &reaction_extents)
            .map_err(Reaction)?;
        let mut oil_mass_out_fg = 0i128;
        let product_masses = effluent.cut_masses_fg(layout, weights).map_err(Inventory)?;
        for &ix in &oil {
            if let Some(MaterialAmount::Attributed { bulk_umol, .. }) = effluent.rows().get(&ix) {
                let (carbon, hydrogen) = (bulk_umol[0], bulk_umol[1]);
                if carbon == 0 {
                    if bulk_umol.iter().any(|&n| n != 0) {
                        return Err(ProductHydrogenCarbon(ix));
                    }
                } else {
                    let ratio = hydrogen as f64 / carbon as f64;
                    if ratio < self.product_hydrogen_to_carbon[0]
                        || ratio > self.product_hydrogen_to_carbon[1]
                    {
                        return Err(ProductHydrogenCarbon(ix));
                    }
                }
            }
            oil_mass_out_fg = oil_mass_out_fg
                .checked_add(product_masses.get(&ix).copied().unwrap_or_default())
                .ok_or(Overflow)?;
        }
        let sulfur_retained = total_sulfur.checked_sub(sulfur_removed).ok_or(Overflow)?;
        let sulfur_retained_mass = sulfur_mass(sulfur_retained)?;
        let product_sulfur_ppmw = ppmw(sulfur_retained_mass, oil_mass_out_fg);
        let requested_retained = total_sulfur
            .checked_sub(requested_sulfur_removed)
            .ok_or(Overflow)?;
        let sulfur_quantization_residual_ppmw =
            ppmw(sulfur_mass(requested_retained)?, oil_mass_in_fg) - kinetics.outlet_sulfur_ppmw;
        let sulfur_supply_shortfall_ppmw = ppmw(
            sulfur_mass(
                requested_sulfur_removed
                    .checked_sub(sulfur_removed)
                    .ok_or(Overflow)?,
            )?,
            oil_mass_in_fg,
        );
        let achieved_removed_fraction = if total_sulfur == 0 {
            0.0
        } else {
            sulfur_removed as f64 / total_sulfur as f64
        };
        if !product_sulfur_ppmw.is_finite()
            || !sulfur_quantization_residual_ppmw.is_finite()
            || !sulfur_supply_shortfall_ppmw.is_finite()
            || !achieved_removed_fraction.is_finite()
        {
            return Err(NumericalRange);
        }
        let refractory = RefractorySulfur::new(layout, &effluent, remaining_refractory)?;
        Ok(HydrotreaterProducts {
            effluent,
            refractory,
            kinetics,
            hydrogen_supply,
            extents,
            hydrogen_consumed_umol: sulfur_removed
                .checked_mul(i128::from(self.stoichiometry.hydrogen_per_sulfur))
                .ok_or(Overflow)?,
            hydrogen_sulfide_produced_umol: sulfur_removed,
            oil_mass_in_fg,
            oil_mass_out_fg,
            product_sulfur_ppmw,
            sulfur_quantization_residual_ppmw,
            sulfur_supply_shortfall_ppmw,
            achieved_removed_fraction,
            removal_parts,
            total_parts: self.denominator,
            receipts,
        })
    }
}
