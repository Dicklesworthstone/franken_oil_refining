//! Nonlinear blend prediction tied to actual tank generations and physical draws.
//!
//! Characterization is supplied model evidence. It does not grant laboratory,
//! certificate or lifting authority. All physical movement and element checks
//! still go through the existing atomic tank blend.

use crate::{
    BlendDraw, BlendError, BlendOutcome, ComponentIx, Digest32, ElementQualitySpec,
    ExactApportioner, RecipientWeight, ReferenceKind, SimTimeNs, TankFarm, TankId,
};
use forl_stream::blend::{
    BlendError as BlendRuleError, BlendGrade, BlendInput, BlendQuality, CharacterizedSplitError,
    CharacterizedStock, GradeAssessment, RefutasCard,
};
use forl_types::Encoder;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub enum TankProfileError {
    UnknownTank(TankId),
    WrongTank {
        expected: TankId,
        actual: TankId,
    },
    StaleGeneration {
        tank: TankId,
        expected: u64,
        actual: u64,
    },
    Stock(BlendRuleError),
}

impl std::fmt::Display for TankProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for TankProfileError {}

/// A supplied or derived property profile for exactly one tank generation.
/// The stock itself binds its complete inventory, layout and atomic weights.
/// Fields are private so a profile cannot silently be reused after a receipt.
#[derive(Clone, Debug)]
pub struct TankBlendProfile {
    tank: TankId,
    generation: u64,
    stock: CharacterizedStock,
    digest: Digest32,
}

impl TankBlendProfile {
    /// Admit explicitly supplied characterization against the current stock.
    /// This is evidence admission, not a measurement or release operation.
    pub fn new(
        farm: &TankFarm<'_>,
        tank: &TankId,
        stock: CharacterizedStock,
    ) -> Result<Self, TankProfileError> {
        let physical = farm
            .tank(tank)
            .ok_or_else(|| TankProfileError::UnknownTank(tank.clone()))?;
        stock
            .check_binding(farm.layout, farm.weights, physical.inventory())
            .map_err(TankProfileError::Stock)?;
        let mut bytes = Encoder::new();
        bytes.field(tank.as_str().as_bytes());
        bytes.field(&physical.generation().to_le_bytes());
        bytes.field(stock.digest().as_bytes());
        Ok(Self {
            tank: tank.clone(),
            generation: physical.generation(),
            stock,
            digest: Digest32::of(
                "forl.tankage.blend-profile.provisional.v1",
                &bytes.into_bytes(),
            ),
        })
    }

    pub fn tank(&self) -> &TankId {
        &self.tank
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn stock(&self) -> &CharacterizedStock {
        &self.stock
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn check(&self, farm: &TankFarm<'_>, tank: &TankId) -> Result<(), TankProfileError> {
        if &self.tank != tank {
            return Err(TankProfileError::WrongTank {
                expected: tank.clone(),
                actual: self.tank.clone(),
            });
        }
        let physical = farm
            .tank(tank)
            .ok_or_else(|| TankProfileError::UnknownTank(tank.clone()))?;
        if self.generation != physical.generation() {
            return Err(TankProfileError::StaleGeneration {
                tank: tank.clone(),
                expected: physical.generation(),
                actual: self.generation,
            });
        }
        self.stock
            .check_binding(farm.layout, farm.weights, physical.inventory())
            .map_err(TankProfileError::Stock)
    }
}

#[derive(Debug)]
pub enum CharacterizedBlendError<E> {
    Physical(BlendError<E>),
    Profile(TankProfileError),
    MissingSourceProfile(TankId),
    UnexpectedSourceProfile(TankId),
    MissingHeelProfile(TankId),
    UnexpectedHeelProfile(TankId),
    Split(CharacterizedSplitError<E>),
    InvalidProfileAllocation(TankId),
    InvalidInputIdentity,
    Rule(BlendRuleError),
    OffSpecification {
        quality: BlendQuality,
        assessment: GradeAssessment,
    },
}

impl<E: std::fmt::Debug> std::fmt::Display for CharacterizedBlendError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for CharacterizedBlendError<E> {}

/// The physical witness, actual final-stock assessment, and profiles usable in
/// subsequent homogeneous draws. No coverage is created or refreshed.
#[derive(Debug)]
pub struct CharacterizedBlendOutcome<R> {
    pub physical: BlendOutcome<R>,
    pub quality: BlendQuality,
    pub assessment: GradeAssessment,
    pub destination_profile: TankBlendProfile,
    pub remaining_profiles: BTreeMap<TankId, TankBlendProfile>,
    pub profile_allocation_receipts: BTreeMap<TankId, Vec<R>>,
    digest: Digest32,
}

impl<R> CharacterizedBlendOutcome<R> {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

impl TankFarm<'_> {
    /// Stage the native exact element-constrained blend, then require the
    /// nonlinear grade to pass on the actual moved material plus opening heel.
    /// A late model, grade or binding refusal leaves every tank and release
    /// exactly as it was before the call.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub fn blend_characterized<A: ExactApportioner>(
        &mut self,
        destination: &TankId,
        at: SimTimeNs,
        draws: Vec<BlendDraw>,
        source_profiles: &BTreeMap<TankId, TankBlendProfile>,
        heel_profile: Option<&TankBlendProfile>,
        specification: &ElementQualitySpec,
        card: &RefutasCard,
        grade: &BlendGrade,
        allocator: &A,
    ) -> Result<CharacterizedBlendOutcome<A::Receipt>, CharacterizedBlendError<A::Error>> {
        let required: BTreeSet<_> = draws.iter().map(|draw| draw.source.clone()).collect();
        for source in &required {
            let profile = source_profiles
                .get(source)
                .ok_or_else(|| CharacterizedBlendError::MissingSourceProfile(source.clone()))?;
            profile
                .check(self, source)
                .map_err(CharacterizedBlendError::Profile)?;
        }
        for source in source_profiles.keys() {
            if !required.contains(source) {
                return Err(CharacterizedBlendError::UnexpectedSourceProfile(
                    source.clone(),
                ));
            }
        }
        let destination_tank = self.tank(destination).ok_or_else(|| {
            CharacterizedBlendError::Profile(TankProfileError::UnknownTank(destination.clone()))
        })?;
        match (destination_tank.mass_fg() > 0, heel_profile) {
            (true, None) => {
                return Err(CharacterizedBlendError::MissingHeelProfile(
                    destination.clone(),
                ));
            }
            (false, Some(_)) => {
                return Err(CharacterizedBlendError::UnexpectedHeelProfile(
                    destination.clone(),
                ));
            }
            (_, Some(profile)) => profile
                .check(self, destination)
                .map_err(CharacterizedBlendError::Profile)?,
            (false, None) => {}
        }

        let mut staged = self.clone();
        let physical = staged
            .blend(destination, at, draws, specification, allocator)
            .map_err(CharacterizedBlendError::Physical)?;
        let mut moved_profiles = Vec::with_capacity(physical.withdrawals.len());
        let mut remaining_profiles = BTreeMap::new();
        let mut profile_allocation_receipts = BTreeMap::new();
        let mut derivations = Vec::with_capacity(physical.withdrawals.len());
        for (draw, withdrawal) in physical.receipt.draws().iter().zip(&physical.withdrawals) {
            let profile = source_profiles.get(&draw.source).ok_or_else(|| {
                CharacterizedBlendError::MissingSourceProfile(draw.source.clone())
            })?;
            let recipients = [
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: draw.fraction.retained_weight(),
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: draw.fraction.withdraw_weight(),
                },
            ];
            let split = profile
                .stock
                .split(self.layout, self.weights, allocator, &recipients)
                .map_err(CharacterizedBlendError::Split)?;
            let split_digest = split.digest;
            let mut children = split.children.into_iter();
            let (retained_id, retained) = children.next().ok_or_else(|| {
                CharacterizedBlendError::InvalidProfileAllocation(draw.source.clone())
            })?;
            let (moved_id, moved) = children.next().ok_or_else(|| {
                CharacterizedBlendError::InvalidProfileAllocation(draw.source.clone())
            })?;
            if retained_id != ComponentIx(0)
                || moved_id != ComponentIx(1)
                || children.next().is_some()
                || moved.inventory() != withdrawal.contents.inventory()
            {
                return Err(CharacterizedBlendError::InvalidProfileAllocation(
                    draw.source.clone(),
                ));
            }
            let remaining = TankBlendProfile::new(&staged, &draw.source, retained)
                .map_err(CharacterizedBlendError::Profile)?;
            derivations.push((draw.source.clone(), profile.digest(), split_digest));
            remaining_profiles.insert(draw.source.clone(), remaining);
            profile_allocation_receipts.insert(draw.source.clone(), split.receipts);
            moved_profiles.push(moved);
        }
        let mut inputs =
            Vec::with_capacity(moved_profiles.len() + usize::from(heel_profile.is_some()));
        if let Some(heel) = heel_profile {
            inputs.push(BlendInput {
                id: ReferenceKind::parse("tank-blend-heel")
                    .map_err(|_| CharacterizedBlendError::InvalidInputIdentity)?,
                stock: &heel.stock,
            });
        }
        for (index, stock) in moved_profiles.iter().enumerate() {
            inputs.push(BlendInput {
                id: ReferenceKind::parse(&format!("tank-blend-source-{index}"))
                    .map_err(|_| CharacterizedBlendError::InvalidInputIdentity)?,
                stock,
            });
        }
        let blended = card
            .blend(self.layout, self.weights, &inputs)
            .map_err(CharacterizedBlendError::Rule)?;
        let assessment = grade
            .evaluate(&blended.quality)
            .map_err(CharacterizedBlendError::Rule)?;
        if !assessment.passed() {
            return Err(CharacterizedBlendError::OffSpecification {
                quality: blended.quality,
                assessment,
            });
        }
        let destination_profile = TankBlendProfile::new(&staged, destination, blended.stock)
            .map_err(CharacterizedBlendError::Profile)?;
        let mut bytes = Encoder::new();
        bytes.field(physical.receipt.digest().as_bytes());
        bytes.field(card.digest().as_bytes());
        bytes.field(grade.digest().as_bytes());
        bytes.field(blended.receipt.digest().as_bytes());
        bytes.field(blended.quality.digest().as_bytes());
        bytes.field(assessment.digest().as_bytes());
        bytes.field(destination_profile.digest().as_bytes());
        match heel_profile {
            Some(heel) => {
                bytes.field(&[1]);
                bytes.field(heel.digest().as_bytes());
            }
            None => bytes.field(&[0]),
        }
        bytes.field(&(derivations.len() as u64).to_le_bytes());
        for (source, opening, split) in derivations {
            bytes.field(source.as_str().as_bytes());
            bytes.field(opening.as_bytes());
            bytes.field(split.as_bytes());
            bytes.field(remaining_profiles[&source].digest().as_bytes());
        }
        let digest = Digest32::of(
            "forl.tankage.characterized-blend.provisional.v1",
            &bytes.into_bytes(),
        );
        // Publication follows every fallible physical and property operation.
        *self = staged;
        Ok(CharacterizedBlendOutcome {
            physical,
            quality: blended.quality,
            assessment,
            destination_profile,
            remaining_profiles,
            profile_allocation_receipts,
            digest,
        })
    }
}
