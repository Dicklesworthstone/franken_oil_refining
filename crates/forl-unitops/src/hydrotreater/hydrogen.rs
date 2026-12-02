//! Exact allocation of an HDS kinetic request to the available hydrogen stock.
use super::{HdsCutExtent, HydrotreaterCard, HydrotreaterError};
use forl_balance::{ApportionmentReceipt, IntegerApportioner, ReactionExtent};
use forl_basis::ExactApportioner;
use forl_stream::{ComponentIx, MaterialAmount, RecipientWeight, StreamInventory};
use forl_types::{Digest32, Encoder};

/// The response to a shortage is part of an operation's declared model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HydrogenPolicy {
    /// Execute the complete kinetic request or preserve the balance layer's
    /// native insufficient-species refusal. This is HydrotreaterCard::run.
    RequireKineticConversion,
    /// Execute only the stoichiometrically supported conversion and report the
    /// resulting sulfur shortfall (plan INV-PS-07).
    LimitToAvailable,
}

impl HydrogenPolicy {
    pub(crate) fn tag(self) -> u8 {
        match self {
            Self::RequireKineticConversion => 0,
            Self::LimitToAvailable => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HydrogenSupplyStatus {
    Sufficient,
    Limited,
    /// No hydrogen is present. The zero-conversion branch checked the other
    /// domains without evaluating or extrapolating the positive-pressure law.
    NoHydrogen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HydrogenSupplyReport {
    pub policy: HydrogenPolicy,
    /// Actual molecule count, including signed fractional micromole carries.
    pub available_nmol: i128,
    /// None only for the explicit NoHydrogen branch, where no kinetic demand
    /// was evaluated. Some(0) is an evaluated zero-conversion request.
    pub kinetic_demand_umol: Option<i128>,
    pub requested_sulfur_removal_umol: Option<i128>,
    pub consumed_umol: i128,
    pub status: HydrogenSupplyStatus,
}

pub(super) fn available_nmol(
    feed: &StreamInventory,
    hydrogen: ComponentIx,
) -> Result<i128, HydrotreaterError> {
    match feed.rows().get(&hydrogen) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => i128::from(*umol)
            .checked_mul(1000)
            .and_then(|n| n.checked_add(i128::from(*carry_nmol)))
            .filter(|n| *n >= 0)
            .ok_or(HydrotreaterError::Overflow),
        None => Ok(0),
        _ => Err(HydrotreaterError::WrongGasSpecies(hydrogen)),
    }
}

/// Apportion the executable extent across the already grain-settled cut
/// requests. A second split allocates each executed cut extent over that cut's
/// requested ordinary/refractory portions. This preserves both parent totals
/// and subaccount bounds exactly. No newly fitted floating fraction is used.
#[allow(clippy::too_many_arguments)]
pub(super) fn allocate(
    card: &HydrotreaterCard,
    policy: HydrogenPolicy,
    available_nmol: i128,
    no_hydrogen: bool,
    requested_sulfur: i128,
    cuts: &mut [HdsCutExtent],
    receipts: &mut Vec<ApportionmentReceipt>,
) -> Result<HydrogenSupplyReport, HydrotreaterError> {
    use HydrotreaterError::{Apportionment, Overflow};
    let per_sulfur = i128::from(card.stoichiometry.hydrogen_per_sulfur);
    let kinetic_demand = requested_sulfur.checked_mul(per_sulfur).ok_or(Overflow)?;
    // The floor is taken in physical nanomoles. A stored `2 umol, -1 nmol`
    // cannot support a reaction that needs two whole micromoles of hydrogen.
    let capacity = available_nmol / 1000 / per_sulfur;
    let limited = policy == HydrogenPolicy::LimitToAvailable && requested_sulfur > capacity;
    let executed_sulfur = if limited { capacity } else { requested_sulfur };
    if limited {
        let mut identity = Encoder::new();
        identity.field(card.layout.as_bytes());
        identity.field(&card.reactions.card().encode());
        identity.field(&available_nmol.to_le_bytes());
        identity.field(&per_sulfur.to_le_bytes());
        let identity = identity.into_bytes();
        let recipients: Vec<_> = cuts
            .iter()
            .map(|cut| {
                Ok(RecipientWeight {
                    component: cut.component,
                    weight: u64::try_from(cut.requested_sulfur_removed.0).map_err(|_| Overflow)?,
                })
            })
            .collect::<Result<_, HydrotreaterError>>()?;
        let split = IntegerApportioner
            .apportion(
                Digest32::of("forl.hds-hydrogen-cut-allocation.provisional.v1", &identity),
                executed_sulfur,
                &recipients,
            )
            .map_err(Apportionment)?;
        receipts.push(split.receipt);
        for (cut, &executed) in cuts.iter_mut().zip(split.amounts.iter()) {
            let executed = i64::try_from(executed).map_err(|_| Overflow)?;
            let requested = cut.requested_sulfur_removed.0;
            if executed < 0 || executed > requested {
                return Err(Overflow);
            }
            if executed == requested {
                continue;
            }
            let mut subaccount_identity = Encoder::new();
            subaccount_identity.field(&identity);
            subaccount_identity.field(&cut.component.0.to_le_bytes());
            // Ordinary sulfur is recipient 0 and wins exact ties. Both weights
            // are actual requested amounts, so no part can be over-consumed.
            let parts = [
                RecipientWeight {
                    component: ComponentIx(0),
                    weight: u64::try_from(requested - cut.refractory_removed_umol)
                        .map_err(|_| Overflow)?,
                },
                RecipientWeight {
                    component: ComponentIx(1),
                    weight: u64::try_from(cut.refractory_removed_umol).map_err(|_| Overflow)?,
                },
            ];
            let subaccounts = IntegerApportioner
                .apportion(
                    Digest32::of(
                        "forl.hds-hydrogen-subaccounts.provisional.v1",
                        &subaccount_identity.into_bytes(),
                    ),
                    i128::from(executed),
                    &parts,
                )
                .map_err(Apportionment)?;
            let executed_refractory =
                i64::try_from(subaccounts.amounts[1]).map_err(|_| Overflow)?;
            cut.sulfur_retained_umol = cut
                .sulfur_retained_umol
                .checked_add(requested - executed)
                .ok_or(Overflow)?;
            cut.refractory_retained_umol = cut
                .refractory_retained_umol
                .checked_add(cut.refractory_removed_umol - executed_refractory)
                .ok_or(Overflow)?;
            cut.sulfur_removed = ReactionExtent(executed);
            cut.refractory_removed_umol = executed_refractory;
            receipts.push(subaccounts.receipt);
        }
    }
    Ok(HydrogenSupplyReport {
        policy,
        available_nmol,
        kinetic_demand_umol: (!no_hydrogen).then_some(kinetic_demand),
        requested_sulfur_removal_umol: (!no_hydrogen).then_some(requested_sulfur),
        consumed_umol: executed_sulfur.checked_mul(per_sulfur).ok_or(Overflow)?,
        status: if no_hydrogen {
            HydrogenSupplyStatus::NoHydrogen
        } else if limited {
            HydrogenSupplyStatus::Limited
        } else {
            HydrogenSupplyStatus::Sufficient
        },
    })
}
