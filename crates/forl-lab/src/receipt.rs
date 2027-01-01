//! A prediction that was there before its result (§20.13). Only such a one says how good the laboratory is.

use crate::error::LabError;
use forl_claim::{Claim, ClaimId, ClaimPayload, MeasurementStatus, MethodObservable, MethodResult};
use forl_types::{Digest32, Encoder, SimTimeNs};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredictionReceipt {
    claim: ClaimId,
    prediction: MethodObservable,
    sealed_at: SimTimeNs,
}

impl PredictionReceipt {
    /// Seals an estimate. A measurement predicts nothing.
    pub fn seal(
        prediction: &Claim<MethodObservable>,
        sealed_at: SimTimeNs,
    ) -> Result<Self, LabError> {
        let value = &prediction.body().value;
        if matches!(value.status(), MeasurementStatus::Measured { .. }) {
            return Err(LabError::Measured);
        }
        Ok(Self {
            claim: prediction.id(),
            prediction: value.clone(),
            sealed_at,
        })
    }

    /// Binds the claim, what it says and when that was sealed.
    #[must_use]
    pub fn digest(&self) -> Digest32 {
        let mut enc = Encoder::new();
        enc.field(self.claim.0.as_bytes());
        enc.field(&self.prediction.encode_payload());
        enc.field(&self.sealed_at.0.to_le_bytes());
        Digest32::of("forl.prediction_receipt.v1", &enc.into_bytes())
    }

    /// What was predicted and what came out, side by side. The result counts only if it is of the same sample by the same
    /// method, and if the prediction was sealed before it was available.
    pub fn against<'a>(
        &'a self,
        measured: &'a MethodObservable,
        available: SimTimeNs,
    ) -> Result<(&'a MethodResult, &'a MethodResult), LabError> {
        let key = self.prediction.key();
        let result = measured.under(key)?;
        if measured.sample() != self.prediction.sample() {
            let sample = measured.sample().clone();
            return Err(LabError::Unsealed { sample });
        }
        if self.sealed_at >= available {
            let sealed_at = self.sealed_at;
            return Err(LabError::Late {
                sealed_at,
                available,
            });
        }
        Ok((self.prediction.under(key)?, result))
    }
}
