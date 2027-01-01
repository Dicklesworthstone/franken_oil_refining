//! What one cut holds, in whole units: its elements, and what is known of their structure (§14.4, §14.6). Mixing is addition.
//! A split keeps every unit, and no child gets more of a part than of its whole (§14.11).

use crate::{ExactApportioner, RecipientWeight};
use forl_types::{Digest32, Refusal, RegistryError};
use std::ops::{Index, IndexMut};

/// The accounts of a cut, in their stable order. The first eight are conserved. The rest say what part of them has a
/// certain structure, or what a test finds in them.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum CutAccount {
    /// µmol, as all seven elements.
    Carbon,
    Hydrogen,
    Sulfur,
    Nitrogen,
    Oxygen,
    Nickel,
    Vanadium,
    /// Ash and everything else, µg.
    Ash,
    /// µmol of sulfur that is hard to remove.
    RefractorySulfur,
    /// µmol of nitrogen that poisons acid catalysts.
    BasicNitrogen,
    /// µmol of carbon, as the next three. The rest of the carbon is unclassified.
    AromaticCarbon,
    OlefinicCarbon,
    NaphthenicCarbon,
    ParaffinicCarbon,
    /// µg of coke that the Conradson test leaves.
    ConradsonCarbon,
    /// µg that heptane does not dissolve.
    Asphaltenes,
    /// µmol of potassium hydroxide that the acids take.
    Acid,
    /// µL at 60 °F, if the volumes added up. Not conserved.
    IdealVolume,
}

use CutAccount::*;

impl CutAccount {
    pub const ALL: [Self; 18] = [
        Carbon,
        Hydrogen,
        Sulfur,
        Nitrogen,
        Oxygen,
        Nickel,
        Vanadium,
        Ash,
        RefractorySulfur,
        BasicNitrogen,
        AromaticCarbon,
        OlefinicCarbon,
        NaphthenicCarbon,
        ParaffinicCarbon,
        ConradsonCarbon,
        Asphaltenes,
        Acid,
        IdealVolume,
    ];
}

/// A conserved amount and the parts of it that exclude each other. `each` is how many units of the whole one unit of a part
/// takes: a carboxylic acid takes two atoms of oxygen.
struct Whole {
    whole: CutAccount,
    parts: &'static [CutAccount],
    each: i64,
}

const WHOLES: [Whole; 4] = [
    Whole {
        whole: Sulfur,
        parts: &[RefractorySulfur],
        each: 1,
    },
    Whole {
        whole: Nitrogen,
        parts: &[BasicNitrogen],
        each: 1,
    },
    Whole {
        whole: Carbon,
        parts: &[
            AromaticCarbon,
            OlefinicCarbon,
            NaphthenicCarbon,
            ParaffinicCarbon,
        ],
        each: 1,
    },
    ACIDS,
];
const ACIDS: Whole = Whole {
    whole: Oxygen,
    parts: &[Acid],
    each: 2,
};
/// Neither a part of another amount nor bounded by one.
const ALONE: [CutAccount; 5] = [Hydrogen, Nickel, Vanadium, Ash, IdealVolume];
/// What a test weighs. It cannot weigh more than the cut.
const WEIGHED: [CutAccount; 2] = [ConradsonCarbon, Asphaltenes];

const FG_PER_UG: i128 = 1_000_000_000;

/// The weights of carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium, in fg/nmol (the same number as pg/µmol).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ElementWeights(pub [i64; 7]);

/// What is known about the oxygen of a cut, and so what its acids say about it (§14.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OxygenEvidence {
    /// A synthetic assay or a fixture, whose acids are declared carboxylic. Two atoms of oxygen belong to each.
    Declared,
    /// Measured on a real assay. Other acids carry less oxygen, so too little of it is worth a note and no refusal.
    Measured,
    /// Nobody measured it. Whoever completes the assay has to fill in at least what is short.
    Unmeasured,
}

/// Less oxygen than carboxylic acids would need, both in µmol.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OxygenShort {
    pub found: i64,
    pub needed: i128,
}

/// Refusal 105: the accounts of one cut contradict each other.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttributeError {
    Negative(CutAccount),
    /// The parts of this account are together more than it holds.
    PartsAboveWhole {
        whole: CutAccount,
        parts: i128,
        held: i64,
    },
    /// A test weighs more than the whole cut does.
    AboveMass {
        account: CutAccount,
        fg: i128,
        cut_fg: i128,
    },
    OxygenBelowAcid(OxygenShort),
}

impl AttributeError {
    pub const CODE: u16 = 105;

    /// # Errors
    ///
    /// The catalogue does not know the code.
    pub fn to_refusal(&self) -> Result<Refusal, RegistryError> {
        Refusal::new(Self::CODE, None, "forl-basis", format!("{self:?}"))
    }
}

/// The amounts of one cut, one for each [`CutAccount`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CutAmounts(pub [i64; Self::LEN]);

impl Index<CutAccount> for CutAmounts {
    type Output = i64;
    fn index(&self, account: CutAccount) -> &i64 {
        &self.0[account as usize]
    }
}

impl IndexMut<CutAccount> for CutAmounts {
    fn index_mut(&mut self, account: CutAccount) -> &mut i64 {
        &mut self.0[account as usize]
    }
}

impl CutAmounts {
    pub const LEN: usize = CutAccount::ALL.len();

    /// Both together, or nothing if an amount leaves its range. The order of mixing never matters.
    pub fn mixed(mut self, other: &Self) -> Option<Self> {
        for (sum, more) in self.0.iter_mut().zip(other.0) {
            *sum = sum.checked_add(more)?;
        }
        Some(self)
    }

    pub fn mass_fg(&self, weights: &ElementWeights) -> i128 {
        let atoms = self.0.iter().zip(weights.0);
        let elements: i128 = atoms.map(|(n, w)| i128::from(*n) * i128::from(w)).sum();
        elements * 1000 + i128::from(self[Ash]) * FG_PER_UG
    }

    /// Whether the accounts can be true together. What comes back is the oxygen that is short beside a measured or an unknown
    /// amount of it.
    ///
    /// # Errors
    ///
    /// 105. Nothing is ever changed to fit.
    pub fn check(
        &self,
        weights: &ElementWeights,
        oxygen: OxygenEvidence,
    ) -> Result<Option<OxygenShort>, AttributeError> {
        if let Some(account) = CutAccount::ALL.into_iter().find(|a| self[*a] < 0) {
            return Err(AttributeError::Negative(account));
        }
        for group in &WHOLES {
            let (whole, parts, held) = (group.whole, self.parts(group), self[group.whole]);
            if whole != Oxygen && parts > i128::from(held) {
                return Err(AttributeError::PartsAboveWhole { whole, parts, held });
            }
        }
        let cut_fg = self.mass_fg(weights);
        for account in WEIGHED {
            let fg = i128::from(self[account]) * FG_PER_UG;
            if fg > cut_fg {
                return Err(AttributeError::AboveMass {
                    account,
                    fg,
                    cut_fg,
                });
            }
        }
        let (found, needed) = (self[Oxygen], self.parts(&ACIDS));
        let short = (needed > i128::from(found)).then_some(OxygenShort { found, needed });
        match (short, oxygen) {
            (Some(short), OxygenEvidence::Declared) => Err(AttributeError::OxygenBelowAcid(short)),
            _ => Ok(short),
        }
    }

    /// How much of the whole its parts take.
    fn parts(&self, group: &Whole) -> i128 {
        let sum: i128 = group.parts.iter().map(|part| i128::from(self[*part])).sum();
        sum * i128::from(group.each)
    }

    /// Share the cut out. `kernel` splits, and `column` names each amount for it: by its account, or by the whole if the amount
    /// is what no part claims.
    ///
    /// Parts that exclude each other are split first, and a child's whole is their sum. Oxygen goes the same way with its acids if
    /// there is enough of it. What a test weighs is split last: a child that would hold more than it weighs gets what it can hold,
    /// and the others share the rest by the same rule. So the bounds of the cut hold in every child.
    ///
    /// # Errors
    ///
    /// 104 if no children in whole units keep every bound, or if the kernel loses or makes a unit. The kernel's own refusal
    /// comes back as it is.
    pub fn split<A: ExactApportioner>(
        &self,
        kernel: &A,
        weights: &ElementWeights,
        mut column: impl FnMut(SplitColumn) -> Digest32,
        recipients: &[RecipientWeight],
    ) -> Result<CutSplit<A::Receipt>, CutSplitError<A::Error>> {
        let mut children = vec![Self::default(); recipients.len()];
        let mut receipts = Vec::new();
        let mut share = |what, amount: i64, to: &[RecipientWeight]| {
            shared(kernel, column(what), what, amount, to, &mut receipts)
        };
        for group in &WHOLES {
            let held = i128::from(self[group.whole]);
            let bound = self.parts(group) <= held;
            if !bound && group.whole != Oxygen {
                return Err(CutSplitError::NoChildren(group.whole));
            }
            // Beside too little oxygen, which a real assay may show, the acids go by themselves.
            let each = if bound { group.each } else { 0 };
            let mut rest = self[group.whole];
            for &part in group.parts {
                let shares = share(SplitColumn::Account(part), self[part], recipients)?;
                for (child, n) in children.iter_mut().zip(shares) {
                    child[part] = n;
                    child[group.whole] += each * n;
                }
                rest -= each * self[part];
            }
            let shares = share(SplitColumn::Unclassified(group.whole), rest, recipients)?;
            for (child, n) in children.iter_mut().zip(shares) {
                child[group.whole] += n;
            }
        }
        for account in ALONE {
            let shares = share(SplitColumn::Account(account), self[account], recipients)?;
            for (child, n) in children.iter_mut().zip(shares) {
                child[account] = n;
            }
        }
        for account in WEIGHED {
            let mut open = recipients.to_vec();
            let mut left = self[account];
            loop {
                let shares = share(SplitColumn::Account(account), left, &open)?;
                let mut full = false;
                for ((child, n), to) in children.iter_mut().zip(shares).zip(&open) {
                    if to.weight == 0 {
                        continue;
                    }
                    child[account] = n;
                    full |= i128::from(n) * FG_PER_UG > child.mass_fg(weights);
                }
                if !full {
                    break;
                }
                for (child, to) in children.iter_mut().zip(&mut open) {
                    let most = child.mass_fg(weights) / FG_PER_UG;
                    if to.weight != 0 && i128::from(child[account]) >= most {
                        // At most what the child holds already, so it fits.
                        child[account] = most as i64;
                        left -= child[account];
                        to.weight = 0;
                    }
                }
                if open.iter().all(|to| to.weight == 0) {
                    return Err(CutSplitError::NoChildren(account));
                }
            }
        }
        Ok(CutSplit { children, receipts })
    }
}

/// Which amount a kernel is asked to split.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplitColumn {
    Account(CutAccount),
    /// What no part of this account claims.
    Unclassified(CutAccount),
}

impl SplitColumn {
    /// Two bytes that tell every column from every other.
    pub fn key(self) -> [u8; 2] {
        match self {
            Self::Account(account) => [0, account as u8],
            Self::Unclassified(whole) => [1, whole as u8],
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutSplit<R> {
    /// One for each recipient, in their order.
    pub children: Vec<CutAmounts>,
    /// One for each split that was asked for. An amount of nothing asks for none.
    pub receipts: Vec<R>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CutSplitError<E> {
    /// Refusal 104: this account cannot be shared out in whole units without breaking a bound.
    NoChildren(CutAccount),
    /// Refusal 104: the kernel had this much of a column, and what it gave is no split of that.
    NotConserved {
        column: SplitColumn,
        total: i64,
        given: Box<[i128]>,
    },
    /// The kernel's own refusal, with its own raise site.
    Apportionment(E),
}

/// One amount split by the kernel, and held to what a split is.
fn shared<A: ExactApportioner>(
    kernel: &A,
    name: Digest32,
    what: SplitColumn,
    amount: i64,
    recipients: &[RecipientWeight],
    receipts: &mut Vec<A::Receipt>,
) -> Result<Vec<i64>, CutSplitError<A::Error>> {
    if amount == 0 {
        return Ok(vec![0; recipients.len()]);
    }
    let split = kernel
        .apportion(name, i128::from(amount), recipients)
        .map_err(CutSplitError::Apportionment)?;
    let lost = || CutSplitError::NotConserved {
        column: what,
        total: amount,
        given: split.amounts.clone(),
    };
    if split.amounts.len() != recipients.len() {
        return Err(lost());
    }
    let mut left = amount;
    let mut shares = Vec::with_capacity(recipients.len());
    for (&share, to) in split.amounts.iter().zip(recipients) {
        let share = i64::try_from(share).map_err(|_| lost())?;
        if share < 0 || share > left || (to.weight == 0 && share != 0) {
            return Err(lost());
        }
        left -= share;
        shares.push(share);
    }
    if left != 0 {
        return Err(lost());
    }
    receipts.push(split.receipt);
    Ok(shares)
}
