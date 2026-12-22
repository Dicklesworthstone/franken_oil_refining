//! Exact element mass-fraction constraints on complete physical inventories.
//!
//! These are supplied composition limits, not laboratory methods, regulatory
//! specifications or product-release authority. No volume mixing rule is used.

use crate::{AtomicWeights, ComponentLayout, ElementInventory, InventoryError, StreamInventory};
use forl_types::{Digest32, Encoder, PassportId};
use std::collections::BTreeSet;

/// Maximum mass of one represented element divided by complete stream mass.
/// A caller may express 10 ppm as 10 / 1_000_000. The admitted specification
/// reduces equivalent ratios and orders rows by their distinct passports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementMassFractionLimit {
    pub passport: PassportId,
    pub element: u8,
    pub maximum_numerator: u64,
    pub maximum_denominator: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum QualityError {
    EmptySpecification,
    DuplicatePassport(PassportId),
    InvalidElement(u8),
    InvalidFraction(PassportId),
    EmptyProduct,
    ArithmeticOverflow,
    Inventory(InventoryError),
}

impl std::fmt::Display for QualityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for QualityError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementMassFractionCheck {
    pub passport: PassportId,
    pub element: u8,
    pub element_mass_fg: u128,
    pub total_mass_fg: u128,
    pub maximum_numerator: u64,
    pub maximum_denominator: u64,
    pub passed: bool,
}

/// Immutable projection bound to its exact physical inputs and complete limits.
/// Checks are read-only through this report; a failed check is useful evidence
/// about a prospective blend and does not itself change any material inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementQualityReport {
    total_mass_fg: u128,
    checks: Vec<ElementMassFractionCheck>,
    inventory: Digest32,
    specification: Digest32,
    digest: Digest32,
}

impl ElementQualityReport {
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|check| check.passed)
    }

    pub fn checks(&self) -> &[ElementMassFractionCheck] {
        &self.checks
    }

    pub fn total_mass_fg(&self) -> u128 {
        self.total_mass_fg
    }

    pub fn inventory_digest(&self) -> Digest32 {
        self.inventory
    }

    pub fn specification_digest(&self) -> Digest32 {
        self.specification
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// Canonical, explicitly supplied physical composition constraints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementQualitySpec {
    limits: Vec<ElementMassFractionLimit>,
    digest: Digest32,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl ElementQualitySpec {
    pub fn new(mut limits: Vec<ElementMassFractionLimit>) -> Result<Self, QualityError> {
        if limits.is_empty() {
            return Err(QualityError::EmptySpecification);
        }
        let mut passports = BTreeSet::new();
        for limit in &mut limits {
            if !passports.insert(limit.passport.clone()) {
                return Err(QualityError::DuplicatePassport(limit.passport.clone()));
            }
            if !(1..=118).contains(&limit.element) {
                return Err(QualityError::InvalidElement(limit.element));
            }
            if limit.maximum_denominator == 0 || limit.maximum_numerator > limit.maximum_denominator
            {
                return Err(QualityError::InvalidFraction(limit.passport.clone()));
            }
            let divisor = gcd(limit.maximum_numerator, limit.maximum_denominator);
            limit.maximum_numerator /= divisor;
            limit.maximum_denominator /= divisor;
        }
        limits.sort_by(|a, b| a.passport.cmp(&b.passport));
        let mut encoded = Encoder::new();
        encoded.field(&(limits.len() as u64).to_le_bytes());
        for limit in &limits {
            encoded.field(limit.passport.as_str().as_bytes());
            encoded.field(&[limit.element]);
            encoded.field(&limit.maximum_numerator.to_le_bytes());
            encoded.field(&limit.maximum_denominator.to_le_bytes());
        }
        Ok(Self {
            limits,
            digest: Digest32::of(
                "forl.stream.element-quality-spec.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }

    pub fn limits(&self) -> &[ElementMassFractionLimit] {
        &self.limits
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn evaluate(
        &self,
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        inventory: &StreamInventory,
    ) -> Result<ElementQualityReport, QualityError> {
        let elements = inventory
            .elements(layout)
            .map_err(QualityError::Inventory)?;
        let total_mass_fg = u128::try_from(
            weights
                .mass_fg(&elements)
                .map_err(QualityError::Inventory)?,
        )
        .map_err(|_| QualityError::ArithmeticOverflow)?;
        if total_mass_fg == 0 {
            return Err(QualityError::EmptyProduct);
        }
        let mut checks = Vec::with_capacity(self.limits.len());
        for limit in &self.limits {
            let mut selected = ElementInventory::default();
            selected.atoms_nmol[usize::from(limit.element)] =
                elements.atoms_nmol[usize::from(limit.element)];
            let element_mass_fg = u128::try_from(
                weights
                    .mass_fg(&selected)
                    .map_err(QualityError::Inventory)?,
            )
            .map_err(|_| QualityError::ArithmeticOverflow)?;
            // Compare the exact mass ratio, never a rounded ppm or a floating
            // property average. Unsupported product domains refuse explicitly.
            let actual = element_mass_fg
                .checked_mul(u128::from(limit.maximum_denominator))
                .ok_or(QualityError::ArithmeticOverflow)?;
            let maximum = total_mass_fg
                .checked_mul(u128::from(limit.maximum_numerator))
                .ok_or(QualityError::ArithmeticOverflow)?;
            checks.push(ElementMassFractionCheck {
                passport: limit.passport.clone(),
                element: limit.element,
                element_mass_fg,
                total_mass_fg,
                maximum_numerator: limit.maximum_numerator,
                maximum_denominator: limit.maximum_denominator,
                passed: actual <= maximum,
            });
        }
        let mut encoded = Encoder::new();
        encoded.field(layout.digest().as_bytes());
        encoded.field(weights.digest().as_bytes());
        encoded.field(inventory.digest().as_bytes());
        encoded.field(self.digest.as_bytes());
        encoded.field(&total_mass_fg.to_le_bytes());
        encoded.field(&(checks.len() as u64).to_le_bytes());
        for check in &checks {
            encoded.field(check.passport.as_str().as_bytes());
            encoded.field(&[check.element]);
            encoded.field(&check.element_mass_fg.to_le_bytes());
            encoded.field(&[u8::from(check.passed)]);
        }
        Ok(ElementQualityReport {
            total_mass_fg,
            checks,
            inventory: inventory.digest(),
            specification: self.digest,
            digest: Digest32::of(
                "forl.stream.element-quality-report.provisional.v1",
                &encoded.into_bytes(),
            ),
        })
    }
}
