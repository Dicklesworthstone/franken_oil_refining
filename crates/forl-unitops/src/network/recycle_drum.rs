//! A drum at the end of a recycle. It holds a stock, hands on what comes, and may stand a trace above or below its stock.
//!
//! A recycle is settled when a pass sends back what it began with, to the last count. A reactor makes whole molecules, so there are intervals in which
//! no amount does that: three micromoles of hydrogen more give three less, for ever (BD-094). In a plant a vessel takes up such a difference. So does
//! this one, and the balance stays exact, because what stays in it is counted.
//!
//! It never stands further from its stock than its card allows, and wherever the loop settles without its help it goes back to the stock. What is in the
//! drum has no temperature or pressure of its own here: it keeps the energy that came with it.

use super::*;
use forl_thermo_bridge::EnthalpyError;
use std::collections::BTreeMap;

/// How far the contents may stand from the stock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowance {
    /// In each account: a species in µmol, an element of a cut in µmol, its ash in µg, and a trace in its own counts.
    pub each: u32,
    pub joules: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DrumError {
    Network(NetworkKernelError),
    /// The contents stand further from the stock than the drum allows, at the start or at the end.
    OffItsStock,
}

impl DrumError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Network(error) => error.refusal_code(),
            Self::OffItsStock => Some(106),
        }
    }
}

impl From<NetworkKernelError> for DrumError {
    fn from(error: NetworkKernelError) -> Self {
        Self::Network(error)
    }
}

impl From<InventoryError> for DrumError {
    fn from(error: InventoryError) -> Self {
        Self::Network(NetworkKernelError::Inventory(error))
    }
}

impl From<EnthalpyError> for DrumError {
    fn from(error: EnthalpyError) -> Self {
        Self::Network(NetworkKernelError::Enthalpy(error))
    }
}

impl From<EnergyReferenceMismatch> for DrumError {
    fn from(error: EnergyReferenceMismatch) -> Self {
        EnthalpyError::Reference(error).into()
    }
}

pub struct RecycleDrum {
    spec: KernelSpec,
    stock: ProcessHoldup,
    allowance: Allowance,
}

impl RecycleDrum {
    /// The drum is full of `stock` when the plant starts, and the card binds stock and allowance.
    pub fn new(
        source: EnergyCard,
        stock: ProcessHoldup,
        allowance: Allowance,
    ) -> Result<Self, DrumError> {
        let mut parameters = Encoder::new();
        parameters.field(stock.inventory.digest().as_bytes());
        let joules = stock.stored_energy_on(source.reference())?;
        parameters.field(&joules.to_le_bytes());
        parameters.field(&allowance.each.to_le_bytes());
        parameters.field(&allowance.joules.to_le_bytes());
        let domain = "forl.network.recycle-drum.provisional.v1";
        let spec = KernelSpec {
            card: bind_card(&source, domain, &parameters.into_bytes())?,
            rung: Rung::L0,
            inlet_count: 1,
            outlet_count: 1,
            holdup_count: 1,
            sink_count: 0,
        };
        spec.validate()?;
        Ok(Self {
            spec,
            stock,
            allowance,
        })
    }

    pub fn stock(&self) -> &ProcessHoldup {
        &self.stock
    }

    fn is_near(&self, held: &ProcessHoldup) -> Result<bool, DrumError> {
        let mut apart = Columns::default();
        apart.add(&held.inventory, 1);
        apart.add(&self.stock.inventory, -1);
        let reference = self.spec.card.reference();
        let [held, stock] = [held, &self.stock].map(|stock| stock.stored_energy_on(reference));
        let joules = i128::from(held?) - i128::from(stock?);
        let most = |column: &Column| match column {
            Column::Species(_) => 1_000 * i128::from(self.allowance.each),
            Column::Part(..) | Column::Trace(_) => i128::from(self.allowance.each),
        };
        Ok(joules.abs() <= self.allowance.joules.into()
            && apart.0.iter().all(|(column, n)| n.abs() <= most(column)))
    }

    /// What is in the drum when `came` came and `left` left.
    fn closing(
        &self,
        layout: &ComponentLayout,
        came: &ProcessStream,
        held: &ProcessHoldup,
        left: &ProcessStream,
    ) -> Result<ProcessHoldup, DrumError> {
        let mut stays = Columns::default();
        stays.add(&held.inventory, 1);
        stays.add(&came.inventory, 1);
        stays.add(&left.inventory, -1);
        if stays.0.values().any(|&n| n < 0) {
            return Err(DrumError::OffItsStock);
        }
        let reference = self.spec.card.reference();
        let held_j = held.stored_energy_on(reference)?;
        let left_j = left.flow_enthalpy_on(reference)?;
        let more = held_j.checked_sub(left_j).ok_or(EnthalpyError::Overflow)?;
        let closing = ProcessHoldup {
            inventory: stays.inventory(layout)?,
            energy: StoredInternalEnergy::from_total_enthalpy(came.enthalpy.add_heat(more)?, 0)?,
        };
        if self.is_near(&closing)? {
            Ok(closing)
        } else {
            Err(DrumError::OffItsStock)
        }
    }

    fn sends(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
        left: ProcessStream,
    ) -> Result<KernelOutput, DrumError> {
        let closing = self.closing(layout, &inputs[0], &opening[0], &left)?;
        let mut output = KernelOutput::transfer(vec![left]);
        output.closing_holdup = vec![closing];
        Ok(output)
    }

    fn check(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<(), DrumError> {
        check_inputs(&self.spec, layout, inputs, opening)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference())?;
        if self.is_near(&opening[0])? {
            Ok(())
        } else {
            Err(DrumError::OffItsStock)
        }
    }
}

impl UnitKernel for RecycleDrum {
    type Error = DrumError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    /// What comes goes, with what the drum has too much. What it lacks stays, as far as enough of it comes.
    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, DrumError> {
        self.check(layout, inputs, opening)?;
        let (came, held) = (&inputs[0], &opening[0]);
        let nothing_comes = came.inventory.rows().is_empty() && came.inventory.traces().is_empty();
        if *held == self.stock || nothing_comes {
            return self.sends(layout, inputs, opening, came.clone());
        }
        let mut leaves = Columns::default();
        leaves.add(&came.inventory, 1);
        leaves.add(&held.inventory, 1);
        leaves.add(&self.stock.inventory, -1);
        for n in leaves.0.values_mut() {
            *n = (*n).max(0);
        }
        let inventory = leaves.inventory(layout)?;
        let reference = self.spec.card.reference();
        let more = if inventory.rows().is_empty() && inventory.traces().is_empty() {
            came.flow_enthalpy_on(reference)?.checked_neg()
        } else {
            let stock_j = self.stock.stored_energy_on(reference)?;
            held.stored_energy_on(reference)?.checked_sub(stock_j)
        };
        let left = ProcessStream {
            inventory,
            enthalpy: came
                .enthalpy
                .add_heat(more.ok_or(EnthalpyError::Overflow)?)?,
        };
        self.sends(layout, inputs, opening, left)
    }

    fn evaluate_sending(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
        outlets: &[ProcessStream],
    ) -> Option<KernelOutput> {
        self.check(layout, inputs, opening).ok()?;
        let [left] = outlets else { return None };
        self.sends(layout, inputs, opening, left.clone()).ok()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Column {
    /// In nmol.
    Species(ComponentIx),
    /// An element of a cut, and its ash as the last.
    Part(ComponentIx, usize),
    Trace(TraceAccount),
}

const ASH: usize = 7;

/// The accounts of material one by one, so that they can be subtracted.
#[derive(Default)]
struct Columns(BTreeMap<Column, i128>);

impl Columns {
    fn add(&mut self, inventory: &StreamInventory, sign: i128) {
        let mut add = |column, n: i128| *self.0.entry(column).or_default() += sign * n;
        for (&ix, &row) in inventory.rows() {
            match row {
                MaterialAmount::Species { umol, carry_nmol } => {
                    let nmol = i128::from(umol) * 1_000 + i128::from(carry_nmol);
                    add(Column::Species(ix), nmol);
                }
                MaterialAmount::Attributed { bulk_umol, ash_ug } => {
                    for (k, n) in bulk_umol.into_iter().chain([ash_ug]).enumerate() {
                        add(Column::Part(ix, k), n.into());
                    }
                }
            }
        }
        for (&trace, &n) in inventory.traces() {
            add(Column::Trace(trace), n.into());
        }
    }

    /// None of them is below zero.
    fn inventory(&self, layout: &ComponentLayout) -> Result<StreamInventory, InventoryError> {
        let counts = |n: i128| i64::try_from(n).map_err(|_| InventoryError::Overflow);
        let mut rows = BTreeMap::<ComponentIx, MaterialAmount>::new();
        let mut traces = Vec::new();
        for (&column, &n) in &self.0 {
            match column {
                Column::Species(ix) => {
                    let umol = counts(n / 1_000)?;
                    let carry_nmol = (n % 1_000) as i16;
                    rows.insert(ix, MaterialAmount::Species { umol, carry_nmol });
                }
                Column::Part(ix, k) => {
                    let empty = MaterialAmount::Attributed {
                        bulk_umol: [0; ASH],
                        ash_ug: 0,
                    };
                    if let MaterialAmount::Attributed { bulk_umol, ash_ug } =
                        rows.entry(ix).or_insert(empty)
                    {
                        *bulk_umol.get_mut(k).unwrap_or(ash_ug) = counts(n)?;
                    }
                }
                Column::Trace(trace) => traces.push((trace, counts(n)?)),
            }
        }
        StreamInventory::new(layout, rows, traces)
    }
}
