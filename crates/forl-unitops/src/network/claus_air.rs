//! Feed-forward Claus furnace air allocation from real SWS overhead (§18.7).
//!
//! Inlets are [wet H2S/NH3 gas, finite O2/N2 air]. Outlets are [mixed furnace
//! feed, surplus air for another service]. This transfer kernel assumes an
//! ammonia-first hot furnace and a whole-µmol oxygen supply. Only the downstream
//! oxidation card executes reactions. This is neither a flame-temperature
//! calculation nor closed-loop tail-gas analyzer feedback.

use super::{
    ComponentIx, ComponentLayout, Digest32, Encoder, EnergyCard, ExactSplitter, KernelOutput,
    KernelSpec, MaterialAmount, Mixer, NetworkKernelError, ProcessHoldup, ProcessStream, Rung,
    UnitKernel, bind_card, check_flow_inlets, check_inputs,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AirTrimSpecies {
    pub hydrogen_sulfide: ComponentIx,
    pub ammonia: ComponentIx,
    pub water: ComponentIx,
    pub oxygen: ComponentIx,
    pub nitrogen: ComponentIx,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AirTrimError {
    InvalidTrim,
    WrongSpecies(ComponentIx),
    UnexpectedComponent {
        inlet: usize,
        component: ComponentIx,
    },
    TraceInventory(usize),
    FractionalOxygen,
    LayoutMismatch,
    Overflow,
    Network(NetworkKernelError),
}

impl AirTrimError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::InvalidTrim | Self::WrongSpecies(_) | Self::LayoutMismatch => Some(902),
            Self::UnexpectedComponent { .. } | Self::TraceInventory(_) | Self::FractionalOxygen => {
                Some(106)
            }
            Self::Overflow => Some(102),
            Self::Network(error) => error.refusal_code(),
        }
    }

    pub fn raised_by(&self) -> &'static str {
        match self {
            Self::Network(error) => error.raised_by(),
            _ => "forl-unitops",
        }
    }

    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::Network(error) => error.subcase(),
            _ => None,
        }
    }
}

impl std::fmt::Display for AirTrimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for AirTrimError {}

#[derive(Debug)]
pub struct AirTrimRun {
    pub output: KernelOutput,
    /// Oxygen demand for ammonia and sulfur before the finite-air ceiling.
    pub ammonia_oxygen_umol: i128,
    pub sulfur_oxygen_umol: i128,
    pub supplied_oxygen_umol: i128,
    pub furnace_oxygen_umol: i128,
}

#[derive(Debug)]
pub struct AirTrimKernel {
    spec: KernelSpec,
    layout: Digest32,
    species: AirTrimSpecies,
    sulfur_trim_percent: u16,
}

impl AirTrimKernel {
    /// A trim of 100 targets oxidation of one third of incoming H2S. At 0 only
    /// NH3 oxidation is requested. At 300 all whole H2S packets are targeted.
    pub fn new(
        layout: &ComponentLayout,
        source: EnergyCard,
        species: AirTrimSpecies,
        sulfur_trim_percent: u16,
    ) -> Result<Self, AirTrimError> {
        use AirTrimError::*;
        if sulfur_trim_percent > 300 {
            return Err(InvalidTrim);
        }
        let mut parameters = Encoder::new();
        parameters.field(layout.digest().as_bytes());
        for (ix, name, formula) in [
            (species.hydrogen_sulfide, "H2S", &[(1u8, 2u16), (16, 1)][..]),
            (species.ammonia, "NH3", &[(1, 3), (7, 1)][..]),
            (species.water, "H2O", &[(1, 2), (8, 1)][..]),
            (species.oxygen, "O2", &[(8, 2)][..]),
            (species.nitrogen, "N2", &[(7, 2)][..]),
        ] {
            let bound = layout.bind_species(ix).map_err(|_| WrongSpecies(ix))?;
            if bound.species.as_str() != name || bound.atoms.as_ref() != formula {
                return Err(WrongSpecies(ix));
            }
            parameters.field(&ix.0.to_le_bytes());
        }
        parameters.field(&sulfur_trim_percent.to_le_bytes());
        let spec = KernelSpec {
            card: bind_card(
                &source,
                "forl.network.claus-air.v1",
                &parameters.into_bytes(),
            )
            .map_err(Network)?,
            rung: Rung::L0,
            inlet_count: 2,
            outlet_count: 2,
            holdup_count: 0,
            sink_count: 0,
        };
        spec.validate().map_err(Network)?;
        Ok(Self {
            spec,
            layout: layout.digest(),
            species,
            sulfur_trim_percent,
        })
    }

    pub fn evaluate_with_report(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<AirTrimRun, AirTrimError> {
        use AirTrimError::*;
        if self.layout != layout.digest() {
            return Err(LayoutMismatch);
        }
        check_inputs(&self.spec, layout, inputs, opening).map_err(Network)?;
        check_flow_inlets(layout, inputs, self.spec.card.reference()).map_err(Network)?;
        let s = self.species;
        for (inlet, input) in inputs.iter().enumerate() {
            if !input.inventory.traces().is_empty() {
                return Err(TraceInventory(inlet));
            }
            for &component in input.inventory.rows().keys() {
                let admitted = if inlet == 0 {
                    [s.hydrogen_sulfide, s.ammonia, s.water].contains(&component)
                } else {
                    [s.oxygen, s.nitrogen].contains(&component)
                };
                if !admitted {
                    return Err(UnexpectedComponent { inlet, component });
                }
            }
        }
        let nmol = |inlet: usize, ix: ComponentIx| match inputs[inlet].inventory.rows().get(&ix) {
            None => Ok(0),
            Some(MaterialAmount::Species { umol, carry_nmol }) => {
                Ok(1000 * i128::from(*umol) + i128::from(*carry_nmol))
            }
            _ => Err(WrongSpecies(ix)),
        };
        // Per whole extent, four NH3 or two H2S require three O2. At nominal
        // trim each six H2S in the feed therefore use one oxidation extent.
        // Signed carries count before division. An i64 amount times 1000
        // and the maximum trim of 300 fit comfortably in i128.
        let ammonia_oxygen_umol = 3 * (nmol(0, s.ammonia)? / 4000);
        let sulfur_oxygen_umol =
            3 * (nmol(0, s.hydrogen_sulfide)? * i128::from(self.sulfur_trim_percent) / 600_000);
        let oxygen = nmol(1, s.oxygen)?;
        if oxygen % 1000 != 0 {
            return Err(FractionalOxygen);
        }
        let supplied_oxygen_umol = oxygen / 1000;
        let furnace_oxygen_umol =
            supplied_oxygen_umol.min(ammonia_oxygen_umol + sulfur_oxygen_umol);
        // O2 splits at its exact whole-micromole grain. N2 and total enthalpy
        // follow the same weights, including for a limited or zero-air charge.
        let shares = if supplied_oxygen_umol == 0 {
            vec![0, 1]
        } else {
            vec![
                u64::try_from(furnace_oxygen_umol).map_err(|_| Overflow)?,
                u64::try_from(supplied_oxygen_umol - furnace_oxygen_umol).map_err(|_| Overflow)?,
            ]
        };
        let mut split = ExactSplitter::new(self.spec.card.clone(), shares)
            .map_err(Network)?
            .evaluate(layout, &inputs[1..], &[])
            .map_err(Network)?;
        let furnace_air = split.outlets.remove(0);
        let mut output = Mixer::new(self.spec.card.clone(), 2)
            .map_err(Network)?
            .evaluate(layout, &[inputs[0].clone(), furnace_air], &[])
            .map_err(Network)?;
        output.outlets.extend(split.outlets);
        output
            .apportionment_receipts
            .extend(split.apportionment_receipts);
        Ok(AirTrimRun {
            output,
            ammonia_oxygen_umol,
            sulfur_oxygen_umol,
            supplied_oxygen_umol,
            furnace_oxygen_umol,
        })
    }
}

impl UnitKernel for AirTrimKernel {
    type Error = AirTrimError;

    fn spec(&self) -> &KernelSpec {
        &self.spec
    }

    fn evaluate(
        &self,
        layout: &ComponentLayout,
        inputs: &[ProcessStream],
        opening: &[ProcessHoldup],
    ) -> Result<KernelOutput, Self::Error> {
        self.evaluate_with_report(layout, inputs, opening)
            .map(|run| run.output)
    }
}
