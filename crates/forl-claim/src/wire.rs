//! A claim as bytes: what is stored and what is sent (§7.3; BD-046).
//!
//! Reading bytes gives no [`ClaimBody`] to the caller, only a [`Claim`](crate::Claim) through
//! [`Claim::from_wire`](crate::Claim::from_wire). Otherwise anyone could write down the bytes of an exact integer and take it out.

use crate::claim::{CLAIM_DOMAIN, ClaimBody, ClaimId, ValidationScope, basis_name, by_name};
use crate::evidence::{
    ClaimError, ClaimKind, EventObservationClass, EvidenceClass, EvidenceFloor, EvidenceLane,
    LaneSet, SubjectWorld,
};
use crate::no_launder::EdgeKind;
use crate::state::EpistemicTag;
use crate::value::{ClaimPayload, Reading};
use forl_qty::{Additivity, BlendRuleCardId, ExtBy, ShrinkageCardId, WeightBasis};
use forl_types::{
    AxisStamp, DecodeError, DecodeErrorKind, Decoder, Digest32, Encoder, RightsLabel, TenantId,
};

/// The schema of a claim on its way.
pub const CLAIM_WIRE_SCHEMA: &str = "forl.claim_wire.v1";

/// A claim on its way. Nothing in it is believed yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimWire {
    /// The id that the sender gives it.
    pub id: ClaimId,
    /// What the sender says of the claim's worth: a class, a colour, a calibration score. All three are computed, so a
    /// claim that comes with any of them is refused (PO-RET-07, NL-8).
    pub asserted: Option<String>,
    /// [`ClaimBody::canonical_bytes`].
    pub body: Vec<u8>,
}

impl ClaimWire {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.field(CLAIM_WIRE_SCHEMA.as_bytes());
        enc.field(self.id.0.as_bytes());
        enc.field(self.asserted.as_deref().unwrap_or("").as_bytes());
        enc.field(&self.body);
        enc.into_bytes()
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ClaimError> {
        let mut dec = Decoder::new(CLAIM_WIRE_SCHEMA, bytes);
        schema(&mut dec, CLAIM_WIRE_SCHEMA)?;
        let wire = Self {
            id: ClaimId(Digest32::from_bytes(dec.fixed()?)),
            asserted: some(dec.text()?).map(str::to_owned),
            body: dec.field()?.to_vec(),
        };
        dec.finish()?;
        Ok(wire)
    }
}

fn some(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

fn schema(dec: &mut Decoder<'_>, name: &str) -> Result<(), DecodeError> {
    if dec.text()? == name {
        Ok(())
    } else {
        Err(dec.error(DecodeErrorKind::UnknownVersion))
    }
}

/// Holds the field that was read last to what its type accepts.
fn valid<V>(dec: &Decoder<'_>, value: Option<V>) -> Result<V, DecodeError> {
    value.ok_or_else(|| dec.error(DecodeErrorKind::InvalidValue))
}

/// The one of these values that has this name.
fn named<V: Copy, const N: usize>(
    dec: &mut Decoder<'_>,
    all: [V; N],
    name: fn(V) -> &'static str,
) -> Result<V, DecodeError> {
    let text = dec.text()?;
    valid(dec, all.into_iter().find(|value| name(*value) == text))
}

fn digest(dec: &mut Decoder<'_>) -> Result<Digest32, DecodeError> {
    Ok(Digest32::from_bytes(dec.fixed()?))
}

fn digest_or_none(dec: &mut Decoder<'_>) -> Result<Option<Digest32>, DecodeError> {
    let bytes = dec.field()?;
    if bytes.is_empty() {
        return Ok(None);
    }
    valid(dec, bytes.try_into().ok())
        .map(Digest32::from_bytes)
        .map(Some)
}

fn additivity(bytes: &[u8]) -> Result<Additivity, DecodeError> {
    let mut dec = Decoder::new("Additivity", bytes);
    let read = match dec.text()? {
        "Extensive" => Additivity::Extensive {
            by: named(
                &mut dec,
                [ExtBy::Mass, ExtBy::Moles, ExtBy::Energy],
                by_name,
            )?,
        },
        "IntensiveWeighted" => Additivity::IntensiveWeighted {
            basis: named(
                &mut dec,
                [
                    WeightBasis::MassFraction,
                    WeightBasis::MoleFraction,
                    WeightBasis::VolumeFraction,
                ],
                basis_name,
            )?,
        },
        card @ ("StdVolume" | "NonAdditive") => {
            let [one] = dec.fixed()?;
            valid(&dec, (one == 1).then_some(()))?;
            let id = dec.text()?;
            if card == "StdVolume" {
                let shrinkage = valid(&dec, ShrinkageCardId::parse(id).ok())?;
                Additivity::StdVolume { shrinkage }
            } else {
                let rule = valid(&dec, BlendRuleCardId::parse(id).ok())?;
                Additivity::NonAdditive { rule }
            }
        }
        "Refuse" => Additivity::Refuse,
        _ => return Err(dec.error(DecodeErrorKind::InvalidValue)),
    };
    dec.finish()?;
    Ok(read)
}

fn floor(bytes: &[u8]) -> Result<Vec<EvidenceClass>, DecodeError> {
    let mut dec = Decoder::new("EvidenceFloor", bytes);
    let mut classes = Vec::new();
    while !dec.is_empty() {
        classes.push(match dec.text()? {
            "Measured" => EvidenceClass::Measured,
            "Derived" => EvidenceClass::Derived,
            "ModelledCalibrated" => EvidenceClass::ModelledCalibrated,
            "ModelledUncalibrated" => EvidenceClass::ModelledUncalibrated,
            "Transferred" => EvidenceClass::Transferred {
                aoa: dec.text()?.to_owned(),
            },
            "Elicited" => EvidenceClass::Elicited,
            "Assumed" => EvidenceClass::Assumed,
            "Assertion" => EvidenceClass::Assertion,
            _ => return Err(dec.error(DecodeErrorKind::InvalidValue)),
        });
    }
    Ok(classes)
}

fn inputs(bytes: &[u8]) -> Result<Vec<(EdgeKind, ClaimId)>, DecodeError> {
    let mut dec = Decoder::new("ClaimInputs", bytes);
    let mut read = Vec::new();
    while !dec.is_empty() {
        let edge = named(&mut dec, EdgeKind::ALL, EdgeKind::as_str)?;
        read.push((edge, ClaimId(digest(&mut dec)?)));
    }
    Ok(read)
}

impl<T: ClaimPayload> ClaimBody<T> {
    /// The body that these canonical bytes are of. There is only one spelling of each body, and any other is refused.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, ClaimError> {
        let mut dec = Decoder::new(CLAIM_DOMAIN, bytes);
        schema(&mut dec, CLAIM_DOMAIN)?;
        let (subject, prop_key, support) = (
            dec.text()?.to_owned(),
            dec.text()?.to_owned(),
            dec.text()?.to_owned(),
        );
        let additivity = additivity(dec.field()?)?;
        let payload = dec.field()?;
        let value = T::decode_payload(payload, &Reading(()));
        let value = valid(&dec, value.filter(|value| value.check().is_ok()))?;
        let epistemic = named(&mut dec, EpistemicTag::ALL, EpistemicTag::as_str)?;
        let evidence = EvidenceFloor::from_classes(floor(dec.field()?)?)?;
        let world = dec.text()?;
        let world: fn(String) -> SubjectWorld = match world {
            "Real" => SubjectWorld::Real,
            "Archetype" => SubjectWorld::Archetype,
            "Synthetic" => SubjectWorld::Synthetic,
            _ => return Err(dec.error(DecodeErrorKind::InvalidValue).into()),
        };
        let subject_world = world(dec.text()?.to_owned());
        let kind = named(&mut dec, ClaimKind::ALL, ClaimKind::as_str)?;
        let [bits] = dec.fixed()?;
        let lanes = EvidenceLane::ALL
            .into_iter()
            .filter(|lane| bits & LaneSet::singleton(*lane).bits() != 0);
        let lanes = LaneSet::from_lanes(lanes)?;
        let scope = ValidationScope {
            validity_box: dec.text()?.to_owned(),
            calibration: digest_or_none(&mut dec)?,
            transfer: digest_or_none(&mut dec)?,
        };
        let observation = match some(dec.text()?) {
            None => None,
            Some(name) => {
                let mut all = EventObservationClass::ALL.into_iter();
                Some(valid(&dec, all.find(|class| class.as_str() == name))?)
            }
        };
        let rights = dec.field()?;
        let rights = valid(&dec, RightsLabel::decode(rights).ok())?;
        let pilot_tenant = match some(dec.text()?) {
            None => None,
            Some(name) => Some(valid(&dec, TenantId::parse(name).ok())?),
        };
        let authority = dec.text()?.to_owned();
        let time = dec.field()?;
        let time = valid(&dec, AxisStamp::decode(time).ok())?;
        let supersedes = digest_or_none(&mut dec)?.map(ClaimId);
        let record = digest_or_none(&mut dec)?;
        let inputs = inputs(dec.field()?)?;
        // What follows from the whole is reported at the last field.
        let whole = dec.error(DecodeErrorKind::InvalidValue);
        dec.finish()?;
        let body = Self {
            subject,
            prop_key,
            support,
            additivity,
            value,
            epistemic,
            evidence,
            subject_world,
            kind,
            lanes,
            scope,
            observation,
            rights,
            pilot_tenant,
            authority,
            time,
            supersedes,
            record,
            inputs,
        };
        // Lane bits that mean nothing, classes out of order or a second spelling of a number all end here.
        let in_order = body.inputs.windows(2).all(|pair| pair[0] < pair[1]);
        if !in_order || body.canonical_bytes() != bytes {
            return Err(whole.into());
        }
        Ok(body)
    }
}
