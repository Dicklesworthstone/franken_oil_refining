use super::*;
use forl_balance::ReactionColumn;
use forl_stream::ComponentKind;
use forl_types::UnitCardRef;
use std::collections::BTreeSet;

fn source_kind(card: &UnitCardRef) -> Result<(), ReformerError> {
    let mut parts = card.id.as_str().split(':');
    if parts.next() != Some("card")
        || parts.next() != Some("reformer")
        || parts.next() != Some("l1")
    {
        return Err(ReformerError::NonL1ReformerCard);
    }
    Ok(())
}

fn attributed(layout: &ComponentLayout, component: ComponentIx) -> bool {
    layout
        .slots()
        .binary_search_by_key(&component, |row| row.0)
        .ok()
        .is_some_and(|index| {
            !matches!(
                layout.slots()[index].1,
                ComponentKind::DefinedSpecies { .. }
            )
        })
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl ReformerCard {
    pub fn new(
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        reactions: AttributedReactionCard,
        mut config: ReformerConfig,
    ) -> Result<Self, ReformerError> {
        use ReformerError::*;
        source_kind(reactions.card())?;
        if reactions.layout_digest() != layout.digest() {
            return Err(LayoutMismatch);
        }
        config.grid.validate()?;
        config.base_wait_k.validate(&config.grid, false)?;
        if config.base_wait_k.ron_trend == Trend::Decreasing {
            return Err(InvalidCard(
                "WAIT must not decrease with requested severity",
            ));
        }
        if config.denominator == 0
            || config.hydrogen == config.coke
            || config.feed_classes.is_empty()
            || !attributed(layout, config.coke)
            || config
                .feed_classes
                .keys()
                .any(|component| *component == config.coke || !attributed(layout, *component))
        {
            return Err(InvalidCard(
                "invalid material roles or quantization denominator",
            ));
        }
        let hydrogen = layout
            .bind_species(config.hydrogen)
            .map_err(|error| Reaction(AttributedReactionError::LayoutBinding(error)))?;
        if hydrogen.species.as_str() != "H2" || hydrogen.atoms.as_ref() != &[(1u8, 2u16)][..] {
            return Err(InvalidCard("hydrogen must be actual H2"));
        }
        let law = config.catalyst;
        if law.clean_catalyst_mass_fg == 0
            || !law.fresh_activity.is_finite()
            || !(0.0..=1.0).contains(&law.fresh_activity)
            || law.fresh_activity == 0.0
            || !law.minimum_activity.is_finite()
            || law.minimum_activity <= 0.0
            || law.minimum_activity > law.fresh_activity
            || !law.deactivation_per_coke_mass_ratio.is_finite()
            || law.deactivation_per_coke_mass_ratio < 0.0
            || !law.wait_activity_coefficient_k.is_finite()
            || law.wait_activity_coefficient_k < 0.0
            || !law.maximum_wait_k.is_finite()
            || law.maximum_wait_k <= 0.0
        {
            return Err(InvalidCard("invalid catalyst compensation law"));
        }
        if !config.feed_quality.limits().iter().any(|limit| {
            limit.element == 16
                && u128::from(limit.maximum_numerator) * 2_000_000
                    <= u128::from(limit.maximum_denominator)
        }) {
            return Err(InvalidCard("missing sulfur feed limit at or below 0.5 ppm"));
        }
        let mut band_components = BTreeSet::new();
        for band in &mut config.hydrogen_to_carbon {
            if !attributed(layout, band.component)
                || !band_components.insert(band.component)
                || band.minimum[1] == 0
                || band.maximum[1] == 0
                || u128::from(band.minimum[0]) * u128::from(band.maximum[1])
                    > u128::from(band.maximum[0]) * u128::from(band.minimum[1])
            {
                return Err(InvalidCard("invalid or duplicate H/C band"));
            }
            for ratio in [&mut band.minimum, &mut band.maximum] {
                let divisor = gcd(ratio[0], ratio[1]);
                ratio[0] /= divisor;
                ratio[1] /= divisor;
            }
        }
        config.hydrogen_to_carbon.sort_by_key(|band| band.component);
        if !config
            .feed_classes
            .keys()
            .chain(std::iter::once(&config.coke))
            .all(|component| band_components.contains(component))
        {
            return Err(InvalidCard(
                "every P/N/A and coke account needs an H/C band",
            ));
        }
        config.channels.sort_by_key(|channel| channel.reaction);
        if config.channels.is_empty()
            || config.channels.len() != reactions.reactions().len()
            || !config
                .channels
                .iter()
                .any(|channel| channel.kind == ReactionKind::CokeLaydown)
            || !config.channels.iter().any(|channel| {
                matches!(
                    channel.kind,
                    ReactionKind::NaphtheneDehydrogenation
                        | ReactionKind::ParaffinDehydrocyclization
                )
            })
        {
            return Err(InvalidCard(
                "reformer needs explicit aromatization and coke channels",
            ));
        }
        for (channel, reaction) in config.channels.iter().zip(reactions.reactions()) {
            if channel.reaction != reaction.index {
                return Err(InvalidCard(
                    "reaction channels must cover each admitted column once",
                ));
            }
            channel.fraction.validate(&config.grid, true)?;
            validate_path(layout, &reactions, &config, channel, reaction)?;
        }
        Ok(Self {
            reactions,
            weights: weights.digest(),
            config,
        })
    }

    pub fn reactions(&self) -> &AttributedReactionCard {
        &self.reactions
    }
    pub fn hydrogen(&self) -> ComponentIx {
        self.config.hydrogen
    }
    pub fn coke_component(&self) -> ComponentIx {
        self.config.coke
    }
    pub fn feed_classes(&self) -> &BTreeMap<ComponentIx, PnaClass> {
        &self.config.feed_classes
    }

    /// Physical configuration identity, separate from the reaction source card.
    pub fn configuration_digest(&self) -> Digest32 {
        let config = &self.config;
        let mut out = Encoder::new();
        out.field(self.reactions.layout_digest().as_bytes());
        out.field(self.weights.as_bytes());
        for component in [config.hydrogen, config.coke] {
            out.field(&component.0.to_le_bytes());
        }
        out.field(&(config.feed_classes.len() as u64).to_le_bytes());
        for (component, role) in &config.feed_classes {
            out.field(&component.0.to_le_bytes());
            out.field(&[match role {
                PnaClass::Paraffin => 0,
                PnaClass::Naphthene => 1,
                PnaClass::Aromatic => 2,
            }]);
        }
        for axis in [&config.grid.ron, &config.grid.n_plus_2a] {
            out.field(&(axis.len() as u64).to_le_bytes());
            for value in axis {
                out.field(&value.to_bits().to_le_bytes());
            }
        }
        fn surface(out: &mut Encoder, value: &MonotoneSurface) {
            for trend in [value.ron_trend, value.feed_trend] {
                out.field(&[match trend {
                    Trend::Increasing => 0,
                    Trend::Decreasing => 1,
                    Trend::Constant => 2,
                }]);
            }
            out.field(&(value.values.len() as u64).to_le_bytes());
            for number in &value.values {
                out.field(&number.to_bits().to_le_bytes());
            }
        }
        out.field(&(config.channels.len() as u64).to_le_bytes());
        for channel in &config.channels {
            out.field(&channel.reaction.to_le_bytes());
            out.field(&channel.driver.0.to_le_bytes());
            out.field(&[match channel.kind {
                ReactionKind::NaphtheneDehydrogenation => 0,
                ReactionKind::ParaffinDehydrocyclization => 1,
                ReactionKind::Hydrocracking => 2,
                ReactionKind::CokeLaydown => 3,
            }]);
            surface(&mut out, &channel.fraction);
        }
        surface(&mut out, &config.base_wait_k);
        let law = config.catalyst;
        out.field(&law.clean_catalyst_mass_fg.to_le_bytes());
        out.field(&law.maximum_coke_mass_fg.to_le_bytes());
        for value in [
            law.fresh_activity,
            law.deactivation_per_coke_mass_ratio,
            law.minimum_activity,
            law.wait_activity_coefficient_k,
            law.maximum_wait_k,
        ] {
            out.field(&value.to_bits().to_le_bytes());
        }
        out.field(&(config.hydrogen_to_carbon.len() as u64).to_le_bytes());
        for band in &config.hydrogen_to_carbon {
            out.field(&band.component.0.to_le_bytes());
            for value in band.minimum.into_iter().chain(band.maximum) {
                out.field(&value.to_le_bytes());
            }
        }
        out.field(config.feed_quality.digest().as_bytes());
        out.field(&config.denominator.to_le_bytes());
        out.field(b"carbon-basis-N+2A;opening-feed-channel-extents;constant-severity-coke-compensation;supplied-unqualified");
        Digest32::of(
            "forl.reformer.configuration.provisional.v1",
            &out.into_bytes(),
        )
    }

    pub fn rebind(
        &self,
        layout: &ComponentLayout,
        card: UnitCardRef,
    ) -> Result<Self, ReformerError> {
        if layout.digest() != self.reactions.layout_digest() {
            return Err(ReformerError::LayoutMismatch);
        }
        source_kind(&card)?;
        let reactions = AttributedReactionCard::admit_in_layout(
            card,
            layout,
            self.reactions.coordinates().to_vec(),
            self.reactions.reactions().to_vec(),
        )
        .map_err(ReformerError::Reaction)?;
        Ok(Self {
            reactions,
            weights: self.weights,
            config: self.config.clone(),
        })
    }
}

/// Check family roles/signs, leaving all A·N and inventory feasibility checks
/// with the admitted reaction owner. This forbids carbon-slack and species
/// relabeling cards from masquerading as a reformer path.
fn validate_path(
    layout: &ComponentLayout,
    reactions: &AttributedReactionCard,
    config: &ReformerConfig,
    channel: &ReformerChannel,
    reaction: &ReactionColumn,
) -> Result<(), ReformerError> {
    use ReactionKind::*;
    let invalid = || ReformerError::InvalidCard("reaction disagrees with declared reformer path");
    let role = *config
        .feed_classes
        .get(&channel.driver)
        .ok_or_else(invalid)?;
    if (channel.kind == NaphtheneDehydrogenation && role != PnaClass::Naphthene)
        || (channel.kind == ParaffinDehydrocyclization && role != PnaClass::Paraffin)
        || (channel.kind == Hydrocracking && role == PnaClass::Aromatic)
    {
        return Err(invalid());
    }
    let (mut driver_c, mut driver_h, mut h2, mut product_carbon, mut light_ends) =
        (0, 0, 0, false, false);
    for (&coordinate, &coefficient) in reactions
        .coordinates()
        .iter()
        .zip(reaction.coefficients.iter())
    {
        if coefficient == 0 {
            continue;
        }
        match coordinate {
            ReactionCoordinate::Species(component) if component == config.hydrogen => {
                h2 = coefficient
            }
            ReactionCoordinate::Species(component) => {
                if channel.kind != Hydrocracking || coefficient <= 0 {
                    return Err(invalid());
                }
                let species = layout.bind_species(component).map_err(|error| {
                    ReformerError::Reaction(AttributedReactionError::LayoutBinding(error))
                })?;
                let carbon = species
                    .atoms
                    .iter()
                    .find(|entry| entry.0 == 6)
                    .map_or(0, |entry| entry.1);
                let hydrogen = species
                    .atoms
                    .iter()
                    .find(|entry| entry.0 == 1)
                    .map_or(0, |entry| entry.1);
                if !(1..=4).contains(&carbon)
                    || hydrogen != 2 * carbon + 2
                    || species
                        .atoms
                        .iter()
                        .any(|entry| entry.0 != 1 && entry.0 != 6)
                {
                    return Err(invalid());
                }
                light_ends = true;
            }
            ReactionCoordinate::AttributedElement {
                component,
                atomic_number,
            } => {
                if atomic_number != 1 && atomic_number != 6 {
                    return Err(invalid());
                }
                if component == channel.driver {
                    if coefficient >= 0 {
                        return Err(invalid());
                    }
                    if atomic_number == 6 {
                        driver_c = coefficient;
                    } else {
                        driver_h = coefficient;
                    }
                } else if component == config.coke {
                    if channel.kind != CokeLaydown || coefficient <= 0 {
                        return Err(invalid());
                    }
                    if atomic_number == 6 {
                        product_carbon = true;
                    }
                } else {
                    if !matches!(
                        channel.kind,
                        NaphtheneDehydrogenation | ParaffinDehydrocyclization
                    ) || coefficient <= 0
                        || config.feed_classes.get(&component) != Some(&PnaClass::Aromatic)
                    {
                        return Err(invalid());
                    }
                    if atomic_number == 6 {
                        product_carbon = true;
                    }
                }
            }
        }
    }
    if driver_c >= 0 || driver_h >= 0 {
        return Err(invalid());
    }
    match channel.kind {
        Hydrocracking if h2 < 0 && light_ends && !product_carbon => Ok(()),
        NaphtheneDehydrogenation | ParaffinDehydrocyclization | CokeLaydown
            if h2 > 0 && product_carbon && !light_ends =>
        {
            Ok(())
        }
        _ => Err(invalid()),
    }
}
