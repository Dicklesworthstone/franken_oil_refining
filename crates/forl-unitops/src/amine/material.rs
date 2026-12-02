use super::AmineError;
use crate::cdu::{CutCard, Draw, FeedAccount};
use forl_balance::ApportionmentReceipt;
use forl_stream::{ComponentIx, ComponentLayout, MaterialAmount, StreamInventory, TraceAccount};
use std::collections::BTreeMap;

pub(super) fn physical_nmol(
    inventory: &StreamInventory,
    component: ComponentIx,
) -> Result<u128, AmineError> {
    match inventory.rows().get(&component) {
        None => Ok(0),
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            u128::try_from(i128::from(*umol) * 1000 + i128::from(*carry_nmol))
                .map_err(|_| AmineError::MolecularAmountOutOfRange(component))
        }
        _ => Err(AmineError::NonMolecularComponent(component)),
    }
}

pub(super) fn amount_nmol(
    inventory: &StreamInventory,
    component: ComponentIx,
) -> Result<u64, AmineError> {
    u64::try_from(physical_nmol(inventory, component)?)
        .map_err(|_| AmineError::MolecularAmountOutOfRange(component))
}

/// Remove exact whole-micromole amounts through the shared material splitter.
/// Relative weights use actual nanomoles, so a signed carry is never lost.
/// A whole-micromole target is representable on both native split grains.
pub(super) fn partition(
    layout: &ComponentLayout,
    input: &StreamInventory,
    transfer_nmol: &BTreeMap<ComponentIx, u64>,
) -> Result<(StreamInventory, StreamInventory, Vec<ApportionmentReceipt>), AmineError> {
    let mut routes = Vec::new();
    for &component in input.rows().keys() {
        let transferred = transfer_nmol.get(&component).copied().unwrap_or_default();
        if transferred == 0 {
            routes.push((FeedAccount::Component(component), Draw::OffGas.exclusive()));
            continue;
        }
        let available = amount_nmol(input, component)?;
        let retained = available
            .checked_sub(transferred)
            .ok_or(AmineError::NumericalRange)?;
        let mut weights = [0; 7];
        weights[Draw::OffGas as usize] = retained;
        weights[Draw::AtmosphericResidue as usize] = transferred;
        routes.push((FeedAccount::Component(component), weights));
    }
    for &trace in input.traces().keys() {
        match trace {
            TraceAccount::OrganicChlorine(component) => {
                // This model admits molecular carriers only. An attributed
                // bound trace is outside its characterized molecular domain.
                return Err(AmineError::NonMolecularComponent(component));
            }
            _ => routes.push((FeedAccount::FreeTrace(trace), Draw::OffGas.exclusive())),
        }
    }
    let result = CutCard::new(layout, routes)
        .map_err(AmineError::Route)?
        .run(layout, input)
        .map_err(AmineError::Route)?;
    let [retained, _, _, _, _, transferred, _] = result.streams;
    Ok((retained, transferred, result.receipts))
}
