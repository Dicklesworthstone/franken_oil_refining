//! Atomic physical blends constrained by exact final-stock composition.

use crate::{
    Digest32, DrawFraction, ExactApportioner, MovementError, MovementReceipt, ReceiptInput,
    ReferenceKind, SimTimeNs, TankError, TankFarm, TankId, Withdrawal,
};
use forl_stream::{ElementQualityReport, ElementQualitySpec, QualityError};
use forl_types::Encoder;

/// Draw a fraction of the actual opening source stock, not a nominal mass.
/// Sources must be distinct and cannot include the destination tank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendDraw {
    pub source: TankId,
    pub fraction: DrawFraction,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlendError<E> {
    EmptyRecipe,
    DuplicateSource(TankId),
    DestinationIsSource(TankId),
    InvalidInputIdentity,
    Movement(MovementError<E>),
    Quality(QualityError),
    /// The report describes the prospective complete destination, including
    /// its heel. No source, destination or release coverage was changed.
    OffSpecification(ElementQualityReport),
}

impl<E> From<TankError> for BlendError<E> {
    fn from(error: TankError) -> Self {
        Self::Movement(MovementError::Tank(error))
    }
}

impl<E: std::fmt::Debug> std::fmt::Display for BlendError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for BlendError<E> {}

/// A successful development witness for one complete, accepted blend.
/// Generic allocator evidence accompanies the outcome separately; this digest
/// binds native movement receipts and does not encode an unknown proof format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendReceipt {
    at: SimTimeNs,
    destination: TankId,
    draws: Vec<BlendDraw>,
    before_farm: Digest32,
    after_farm: Digest32,
    quality: Digest32,
    withdrawals: Vec<MovementReceipt>,
    receipt: MovementReceipt,
    digest: Digest32,
}

impl BlendReceipt {
    pub fn at(&self) -> SimTimeNs {
        self.at
    }
    pub fn destination(&self) -> &TankId {
        &self.destination
    }
    pub fn draws(&self) -> &[BlendDraw] {
        &self.draws
    }
    pub fn before_farm_digest(&self) -> Digest32 {
        self.before_farm
    }
    pub fn after_farm_digest(&self) -> Digest32 {
        self.after_farm
    }
    pub fn quality_digest(&self) -> Digest32 {
        self.quality
    }
    pub fn withdrawals(&self) -> &[MovementReceipt] {
        &self.withdrawals
    }
    pub fn destination_receipt(&self) -> &MovementReceipt {
        &self.receipt
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Debug)]
pub struct BlendOutcome<R> {
    pub quality: ElementQualityReport,
    pub receipt: BlendReceipt,
    /// Canonical source order. Contents are already in the destination; these
    /// returned values retain the actual moved material and allocator evidence.
    pub withdrawals: Vec<Withdrawal<R>>,
}

impl TankFarm<'_> {
    /// Stage distinct source withdrawals and one simultaneous destination fill.
    /// Every actual final-stock quality limit must pass before publishing any
    /// change. The destination's opening stock and heel participate in quality.
    ///
    /// This is a supplied physical constraint, not a CoA or authority to lift.
    /// A successful nonzero receipt changes the existing quality generation and
    /// makes an earlier release stale exactly as an ordinary receipt does.
    pub fn blend<A: ExactApportioner>(
        &mut self,
        destination: &TankId,
        at: SimTimeNs,
        mut draws: Vec<BlendDraw>,
        specification: &ElementQualitySpec,
        allocator: &A,
    ) -> Result<BlendOutcome<A::Receipt>, BlendError<A::Error>> {
        if draws.is_empty() {
            return Err(BlendError::EmptyRecipe);
        }
        if self.tank(destination).is_none() {
            return Err(TankError::UnknownTank(destination.clone()).into());
        }
        draws.sort_by(|a, b| a.source.cmp(&b.source));
        for (index, draw) in draws.iter().enumerate() {
            if &draw.source == destination {
                return Err(BlendError::DestinationIsSource(destination.clone()));
            }
            if index > 0 && draws[index - 1].source == draw.source {
                return Err(BlendError::DuplicateSource(draw.source.clone()));
            }
            if self.tank(&draw.source).is_none() {
                return Err(TankError::UnknownTank(draw.source.clone()).into());
            }
        }
        let before_farm = self.digest();
        let mut staged = self.clone();
        let mut withdrawals = Vec::with_capacity(draws.len());
        let mut inputs = Vec::with_capacity(draws.len());
        for (index, draw) in draws.iter().enumerate() {
            let segregation = staged
                .tank(&draw.source)
                .ok_or_else(|| TankError::UnknownTank(draw.source.clone()))?
                .spec()
                .segregation
                .clone();
            let withdrawal = staged
                .withdraw(&draw.source, at, draw.fraction, allocator)
                .map_err(BlendError::Movement)?;
            inputs.push(ReceiptInput {
                id: ReferenceKind::parse(&format!("blend-input-{index}"))
                    .map_err(|_| BlendError::InvalidInputIdentity)?,
                segregation,
                contents: withdrawal.contents.clone(),
            });
            withdrawals.push(withdrawal);
        }
        // One n-ary fill includes the destination's opening stock and advances
        // its generation only once, independent of source declaration order.
        let received = staged.receive(destination, at, inputs)?;
        let final_stock = staged
            .tank(destination)
            .ok_or_else(|| TankError::UnknownTank(destination.clone()))?;
        let quality = specification
            .evaluate(staged.layout, staged.weights, final_stock.inventory())
            .map_err(BlendError::Quality)?;
        if !quality.passed() {
            return Err(BlendError::OffSpecification(quality));
        }
        let after_farm = staged.digest();
        let mut encoded = Encoder::new();
        encoded.field(&at.0.to_le_bytes());
        encoded.field(destination.as_str().as_bytes());
        encoded.field(before_farm.as_bytes());
        encoded.field(after_farm.as_bytes());
        encoded.field(specification.digest().as_bytes());
        encoded.field(quality.digest().as_bytes());
        encoded.field(&(draws.len() as u64).to_le_bytes());
        for (draw, withdrawal) in draws.iter().zip(&withdrawals) {
            encoded.field(draw.source.as_str().as_bytes());
            draw.fraction.encode(&mut encoded);
            encoded.field(withdrawal.receipt.digest().as_bytes());
        }
        encoded.field(received.digest().as_bytes());
        let receipt = BlendReceipt {
            at,
            destination: destination.clone(),
            draws,
            before_farm,
            after_farm,
            quality: quality.digest(),
            withdrawals: withdrawals
                .iter()
                .map(|draw| draw.receipt.clone())
                .collect(),
            receipt: received,
            digest: Digest32::of("forl.tankage.blend.provisional.v1", &encoded.into_bytes()),
        };
        *self = staged;
        Ok(BlendOutcome {
            quality,
            receipt,
            withdrawals,
        })
    }
}
