//! What is known of a crude's contaminants beside the nine accounts of its assay (§15.5): the acids of each cut, and the salts, the metals, the water and
//! the sediment of the whole crude. Each is known or not by itself, because a laboratory measures some of them and not the others. What is not known is
//! never zero.

use crate::{AssayRights, Digest32};
use forl_basis::cut::CutAccount;
use forl_types::{Encoder, Refusal, RegistryError};
use std::collections::BTreeMap;

/// What is measured once for the whole crude.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Contaminant {
    /// nmol of the salt, as the next two.
    SodiumChloride,
    MagnesiumChloride,
    CalciumChloride,
    /// nmol of the element, as the next three. Sodium is what the salts do not hold.
    Sodium,
    Mercury,
    Arsenic,
    Silicon,
    /// µmol.
    Water,
    /// µg.
    Sediment,
}

use Contaminant::*;

impl Contaminant {
    pub const ALL: [Self; 9] = [
        SodiumChloride,
        MagnesiumChloride,
        CalciumChloride,
        Sodium,
        Mercury,
        Arsenic,
        Silicon,
        Water,
        Sediment,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reading {
    pub amount: i64,
    /// Nobody measured it on this crude (OPEN-CRUDE-01).
    pub estimated: bool,
}

/// How much of an element is bound in one way, up to each temperature of the assay, and how much of it in the measured residue. All of it is in µmol,
/// acid as the potassium hydroxide that it takes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundCurve {
    pub account: CutAccount,
    pub through: Vec<i64>,
    pub residue: i64,
    pub estimated: bool,
}

/// The accounts that have a curve, the element that each is a part of, and how many atoms of that element one unit takes. A carboxylic acid takes two of
/// oxygen.
pub(crate) const BOUND: [(CutAccount, CutAccount, i64); 3] = [
    (CutAccount::RefractorySulfur, CutAccount::Sulfur, 1),
    (CutAccount::BasicNitrogen, CutAccount::Nitrogen, 1),
    (CutAccount::Acid, CutAccount::Oxygen, 2),
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContaminantError {
    /// Nobody said how much of it there is.
    Unknown(Contaminant),
    UnknownInCuts(CutAccount),
    /// Two curves or two readings of one contaminant.
    Twice,
    Negative(Contaminant),
    /// Only acid, basic nitrogen and refractory sulfur have a curve.
    NoCurve(CutAccount),
    /// It does not have one reading for each temperature of the assay, starts above zero, falls, or is negative or too large.
    Malformed(CutAccount),
    /// There is a reading for the residue of an assay that has none.
    NoResidue(CutAccount),
    /// A cut or the residue would hold more of it than there is of its element. The number is that of the cut, counted from the lightest.
    MoreThanItsElement(CutAccount, usize),
}

impl ContaminantError {
    /// 203 for what is not known, 105 for what cannot be. The others are mistakes in the call.
    ///
    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Option<Refusal>, RegistryError> {
        let code = match self {
            Self::Unknown(_) | Self::UnknownInCuts(_) => 203,
            Self::MoreThanItsElement(..) => 105,
            _ => return Ok(None),
        };
        Refusal::new(code, None, "forl-assay", format!("{self:?}")).map(Some)
    }
}

/// What is known, from one source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContaminantProfile {
    source: Digest32,
    whole: BTreeMap<Contaminant, Reading>,
    curves: BTreeMap<CutAccount, BoundCurve>,
}

impl ContaminantProfile {
    /// Leave out what is not known.
    ///
    /// # Errors
    ///
    /// Something is said twice, is negative, or has no curve.
    pub fn new(
        source: Digest32,
        whole: impl IntoIterator<Item = (Contaminant, Reading)>,
        curves: impl IntoIterator<Item = BoundCurve>,
    ) -> Result<Self, ContaminantError> {
        let mut profile = Self {
            source,
            whole: BTreeMap::new(),
            curves: BTreeMap::new(),
        };
        for (contaminant, reading) in whole {
            if reading.amount < 0 {
                return Err(ContaminantError::Negative(contaminant));
            }
            if profile.whole.insert(contaminant, reading).is_some() {
                return Err(ContaminantError::Twice);
            }
        }
        for curve in curves {
            if BOUND.iter().all(|(account, ..)| *account != curve.account) {
                return Err(ContaminantError::NoCurve(curve.account));
            }
            if profile.curves.insert(curve.account, curve).is_some() {
                return Err(ContaminantError::Twice);
            }
        }
        Ok(profile)
    }

    /// How much of it the whole crude holds.
    ///
    /// # Errors
    ///
    /// [`ContaminantError::Unknown`], and never a zero in its place.
    pub fn reading(&self, contaminant: Contaminant) -> Result<Reading, ContaminantError> {
        let known = self.whole.get(&contaminant).copied();
        known.ok_or(ContaminantError::Unknown(contaminant))
    }

    pub fn curve(&self, account: CutAccount) -> Option<&BoundCurve> {
        self.curves.get(&account)
    }

    pub fn source(&self) -> Digest32 {
        self.source
    }

    /// Whether it fits an assay with these elements in each interval between its temperatures and in its residue. A measured crude may show less oxygen
    /// than carboxylic acids need, because other acids take less. A synthetic one declares that its acids are carboxylic.
    pub(crate) fn fits(
        &self,
        intervals: &[[i64; 9]],
        residue: Option<[i64; 9]>,
        rights: AssayRights,
    ) -> Result<(), ContaminantError> {
        for (account, element, each) in BOUND {
            let Some(curve) = self.curves.get(&account) else {
                continue;
            };
            let rises = curve.through.windows(2).all(|two| two[0] <= two[1]);
            let all = curve
                .through
                .last()
                .and_then(|n| n.checked_add(curve.residue));
            if curve.through.len() != intervals.len() + 1
                || curve.through[0] != 0
                || !rises
                || curve.residue < 0
                || all.is_none()
            {
                return Err(ContaminantError::Malformed(account));
            }
            if residue.is_none() && curve.residue > 0 {
                return Err(ContaminantError::NoResidue(account));
            }
            if account == CutAccount::Acid && rights != AssayRights::Synthetic {
                continue;
            }
            let parts = curve.through.windows(2).map(|two| two[1] - two[0]);
            let parts = parts.chain([curve.residue]);
            let wholes = intervals
                .iter()
                .copied()
                .chain([residue.unwrap_or_default()]);
            for (cut, (part, whole)) in parts.zip(wholes).enumerate() {
                if i128::from(part) * i128::from(each) > i128::from(whole[element as usize]) {
                    return Err(ContaminantError::MoreThanItsElement(account, cut));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn encode(&self, out: &mut Encoder) {
        out.field(self.source.as_bytes());
        out.field(&(self.whole.len() as u64).to_le_bytes());
        for (contaminant, reading) in &self.whole {
            out.field(format!("{contaminant:?}").as_bytes());
            out.field(&reading.amount.to_le_bytes());
            out.field(&[u8::from(reading.estimated)]);
        }
        for (account, curve) in &self.curves {
            out.field(format!("{account:?}").as_bytes());
            for amount in curve.through.iter().chain([&curve.residue]) {
                out.field(&amount.to_le_bytes());
            }
            out.field(&[u8::from(curve.estimated)]);
        }
    }
}
