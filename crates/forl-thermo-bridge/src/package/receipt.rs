//! What a flash leaves behind, and the whole numbers by which its phases part (§14.13, §55.2).
//!
//! The equation of state is computed on one machine and may come out a little different on another. What it does to an inventory may not: a receipt gives
//! each component a whole number of parts that go into the vapor, and from there on only integers are divided. A replay takes those numbers from the
//! record and does not ask the equation again.

use super::state::{FlashCondition, FlashSpec, Phases, Purpose, Standing};
use super::{FRANKENSIM, PrPackage, ThermoError, Uncertified};
use forl_basis::{ExactApportioner, RecipientWeight};
use forl_stream::ComponentIx;
use forl_types::{DeterminismClass, Digest32, DigestEncoder, HostScope};

/// How far an answer reaches (FE-08).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThermoScope {
    pub host: HostScope,
    /// Does it come out the same with any number of workers? Every flash runs in one, so it does.
    pub worker_invariant: bool,
    /// The class of what it rests on. Nobody has measured FrankenSim's yet (BD-090).
    pub weakest_dep: DeterminismClass,
}

pub(super) const SCOPE: ThermoScope = ThermoScope {
    host: HostScope::OneHost,
    worker_invariant: true,
    weakest_dep: DeterminismClass::C4Uncontrolled,
};

/// A state that was found. The lists have one entry for each component of the package.
#[derive(Clone, Debug, PartialEq)]
pub struct FlashReceipt {
    pub package: Digest32,
    /// Of what was asked.
    pub question: Digest32,
    pub kelvin: f64,
    pub pascal: f64,
    pub standing: Standing,
    /// Moles of vapor in a mole of the mixture.
    pub vapor: f64,
    /// Moles in a mole of the liquid and of the vapor. A phase that is not there repeats the mixture.
    pub liquid_shares: Vec<f64>,
    pub vapor_shares: Vec<f64>,
    /// The part of each component that is in the vapor.
    pub recovered: Vec<f64>,
    pub slots: Vec<ComponentIx>,
    /// The heat of the mixture on the package's reference. `None` with a coefficient that changes with temperature.
    pub j_mol: Option<f64>,
    /// How much more that is than what was asked for.
    pub residual_j_mol: f64,
    /// The largest part of a mole of mixture that a component has more or less in both phases together than in the feed.
    pub closure: f64,
    pub evaluations: usize,
    /// Pairs of hydrocarbons that went without a coefficient. Nobody measured the zero that stands for it.
    pub assumed: Vec<[ComponentIx; 2]>,
    /// Empty where the equation has been checked (§55).
    pub uncertified: Vec<Uncertified>,
    pub scope: ThermoScope,
}

/// Is a split computed now, or taken from the record?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThermoReplayMode<'a> {
    Recompute,
    /// The receipt that the record names, and the bytes of [`PhaseWeights::encode`].
    Recorded {
        receipt: Digest32,
        weights: &'a [u8],
    },
}

/// Of each component, how many of `denominator` parts are vapor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseWeights {
    receipt: Digest32,
    denominator: u64,
    vapor: Vec<(ComponentIx, u64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TransferError<E> {
    /// The flash knew nothing of this component.
    NoWeight(ComponentIx),
    Apportionment(E),
}

/// One component's amounts in the liquid and in the vapor, and how they were divided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parted<R> {
    pub slot: ComponentIx,
    pub liquid: i128,
    pub vapor: i128,
    pub receipt: R,
}

fn numbers(body: &mut DigestEncoder, row: &[f64]) {
    for x in row {
        body.field(&x.to_bits().to_le_bytes());
    }
}

impl FlashSpec<'_> {
    pub(super) fn digest(&self) -> Digest32 {
        let mut body = DigestEncoder::new("forl.thermo.flash-spec.provisional.v1");
        let (kind, of) = match self.condition {
            FlashCondition::Pt { kelvin, pascal } => (0, [kelvin, pascal]),
            FlashCondition::Ph { j_mol, pascal } => (1, [j_mol, pascal]),
            FlashCondition::PhMass { j_kg, pascal } => (2, [j_kg, pascal]),
        };
        body.field(&[
            kind,
            u8::from(self.phases == Phases::AndAThird),
            u8::from(self.purpose == Purpose::Decision),
        ]);
        numbers(&mut body, &of);
        numbers(&mut body, self.moles);
        body.field(&(self.evaluations as u64).to_le_bytes());
        body.digest()
    }
}

impl FlashReceipt {
    pub fn digest(&self) -> Digest32 {
        let mut body = DigestEncoder::new("forl.thermo.flash-receipt.provisional.v1");
        body.field(FRANKENSIM.as_bytes());
        body.field(self.package.as_bytes());
        body.field(self.question.as_bytes());
        body.field(&self.scope.host.encode());
        body.field(&[u8::from(self.scope.worker_invariant)]);
        body.field(&self.scope.weakest_dep.encode());
        body.field(&[self.standing as u8, u8::from(self.j_mol.is_some())]);
        let heat = self.j_mol.unwrap_or(0.0);
        let state = [
            self.kelvin,
            self.pascal,
            self.vapor,
            heat,
            self.residual_j_mol,
            self.closure,
        ];
        numbers(&mut body, &state);
        numbers(&mut body, &self.liquid_shares);
        numbers(&mut body, &self.vapor_shares);
        numbers(&mut body, &self.recovered);
        for slot in &self.slots {
            body.field(&slot.0.to_le_bytes());
        }
        body.field(&(self.evaluations as u64).to_le_bytes());
        for [a, b] in &self.assumed {
            body.field(&[a.0.to_le_bytes(), b.0.to_le_bytes()].concat());
        }
        for why in &self.uncertified {
            body.field(format!("{why:?}").as_bytes());
        }
        body.digest()
    }

    /// The receipt, if the equation has been checked where the mixture lies.
    pub fn qualified(&self) -> Result<&Self, ThermoError> {
        if self.uncertified.is_empty() {
            Ok(self)
        } else {
            Err(ThermoError::Uncertified(self.uncertified.clone()))
        }
    }

    /// Whole numbers of parts, each the nearest one.
    pub fn weights(&self, denominator: u64) -> Result<PhaseWeights, ThermoError> {
        if denominator == 0 {
            return Err(ThermoError::Malformed("no parts to divide into"));
        }
        let vapor = self.slots.iter().zip(&self.recovered);
        Ok(PhaseWeights {
            receipt: self.digest(),
            denominator,
            vapor: vapor
                .map(|(slot, part)| (*slot, quantize_fraction(*part, denominator)))
                .collect(),
        })
    }
}

impl PrPackage {
    /// The whole numbers of a split, from the equation or from the record.
    pub fn weights(
        &self,
        spec: &FlashSpec<'_>,
        denominator: u64,
        mode: ThermoReplayMode<'_>,
    ) -> Result<PhaseWeights, ThermoError> {
        match mode {
            ThermoReplayMode::Recompute => self.flash(spec)?.weights(denominator),
            ThermoReplayMode::Recorded { receipt, weights } => {
                let known = PhaseWeights::decode(weights)?;
                if known.receipt == receipt && known.denominator == denominator {
                    Ok(known)
                } else {
                    Err(ThermoError::Malformed("the recorded split is another one"))
                }
            }
        }
    }
}

impl PhaseWeights {
    /// The flash that they come from.
    pub fn receipt(&self) -> Digest32 {
        self.receipt
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = self.receipt.as_bytes().to_vec();
        bytes.extend(self.denominator.to_le_bytes());
        for (slot, weight) in &self.vapor {
            bytes.extend(slot.0.to_le_bytes());
            bytes.extend(weight.to_le_bytes());
        }
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ThermoError> {
        const ROW: usize = size_of::<ComponentIx>() + size_of::<u64>();
        let bad = ThermoError::Malformed("no record of a split");
        let Some((receipt, rest)) = bytes.split_first_chunk::<32>() else {
            return Err(bad);
        };
        let Some((denominator, rows)) = rest.split_first_chunk::<8>() else {
            return Err(bad);
        };
        let denominator = u64::from_le_bytes(*denominator);
        let row = |row: &[u8]| {
            let (slot, weight) = row.split_first_chunk()?;
            let weight = u64::from_le_bytes(weight.try_into().ok()?);
            (weight <= denominator).then_some((ComponentIx(u32::from_le_bytes(*slot)), weight))
        };
        let vapor: Option<Vec<_>> = rows.chunks(ROW).map(row).collect();
        match vapor {
            Some(vapor) if denominator > 0 && vapor.windows(2).all(|two| two[0].0 < two[1].0) => {
                Ok(Self {
                    receipt: Digest32::from_bytes(*receipt),
                    denominator,
                    vapor,
                })
            }
            _ => Err(bad),
        }
    }

    /// The same split for other slots, each of which parts as one of these does.
    pub(super) fn shared_out(
        &self,
        slots: impl Iterator<Item = (ComponentIx, ComponentIx)>,
    ) -> Result<Self, ThermoError> {
        let vapor = slots.map(|(slot, of)| {
            let found = self.vapor.binary_search_by_key(&of, |row| row.0);
            found.map(|place| (slot, self.vapor[place].1))
        });
        let vapor: Result<Vec<_>, usize> = vapor.collect();
        Ok(Self {
            vapor: vapor.map_err(|_| ThermoError::Malformed("a lump without a split"))?,
            ..*self
        })
    }

    pub fn digest(&self) -> Digest32 {
        let mut body = DigestEncoder::new("forl.thermo.phase-weights.provisional.v1");
        body.field(&self.encode());
        body.digest()
    }

    /// Divide exact amounts between the liquid and the vapor. Nothing is lost, whatever the weights are.
    pub fn transfer<A: ExactApportioner>(
        &self,
        apportioner: &A,
        amounts: &[(ComponentIx, i128)],
    ) -> Result<Vec<Parted<A::Receipt>>, TransferError<A::Error>> {
        let each = amounts.iter().map(|&(slot, amount)| {
            let found = self.vapor.binary_search_by_key(&slot, |row| row.0);
            let weight = self.vapor[found.map_err(|_| TransferError::NoWeight(slot))?].1;
            let mut column = DigestEncoder::new("forl.thermo.phase-split.provisional.v1");
            column.field(self.receipt.as_bytes());
            column.field(&slot.0.to_le_bytes());
            let parts = [self.denominator - weight, weight];
            let phases = [0, 1].map(|phase: u32| RecipientWeight {
                component: ComponentIx(phase),
                weight: parts[phase as usize],
            });
            let split = apportioner
                .apportion(column.digest(), amount, &phases)
                .map_err(TransferError::Apportionment)?;
            Ok(Parted {
                slot,
                liquid: split.amounts[0],
                vapor: split.amounts[1],
                receipt: split.receipt,
            })
        });
        each.collect()
    }
}

/// The nearest whole number of parts to a fraction, to the even one of two that are equally near.
///
/// A product in binary64 would be rounded before it is compared, and it cannot hold every denominator. This one takes at most 117 bits.
pub fn quantize_fraction(fraction: f64, denominator: u64) -> u64 {
    debug_assert!((0.0..=1.0).contains(&fraction));
    let bits = fraction.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as u32;
    if exponent == 0 {
        // Every subnormal times u64::MAX is less than half a part.
        return 0;
    }
    let shift = 1075 - exponent;
    if shift >= 128 {
        return 0;
    }
    let significand = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
    let product = u128::from(significand) * u128::from(denominator);
    let whole = product >> shift;
    let remainder = product & ((1u128 << shift) - 1);
    let half = 1u128 << (shift - 1);
    (whole + u128::from(remainder > half || (remainder == half && whole & 1 != 0))) as u64
}
