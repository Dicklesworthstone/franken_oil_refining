//! Common-pressure hydrogen dispatch with exact material and enthalpy outlets.
//!
//! Source pressures and consumer requests are digest-bound operating data.
//! Pressure screening creates no compression work. Admitted supplies mix
//! adiabatically; actual draws partition their existing signed enthalpy.

use super::limits::{LimitUse, Origin};
use super::{
    ApportionmentReceipt, ComponentIx, ComponentLayout, Digest32, Encoder, EnergyCard,
    FlowEnthalpyPort, KernelOutput, KernelSpec, NetworkKernelError, ProcessHoldup, ProcessStream,
    Rung, TotalEnthalpy, UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use crate::hydrogen_header::{
    HydrogenDeliveryReport, HydrogenHeaderCard, HydrogenHeaderError, HydrogenHeaderProducts,
};
use forl_balance::IntegerApportioner;
use forl_basis::{ExactApportioner, RecipientWeight};
use forl_thermo_bridge::EnthalpyError;

#[derive(Debug, PartialEq, Eq)]
pub enum HydrogenHeaderKernelError {
    Header(HydrogenHeaderError),
    Network(NetworkKernelError),
}

impl HydrogenHeaderKernelError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Header(error) => error.refusal_code(),
            Self::Network(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Header(error) => error.subcase(),
            Self::Network(error) => error.subcase(),
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Header(error) => error.raised_by(),
            Self::Network(error) => error.raised_by(),
        }
    }
}

impl std::fmt::Display for HydrogenHeaderKernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for HydrogenHeaderKernelError {}

#[derive(Debug)]
pub struct HydrogenHeaderRun {
    pub output: KernelOutput,
    pub products: HydrogenHeaderProducts,
}

pub struct HydrogenHeaderKernel {
    spec: KernelSpec,
    header: HydrogenHeaderCard,
    requests_nmol: Vec<u128>,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn partition(
    enthalpy: TotalEnthalpy,
    card: &EnergyCard,
    run_identity: &[u8],
    index: usize,
    report: &HydrogenDeliveryReport,
) -> Result<([TotalEnthalpy; 2], ApportionmentReceipt), NetworkKernelError> {
    // A nonzero grid fraction can exhaust a coarse material account. Its
    // physically empty complement must receive zero extensive energy.
    let mut parts = if report.delivered.total_nmol == 0 {
        [0, 1]
    } else if report.delivered.total_nmol == report.available_before.total_nmol {
        [1, 0]
    } else {
        [
            report.selected_parts,
            report.denominator - report.selected_parts,
        ]
    };
    let divisor = gcd(parts[0], parts[1]);
    for part in &mut parts {
        *part /= divisor;
    }
    let recipients = [
        RecipientWeight {
            component: ComponentIx(0),
            weight: parts[0],
        },
        RecipientWeight {
            component: ComponentIx(1),
            weight: parts[1],
        },
    ];
    let mut column = Encoder::new();
    column.field(&card.unit_card().encode());
    column.field(run_identity);
    column.field(&(index as u64).to_le_bytes());
    column.field(&report.selected_parts.to_le_bytes());
    column.field(&report.denominator.to_le_bytes());
    column.field(&report.delivered.total_nmol.to_le_bytes());
    column.field(&report.available_before.total_nmol.to_le_bytes());
    let total = enthalpy
        .flow_enthalpy_on(card.reference())
        .map_err(|error| NetworkKernelError::Enthalpy(EnthalpyError::Reference(error)))?;
    let allocation = IntegerApportioner
        .apportion(
            Digest32::of(
                "forl.network.hydrogen-enthalpy.provisional.v1",
                &column.into_bytes(),
            ),
            i128::from(total),
            &recipients,
        )
        .map_err(NetworkKernelError::Apportionment)?;
    let shares = [
        i64::try_from(allocation.amounts[0])
            .map_err(|_| NetworkKernelError::Enthalpy(EnthalpyError::Overflow))?,
        i64::try_from(allocation.amounts[1])
            .map_err(|_| NetworkKernelError::Enthalpy(EnthalpyError::Overflow))?,
    ];
    let values = enthalpy
        .partition(&shares)
        .map_err(NetworkKernelError::EnthalpyPartition)?;
    Ok(([values[0], values[1]], allocation.receipt))
}

impl HydrogenHeaderKernel {
    /// Inlets follow sources. Outlets: consumers, header surplus, unused sources.
    /// Every port remains present at zero flow.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        header: HydrogenHeaderCard,
        requests_nmol: Vec<u128>,
    ) -> Result<Self, HydrogenHeaderKernelError> {
        use HydrogenHeaderKernelError::*;
        if layout.digest() != header.layout_digest() {
            return Err(Header(HydrogenHeaderError::LayoutMismatch));
        }
        header.validate_requests(&requests_nmol).map_err(Header)?;
        let mut parameters = Encoder::new();
        parameters.field(header.configuration_digest().as_bytes());
        parameters.field(&(requests_nmol.len() as u64).to_le_bytes());
        for request in &requests_nmol {
            parameters.field(&request.to_le_bytes());
        }
        let inlet_count = header.specification().sources.len();
        let outlet_count = requests_nmol
            .len()
            .checked_add(1)
            .and_then(|count| count.checked_add(inlet_count))
            .ok_or(Header(HydrogenHeaderError::Overflow))?;
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.hydrogen-header.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L1,
            inlet_count,
            outlet_count,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            header,
            requests_nmol,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<HydrogenHeaderRun, HydrogenHeaderKernelError> {
        use HydrogenHeaderKernelError::*;
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let inventories: Vec<_> = inputs.iter().map(|input| input.inventory.clone()).collect();
        let products = self
            .header
            .run(layout, &inventories, &self.requests_nmol)
            .map_err(Header)?;
        let mut admitted_energy = Vec::new();
        let mut run_identity = Encoder::new();
        let zero = TotalEnthalpy::sum(reference, &[])
            .map_err(|error| Network(NetworkKernelError::Enthalpy(error)))?;
        let mut unused_energy = Vec::with_capacity(inputs.len());
        for (input, source) in inputs.iter().zip(&products.sources) {
            run_identity.field(input.inventory.digest().as_bytes());
            if source.admitted_to_header {
                admitted_energy.push(input.enthalpy);
                unused_energy.push(zero);
            } else {
                unused_energy.push(input.enthalpy);
            }
        }
        let mut remaining_energy = TotalEnthalpy::sum(reference, &admitted_energy)
            .map_err(|error| Network(NetworkKernelError::Enthalpy(error)))?;
        let run_identity = run_identity.into_bytes();
        let mut output = KernelOutput::transfer(Vec::with_capacity(self.spec.outlet_count));
        output.apportionment_receipts = products.receipts.clone();
        for (index, (inventory, report)) in products
            .deliveries
            .iter()
            .zip(&products.consumers)
            .enumerate()
        {
            let ([delivered, remaining], receipt) = partition(
                remaining_energy,
                &self.spec.card,
                &run_identity,
                index,
                report,
            )
            .map_err(Network)?;
            remaining_energy = remaining;
            output.apportionment_receipts.push(receipt);
            output.outlets.push(ProcessStream {
                inventory: inventory.clone(),
                enthalpy: delivered,
            });
        }
        output.outlets.push(ProcessStream {
            inventory: products.surplus.clone(),
            enthalpy: remaining_energy,
        });
        for (inventory, enthalpy) in products.unused_sources.iter().zip(unused_energy) {
            output.outlets.push(ProcessStream {
                inventory: inventory.clone(),
                enthalpy,
            });
        }
        let sources = self.header.specification().sources.iter();
        output.limits = sources
            .zip(&products.sources)
            .map(|(source, came)| {
                LimitUse::new(
                    Origin::Physical,
                    "source-capacity",
                    "hydrogen of a source (nmol)",
                    came.composition.hydrogen_nmol as f64,
                    [0.0, source.maximum_hydrogen_nmol as f64],
                )
                .with_passport(source.capacity_passport.clone())
            })
            .collect();
        Ok(HydrogenHeaderRun { output, products })
    }
}

impl UnitKernel for HydrogenHeaderKernel {
    type Error = HydrogenHeaderKernelError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening_holdup)
            .map(|run| run.output)
    }
}
