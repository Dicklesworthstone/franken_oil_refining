//! The hidden numbers of a world, by name.

use forl_gym_contract::{CanonicalRecord, DecodeError, Decoder, Encoder};
use std::collections::BTreeMap;
use std::fmt;

/// Named numbers. Every one of them is finite and none is a negative zero, so equal maps have equal bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Theta(BTreeMap<String, f64>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThetaError {
    /// This number is not finite, or in bytes a negative zero.
    Unusable(String),
    /// The same name twice, or in bytes names out of order.
    Disordered,
    Decode(DecodeError),
}

impl fmt::Display for ThetaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unusable(name) => write!(f, "{name} is no usable number"),
            Self::Disordered => write!(f, "names are repeated or out of order"),
            Self::Decode(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ThetaError {}

impl From<DecodeError> for ThetaError {
    fn from(error: DecodeError) -> Self {
        Self::Decode(error)
    }
}

impl Theta {
    pub fn new<'a>(numbers: impl IntoIterator<Item = (&'a str, f64)>) -> Result<Self, ThetaError> {
        let mut all = BTreeMap::new();
        for (name, value) in numbers {
            if !value.is_finite() {
                return Err(ThetaError::Unusable(name.into()));
            }
            // Adding zero turns a negative zero into the usual one.
            if all.insert(name.to_owned(), value + 0.0).is_some() {
                return Err(ThetaError::Disordered);
            }
        }
        Ok(Self(all))
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        self.0.get(name).copied()
    }
}

impl CanonicalRecord for Theta {
    type Error = ThetaError;
    const SCHEMA: &'static str = "forl.theta.v1";

    fn encode(&self) -> Vec<u8> {
        let mut out = Encoder::new();
        for (name, value) in &self.0 {
            out.field(name.as_bytes());
            out.field(&value.to_bits().to_le_bytes());
        }
        out.into_bytes()
    }

    fn decode(bytes: &[u8]) -> Result<Self, ThetaError> {
        let mut from = Decoder::new(Self::SCHEMA, bytes);
        let mut all = BTreeMap::new();
        while !from.is_empty() {
            let name = from.text()?.to_owned();
            let value = f64::from_bits(u64::from_le_bytes(from.fixed::<8>()?));
            if !value.is_finite() || value.to_bits() == (-0.0_f64).to_bits() {
                return Err(ThetaError::Unusable(name));
            }
            if all.last_key_value().is_some_and(|(last, _)| *last >= name) {
                return Err(ThetaError::Disordered);
            }
            all.insert(name, value);
        }
        from.finish()?;
        Ok(Self(all))
    }
}
