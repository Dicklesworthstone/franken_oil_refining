//! Admission and complete physical identity of L0 reaction-conversion vectors.

use super::*;
use forl_stream::ComponentKind;
use forl_types::UnitCardRef;
use std::collections::BTreeSet;

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

impl L0ConversionCard {
    /// A reaction card must already have passed the balance owner's A·N=0
    /// admission. Every reaction has exactly one conversion channel and one
    /// fraction in every mode. All attributed accounts whose C/H is changed
    /// require explicit product H/C bands, including the remaining feed cut.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        layout: &ComponentLayout,
        reactions: AttributedReactionCard,
        variables: Vec<L0Variable>,
        modes: Vec<L0Mode>,
        mut channels: Vec<ConversionChannel>,
        hydrogen_to_carbon: Vec<(ComponentIx, [f64; 2])>,
        denominator: u64,
    ) -> Result<Self, L0ConversionError> {
        use L0ConversionError::*;
        if reactions.card().id.as_str().split(':').nth(2) != Some("l0") {
            return Err(NonL0Card);
        }
        if layout.digest() != reactions.layout_digest() {
            return Err(LayoutMismatch);
        }
        if denominator == 0 || modes.is_empty() {
            return Err(InvalidCard);
        }
        channels.sort_by_key(|channel| channel.reaction);
        if channels.len() != reactions.reactions().len()
            || channels
                .iter()
                .zip(reactions.reactions())
                .any(|(channel, column)| channel.reaction != column.index)
        {
            return Err(InvalidCard);
        }
        for (channel, column) in channels.iter().zip(reactions.reactions()) {
            let coordinate = reactions.coordinates().binary_search(&channel.driver);
            if coordinate.is_err()
                || column.coefficients[coordinate.expect("checked coordinate")] >= 0
            {
                return Err(InvalidDriver {
                    reaction: channel.reaction,
                    coordinate: channel.driver,
                });
            }
        }
        let mut variables_by_name = BTreeMap::new();
        for variable in variables {
            if !valid_name(&variable.name)
                || !variable.reference.is_finite()
                || !variable.bounds.into_iter().all(f64::is_finite)
                || variable.bounds[0] > variable.bounds[1]
                || variable.reference < variable.bounds[0]
                || variable.reference > variable.bounds[1]
            {
                return Err(InvalidCard);
            }
            let name = variable.name.clone();
            if variables_by_name.insert(name.clone(), variable).is_some() {
                return Err(DuplicateVariable(name));
            }
        }
        let reaction_indices: Vec<_> = channels.iter().map(|channel| channel.reaction).collect();
        let mut modes_by_name = BTreeMap::new();
        for mode in modes {
            if !valid_name(&mode.name)
                || mode.conversions.keys().copied().collect::<Vec<_>>() != reaction_indices
            {
                return Err(InvalidCard);
            }
            for row in mode.conversions.values() {
                if !row.base.is_finite() || !(0.0..=1.0).contains(&row.base) {
                    return Err(InvalidCard);
                }
                for (name, slope) in &row.slopes {
                    if !variables_by_name.contains_key(name) {
                        return Err(UnknownVariable(name.clone()));
                    }
                    if !slope.is_finite() {
                        return Err(InvalidCard);
                    }
                }
            }
            let name = mode.name.clone();
            if modes_by_name.insert(name.clone(), mode).is_some() {
                return Err(DuplicateMode(name));
            }
        }
        let mut bands = BTreeMap::new();
        for (component, band) in hydrogen_to_carbon {
            let position = layout.slots().binary_search_by_key(&component, |row| row.0);
            if !band
                .into_iter()
                .all(|bound| bound.is_finite() && bound >= 0.0)
                || band[0] > band[1]
                || position.is_err()
                || matches!(
                    layout.slots()[position.expect("checked component")].1,
                    ComponentKind::DefinedSpecies { .. }
                )
                || bands.insert(component, band).is_some()
            {
                return Err(InvalidHydrogenCarbonBand(component));
            }
        }
        let mut needs_band = BTreeSet::new();
        for (index, coordinate) in reactions.coordinates().iter().enumerate() {
            if let ReactionCoordinate::AttributedElement {
                component,
                atomic_number: 1 | 6,
            } = *coordinate
                && reactions
                    .reactions()
                    .iter()
                    .any(|column| column.coefficients[index] != 0)
            {
                needs_band.insert(component);
            }
        }
        for component in needs_band {
            if !bands.contains_key(&component) {
                return Err(MissingHydrogenCarbonBand(component));
            }
        }
        Ok(Self {
            reactions,
            variables: variables_by_name,
            modes: modes_by_name,
            channels,
            hydrogen_to_carbon: bands,
            denominator,
        })
    }

    pub fn reactions(&self) -> &AttributedReactionCard {
        &self.reactions
    }

    pub fn variables(&self) -> &BTreeMap<String, L0Variable> {
        &self.variables
    }

    pub fn modes(&self) -> &BTreeMap<String, L0Mode> {
        &self.modes
    }

    pub fn channels(&self) -> &[ConversionChannel] {
        &self.channels
    }

    pub fn hydrogen_to_carbon(&self) -> &BTreeMap<ComponentIx, [f64; 2]> {
        &self.hydrogen_to_carbon
    }

    pub fn denominator(&self) -> u64 {
        self.denominator
    }

    /// Bind physical content independently of the source card reference. An
    /// enclosing network operation can rebind this same law under a derived
    /// card identity without changing the configuration digest.
    pub fn configuration_digest(&self) -> Digest32 {
        let mut record = Encoder::new();
        record.field(self.reactions.layout_digest().as_bytes());
        record.field(b"L0");
        record.field(b"ReactantConversionFraction");
        record.field(b"DecisionOnly");
        record.field(&self.denominator.to_le_bytes());
        record.field(&(self.reactions.coordinates().len() as u64).to_le_bytes());
        for &coordinate in self.reactions.coordinates() {
            encode_coordinate(&mut record, coordinate);
        }
        record.field(&(self.reactions.reactions().len() as u64).to_le_bytes());
        for reaction in self.reactions.reactions() {
            record.field(&reaction.index.to_le_bytes());
            record.field(&(reaction.coefficients.len() as u64).to_le_bytes());
            for coefficient in &reaction.coefficients {
                record.field(&coefficient.to_le_bytes());
            }
        }
        record.field(&(self.variables.len() as u64).to_le_bytes());
        for (name, variable) in &self.variables {
            record.field(name.as_bytes());
            for value in [variable.reference, variable.bounds[0], variable.bounds[1]] {
                record.field(&value.to_bits().to_le_bytes());
            }
        }
        record.field(&(self.modes.len() as u64).to_le_bytes());
        for (name, mode) in &self.modes {
            record.field(name.as_bytes());
            record.field(&(mode.conversions.len() as u64).to_le_bytes());
            for (&reaction, fraction) in &mode.conversions {
                record.field(&reaction.to_le_bytes());
                record.field(&fraction.base.to_bits().to_le_bytes());
                record.field(&(fraction.slopes.len() as u64).to_le_bytes());
                for (name, slope) in &fraction.slopes {
                    record.field(name.as_bytes());
                    record.field(&slope.to_bits().to_le_bytes());
                }
            }
        }
        record.field(&(self.channels.len() as u64).to_le_bytes());
        for channel in &self.channels {
            record.field(&channel.reaction.to_le_bytes());
            encode_coordinate(&mut record, channel.driver);
        }
        record.field(&(self.hydrogen_to_carbon.len() as u64).to_le_bytes());
        for (component, band) in &self.hydrogen_to_carbon {
            record.field(&component.0.to_le_bytes());
            for bound in band {
                record.field(&bound.to_bits().to_le_bytes());
            }
        }
        Digest32::of(
            "forl.l0-conversion.configuration.provisional.v1",
            &record.into_bytes(),
        )
    }

    pub fn rebind(
        self,
        layout: &ComponentLayout,
        card: UnitCardRef,
    ) -> Result<Self, L0ConversionError> {
        if layout.digest() != self.reactions.layout_digest() {
            return Err(L0ConversionError::LayoutMismatch);
        }
        let reactions = AttributedReactionCard::admit_in_layout(
            card,
            layout,
            self.reactions.coordinates().to_vec(),
            self.reactions.reactions().to_vec(),
        )
        .map_err(L0ConversionError::Reaction)?;
        Self::new(
            layout,
            reactions,
            self.variables.into_values().collect(),
            self.modes.into_values().collect(),
            self.channels,
            self.hydrogen_to_carbon.into_iter().collect(),
            self.denominator,
        )
    }
}

fn encode_coordinate(record: &mut Encoder, coordinate: ReactionCoordinate) {
    match coordinate {
        ReactionCoordinate::Species(component) => {
            record.field(&[0]);
            record.field(&component.0.to_le_bytes());
        }
        ReactionCoordinate::AttributedElement {
            component,
            atomic_number,
        } => {
            record.field(&[1]);
            record.field(&component.0.to_le_bytes());
            record.field(&[atomic_number]);
        }
    }
}
