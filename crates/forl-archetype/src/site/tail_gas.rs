//! The unit behind the refinery's sulfur plant that takes the sulfur out of its tail gas (RC-68).
//!
//! ```text
//!                                                                      ┌─► clean gas ─► burner ─► chimney
//! tail gas ─► steam heater ─► bed ─► quench ─► hydrogen sulfide ─► absorber
//!                                       │                           ▲  │
//!                                  sour water                  lean ┘  └─► regenerator ─► back to the sulfur plant's furnace
//! ```
//!
//! - **The bed** turns every kind of sulfur back into hydrogen sulfide, with the hydrogen that the furnace left in the gas. What comes out follows from the
//!   free energies of the molecules (`forl_thermo_bridge::sulfur`), as in the sulfur plant's own beds. A tail gas with too little hydrogen is refused.
//! - **The quench** cools the gas with water until what steam it still holds is that over water of the same temperature.
//! - **The wash** is a small circuit of FORL's amine, closed on itself (`forl_unitops::amine::contactor::AmineCircuit`). Its solution, its regenerator with
//!   steam and temperatures, and how fast carbon dioxide goes in are the Signalta plant's, like those of the refinery's other two circuits. Its size is FORL's.
//! - **What the solvent takes out** goes back to the furnace.
//!
//! Not in here: hydrogen sulfide that the quench water takes along (about a mole in an hour), ammonia, the time that the bed's reactions take, a boiler
//! between bed and quench, and the circuit's pumps.
//!
//! numbers: invented (the pressures, how warm the gas comes to the bed, how much solvent goes round and over how many stages)

use super::refinery::joints::{COOLED_K, LEAN_K};
use super::refinery::plant::plant;
use super::refinery::{absorber_operation, amine_system, regenerator_operation};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::water::Saturation;
use forl_thermo_bridge::sulfur::{
    self as gases, Moles, S2, SULFUR, adiabatic, atoms, condensed, free_sulfur, heat,
};
use forl_unitops::amine::contactor::{Absorption, AmineCircuit, ContactStage, Contactor, SourGas};
use forl_unitops::amine::equilibrium::{SOLUTION_KG_M3, Solvent};
use forl_unitops::amine::stripper::Regeneration;

/// How warm the gas comes to the bed, K. The high main's steam condenses 15 K above that.
/// numbers: invented
pub const BED_K: f64 = 507.15;
/// In the bed, the quench and the absorber, Pa.
/// numbers: invented
pub const PASCAL: [f64; 3] = [1.06e5, 1.04e5, 1.03e5];
/// Solution that goes round, without what it carries, kg/s.
/// numbers: invented
pub const SOLVENT_KG_S: f64 = 2.5;
/// Equilibrium stages of the absorber, and the trays in each of them.
/// numbers: invented
pub const STAGES: usize = 4;
const TRAYS: f64 = 3.0;

/// So much warmer than its feed the bed is at most, K.
/// numbers: solver
const HOTTER_K: f64 = 300.0;
/// The share of the sulfur that a bed with enough hydrogen may leave as something else.
/// numbers: solver
const UNREDUCED: f64 = 1e-6;
const HOUR_S: f64 = 3600.0;

/// What the catalyst turns into each other.
const BED: [usize; 15] = [
    gases::H2S,
    gases::SO2,
    gases::H2O,
    gases::H2,
    gases::CO,
    gases::CO2,
    gases::COS,
    gases::CS2,
    S2,
    S2 + 1,
    S2 + 2,
    S2 + 3,
    S2 + 4,
    S2 + 5,
    S2 + 6,
];

/// What one hour does: moles, K and J.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cleaned {
    /// How warm the gas leaves the bed.
    pub bed_k: f64,
    /// Behind the bed.
    pub reduced: Moles,
    /// What the quench makes liquid. It leaves with [`COOLED_K`].
    pub water: f64,
    pub absorbed: Absorption,
    pub regenerated: Regeneration,
    /// What steam gives before the bed, and under the regenerator.
    pub warmed_j: f64,
    pub reboiled_j: f64,
    /// What quench, regenerator and the solvent's cooler leave for the cooling water.
    pub cooled_j: f64,
    /// To the furnace of the sulfur plant, with its heat.
    pub back: Moles,
    pub back_j: f64,
    /// To the burner, as warm as `absorbed` says.
    pub clean: Moles,
}

impl Cleaned {
    /// The share of hydrogen sulfide in the gas that comes to the absorber.
    pub fn sour(&self) -> f64 {
        let all: f64 = self.clean.iter().chain(&self.back).sum();
        self.reduced[gases::H2S] / all
    }
}

/// The small circuit, and the heat that its regenerator gets for each kilogram of solution, J.
pub fn circuit() -> (AmineCircuit, f64) {
    let signalta = |quantity: &str| plant("amine-circuit/signalta-a", quantity);
    let system = amine_system();
    let regenerator = regenerator_operation();
    let held_s = TRAYS * signalta("residence_trays_1_6");
    let stage = |i: usize| ContactStage {
        lean_share: if i == 0 { 1.0 } else { 0.0 },
        liquid_m3: SOLVENT_KG_S / SOLUTION_KG_M3 * held_s,
    };
    let circuit = AmineCircuit {
        contactor: Contactor {
            stages: (0..STAGES).map(stage).collect(),
            co2_rate_m3_mol_s: absorber_operation().contactor.co2_rate_m3_mol_s,
        },
        stripper: regenerator.stripper,
        solvent: Solvent {
            amine: system.kind,
            mass_fraction: signalta("amine") / 100.0,
            bound_acid: system.bound_acid,
        },
        solvent_kg_s: SOLVENT_KG_S,
        lean_k: LEAN_K,
        stripper_feed_k: regenerator.feed_k,
    };
    (circuit, regenerator.heat_j_kg)
}

fn refused(why: &str) -> ModelError {
    GasError::Refused(why.to_owned()).into()
}

/// Cleans an hour's tail gas of `tail_k`. `water_j`: the heat of a mole of water that leaves the quench, J, from the same elements as the gases'.
pub fn clean(
    tail: &Moles,
    tail_k: f64,
    water_j: f64,
    circuit: &AmineCircuit,
    heat_j_kg: f64,
) -> Result<Cleaned, ModelError> {
    let [in_bed, in_quench, in_absorber] = PASCAL;
    let (warm, drops) = condensed(tail, BED_K, in_bed)?;
    if drops > 0.0 {
        return Err(refused("sulfur would wet the tail gas unit's bed"));
    }
    let brings_j = heat(tail, tail_k)?;
    let comes_j = heat(&warm, BED_K)?;
    let inside = [BED_K, BED_K + HOTTER_K];
    let (bed_k, reduced) = adiabatic(&BED, &warm, comes_j, in_bed, inside)?;
    let left = reduced[gases::SO2] + free_sulfur(&reduced);
    if left > UNREDUCED * atoms(&reduced)[SULFUR] {
        return Err(refused(
            "the tail gas has too little hydrogen for its sulfur",
        ));
    }

    let over_water = Saturation::at_temperature(COOLED_K)?.pressure_pa;
    let dry: f64 = reduced.iter().sum::<f64>() - reduced[gases::H2O];
    let steam = dry * over_water / (in_quench - over_water);
    let water = reduced[gases::H2O] - steam;
    if water < 0.0 {
        return Err(refused("the tail gas is too dry for a quench"));
    }
    let mut cold = reduced;
    cold[gases::H2O] = steam;
    let all = dry + steam;
    let warmer_k = COOLED_K + 10.0;
    let gas = SourGas {
        mol_s: all / HOUR_S,
        h2s: cold[gases::H2S] / all,
        co2: cold[gases::CO2] / all,
        temperature_k: COOLED_K,
        pressure_pa: in_absorber,
        heat_capacity_j_mol_k: (heat(&cold, warmer_k)? - heat(&cold, COOLED_K)?)
            / (warmer_k - COOLED_K)
            / all,
    };
    let (absorbed, regenerated) = circuit.run(&gas, heat_j_kg)?;

    let passes = all - cold[gases::H2S] - cold[gases::CO2];
    let stays = passes / (1.0 - absorbed.h2s - absorbed.co2);
    let mut clean = cold;
    clean[gases::H2S] = stays * absorbed.h2s;
    clean[gases::CO2] = stays * absorbed.co2;
    let back: Moles = std::array::from_fn(|i| cold[i] - clean[i]);
    let back_j = heat(&back, circuit.stripper.condenser_k)?;
    let warmed_j = comes_j - brings_j;
    let reboiled_j = heat_j_kg * circuit.solvent_kg_s * HOUR_S;
    let leaves_j = heat(&clean, absorbed.gas_out_k)? + back_j + water * water_j;
    Ok(Cleaned {
        bed_k,
        reduced,
        water,
        absorbed,
        regenerated,
        warmed_j,
        reboiled_j,
        cooled_j: brings_j + warmed_j + reboiled_j - leaves_j,
        back,
        back_j,
        clean,
    })
}
