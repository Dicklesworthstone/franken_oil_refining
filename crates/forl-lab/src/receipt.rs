//! A prediction that was there before its result (§20.13). Only such a one says how good the laboratory is.
//!
//! A receipt with an early time on it proves nothing, because anybody can write one. What counts is that the book of seals holds
//! it, and nothing enters that book but at its end.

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
    /// Binds the claim, what it says and when that was sealed.
    #[must_use]
    pub fn digest(&self) -> Digest32 {
        let mut enc = Encoder::new();
        enc.field(self.claim.0.as_bytes());
        enc.field(&self.prediction.encode_payload());
        enc.field(&self.sealed_at.0.to_le_bytes());
        Digest32::of("forl.prediction_receipt.v1", &enc.into_bytes())
    }
}

/// The seals in the order in which they were set, on one timeline.
#[derive(Clone, Debug, Default)]
pub struct SealBook {
    /// A receipt's digest, and the book's head once it was in.
    seals: Vec<(Digest32, Digest32)>,
    last: Option<SimTimeNs>,
}

impl SealBook {
    /// Seals an estimate now. A measurement predicts nothing, and no seal is set before the last one.
    pub fn seal(
        &mut self,
        prediction: &Claim<MethodObservable>,
        now: SimTimeNs,
    ) -> Result<PredictionReceipt, LabError> {
        let value = &prediction.body().value;
        if matches!(value.status(), MeasurementStatus::Measured { .. }) {
            return Err(LabError::Measured);
        }
        if let Some(last) = self.last.filter(|last| now < *last) {
            return Err(LabError::Backdated { now, last });
        }
        let receipt = PredictionReceipt {
            claim: prediction.id(),
            prediction: value.clone(),
            sealed_at: now,
        };
        let digest = receipt.digest();
        let mut enc = Encoder::new();
        if let Some(head) = self.head() {
            enc.field(head.as_bytes());
        }
        enc.field(digest.as_bytes());
        let head = Digest32::of("forl.prediction_seal.v1", &enc.into_bytes());
        self.seals.push((digest, head));
        self.last = Some(now);
        Ok(receipt)
    }

    /// Binds every seal so far and their order. Whoever keeps the book elsewhere pins this.
    #[must_use]
    pub fn head(&self) -> Option<Digest32> {
        self.seals.last().map(|(_, head)| *head)
    }

    /// What was predicted and what came out, side by side. The result counts only if it is of the same sample by the same
    /// method, if this book holds the receipt, and if that was sealed before the result was available.
    pub fn against<'a>(
        &self,
        receipt: &'a PredictionReceipt,
        measured: &'a MethodObservable,
        available: SimTimeNs,
    ) -> Result<(&'a MethodResult, &'a MethodResult), LabError> {
        let prediction = &receipt.prediction;
        let result = measured.under(prediction.key())?;
        let digest = receipt.digest();
        let held = self.seals.iter().any(|(sealed, _)| *sealed == digest);
        if !held || measured.sample() != prediction.sample() {
            let sample = measured.sample().clone();
            return Err(LabError::Unsealed { sample });
        }
        let sealed_at = receipt.sealed_at;
        if sealed_at >= available {
            return Err(LabError::Late {
                sealed_at,
                available,
            });
        }
        Ok((prediction.under(prediction.key())?, result))
    }
}
