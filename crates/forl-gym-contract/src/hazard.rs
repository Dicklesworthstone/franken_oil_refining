//! What a failure process draws its events by, as data (§25.6, §38.6; P3R R2-05; BD-140). The trusted world fills the record from its own processes, and
//! whoever weighs paths reads it. How a path is weighed stands in §25.6 and is not here.
//!
//! The record says which kind of law it is and not only its numbers: 0.02 a year as a rate and 0.02 a year as a chance give other weights (FX-EDR-10).

use crate::canon::{Canon, digest_ref, nested, variant};
use crate::gym::ChannelRef;
use forl_types::{C1Float, Digest32, Encoder, SimDurationNs, SimTimeNs};

digest_ref!(
    /// The digest of a [`HazardLawDecl`].
    LawRef,
);

/// §25.6 and §38.6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LawKind {
    HomogeneousPoisson,
    /// A Poisson process whose rate changes with time.
    Nhpp,
    /// The first failure, or the end of watching if there is none.
    CensoredFirstFailure,
    /// Each repair starts the clock again.
    Renewal,
    ConditionDependent,
    /// One draw for each year. It is no rate.
    BernoulliYear,
}

/// The numbers of a law. A rate is for the time `per` of its [`HazardLawDecl`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HazardForm {
    Constant {
        rate: C1Float,
    },
    /// Up to t, `scale` · t^`shape` failures are expected (Crow and AMSAA). Weibull's life η is `scale` = η^−`shape`.
    Power {
        scale: C1Float,
        shape: C1Float,
    },
    /// On the season's clock: each rate from its time on, until the next one.
    Table(Vec<(SimTimeNs, C1Float)>),
    /// `base` · exp(Σ weight · channel).
    Proportional {
        base: Box<HazardForm>,
        weights: Vec<(ChannelRef, C1Float)>,
    },
    Chance {
        chance: C1Float,
    },
}

/// What a failure does to the clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RepairRule {
    /// It ends the exposure.
    FirstFailure,
    /// The item is as old as before.
    MinimalRepair,
    /// The item is new.
    Renewal,
}

/// Which time counts as exposure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AtRiskRule {
    Always,
    WhileInService,
}

macro_rules! canon_by_name {
    ($($t:ty),*) => {$(
        impl Canon for $t {
            fn canon(&self, e: &mut Encoder) {
                variant(e, &format!("{self:?}"), |_| {});
            }
        }
    )*};
}
canon_by_name!(LawKind, RepairRule, AtRiskRule);

/// Why something is no law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LawError {
    /// A rate, a scale, a shape or a chance that cannot be one.
    Number,
    /// A table that is empty or whose times do not rise.
    Table,
    /// A law of this kind does not have numbers of this form.
    Form,
    /// A law of this kind does not treat its clock so.
    Repair,
    /// Rates without the time that they are for.
    Per,
    /// Weights that are missing, name a channel twice or stand on something that has weights itself.
    Weights,
}

impl HazardForm {
    fn check(&self) -> Result<(), LawError> {
        let number = |n: &C1Float| {
            let n = n.value();
            (n.is_finite() && n >= 0.0)
                .then_some(n)
                .ok_or(LawError::Number)
        };
        match self {
            Self::Constant { rate } => number(rate).map(|_| ()),
            Self::Power { scale, shape } => {
                let shape = number(shape)?;
                number(scale)?;
                (shape > 0.0).then_some(()).ok_or(LawError::Number)
            }
            Self::Table(rows) => {
                if rows.is_empty() || rows.windows(2).any(|w| w[0].0 >= w[1].0) {
                    return Err(LawError::Table);
                }
                rows.iter()
                    .try_for_each(|(_, rate)| number(rate).map(|_| ()))
            }
            Self::Proportional { base, weights } => {
                let twice = |i: usize| weights[..i].iter().any(|(name, _)| *name == weights[i].0);
                let nested = matches!(**base, Self::Proportional { .. } | Self::Chance { .. });
                if weights.is_empty() || nested || (0..weights.len()).any(twice) {
                    return Err(LawError::Weights);
                }
                if weights.iter().any(|(_, w)| !w.value().is_finite()) {
                    return Err(LawError::Number);
                }
                base.check()
            }
            Self::Chance { chance } => (number(chance)? <= 1.0)
                .then_some(())
                .ok_or(LawError::Number),
        }
    }
}

impl Canon for HazardForm {
    fn canon(&self, e: &mut Encoder) {
        match self {
            Self::Constant { rate } => variant(e, "Constant", |i| rate.canon(i)),
            Self::Power { scale, shape } => variant(e, "Power", |i| {
                scale.canon(i);
                shape.canon(i);
            }),
            Self::Table(rows) => variant(e, "Table", |i| rows.canon(i)),
            Self::Proportional { base, weights } => variant(e, "Proportional", |i| {
                base.canon(i);
                weights.canon(i);
            }),
            Self::Chance { chance } => variant(e, "Chance", |i| chance.canon(i)),
        }
    }
}

/// One hazard law with all that a weight needs to know of it. Only [`new`](Self::new) makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HazardLawDecl {
    kind: LawKind,
    form: HazardForm,
    per: SimDurationNs,
    repair: RepairRule,
    at_risk: AtRiskRule,
}

impl HazardLawDecl {
    /// `per` is the time that the rates or the chance are for, such as a year.
    pub fn new(
        kind: LawKind,
        form: HazardForm,
        per: SimDurationNs,
        repair: RepairRule,
        at_risk: AtRiskRule,
    ) -> Result<Self, LawError> {
        use HazardForm as F;
        form.check()?;
        if per.0 <= 0 {
            return Err(LawError::Per);
        }
        let fits = match kind {
            LawKind::HomogeneousPoisson => matches!(form, F::Constant { .. }),
            LawKind::Nhpp => matches!(form, F::Power { .. } | F::Table(_)),
            LawKind::CensoredFirstFailure => {
                matches!(form, F::Constant { .. } | F::Power { .. } | F::Table(_))
            }
            // A table lies on the season's clock, which no repair starts again.
            LawKind::Renewal => matches!(form, F::Constant { .. } | F::Power { .. }),
            LawKind::ConditionDependent => matches!(form, F::Proportional { .. }),
            LawKind::BernoulliYear => matches!(form, F::Chance { .. }),
        };
        if !fits {
            return Err(LawError::Form);
        }
        let first = repair == RepairRule::FirstFailure;
        let fits = match kind {
            LawKind::HomogeneousPoisson | LawKind::Nhpp => repair == RepairRule::MinimalRepair,
            LawKind::CensoredFirstFailure => first,
            LawKind::Renewal => repair == RepairRule::Renewal,
            LawKind::ConditionDependent => true,
            // A year is drawn whatever the years before it gave.
            LawKind::BernoulliYear => !first,
        };
        if !fits {
            return Err(LawError::Repair);
        }
        Ok(Self {
            kind,
            form,
            per,
            repair,
            at_risk,
        })
    }

    pub const fn kind(&self) -> LawKind {
        self.kind
    }

    pub const fn form(&self) -> &HazardForm {
        &self.form
    }

    pub const fn per(&self) -> SimDurationNs {
        self.per
    }

    pub const fn repair(&self) -> RepairRule {
        self.repair
    }

    pub const fn at_risk(&self) -> AtRiskRule {
        self.at_risk
    }

    pub fn law_ref(&self) -> LawRef {
        let bytes = self.canonical_bytes();
        LawRef(Digest32::of("forl.gym.hazard_law.v1", &bytes))
    }
}

impl Canon for HazardLawDecl {
    fn canon(&self, e: &mut Encoder) {
        let Self {
            kind,
            form,
            per,
            repair,
            at_risk,
        } = self;
        nested(e, |i| {
            i.field(b"HazardLawDecl");
            let mut put = |name: &str, value: &dyn Canon| {
                i.field(name.as_bytes());
                value.canon(i);
            };
            put("kind", kind);
            put("form", form);
            put("per", per);
            put("repair", repair);
            put("at_risk", at_risk);
        });
    }
}
