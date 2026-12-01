//! Quantized trace chemistry bridging nmol salt accounts and µmol molecular inventory (§14.8).
use forl_basis::{ComponentIx, ComponentLayout};
use forl_stream::{InventoryError, MaterialAmount, StreamInventory, TraceAccount};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceReaction {
    MagnesiumChlorideHydrolysis { water: ComponentIx },
    CalciumChlorideHydrolysis { water: ComponentIx },
    HydrogenChlorideNeutralization { water: ComponentIx },
    MagnesiumCausticExchange,
    AmmoniumChlorideFormation { ammonia: ComponentIx },
}

#[derive(Debug, Eq, PartialEq)]
pub enum TraceReactionError {
    LayoutMismatch,
    WrongBulkSpecies(ComponentIx),
    NegativeExtent,
    InsufficientTrace(TraceAccount),
    InsufficientBulk(ComponentIx),
    Overflow,
    Inventory(InventoryError),
    ElementClosure,
}

fn add<K: Ord>(map: &mut BTreeMap<K, i128>, key: K, change: i128) -> Result<(), TraceReactionError> {
    let value = map.entry(key).or_default();
    *value = value.checked_add(change).ok_or(TraceReactionError::Overflow)?;
    Ok(())
}

/// Apply extents supplied by an upstream unit card. Net all legs in nmol before
/// checking availability, then settle signed carries and verify the product's atoms.
pub fn apply_trace_extents(
    layout: &ComponentLayout, feed: &StreamInventory, extents_nmol: &[(TraceReaction, i64)],
) -> Result<StreamInventory, TraceReactionError> {
    use TraceAccount::*;
    use TraceReaction::*;
    use TraceReactionError::*;
    if layout.digest() != feed.layout_digest() { return Err(LayoutMismatch); }
    let mut bulk_delta = BTreeMap::new();
    let mut trace_delta = BTreeMap::new();
    for &(reaction, extent) in extents_nmol {
        if extent < 0 { return Err(NegativeExtent); }
        let (traces, bulk): (&[(TraceAccount, i8)], _) = match reaction {
            MagnesiumChlorideHydrolysis { water } => (
                &[(MagnesiumChloride, -1), (MagnesiumHydroxide, 1), (HydrogenChloride, 2)],
                Some((water, "H2O", &[(1u8, 2u16), (8, 1)][..], -2i8)),
            ),
            CalciumChlorideHydrolysis { water } => (
                &[(CalciumChloride, -1), (CalciumHydroxide, 1), (HydrogenChloride, 2)],
                Some((water, "H2O", &[(1, 2), (8, 1)][..], -2)),
            ),
            HydrogenChlorideNeutralization { water } => (
                &[(HydrogenChloride, -1), (SodiumHydroxide, -1), (SodiumChloride, 1)],
                Some((water, "H2O", &[(1, 2), (8, 1)][..], 1)),
            ),
            MagnesiumCausticExchange => (
                &[(MagnesiumChloride, -1), (SodiumHydroxide, -2), (MagnesiumHydroxide, 1), (SodiumChloride, 2)], None,
            ),
            AmmoniumChlorideFormation { ammonia } => (
                &[(HydrogenChloride, -1), (AmmoniumChloride, 1)],
                Some((ammonia, "NH3", &[(1, 3), (7, 1)][..], -1)),
            ),
        };
        if let Some((ix, token, atoms, coeff)) = bulk {
            let f = layout.bind_species(ix).map_err(|_| WrongBulkSpecies(ix))?;
            if f.species.as_str() != token || f.atoms.as_ref() != atoms { return Err(WrongBulkSpecies(ix)); }
            add(&mut bulk_delta, ix, i128::from(coeff) * i128::from(extent))?;
        }
        for &(account, coeff) in traces {
            add(&mut trace_delta, account, i128::from(coeff) * i128::from(extent))?;
        }
    }
    let mut traces = feed.traces().clone();
    for (account, delta) in trace_delta {
        let initial = i128::from(traces.get(&account).copied().unwrap_or_default());
        let next = initial.checked_add(delta).ok_or(Overflow)?;
        if next < 0 { return Err(InsufficientTrace(account)); }
        traces.insert(account, i64::try_from(next).map_err(|_| Overflow)?);
    }
    let mut rows = feed.rows().clone();
    for (ix, delta) in bulk_delta {
        let (whole, remainder) = match rows.get(&ix) {
            Some(MaterialAmount::Species { umol, carry_nmol }) => (*umol, *carry_nmol),
            None => (0, 0),
            _ => return Err(WrongBulkSpecies(ix)),
        };
        let carry = delta.checked_add(i128::from(remainder)).ok_or(Overflow)?;
        let mut next = i128::from(whole).checked_add(carry / 1000).ok_or(Overflow)?;
        let mut small = (carry % 1000) as i16;
        if next < 0 || (next == 0 && small < 0) { return Err(InsufficientBulk(ix)); }
        if next > i128::from(i64::MAX) && small < 0 {
            next -= 1;
            small += 1000;
        }
        rows.insert(ix, MaterialAmount::Species { umol: i64::try_from(next).map_err(|_| Overflow)?, carry_nmol: small });
    }
    let product = StreamInventory::new(layout, rows, traces).map_err(Inventory)?;
    if feed.elements(layout).map_err(Inventory)? != product.elements(layout).map_err(Inventory)? {
        return Err(ElementClosure);
    }
    Ok(product)
}
