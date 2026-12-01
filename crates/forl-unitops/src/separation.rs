//! Apply an isothermal ideal flash to the material inventory. The equilibrium
//! calculation uses moles; phase routing uses the original integer accounts.
use crate::cdu::{CutCard, CutError, Draw, FeedAccount, Recoveries};
use crate::recovery::quantize_fraction;
use forl_balance::ApportionmentReceipt;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentLayout, InventoryError, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_thermo_bridge::flash::{
    FlashError, FlashResult, Phase, PropertyBin, VaporRecovery, flash_pt,
};
use forl_thermo_bridge::vapor_pressure::LeeKeslerCard;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub enum FlashBinding {
    /// Use the component's actual molecular stock, including its signed carry.
    Defined(LeeKeslerCard),
    /// Use a characterized mean molar mass for the entire attributed stock,
    /// including attached chlorine. One g/mol equals 1,000,000 fg/nmol.
    Attributed {
        pressure: LeeKeslerCard,
        molar_mass_fg_per_nmol: u64,
    },
    /// A separate phase excluded from the hydrocarbon equilibrium calculation.
    Bypass(PhaseOutlet),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseOutlet {
    Liquid,
    Vapor,
}

impl PhaseOutlet {
    fn port(self) -> Draw {
        match self {
            Self::Liquid => Draw::AtmosphericResidue,
            Self::Vapor => Draw::OffGas,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MaterialFlashError {
    MissingBinding(ComponentIx),
    WrongStockKind(ComponentIx),
    InvalidMolarMass(ComponentIx),
    MoleGrain(ComponentIx),
    MissingTraceRoute(TraceAccount),
    BoundTraceRoute(ComponentIx),
    ZeroDenominator,
    Inventory(InventoryError),
    Equilibrium(FlashError),
    Route(CutError),
}

#[derive(Clone, Copy, Debug)]
pub struct FlashConditions {
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub beta_tolerance: f64,
    pub iterations: u8,
    /// Denominator for the exact material recovery weights.
    pub recovery_denominator: u64,
}

#[derive(Debug)]
pub struct MaterialFlash {
    /// Molar equilibrium for the participating mixture, excluding bypass stock.
    pub equilibrium: FlashResult,
    pub vapor: StreamInventory,
    pub liquid: StreamInventory,
    pub receipts: Vec<ApportionmentReceipt>,
}

pub fn flash_inventory(
    layout: &ComponentLayout,
    feed: &StreamInventory,
    weights: &AtomicWeights,
    bindings: &BTreeMap<ComponentIx, FlashBinding>,
    free_traces: &BTreeMap<TraceAccount, PhaseOutlet>,
    conditions: FlashConditions,
) -> Result<MaterialFlash, MaterialFlashError> {
    if conditions.recovery_denominator == 0 {
        return Err(MaterialFlashError::ZeroDenominator);
    }
    PreparedFlash::new(layout, feed, weights, bindings, free_traces)?.evaluate(conditions)
}

/// Molecular property inputs and explicit bypass routes are prepared once
/// for a bounded inverse flash. All splits still use the original inventory.
pub(crate) struct PreparedFlash<'a> {
    layout: &'a ComponentLayout,
    feed: &'a StreamInventory,
    pub(crate) bins: Vec<PropertyBin>,
    routes: Vec<(FeedAccount, Recoveries)>,
}

impl<'a> PreparedFlash<'a> {
    pub(crate) fn new(
        layout: &'a ComponentLayout,
        feed: &'a StreamInventory,
        weights: &AtomicWeights,
        bindings: &BTreeMap<ComponentIx, FlashBinding>,
        free_traces: &BTreeMap<TraceAccount, PhaseOutlet>,
    ) -> Result<Self, MaterialFlashError> {
        use MaterialFlashError::*;
        if layout.digest() != feed.layout_digest() {
            return Err(Inventory(InventoryError::LayoutMismatch));
        }
        let mut active: BTreeSet<_> = feed.rows().keys().copied().collect();
        let mut routes = Vec::new();
        for &trace in free_traces.keys() {
            if let TraceAccount::OrganicChlorine(ix) = trace {
                return Err(BoundTraceRoute(ix));
            }
        }
        for &trace in feed.traces().keys() {
            if let TraceAccount::OrganicChlorine(ix) = trace {
                active.insert(ix);
            } else {
                let port = free_traces
                    .get(&trace)
                    .ok_or(MissingTraceRoute(trace))?
                    .port();
                routes.push((FeedAccount::FreeTrace(trace), port.exclusive()));
            }
        }
        let mut bins = Vec::new();
        for ix in active {
            let (card, moles) = match *bindings.get(&ix).ok_or(MissingBinding(ix))? {
                FlashBinding::Bypass(port) => {
                    routes.push((FeedAccount::Component(ix), port.port().exclusive()));
                    continue;
                }
                FlashBinding::Defined(card) => {
                    let Some(MaterialAmount::Species { umol, carry_nmol }) = feed.rows().get(&ix)
                    else {
                        return Err(WrongStockKind(ix));
                    };
                    (card, i128::from(*umol) * 1000 + i128::from(*carry_nmol))
                }
                FlashBinding::Attributed {
                    pressure,
                    molar_mass_fg_per_nmol,
                } => {
                    if matches!(feed.rows().get(&ix), Some(MaterialAmount::Species { .. })) {
                        return Err(WrongStockKind(ix));
                    }
                    if molar_mass_fg_per_nmol == 0 {
                        return Err(InvalidMolarMass(ix));
                    }
                    let stock = feed.cut_mass_fg(layout, weights, ix).map_err(Inventory)?;
                    let unit = i128::from(molar_mass_fg_per_nmol);
                    let floor = stock / unit;
                    let rem = stock % unit;
                    // Round the property model's nmol estimate only; the material
                    // draw below retains every original element, ash and trace unit.
                    let nmol =
                        floor + i128::from(2 * rem > unit || (2 * rem == unit && floor % 2 == 1));
                    (pressure, nmol)
                }
            };
            let amount_nmol = u64::try_from(moles).map_err(|_| MoleGrain(ix))?;
            if amount_nmol == 0 {
                return Err(MoleGrain(ix));
            }
            bins.push(PropertyBin {
                component: ix,
                amount_nmol,
                card,
            });
        }
        Ok(Self {
            layout,
            feed,
            bins,
            routes,
        })
    }

    pub(crate) fn evaluate(
        &self,
        conditions: FlashConditions,
    ) -> Result<MaterialFlash, MaterialFlashError> {
        if conditions.recovery_denominator == 0 {
            return Err(MaterialFlashError::ZeroDenominator);
        }
        let equilibrium = flash_pt(
            &self.bins,
            conditions.temperature_k,
            conditions.pressure_pa,
            conditions.beta_tolerance,
            conditions.iterations,
        )
        .map_err(MaterialFlashError::Equilibrium)?;
        let recoveries = equilibrium
            .recoveries
            .iter()
            .map(|row| {
                (
                    row.component,
                    quantize_fraction(row.vapor_fraction, conditions.recovery_denominator),
                )
            })
            .collect::<Vec<_>>();
        self.route(equilibrium, &recoveries, conditions.recovery_denominator)
    }

    /// The PH caller has located the saturation temperature of the sole
    /// participating component. Use the exact selected recovery numerator,
    /// including at denominators that exceed binary64's integer precision.
    pub(crate) fn saturated(
        &self,
        vapor: u64,
        denominator: u64,
    ) -> Result<MaterialFlash, MaterialFlashError> {
        if denominator == 0 {
            return Err(MaterialFlashError::ZeroDenominator);
        }
        if self.bins.len() != 1 || vapor > denominator {
            return Err(MaterialFlashError::Equilibrium(
                FlashError::IndeterminatePhase,
            ));
        }
        let component = self.bins[0].component;
        let beta = vapor as f64 / denominator as f64;
        let phase = if vapor == 0 {
            Phase::Liquid
        } else if vapor == denominator {
            Phase::Vapor
        } else {
            Phase::TwoPhase
        };
        let equilibrium = FlashResult {
            phase,
            vapor_fraction: beta,
            recovered_vapor_fraction: beta,
            recoveries: vec![VaporRecovery {
                component,
                vapor_fraction: beta,
            }],
            iterations: 0,
        };
        self.route(equilibrium, &[(component, vapor)], denominator)
    }

    fn route(
        &self,
        equilibrium: FlashResult,
        recoveries: &[(ComponentIx, u64)],
        denominator: u64,
    ) -> Result<MaterialFlash, MaterialFlashError> {
        let mut routes = self.routes.clone();
        for &(component, vapor) in recoveries {
            let mut shares = [0; 7];
            shares[Draw::OffGas as usize] = vapor;
            shares[Draw::AtmosphericResidue as usize] = denominator - vapor;
            routes.push((FeedAccount::Component(component), shares));
        }
        let split = CutCard::new(self.layout, routes)
            .map_err(MaterialFlashError::Route)?
            .run(self.layout, self.feed)
            .map_err(MaterialFlashError::Route)?;
        let [vapor, _, _, _, _, liquid, _] = split.streams;
        Ok(MaterialFlash {
            equilibrium,
            vapor,
            liquid,
            receipts: split.receipts,
        })
    }
}
