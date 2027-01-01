//! What the table of test methods says, in the types of `forl-claim`.

use crate::error::LabError;
use forl_claim::{
    Additive, EditionId, MethodObservableKey, MethodStandard, ObservableQuantity,
    SampleConditioning, TestMethodId,
};
use forl_types::Digest32;
use std::collections::{BTreeMap, BTreeSet};

/// The one need that a row can name today: the sample took up air before the test.
pub const AIR_SATURATED: &str = "air_saturated";

/// A row of `registries/test_methods.toml`, as the composition root hands it over. This crate reads no registry.
#[derive(Clone, Copy, Debug)]
pub struct MethodRow<'a> {
    pub standard: &'a str,
    pub edition: &'a str,
    pub quantity: &'a str,
    pub needs: &'a [String],
    pub excludes: &'a [String],
    /// From where to where a quantity may lie. The name of each has its unit in it.
    pub limits: &'a BTreeMap<String, (f64, f64)>,
    pub digest: Digest32,
}

/// One edition of one method: what it reports, and for which samples.
#[derive(Clone, Debug, PartialEq)]
pub struct Method {
    key: MethodObservableKey,
    needs_air: bool,
    excludes: BTreeSet<Additive>,
    limits: BTreeMap<String, (f64, f64)>,
    row: Digest32,
}

impl Method {
    pub fn read(row: &MethodRow<'_>) -> Result<Self, LabError> {
        let wrong = |what| LabError::Row {
            edition: row.edition.into(),
            what,
        };
        let standard = MethodStandard::named(row.standard);
        let standard = standard.ok_or(wrong("a standard that §20.13 does not name"))?;
        let edition = EditionId::parse(row.edition);
        let id = edition.and_then(|edition| TestMethodId::new(standard, edition));
        let id = id.map_err(|_| wrong("not an edition of its standard"))?;
        let quantity = ObservableQuantity::named(row.quantity);
        let key = quantity.and_then(|quantity| MethodObservableKey::new(id, quantity).ok());
        let excludes = row.excludes.iter().map(|name| Additive::named(name));
        let excludes: Option<BTreeSet<Additive>> = excludes.collect();
        if row.needs.iter().any(|need| need != AIR_SATURATED) {
            return Err(wrong("it needs something that no sample says of itself"));
        }
        Ok(Self {
            key: key.ok_or(wrong("not what its standard reports"))?,
            needs_air: !row.needs.is_empty(),
            excludes: excludes.ok_or(wrong("it excludes something that no sample names"))?,
            limits: row.limits.clone(),
            row: row.digest,
        })
    }

    #[must_use]
    pub const fn key(&self) -> &MethodObservableKey {
        &self.key
    }

    /// The row that this was read from.
    #[must_use]
    pub const fn row(&self) -> Digest32 {
        self.row
    }

    /// What the method sets a limit to, and which.
    #[must_use]
    pub const fn limits(&self) -> &BTreeMap<String, (f64, f64)> {
        &self.limits
    }

    /// Why this method is not for such a sample, if it is not.
    #[must_use]
    pub fn bars(&self, sample: &SampleConditioning) -> Option<String> {
        let method = self.key.method();
        if let Some(held) = sample.holds.intersection(&self.excludes).next() {
            let held = held.as_str();
            return Some(format!("the sample holds {held}, which {method} excludes"));
        }
        let short = self.needs_air && !sample.air_saturated;
        short.then(|| format!("the sample took up no air, which {method} needs"))
    }

    /// Why the method does not go as far as one of these numbers, if it does not. A number without a limit says nothing.
    #[must_use]
    pub fn beyond(&self, known: &BTreeMap<&'static str, f64>) -> Option<String> {
        let method = self.key.method();
        known.iter().find_map(|(name, value)| {
            let (from, to) = self.limits.get(*name)?;
            let out = !(from..=to).contains(&value);
            out.then(|| format!("{name} is {value}, and {method} goes from {from} to {to}"))
        })
    }
}

/// Every method with a row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Methods(BTreeMap<MethodObservableKey, Method>);

impl Methods {
    pub fn read<'a>(rows: impl IntoIterator<Item = MethodRow<'a>>) -> Result<Self, LabError> {
        let mut all = BTreeMap::new();
        for row in rows {
            let method = Method::read(&row)?;
            if all.insert(method.key.clone(), method).is_some() {
                let what = "it is twice there";
                let edition = row.edition.into();
                return Err(LabError::Row { edition, what });
            }
        }
        Ok(Self(all))
    }

    /// The method with exactly this key. Another edition is another method.
    pub fn get(&self, key: &MethodObservableKey) -> Result<&Method, LabError> {
        self.0.get(key).ok_or_else(|| LabError::Pending {
            asked: key.clone(),
            lacks: "row in registries/test_methods.toml",
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = &Method> {
        self.0.values()
    }
}
