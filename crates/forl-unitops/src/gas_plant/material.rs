use super::{GasPlantError, Outlet};
use crate::cdu::{CutCard, Draw, FeedAccount};
use forl_balance::ApportionmentReceipt;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory,
    TraceAccount,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub enum MolarBasis {
    /// Actual defined-molecule stock, including its signed nmol carry.
    Defined,
    /// Mean molar mass for the complete attributed cut including bound chlorine.
    /// 1 g/mol = 1,000,000 fg/nmol. This characterizes a model, not a fixed formula.
    Attributed { molar_mass_fg_per_nmol: u64 },
}

pub(super) fn check_layout(
    layout: &ComponentLayout,
    feed: &StreamInventory,
) -> Result<(), GasPlantError> {
    if layout.digest() != feed.layout_digest() {
        return Err(GasPlantError::Inventory(InventoryError::LayoutMismatch));
    }
    Ok(())
}

pub(super) fn active_components(feed: &StreamInventory) -> BTreeSet<ComponentIx> {
    feed.rows()
        .keys()
        .copied()
        .chain(feed.traces().keys().filter_map(|account| match account {
            TraceAccount::OrganicChlorine(ix) => Some(*ix),
            _ => None,
        }))
        .collect()
}

pub(super) fn amount_nmol(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    feed: &StreamInventory,
    component: ComponentIx,
    basis: MolarBasis,
) -> Result<u64, GasPlantError> {
    use GasPlantError::*;
    let amount = match basis {
        MolarBasis::Defined => {
            let Some(MaterialAmount::Species { umol, carry_nmol }) = feed.rows().get(&component)
            else {
                return Err(WrongStockKind(component));
            };
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        MolarBasis::Attributed {
            molar_mass_fg_per_nmol,
        } => {
            if matches!(
                feed.rows().get(&component),
                Some(MaterialAmount::Species { .. })
            ) {
                return Err(WrongStockKind(component));
            }
            if molar_mass_fg_per_nmol == 0 {
                return Err(InvalidMolarMass(component));
            }
            let mass = feed
                .cut_mass_fg(layout, weights, component)
                .map_err(Inventory)?;
            let divisor = i128::from(molar_mass_fg_per_nmol);
            let whole = mass / divisor;
            let remainder = mass % divisor;
            whole
                + i128::from(
                    2 * remainder > divisor || (2 * remainder == divisor && whole % 2 == 1),
                )
        }
    };
    let amount = u64::try_from(amount).map_err(|_| MoleGrain(component))?;
    if amount == 0 {
        return Err(MoleGrain(component));
    }
    Ok(amount)
}

pub(super) fn route(
    layout: &ComponentLayout,
    feed: &StreamInventory,
    overhead_parts: &BTreeMap<ComponentIx, u64>,
    free_traces: &BTreeMap<TraceAccount, Outlet>,
    denominator: u64,
) -> Result<(StreamInventory, StreamInventory, Vec<ApportionmentReceipt>), GasPlantError> {
    use GasPlantError::*;
    for trace in free_traces.keys() {
        if let TraceAccount::OrganicChlorine(ix) = trace {
            return Err(BoundTraceRoute(*ix));
        }
    }
    let mut routes = Vec::new();
    for component in active_components(feed) {
        let overhead = *overhead_parts
            .get(&component)
            .ok_or(MissingBinding(component))?;
        if overhead > denominator {
            return Err(InvalidOperatingPoint);
        }
        let mut shares = [0; 7];
        shares[Draw::OffGas as usize] = overhead;
        shares[Draw::AtmosphericResidue as usize] = denominator - overhead;
        routes.push((FeedAccount::Component(component), shares));
    }
    for &trace in feed.traces().keys() {
        if matches!(trace, TraceAccount::OrganicChlorine(_)) {
            continue;
        }
        let outlet = free_traces.get(&trace).ok_or(MissingTraceRoute(trace))?;
        let draw = match outlet {
            Outlet::Overhead => Draw::OffGas,
            Outlet::Bottoms => Draw::AtmosphericResidue,
        };
        routes.push((FeedAccount::FreeTrace(trace), draw.exclusive()));
    }
    let split = CutCard::new(layout, routes)
        .map_err(Route)?
        .run(layout, feed)
        .map_err(Route)?;
    let [overhead, _, _, _, _, bottoms, _] = split.streams;
    Ok((overhead, bottoms, split.receipts))
}
