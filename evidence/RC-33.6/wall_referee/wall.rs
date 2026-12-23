//! Heat through a wall of flat layers with a fluid on each side, per square metre of wall.
//!
//! Storage, conduction and the joule account are FrankenSim's (`fs-thermal`): one control volume per cell, conductances in
//! series between their centres, and one implicit interval per [`Wall::step`]. This module only builds the chain, adds a
//! layer on the inside when material settles there, and says how much heat came in through each face.
use fs_thermal::enthalpy::conduction::implicit::{
    ImplicitConductionChain, ImplicitConductionControls, ImplicitConductionLaw,
    ImplicitConductionState, ImplicitConductionWorkspace,
};
use fs_thermal::enthalpy::conduction::{
    ConductionObserver, ConductiveLink, ConductiveReservoir, ConductivityLaw,
};
use fs_thermal::enthalpy::{
    Boundary, CellGeometry, CellId, DepositedCell, DepositionBudget, DepositionError,
    DepositionSimulation, Event, MaterialId, Reservoir, StepConfig, ThermalLaw, ThermalLink,
    ThermalStorageBasis, TimedEvent,
};

/// Temperatures (K) between which a wall answers.
pub const RANGE_K: [f64; 2] = [200.0, 1500.0]; // numbers: solver
/// The largest leftover of one step, in J/m²: a wall holds some 10⁸ J/m².
const LEFTOVER_J: f64 = 1.0e-3; // numbers: solver

/// One material with constant properties, cut into equal cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub thickness_m: f64,
    pub density_kg_m3: f64,
    pub heat_j_kg_k: f64,
    pub conductivity_w_m_k: f64,
    pub cells: usize,
}

/// A fluid that touches one face: its temperature and the resistance of its film. A film without resistance puts the face at
/// the fluid's temperature. `None` in place of a side is a face that lets no heat through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub temperature_k: f64,
    pub resistance_m2_k_w: f64,
}

/// The heat account of one step, in J/m². `stored = from_inside + from_outside + leftover`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallStep {
    pub from_inside: f64,
    pub from_outside: f64,
    pub stored: f64,
    pub leftover: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WallError {
    /// A layer, side, temperature or time that is not a positive finite number, or a wall without cells.
    Invalid,
    /// A cell or a fluid outside [`RANGE_K`].
    OutsideRange,
    /// FrankenSim refused the step or did not close it.
    Solver(String),
}

impl WallError {
    pub fn refusal_code(&self) -> u16 {
        match self {
            Self::Invalid => 902,
            Self::OutsideRange => 106,
            Self::Solver(_) => 107,
        }
    }
}

struct Plain {
    heat: f64,
    conductivity: f64,
}

impl ThermalLaw for Plain {
    fn storage_basis(&self) -> ThermalStorageBasis {
        ThermalStorageBasis::DeclaredSensibleStorage
    }
    fn temperature_k(&self, stored: f64) -> Result<f64, DepositionError> {
        let kelvin = stored / self.heat;
        if (RANGE_K[0]..=RANGE_K[1]).contains(&kelvin) {
            Ok(kelvin)
        } else {
            Err(DepositionError::MaterialDomain)
        }
    }
    fn maximum_temperature_slope(&self) -> f64 {
        self.heat.recip()
    }
    fn specific_entropy_change_j_kg_k(
        &self,
        from: f64,
        to: f64,
    ) -> Result<Option<f64>, DepositionError> {
        Ok(Some(
            self.heat * (self.temperature_k(to)? / self.temperature_k(from)?).ln(),
        ))
    }
}

impl ConductivityLaw for Plain {
    fn conductivity_w_m_k(&self, _: f64) -> Result<f64, DepositionError> {
        Ok(self.conductivity)
    }
}

impl ImplicitConductionLaw for Plain {
    fn caloric_law(&self) -> &dyn ThermalLaw {
        self
    }
    fn conductivity_law(&self) -> &dyn ConductivityLaw {
        self
    }
    fn enthalpy_bounds_j_kg(&self) -> [f64; 2] {
        RANGE_K.map(|kelvin| kelvin * self.heat)
    }
    fn state_at_specific_enthalpy(
        &self,
        stored: f64,
    ) -> Result<ImplicitConductionState, DepositionError> {
        Ok(ImplicitConductionState {
            temperature_k: self.temperature_k(stored)?,
            temperature_slope_kg_k_j: self.heat.recip(),
            conductivity_w_m_k: self.conductivity,
            conductivity_slope_kg_w_m_k_j: 0.0,
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct Cell {
    layer: usize,
    kelvin: f64,
}

/// Cells run from the inside to the outside.
#[derive(Clone, Debug)]
pub struct Wall {
    layers: Vec<Layer>,
    cells: Vec<Cell>,
}

impl Wall {
    /// Layers from the inside to the outside, all at one temperature.
    pub fn new(layers: &[Layer], kelvin: f64) -> Result<Self, WallError> {
        let mut wall = Self {
            layers: Vec::new(),
            cells: Vec::new(),
        };
        if layers.is_empty() {
            return Err(WallError::Invalid);
        }
        for &layer in layers.iter().rev() {
            wall.settle(layer, kelvin)?;
        }
        Ok(wall)
    }

    /// Material settles on the inside face with its own temperature. Returns the heat it brings, in J/m² above 0 K, on the
    /// scale of [`Self::stored_j_m2`].
    pub fn settle(&mut self, layer: Layer, kelvin: f64) -> Result<f64, WallError> {
        let sizes = [
            layer.thickness_m,
            layer.density_kg_m3,
            layer.heat_j_kg_k,
            layer.conductivity_w_m_k,
        ];
        if layer.cells == 0 || sizes.iter().any(|x| !(x.is_finite() && *x > 0.0)) {
            return Err(WallError::Invalid);
        }
        in_range(kelvin)?;
        self.layers.push(layer);
        let new = Cell {
            layer: self.layers.len() - 1,
            kelvin,
        };
        self.cells
            .splice(0..0, std::iter::repeat_n(new, layer.cells));
        Ok(layer.cells as f64 * self.capacity(new) * kelvin)
    }

    /// Heat a cell takes up per kelvin, J/(m² K).
    fn capacity(&self, cell: Cell) -> f64 {
        let layer = self.layers[cell.layer];
        self.half(cell) * 2.0 * layer.density_kg_m3 * layer.heat_j_kg_k
    }

    fn half(&self, cell: Cell) -> f64 {
        let layer = self.layers[cell.layer];
        layer.thickness_m / (2 * layer.cells) as f64
    }

    /// Temperatures at the centres of the cells, from the inside to the outside.
    pub fn temperatures(&self) -> impl ExactSizeIterator<Item = f64> + '_ {
        self.cells.iter().map(|cell| cell.kelvin)
    }

    pub fn stored_j_m2(&self) -> f64 {
        self.cells
            .iter()
            .map(|&cell| self.capacity(cell) * cell.kelvin)
            .sum()
    }

    /// One implicit interval with both fluids held. A refused step leaves the wall as it was.
    pub fn step(
        &mut self,
        seconds: f64,
        inside: Option<Side>,
        outside: Option<Side>,
    ) -> Result<WallStep, WallError> {
        if !(seconds.is_finite() && seconds > 0.0) {
            return Err(WallError::Invalid);
        }
        for side in [inside, outside].into_iter().flatten() {
            in_range(side.temperature_k)?;
            if !(side.resistance_m2_k_w.is_finite() && side.resistance_m2_k_w >= 0.0) {
                return Err(WallError::Invalid);
            }
        }
        let last = self.cells.len() - 1;
        // A single cell has one reservoir only, so a wall of one cell cannot hold two fluids.
        if last == 0 && inside.is_some() && outside.is_some() {
            return Err(WallError::Invalid);
        }
        let side_of = |n: usize| {
            if n == 0 && inside.is_some() {
                inside
            } else if n == last {
                outside
            } else {
                None
            }
        };
        let laws: Vec<Plain> = self
            .layers
            .iter()
            .map(|layer| Plain {
                heat: layer.heat_j_kg_k,
                conductivity: layer.conductivity_w_m_k,
            })
            .collect();
        let materials: Vec<MaterialId> = (0..laws.len()).map(|n| MaterialId(n as u64)).collect();
        let (mut events, mut links, mut faces) = (Vec::new(), Vec::new(), Vec::new());
        let mut depth = 0.0;
        for (n, &cell) in self.cells.iter().enumerate() {
            let thick = 2.0 * self.half(cell);
            let side = side_of(n);
            events.push(Event::Birth(DepositedCell {
                id: CellId(n as u64),
                segment_id: 0,
                body_id: 0,
                material_id: materials[cell.layer],
                mass_kg: thick * self.layers[cell.layer].density_kg_m3,
                specific_h_j_kg: cell.kelvin * laws[cell.layer].heat,
                geometry: CellGeometry {
                    start_m: [depth, 0.0, 0.0],
                    end_m: [depth + thick, 0.0, 0.0],
                    volume_m3: thick,
                    surface_area_m2: 2.0,
                },
                boundary: Boundary {
                    ambient_k: cell.kelvin,
                    htc_w_m2_k: 0.0,
                    source_w: 0.0,
                    reservoir: side.map(|side| Reservoir {
                        area_m2: 1.0,
                        conductance_w_k: 0.0,
                        temperature_k: side.temperature_k,
                    }),
                },
            }));
            depth += thick;
            if let Some(side) = side {
                faces.push(ConductiveReservoir {
                    cell_id: CellId(n as u64),
                    half_distance_m: thick / 2.0,
                    surface_resistance_m2_k_w: side.resistance_m2_k_w,
                });
            }
        }
        for n in 0..last {
            events.push(Event::Contact(ThermalLink {
                id: n as u64,
                a: CellId(n as u64),
                b: CellId(n as u64 + 1),
                area_m2: 1.0,
                conductance_w_k: 0.0,
            }));
            links.push(ConductiveLink {
                link_id: n as u64,
                half_distances_m: [self.half(self.cells[n]), self.half(self.cells[n + 1])],
                contact_resistance_m2_k_w: 0.0,
            });
        }
        let schedule: Vec<TimedEvent> = events
            .into_iter()
            .map(|event| TimedEvent { time_s: 0.0, event })
            .collect();
        let budget = DepositionBudget {
            max_cells: self.cells.len().max(laws.len()),
            max_links: self.cells.len(),
            max_events: schedule.len(),
            max_substeps: 1,
        };
        let caloric: Vec<(MaterialId, &dyn ThermalLaw)> = materials
            .iter()
            .zip(&laws)
            .map(|(&id, law)| (id, law as &dyn ThermalLaw))
            .collect();
        let conductive: Vec<(MaterialId, &dyn ConductivityLaw)> = materials
            .iter()
            .zip(&laws)
            .map(|(&id, law)| (id, law as &dyn ConductivityLaw))
            .collect();
        let implicit: Vec<(MaterialId, &dyn ImplicitConductionLaw)> = materials
            .iter()
            .zip(&laws)
            .map(|(&id, law)| (id, law as &dyn ImplicitConductionLaw))
            .collect();
        let born = DepositionSimulation::new(schedule, &caloric, budget)
            .and_then(|empty| {
                empty.advance_to(
                    0.0,
                    StepConfig {
                        max_dt_s: seconds,
                        energy_tolerance_j: LEFTOVER_J,
                    },
                    || Ok(()),
                )
            })
            .map_err(refused)?
            .0;
        let observer = ConductionObserver::new(&born, &conductive, &links, &faces, || Ok(()))
            .map_err(refused)?;
        let controls = ImplicitConductionControls {
            maximum_dt_s: seconds,
            minimum_dt_s: seconds,
            maximum_steps: 1,
            maximum_halvings: 0,
            cell_tolerance_j: LEFTOVER_J / self.cells.len() as f64,
            total_tolerance_j: LEFTOVER_J,
            ..ImplicitConductionControls::default()
        };
        let mut workspace = ImplicitConductionWorkspace::new(self.cells.len()).map_err(refused)?;
        let (after, report) = ImplicitConductionChain::new(&born, &observer, &implicit, || Ok(()))
            .and_then(|chain| chain.advance_to(&born, seconds, controls, &mut workspace, || Ok(())))
            .map_err(refused)?;
        let mut kelvins = Vec::with_capacity(self.cells.len());
        for n in 0..=last {
            kelvins.push(after.temperature_k(CellId(n as u64)).map_err(refused)?);
        }
        // Backward Euler: the heat through a face is that of the end state, held over the interval.
        let through = |n: usize, side: Option<Side>| {
            side.map_or(0.0, |side| {
                let cell = self.cells[n];
                let resistance = self.half(cell) / self.layers[cell.layer].conductivity_w_m_k
                    + side.resistance_m2_k_w;
                seconds * (side.temperature_k - kelvins[n]) / resistance
            })
        };
        let step = WallStep {
            from_inside: through(0, inside),
            from_outside: through(last, outside),
            stored: report.energy.stored_energy_change_j,
            leftover: report.energy.residual_j,
        };
        for (cell, kelvin) in self.cells.iter_mut().zip(kelvins) {
            cell.kelvin = kelvin;
        }
        Ok(step)
    }
}

fn in_range(kelvin: f64) -> Result<(), WallError> {
    if (RANGE_K[0]..=RANGE_K[1]).contains(&kelvin) {
        Ok(())
    } else {
        Err(WallError::OutsideRange)
    }
}

fn refused(error: impl std::fmt::Debug) -> WallError {
    WallError::Solver(format!("{error:?}"))
}
