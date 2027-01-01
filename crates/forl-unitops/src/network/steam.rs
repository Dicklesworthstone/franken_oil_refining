//! Pressure-qualified pure-water delivery on one supplied plant energy datum.
//!
//! Higher-pressure supplies let down isenthalpically into the declared header.
//! This is an exact material/energy routing model, not an IF97 evaluator or a
//! hydraulic pressure solve. A supplied specific-enthalpy envelope is required
//! before a consumer receives steam; missing quality data remains unresolved.

use super::limits::LimitUse;
use super::{
    ApportionmentReceipt, AtomicWeights, ComponentIx, ComponentLayout, Digest32, Encoder,
    EnergyCard, FlowEnthalpyPort, KernelOutput, KernelSpec, MaterialAmount, NetworkKernelError,
    PassportId, ProcessHoldup, ProcessStream, Rung, StreamInventory, TotalEnthalpy, UnitId,
    UnitKernel, bind_card, check_flow_inlets, check_inputs,
};
use forl_balance::IntegerApportioner;
use forl_basis::{ExactApportioner, LayoutError, RecipientWeight};
use forl_stream::SplitError;
use forl_thermo_bridge::EnthalpyError;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SteamSource {
    pub unit: UnitId,
    /// H2O nanomoles available at nameplate over the complete interval.
    pub maximum_water_nmol: u128,
    pub pressure_pa: u64,
    pub capacity_passport: PassportId,
    pub pressure_passport: PassportId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SteamConsumer {
    pub unit: UnitId,
    pub minimum_pressure_pa: u64,
    /// Inclusive bounds on the supplied plant datum, at this header pressure.
    /// The caller obtains these from its characterized water/steam states.
    /// None is unresolved quality and delivers no material. A band is not an
    /// independent phase/IF97 certificate; negative formation datums are valid.
    pub specific_enthalpy_j_per_kg: Option<[i64; 2]>,
    pub pressure_passport: PassportId,
    pub quality_passport: PassportId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SteamHeaderSpecification {
    pub water: ComponentIx,
    pub pressure_pa: u64,
    pub split_denominator: u64,
    pub availability_passport: PassportId,
    pub sources: Vec<SteamSource>,
    /// Priority order; every consumer has a stable outlet, including zero flow.
    pub consumers: Vec<SteamConsumer>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SteamDeliveryStatus {
    NoDemand,
    Met,
    SupplyLimited,
    PressureLimited,
    QualityUnspecified,
    QualityLimited,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SteamSourceReport {
    pub source: UnitId,
    pub water_nmol: u128,
    pub enthalpy_j: i64,
    pub pressure_pa: u64,
    pub admitted_to_header: bool,
    pub binding_passport: Option<PassportId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SteamDeliveryReport {
    pub consumer: UnitId,
    pub requested_water_nmol: u128,
    pub delivered_water_nmol: u128,
    pub unserved_water_nmol: u128,
    pub excess_water_nmol: u128,
    pub delivered_enthalpy_j: i64,
    pub pressure_pa: u64,
    pub selected_parts: u64,
    pub denominator: u64,
    pub status: SteamDeliveryStatus,
    pub binding_passport: Option<PassportId>,
}

#[derive(Debug)]
pub struct SteamHeaderRun {
    pub output: KernelOutput,
    pub sources: Vec<SteamSourceReport>,
    pub consumers: Vec<SteamDeliveryReport>,
    pub mixed_water_nmol: u128,
    pub mixed_enthalpy_j: i64,
}

#[derive(Debug, Eq, PartialEq)]
pub enum SteamHeaderError {
    InvalidSpecification,
    DuplicatePassport(PassportId),
    LayoutMismatch,
    WaterBinding(LayoutError),
    WrongWaterSpecies(ComponentIx),
    ImpureWater(ComponentIx),
    TraceInventory,
    RequestCount {
        expected: usize,
        actual: usize,
    },
    RequestCapacityExceeded {
        passport: PassportId,
        requested_nmol: u128,
        maximum_nmol: u128,
    },
    SourceCapacityExceeded {
        source: UnitId,
        passport: PassportId,
        actual_nmol: u128,
        maximum_nmol: u128,
    },
    Overflow,
    Network(NetworkKernelError),
}

impl SteamHeaderError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidSpecification | Self::DuplicatePassport(_) | Self::RequestCount { .. } => {
                Some(902)
            }
            Self::LayoutMismatch
            | Self::WrongWaterSpecies(_)
            | Self::ImpureWater(_)
            | Self::TraceInventory => Some(106),
            Self::WaterBinding(error) => error.refusal_code().or(Some(902)),
            Self::RequestCapacityExceeded { .. } | Self::SourceCapacityExceeded { .. } => Some(111),
            Self::Overflow => Some(102),
            Self::Network(error) => error.refusal_code(),
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::WaterBinding(error) => error.subcase(),
            Self::Network(error) => error.subcase(),
            _ => None,
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::WaterBinding(_) => "forl-basis",
            Self::Network(error) => error.raised_by(),
            _ => "forl-unitops",
        }
    }
}

impl std::fmt::Display for SteamHeaderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}
impl std::error::Error for SteamHeaderError {}

pub struct SteamHeaderKernel {
    spec: KernelSpec,
    layout: Digest32,
    header: SteamHeaderSpecification,
    requests_nmol: Vec<u128>,
    water_mass_fg_per_nmol: i128,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn water_amount(inventory: &StreamInventory, water: ComponentIx) -> Result<u128, SteamHeaderError> {
    if !inventory.traces().is_empty() {
        return Err(SteamHeaderError::TraceInventory);
    }
    let mut amount = 0;
    for (&component, row) in inventory.rows() {
        if component != water {
            return Err(SteamHeaderError::ImpureWater(component));
        }
        let MaterialAmount::Species { umol, carry_nmol } = *row else {
            return Err(SteamHeaderError::ImpureWater(component));
        };
        amount = u128::try_from(1000 * i128::from(umol) + i128::from(carry_nmol))
            .map_err(|_| SteamHeaderError::Overflow)?;
    }
    Ok(amount)
}

impl SteamHeaderKernel {
    /// Inlets follow sources; outlets are consumers, surplus/vent, unused sources.
    /// Requests and source ratings are interval amounts, never unintegrated rates.
    pub fn new(
        layout: &ComponentLayout,
        weights: &AtomicWeights,
        source: EnergyCard,
        header: SteamHeaderSpecification,
        requests_nmol: Vec<u128>,
    ) -> Result<Self, SteamHeaderError> {
        use SteamHeaderError::*;
        if header.pressure_pa == 0
            || header.split_denominator == 0
            || header.sources.is_empty()
            || header.consumers.is_empty()
            || header.sources.iter().any(|source| source.pressure_pa == 0)
            || header.consumers.iter().any(|consumer| {
                consumer.minimum_pressure_pa == 0
                    || consumer
                        .specific_enthalpy_j_per_kg
                        .is_some_and(|band| band[0] > band[1])
            })
        {
            return Err(InvalidSpecification);
        }
        if header
            .sources
            .iter()
            .map(|s| &s.unit)
            .collect::<BTreeSet<_>>()
            .len()
            != header.sources.len()
            || header
                .consumers
                .iter()
                .map(|c| &c.unit)
                .collect::<BTreeSet<_>>()
                .len()
                != header.consumers.len()
        {
            return Err(InvalidSpecification);
        }
        if requests_nmol.len() != header.consumers.len() {
            return Err(RequestCount {
                expected: header.consumers.len(),
                actual: requests_nmol.len(),
            });
        }
        let molecule = layout.bind_species(header.water).map_err(WaterBinding)?;
        if molecule.species.as_str() != "H2O"
            || molecule.atoms.as_ref() != &[(1u8, 2u16), (8u8, 1u16)][..]
        {
            return Err(WrongWaterSpecies(header.water));
        }
        let unit_water = StreamInventory::new(
            layout,
            [(
                header.water,
                MaterialAmount::Species {
                    umol: 0,
                    carry_nmol: 1,
                },
            )],
            [],
        )
        .map_err(|e| Network(NetworkKernelError::Inventory(e)))?;
        let elements = unit_water
            .elements(layout)
            .map_err(|e| Network(NetworkKernelError::Inventory(e)))?;
        let water_mass_fg_per_nmol = weights
            .mass_fg(&elements)
            .map_err(|e| Network(NetworkKernelError::Inventory(e)))?;
        let maximum_nmol = header.sources.iter().try_fold(0u128, |sum, s| {
            sum.checked_add(s.maximum_water_nmol).ok_or(Overflow)
        })?;
        let requested_nmol = requests_nmol
            .iter()
            .try_fold(0u128, |sum, n| sum.checked_add(*n).ok_or(Overflow))?;
        if requested_nmol > maximum_nmol {
            return Err(RequestCapacityExceeded {
                passport: header.availability_passport.clone(),
                requested_nmol,
                maximum_nmol,
            });
        }
        let mut passports = BTreeSet::from([header.availability_passport.clone()]);
        for passport in header
            .sources
            .iter()
            .flat_map(|s| [&s.capacity_passport, &s.pressure_passport])
            .chain(
                header
                    .consumers
                    .iter()
                    .flat_map(|c| [&c.pressure_passport, &c.quality_passport]),
            )
        {
            if !passports.insert(passport.clone()) {
                return Err(DuplicatePassport(passport.clone()));
            }
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        parameters.field(weights.digest().as_bytes());
        parameters.field(&header.water.0.to_le_bytes());
        parameters.field(&header.pressure_pa.to_le_bytes());
        parameters.field(&header.split_denominator.to_le_bytes());
        parameters.field(header.availability_passport.as_str().as_bytes());
        parameters.field(&(header.sources.len() as u64).to_le_bytes());
        for s in &header.sources {
            parameters.field(s.unit.as_str().as_bytes());
            parameters.field(&s.maximum_water_nmol.to_le_bytes());
            parameters.field(&s.pressure_pa.to_le_bytes());
            parameters.field(s.capacity_passport.as_str().as_bytes());
            parameters.field(s.pressure_passport.as_str().as_bytes());
        }
        parameters.field(&(header.consumers.len() as u64).to_le_bytes());
        for (consumer, requested) in header.consumers.iter().zip(&requests_nmol) {
            parameters.field(consumer.unit.as_str().as_bytes());
            parameters.field(&consumer.minimum_pressure_pa.to_le_bytes());
            match consumer.specific_enthalpy_j_per_kg {
                Some([min, max]) => {
                    parameters.field(&[1]);
                    parameters.field(&min.to_le_bytes());
                    parameters.field(&max.to_le_bytes());
                }
                None => parameters.field(&[0]),
            }
            parameters.field(consumer.pressure_passport.as_str().as_bytes());
            parameters.field(consumer.quality_passport.as_str().as_bytes());
            parameters.field(&requested.to_le_bytes());
        }
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.steam-header.provisional.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L1,
            inlet_count: header.sources.len(),
            outlet_count: header
                .consumers
                .len()
                .checked_add(1)
                .and_then(|n| n.checked_add(header.sources.len()))
                .ok_or(Overflow)?,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            header,
            requests_nmol,
            water_mass_fg_per_nmol,
        })
    }

    pub fn specification(&self) -> &SteamHeaderSpecification {
        &self.header
    }

    fn quality_passes(
        &self,
        amount: u128,
        joules: i64,
        band: [i64; 2],
    ) -> Result<bool, SteamHeaderError> {
        use SteamHeaderError::Overflow;
        if amount == 0 {
            return Ok(false);
        }
        let mass = i128::try_from(amount)
            .map_err(|_| Overflow)?
            .checked_mul(self.water_mass_fg_per_nmol)
            .ok_or(Overflow)?;
        let energy = i128::from(joules)
            .checked_mul(1_000_000_000_000_000_000)
            .ok_or(Overflow)?;
        let minimum = mass.checked_mul(i128::from(band[0])).ok_or(Overflow)?;
        let maximum = mass.checked_mul(i128::from(band[1])).ok_or(Overflow)?;
        Ok(minimum <= energy && energy <= maximum)
    }

    fn project(
        &self,
        supply: &StreamInventory,
        parts: u64,
    ) -> Result<(StreamInventory, StreamInventory, Vec<ApportionmentReceipt>), SteamHeaderError>
    {
        let denominator = self.header.split_denominator;
        let divisor = gcd(parts, denominator);
        let split = supply
            .split(
                &IntegerApportioner,
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: parts / divisor,
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: (denominator - parts) / divisor,
                    },
                ],
            )
            .map_err(|e| SteamHeaderError::Network(NetworkKernelError::Split(e)))?;
        let [(_, taken), (_, remaining)]: [_; 2] = split.children.try_into().map_err(|_| {
            SteamHeaderError::Network(NetworkKernelError::Split(SplitError::InvalidAllocation))
        })?;
        Ok((taken, remaining, split.receipts))
    }

    fn draw_parts(
        &self,
        supply: &StreamInventory,
        available: u128,
        requested: u128,
    ) -> Result<u64, SteamHeaderError> {
        if requested >= available {
            return Ok(self.header.split_denominator);
        }
        let (mut low, mut high) = (0, self.header.split_denominator);
        while low < high {
            let middle = low + (high - low) / 2;
            let (taken, _, _) = self.project(supply, middle)?;
            if water_amount(&taken, self.header.water)? >= requested {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        Ok(low)
    }

    fn partition_energy(
        &self,
        enthalpy: TotalEnthalpy,
        index: usize,
        parts: u64,
        taken: u128,
        available: u128,
    ) -> Result<([TotalEnthalpy; 2], ApportionmentReceipt), SteamHeaderError> {
        use SteamHeaderError::Network;
        let mut shares = if taken == 0 {
            [0, 1]
        } else if taken == available {
            [1, 0]
        } else {
            [parts, self.header.split_denominator - parts]
        };
        let divisor = gcd(shares[0], shares[1]);
        for share in &mut shares {
            *share /= divisor;
        }
        let reference = self.spec.card.reference();
        let joules = enthalpy
            .flow_enthalpy_on(reference)
            .map_err(|e| Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e))))?;
        let mut column = Encoder::new();
        column.field(&self.spec.card.unit_card().encode());
        column.field(&(index as u64).to_le_bytes());
        column.field(&parts.to_le_bytes());
        column.field(&taken.to_le_bytes());
        column.field(&available.to_le_bytes());
        let allocation = IntegerApportioner
            .apportion(
                Digest32::of(
                    "forl.steam-header.enthalpy.provisional.v1",
                    &column.into_bytes(),
                ),
                i128::from(joules),
                &[
                    RecipientWeight {
                        component: ComponentIx(0),
                        weight: shares[0],
                    },
                    RecipientWeight {
                        component: ComponentIx(1),
                        weight: shares[1],
                    },
                ],
            )
            .map_err(|e| Network(NetworkKernelError::Apportionment(e)))?;
        let amounts = [
            i64::try_from(allocation.amounts[0]).map_err(|_| SteamHeaderError::Overflow)?,
            i64::try_from(allocation.amounts[1]).map_err(|_| SteamHeaderError::Overflow)?,
        ];
        let values = enthalpy
            .partition(&amounts)
            .map_err(|e| Network(NetworkKernelError::EnthalpyPartition(e)))?;
        Ok(([values[0], values[1]], allocation.receipt))
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening_holdup: &[ProcessHoldup],
    ) -> Result<SteamHeaderRun, SteamHeaderError> {
        use SteamDeliveryStatus::*;
        use SteamHeaderError::Network;
        if layout.digest() != self.layout {
            return Err(SteamHeaderError::LayoutMismatch);
        }
        check_inputs(&self.spec, layout, inputs, opening_holdup).map_err(Network)?;
        let reference = self.spec.card.reference();
        check_flow_inlets(layout, inputs, reference).map_err(Network)?;
        let empty_inventory = StreamInventory::new(layout, [], [])
            .map_err(|e| Network(NetworkKernelError::Inventory(e)))?;
        let zero = TotalEnthalpy::sum(reference, &[])
            .map_err(|e| Network(NetworkKernelError::Enthalpy(e)))?;
        let empty = ProcessStream {
            inventory: empty_inventory.clone(),
            enthalpy: zero,
        };
        let mut sources = Vec::with_capacity(inputs.len());
        let mut unused = Vec::with_capacity(inputs.len());
        let mut admitted_material = Vec::new();
        let mut admitted_energy = Vec::new();
        let mut limits = Vec::with_capacity(inputs.len());
        for (input, source) in inputs.iter().zip(&self.header.sources) {
            let amount = water_amount(&input.inventory, self.header.water)?;
            if amount > source.maximum_water_nmol {
                return Err(SteamHeaderError::SourceCapacityExceeded {
                    source: source.unit.clone(),
                    passport: source.capacity_passport.clone(),
                    actual_nmol: amount,
                    maximum_nmol: source.maximum_water_nmol,
                });
            }
            let most = source.maximum_water_nmol as f64;
            let used = LimitUse::at_most(
                "source-capacity",
                "steam of a source (nmol)",
                amount as f64,
                most,
            );
            limits.push(used.with_passport(source.capacity_passport.clone()));
            let joules = input
                .flow_enthalpy_on(reference)
                .map_err(|e| Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e))))?;
            let admitted = source.pressure_pa >= self.header.pressure_pa;
            if admitted {
                admitted_material.push(input.inventory.clone());
                admitted_energy.push(input.enthalpy);
                unused.push(empty.clone());
            } else {
                unused.push(input.clone());
            }
            sources.push(SteamSourceReport {
                source: source.unit.clone(),
                water_nmol: amount,
                enthalpy_j: joules,
                pressure_pa: source.pressure_pa,
                admitted_to_header: admitted,
                binding_passport: (!admitted && amount != 0)
                    .then(|| source.pressure_passport.clone()),
            });
        }
        let mut remaining = if admitted_material.is_empty() {
            empty_inventory
        } else {
            StreamInventory::mix(layout, &admitted_material)
                .map_err(|e| Network(NetworkKernelError::Inventory(e)))?
        };
        let mut remaining_energy = TotalEnthalpy::sum(reference, &admitted_energy)
            .map_err(|e| Network(NetworkKernelError::Enthalpy(e)))?;
        let mixed_water_nmol = water_amount(&remaining, self.header.water)?;
        let mixed_enthalpy_j = remaining_energy
            .flow_enthalpy_on(reference)
            .map_err(|e| Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e))))?;
        let mut output = KernelOutput::transfer(Vec::with_capacity(self.spec.outlet_count));
        output.limits = limits;
        let mut consumers = Vec::with_capacity(self.header.consumers.len());
        for (index, (consumer, &requested)) in self
            .header
            .consumers
            .iter()
            .zip(&self.requests_nmol)
            .enumerate()
        {
            let available = water_amount(&remaining, self.header.water)?;
            let available_j = remaining_energy
                .flow_enthalpy_on(reference)
                .map_err(|e| Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e))))?;
            let mut status = if requested == 0 {
                NoDemand
            } else if self.header.pressure_pa < consumer.minimum_pressure_pa {
                PressureLimited
            } else if available == 0 {
                SupplyLimited
            } else if let Some(band) = consumer.specific_enthalpy_j_per_kg {
                if self.quality_passes(available, available_j, band)? {
                    Met
                } else {
                    QualityLimited
                }
            } else {
                QualityUnspecified
            };
            let mut delivered = empty.clone();
            let mut parts = 0;
            if status == Met {
                let band = consumer
                    .specific_enthalpy_j_per_kg
                    .ok_or(SteamHeaderError::InvalidSpecification)?;
                let fraction = self.draw_parts(&remaining, available, requested)?;
                let (candidate, rest, receipts) = self.project(&remaining, fraction)?;
                let amount = water_amount(&candidate, self.header.water)?;
                let ([candidate_energy, rest_energy], energy_receipt) =
                    self.partition_energy(remaining_energy, index, fraction, amount, available)?;
                let candidate_j = candidate_energy.flow_enthalpy_on(reference).map_err(|e| {
                    Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e)))
                })?;
                // Integer grains can alter the delivered specific enthalpy.
                // Reject this draw without consuming stock; do not search for
                // an undisclosed larger draw or silently relax the quality band.
                if !self.quality_passes(amount, candidate_j, band)? {
                    status = QualityLimited;
                } else {
                    delivered = ProcessStream {
                        inventory: candidate,
                        enthalpy: candidate_energy,
                    };
                    remaining = rest;
                    remaining_energy = rest_energy;
                    parts = fraction;
                    output.apportionment_receipts.extend(receipts);
                    output.apportionment_receipts.push(energy_receipt);
                    if amount < requested {
                        status = SupplyLimited;
                    }
                }
            }
            let amount = water_amount(&delivered.inventory, self.header.water)?;
            let joules = delivered
                .flow_enthalpy_on(reference)
                .map_err(|e| Network(NetworkKernelError::Enthalpy(EnthalpyError::Reference(e))))?;
            consumers.push(SteamDeliveryReport {
                consumer: consumer.unit.clone(),
                requested_water_nmol: requested,
                delivered_water_nmol: amount,
                unserved_water_nmol: requested.saturating_sub(amount),
                excess_water_nmol: amount.saturating_sub(requested),
                delivered_enthalpy_j: joules,
                pressure_pa: self.header.pressure_pa,
                selected_parts: parts,
                denominator: self.header.split_denominator,
                status,
                binding_passport: match status {
                    SupplyLimited => Some(self.header.availability_passport.clone()),
                    PressureLimited => Some(consumer.pressure_passport.clone()),
                    QualityLimited | QualityUnspecified => Some(consumer.quality_passport.clone()),
                    NoDemand | Met => None,
                },
            });
            output.outlets.push(delivered);
        }
        output.outlets.push(ProcessStream {
            inventory: remaining,
            enthalpy: remaining_energy,
        });
        output.outlets.extend(unused);
        Ok(SteamHeaderRun {
            output,
            sources,
            consumers,
            mixed_water_nmol,
            mixed_enthalpy_j,
        })
    }
}

impl UnitKernel for SteamHeaderKernel {
    type Error = SteamHeaderError;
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
