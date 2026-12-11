//! Admission and identity of a characterized HDS material card.
use super::*;
use forl_balance::ReactionColumn;
use forl_balance::attributed_reaction::{AttributedReactionCard, ReactionCoordinate};
use forl_types::UnitCardRef;
use std::collections::BTreeSet;

/// Every present component other than the two reaction-gas species has an
/// explicit role. Free traces are retained unchanged; bound organic chlorine
/// follows its declared component and contributes to that cut's inlet mass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HydrotreaterComponent {
    Oil,
    Unreacted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HdsStoichiometry {
    pub hydrogen: ComponentIx,
    pub hydrogen_sulfide: ComponentIx,
    /// Integer moles H₂ per mole sulfur removed, at least one. The card's HDS
    /// column puts 2*(this-1) H atoms into oil for each H₂S molecule produced.
    pub hydrogen_per_sulfur: u16,
}

#[derive(Clone, Debug)]
pub struct HydrotreaterCard {
    pub(super) layout: Digest32,
    pub(super) components: BTreeMap<ComponentIx, HydrotreaterComponent>,
    pub(super) stoichiometry: HdsStoichiometry,
    pub(super) kinetics: HdsKinetics,
    pub(super) product_hydrogen_to_carbon: [f64; 2],
    pub(super) denominator: u64,
    pub(super) reactions: AttributedReactionCard,
}

impl HydrotreaterCard {
    /// All coefficients, material roles, reaction stoichiometry, fixed-point
    /// resolution and product H/C limits must be explicitly characterized.
    pub fn new(
        card: UnitCardRef,
        layout: &ComponentLayout,
        components: impl IntoIterator<Item = (ComponentIx, HydrotreaterComponent)>,
        stoichiometry: HdsStoichiometry,
        kinetics: HdsKinetics,
        product_hydrogen_to_carbon: [f64; 2],
        recovery_denominator: u64,
    ) -> Result<Self, HydrotreaterError> {
        use HydrotreaterError::*;
        if recovery_denominator == 0
            || stoichiometry.hydrogen_per_sulfur == 0
            || stoichiometry.hydrogen == stoichiometry.hydrogen_sulfide
            || !product_hydrogen_to_carbon
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.0)
            || product_hydrogen_to_carbon[0] > product_hydrogen_to_carbon[1]
        {
            return Err(InvalidCard);
        }
        for (ix, expected_name, expected_formula) in [
            (stoichiometry.hydrogen, "H2", &[(1u8, 2u16)][..]),
            (
                stoichiometry.hydrogen_sulfide,
                "H2S",
                &[(1u8, 2u16), (16, 1)][..],
            ),
        ] {
            let species = layout
                .bind_species(ix)
                .map_err(|error| Reaction(AttributedReactionError::LayoutBinding(error)))?;
            if species.species.as_str() != expected_name
                || species.atoms.as_ref() != expected_formula
            {
                return Err(WrongGasSpecies(ix));
            }
        }
        let mut roles = BTreeMap::new();
        for (ix, role) in components {
            if ix == stoichiometry.hydrogen || ix == stoichiometry.hydrogen_sulfide {
                return Err(InvalidCard);
            }
            let component_kind = kind(layout, ix)?;
            if role == HydrotreaterComponent::Oil
                && matches!(component_kind, ComponentKind::DefinedSpecies { .. })
            {
                return Err(MolecularOil(ix));
            }
            if roles.insert(ix, role).is_some() {
                return Err(DuplicateComponent(ix));
            }
        }
        let oil: Vec<_> = roles
            .iter()
            .filter_map(|(&ix, role)| (*role == HydrotreaterComponent::Oil).then_some(ix))
            .collect();
        if oil.is_empty() {
            return Err(InvalidCard);
        }
        use ReactionCoordinate::{AttributedElement, Species};
        let mut coordinates = BTreeSet::from([
            Species(stoichiometry.hydrogen),
            Species(stoichiometry.hydrogen_sulfide),
        ]);
        for &ix in &oil {
            for atomic_number in [1, 16] {
                coordinates.insert(AttributedElement {
                    component: ix,
                    atomic_number,
                });
            }
        }
        let coordinates: Vec<_> = coordinates.into_iter().collect();
        let h2_per_s = i32::from(stoichiometry.hydrogen_per_sulfur);
        let columns = oil
            .iter()
            .map(|&ix| ReactionColumn {
                index: ix.0,
                coefficients: coordinates
                    .iter()
                    .map(|coordinate| match *coordinate {
                        Species(component) if component == stoichiometry.hydrogen => -h2_per_s,
                        Species(component) if component == stoichiometry.hydrogen_sulfide => 1,
                        AttributedElement {
                            component,
                            atomic_number: 16,
                        } if component == ix => -1,
                        AttributedElement {
                            component,
                            atomic_number: 1,
                        } if component == ix => 2 * (h2_per_s - 1),
                        _ => 0,
                    })
                    .collect(),
            })
            .collect();
        let reactions = AttributedReactionCard::admit_in_layout(card, layout, coordinates, columns)
            .map_err(Reaction)?;
        Ok(Self {
            layout: layout.digest(),
            components: roles,
            stoichiometry,
            kinetics,
            product_hydrogen_to_carbon,
            denominator: recovery_denominator,
            reactions,
        })
    }

    pub fn reactions(&self) -> &AttributedReactionCard {
        &self.reactions
    }

    pub fn kinetics(&self) -> &HdsKinetics {
        &self.kinetics
    }

    pub fn stoichiometry(&self) -> HdsStoichiometry {
        self.stoichiometry
    }

    pub fn components(&self) -> &BTreeMap<ComponentIx, HydrotreaterComponent> {
        &self.components
    }

    /// Identity of every admitted physical parameter, independently of the
    /// caller's source-card reference. Operating conditions and caloric laws
    /// belong to the enclosing operation and must be bound there as well.
    pub fn configuration_digest(&self) -> Digest32 {
        let mut record = Encoder::new();
        record.field(self.layout.as_bytes());
        record.field(&(self.components.len() as u64).to_le_bytes());
        for (component, role) in &self.components {
            record.field(&component.0.to_le_bytes());
            record.field(&[match role {
                HydrotreaterComponent::Oil => 0,
                HydrotreaterComponent::Unreacted => 1,
            }]);
        }
        record.field(&self.stoichiometry.hydrogen.0.to_le_bytes());
        record.field(&self.stoichiometry.hydrogen_sulfide.0.to_le_bytes());
        record.field(&self.stoichiometry.hydrogen_per_sulfur.to_le_bytes());
        let c = self.kinetics.coefficients();
        for value in [
            c.order,
            c.rate_at_reference,
            c.activation_temperature_k,
            c.reference_temperature_k,
            c.reference_hydrogen_pressure_pa,
            c.hydrogen_pressure_order,
            c.lhsv_exponent,
            c.refractory_inhibition,
        ] {
            record.field(&value.to_bits().to_le_bytes());
        }
        let d = self.kinetics.domain();
        for range in [
            d.temperature_k,
            d.hydrogen_partial_pressure_pa,
            d.lhsv_per_hour,
            d.inlet_sulfur_ppmw,
            self.product_hydrogen_to_carbon,
        ] {
            for value in range {
                record.field(&value.to_bits().to_le_bytes());
            }
        }
        record.field(&self.denominator.to_le_bytes());
        Digest32::of(
            "forl.hydrotreater.configuration.provisional.v1",
            &record.into_bytes(),
        )
    }

    /// Re-admit the same material law under an explicitly derived operation
    /// identity. This preserves the exact energy/molecular card equality used
    /// by the independent audit; it does not supply qualification evidence.
    pub fn rebind(
        self,
        layout: &ComponentLayout,
        card: UnitCardRef,
    ) -> Result<Self, HydrotreaterError> {
        if self.layout != layout.digest() {
            return Err(HydrotreaterError::LayoutMismatch);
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
