//! Periodic two-chamber batch collection with explicit fixed-state calorics.
//!
//! The collecting chamber receives inlet material throughout a cycle. At the
//! declared endpoint the sealed chamber discharges as the completed interval's
//! outlet, and the collecting chamber seals. A batch then spends one complete
//! cycle sealed. An observation or other intermediate event cannot open it.
//! This is an L0 batch law; collection time adds to time spent sealed.

use super::*;
use forl_thermo_bridge::EnthalpyError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchCycle {
    anchor: SimTimeNs,
    period: SimDurationNs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleError {
    NonpositivePeriod,
    MissingInterval,
    InvalidInterval {
        start: SimTimeNs,
        end: SimTimeNs,
    },
    /// The integrated feed cannot be unambiguously divided at this edge.
    CrossedEdge {
        edge: SimTimeNs,
    },
}

impl BatchCycle {
    pub fn new(anchor: SimTimeNs, period: SimDurationNs) -> Result<Self, CycleError> {
        if period.0 <= 0 {
            return Err(CycleError::NonpositivePeriod);
        }
        Ok(Self { anchor, period })
    }

    pub fn anchor(self) -> SimTimeNs {
        self.anchor
    }
    pub fn period(self) -> SimDurationNs {
        self.period
    }

    /// The next physical edge, or None when it lies beyond the clock domain.
    /// At an edge, return the following edge: an accepted boundary must not
    /// immediately schedule itself again.
    pub fn next_boundary(self, after: SimTimeNs) -> Option<SimTimeNs> {
        let period = i128::from(self.period.0);
        let elapsed = i128::from(after.0) - i128::from(self.anchor.0);
        let next = i128::from(after.0) + period - elapsed.rem_euclid(period);
        i64::try_from(next).ok().map(SimTimeNs)
    }

    /// True when the interval ends exactly on the next edge. Use widened
    /// arithmetic so anchors and endpoints may span the complete clock domain.
    pub fn seals_at_end(self, start: SimTimeNs, end: SimTimeNs) -> Result<bool, CycleError> {
        if end <= start {
            return Err(CycleError::InvalidInterval { start, end });
        }
        let period = i128::from(self.period.0);
        let elapsed = i128::from(start.0) - i128::from(self.anchor.0);
        let next = i128::from(start.0) + period - elapsed.rem_euclid(period);
        if next < i128::from(end.0) {
            // Strictly between two representable endpoints.
            return Err(CycleError::CrossedEdge {
                edge: SimTimeNs(next as i64),
            });
        }
        Ok(next == i128::from(end.0))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BatchError<E> {
    Cycle(CycleError),
    Network(NetworkKernelError),
    Thermal(E),
    /// Opening U must match the admitted fixed-state H and PV.
    OpeningEnergy {
        chamber: usize,
    },
    /// Empty material cannot carry H, U, or PV.
    EnergyOnEmptyStock,
}

impl<E> BatchError<E> {
    pub fn refusal_code_with(&self, thermal_code: impl FnOnce(&E) -> Option<u16>) -> Option<u16> {
        match self {
            Self::Network(error) => error.refusal_code(),
            Self::Thermal(error) => thermal_code(error),
            Self::OpeningEnergy { .. } | Self::EnergyOnEmptyStock => Some(103),
            Self::Cycle(_) => None,
        }
    }
}

/// The supplied source card must bind the pure thermal evaluator, including
/// its material layout, state, reference and PV law. It returns total H (J)
/// and PV (J) for the full inventory. Physical holdup order is [collecting,
/// sealed]; initialize both on the card's reference. A resumed nonempty
/// sealed chamber is the batch accepted at the preceding physical edge.
pub struct BatchAccumulator<F> {
    spec: KernelSpec,
    cycle: BatchCycle,
    thermal: F,
}

impl<F> BatchAccumulator<F> {
    pub fn new(
        source: EnergyCard,
        cycle: BatchCycle,
        thermal: F,
    ) -> Result<Self, NetworkKernelError> {
        let mut parameters = Encoder::new();
        parameters.field(&cycle.anchor.0.to_le_bytes());
        parameters.field(&cycle.period.0.to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.batch-accumulator.provisional.v1",
                &parameters.into_bytes(),
            )?,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 1,
            holdup_count: 2,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            cycle,
            thermal,
        })
    }
}

struct ChamberEnergy {
    enthalpy: TotalEnthalpy,
    internal: StoredInternalEnergy,
    h_j: i64,
    pv_j: u64,
}

impl<F, E> BatchAccumulator<F>
where
    F: Fn(&StreamInventory) -> Result<(TotalEnthalpy, u64), E>,
{
    fn energy(&self, inventory: &StreamInventory) -> Result<ChamberEnergy, BatchError<E>> {
        let (enthalpy, pv_j) = (self.thermal)(inventory).map_err(BatchError::Thermal)?;
        let h_j = enthalpy
            .flow_enthalpy_on(self.spec.card.reference())
            .map_err(|e| {
                BatchError::Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e)))
            })?;
        if inventory.rows().is_empty() && inventory.traces().is_empty() && (h_j != 0 || pv_j != 0) {
            return Err(BatchError::EnergyOnEmptyStock);
        }
        let internal = StoredInternalEnergy::from_total_enthalpy(enthalpy, pv_j)
            .map_err(|e| BatchError::Network(NetworkKernelError::Enthalpy(e)))?;
        Ok(ChamberEnergy {
            enthalpy,
            internal,
            h_j,
            pv_j,
        })
    }
}

impl<F, E> UnitKernel for BatchAccumulator<F>
where
    F: Fn(&StreamInventory) -> Result<(TotalEnthalpy, u64), E> + Send + Sync,
{
    type Error = BatchError<E>;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn next_interval_boundary(&self, after: SimTimeNs) -> Option<SimTimeNs> {
        self.cycle.next_boundary(after)
    }

    fn evaluate(
        &self,
        _layout: &ComponentLayout,
        _inputs: &[ProcessStream],
        _opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        Err(BatchError::Cycle(CycleError::MissingInterval))
    }

    fn evaluate_interval(
        &self,
        start: SimTimeNs,
        end: SimTimeNs,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        let seal = self
            .cycle
            .seals_at_end(start, end)
            .map_err(BatchError::Cycle)?;
        check_inputs(&self.spec, layout, inputs, opening).map_err(BatchError::Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(BatchError::Network)?;
        let collecting = self.energy(&opening[0].inventory)?;
        let sealed = self.energy(&opening[1].inventory)?;
        for (chamber, value) in [&collecting, &sealed].into_iter().enumerate() {
            if value.internal != opening[chamber].energy {
                return Err(BatchError::OpeningEnergy { chamber });
            }
        }
        let merged = StreamInventory::mix(
            layout,
            &[opening[0].inventory.clone(), inputs[0].inventory.clone()],
        )
        .map_err(|e| BatchError::Network(NetworkKernelError::Inventory(e)))?;
        let merged_energy = self.energy(&merged)?;
        let empty = StreamInventory::new(layout, [], [])
            .map_err(|e| BatchError::Network(NetworkKernelError::Inventory(e)))?;
        let empty_energy = self.energy(&empty)?;
        let inlet_j = inputs[0].flow_enthalpy_on(reference).map_err(|e| {
            BatchError::Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e)))
        })?;
        let merged_stock = ProcessHoldup {
            inventory: merged,
            energy: merged_energy.internal,
        };
        let (outlet, closing, release_pv) = if seal {
            (
                ProcessStream {
                    inventory: opening[1].inventory.clone(),
                    enthalpy: sealed.enthalpy,
                },
                vec![
                    ProcessHoldup {
                        inventory: empty,
                        energy: empty_energy.internal,
                    },
                    merged_stock,
                ],
                sealed.pv_j,
            )
        } else {
            (
                ProcessStream {
                    inventory: empty,
                    enthalpy: empty_energy.enthalpy,
                },
                vec![merged_stock, opening[1].clone()],
                0,
            )
        };
        // Piston work is the change in total chamber PV. With U=H-PV, the
        // first law then requires Q=H_merged-H_collecting-H_in. Discharging
        // a sealed batch carries away its full H without adding heat.
        let work =
            i128::from(merged_energy.pv_j) - i128::from(collecting.pv_j) - i128::from(release_pv);
        let heat = i128::from(merged_energy.h_j) - i128::from(collecting.h_j) - i128::from(inlet_j);
        let joules = |value: i128| {
            i64::try_from(value).map_err(|_| {
                BatchError::Network(NetworkKernelError::Enthalpy(EnthalpyError::Overflow))
            })
        };
        let mut output = KernelOutput::transfer(vec![outlet]);
        output.closing_holdup = closing;
        output.shaft_work_by_unit_j = joules(work)?;
        output.heat_into_unit_j = joules(heat)?;
        Ok(output)
    }
}
