//! Heat in the wall of a coke drum and in the coke that settled behind it, per square metre of wall (RC-33.6).
//!
//! The wall is a row of cells from the inside to the outside. A step is implicit: the heat between two cells, and through each
//! face, is that of the temperatures at the end of the step, so no step is too long to be stable and every joule that leaves
//! one cell enters its neighbour. The error of a long step is first order; `tests/slow_state.rs` states its size.
//!
//! The coke of a filled drum stands still, so it passes heat by conduction alone. What it does not do here: shrink, crack, or
//! let steam and water through. The wall is flat, one-dimensional and has constant properties.
use forl_types::SimDurationNs;

const NS_PER_SECOND: f64 = 1.0e9; // numbers: exact
/// Temperatures (K) between which steel and coke with constant properties are answered for.
pub const WALL_RANGE_K: [f64; 2] = [250.0, 1000.0]; // numbers: invented

/// One material, cut into equal cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallLayer {
    pub thickness_m: f64,
    pub density_kg_m3: f64,
    pub heat_j_kg_k: f64,
    pub conductivity_w_m_k: f64,
    pub cells: usize,
}

/// A fluid that touches a face, and the resistance of its film. Without resistance the face has the fluid's temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallSide {
    pub temperature_k: f64,
    pub resistance_m2_k_w: f64,
}

/// The heat account of one step in J/m²: `stored = from_inside + from_outside` up to `leftover`, which is rounding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallStep {
    pub from_inside: f64,
    pub from_outside: f64,
    pub stored: f64,
    pub leftover: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallError {
    /// A size, property, resistance or time that is not a positive finite number, or no cells.
    Invalid,
    /// A temperature outside [`WALL_RANGE_K`].
    OutsideRange,
}

impl WallError {
    pub fn refusal_code(self) -> u16 {
        match self {
            Self::Invalid => 902,
            Self::OutsideRange => 106,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    kelvin: f64,
    /// J/(m² K).
    capacity: f64,
    /// From the centre to either face, m² K/W.
    resistance: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrumWall {
    /// From the inside to the outside. The first `settled` of them are coke.
    cells: Vec<Cell>,
    settled: usize,
}

fn cells_of(layer: WallLayer, kelvin: f64) -> Result<impl Iterator<Item = Cell>, WallError> {
    let WallLayer {
        thickness_m,
        density_kg_m3,
        heat_j_kg_k,
        conductivity_w_m_k,
        cells,
    } = layer;
    let sizes = [thickness_m, density_kg_m3, heat_j_kg_k, conductivity_w_m_k];
    if cells == 0 || sizes.iter().any(|x| !(x.is_finite() && *x > 0.0)) {
        return Err(WallError::Invalid);
    }
    let thick = thickness_m / cells as f64;
    let cell = Cell {
        kelvin: in_range(kelvin)?,
        capacity: thick * density_kg_m3 * heat_j_kg_k,
        resistance: thick / (2.0 * conductivity_w_m_k),
    };
    Ok(std::iter::repeat_n(cell, cells))
}

fn in_range(kelvin: f64) -> Result<f64, WallError> {
    if (WALL_RANGE_K[0]..=WALL_RANGE_K[1]).contains(&kelvin) {
        Ok(kelvin)
    } else {
        Err(WallError::OutsideRange)
    }
}

impl DrumWall {
    /// The empty drum's wall at one temperature, layers from the inside to the outside.
    pub fn new(layers: &[WallLayer], kelvin: f64) -> Result<Self, WallError> {
        let mut cells = Vec::new();
        for &layer in layers {
            cells.extend(cells_of(layer, kelvin)?);
        }
        if cells.is_empty() {
            return Err(WallError::Invalid);
        }
        Ok(Self { cells, settled: 0 })
    }

    /// Coke settles on the inside with its own temperature. Returns the heat it brings, in J/m² above 0 K.
    pub fn settle(&mut self, coke: WallLayer, kelvin: f64) -> Result<f64, WallError> {
        let new = cells_of(coke, kelvin)?;
        self.cells.splice(0..0, new);
        self.settled += coke.cells;
        Ok(heat(&self.cells[..coke.cells]))
    }

    /// The coke is cut out of the drum. Returns the heat that leaves with it, in J/m² above 0 K.
    pub fn cut(&mut self) -> f64 {
        let gone = heat(&self.cells[..self.settled]);
        self.cells.drain(..self.settled);
        self.settled = 0;
        gone
    }

    /// Heat in J/m² above 0 K.
    pub fn stored(&self) -> f64 {
        heat(&self.cells)
    }

    /// Temperatures at the centres of the cells, from the inside to the outside.
    pub fn temperatures(&self) -> impl ExactSizeIterator<Item = f64> + '_ {
        self.cells.iter().map(|cell| cell.kelvin)
    }

    /// What a thermocouple on the outer face reads, K: the last cell's centre, corrected by the heat it passes outwards.
    pub fn outer_face_k(&self, outside: Option<WallSide>) -> f64 {
        let last = self.cells[self.cells.len() - 1];
        outside.map_or(last.kelvin, |side| {
            let share = last.resistance / (last.resistance + side.resistance_m2_k_w);
            (side.temperature_k - last.kelvin).mul_add(share, last.kelvin)
        })
    }

    /// Hold both fluids for `interval`. A face without a fluid passes no heat. A refused step leaves the wall as it was.
    pub fn step(
        &mut self,
        interval: SimDurationNs,
        inside: Option<WallSide>,
        outside: Option<WallSide>,
    ) -> Result<WallStep, WallError> {
        if interval.0 <= 0 {
            return Err(WallError::Invalid);
        }
        let seconds = interval.0 as f64 / NS_PER_SECOND;
        let count = self.cells.len();
        // Conductance and temperature beyond each face, W/(m² K) and K.
        let face = |side: Option<WallSide>, cell: Cell| match side {
            None => Ok((0.0, cell.kelvin)),
            Some(side) => {
                let film = side.resistance_m2_k_w;
                if !(film.is_finite() && film >= 0.0) {
                    return Err(WallError::Invalid);
                }
                Ok((
                    (cell.resistance + film).recip(),
                    in_range(side.temperature_k)?,
                ))
            }
        };
        let inner = face(inside, self.cells[0])?;
        let outer = face(outside, self.cells[count - 1])?;
        let between: Vec<f64> = self
            .cells
            .windows(2)
            .map(|pair| (pair[0].resistance + pair[1].resistance).recip())
            .collect();
        // Solve for the rise of every cell: (C/dt + ΣG) rise - G rise(neighbour) = ΣG (T(neighbour) - T), all T at the start.
        let mut diagonal = Vec::with_capacity(count);
        let mut rise = Vec::with_capacity(count);
        for (n, cell) in self.cells.iter().enumerate() {
            let left = if n == 0 {
                inner
            } else {
                (between[n - 1], self.cells[n - 1].kelvin)
            };
            let right = if n + 1 == count {
                outer
            } else {
                (between[n], self.cells[n + 1].kelvin)
            };
            diagonal.push(cell.capacity / seconds + left.0 + right.0);
            rise.push(left.0 * (left.1 - cell.kelvin) + right.0 * (right.1 - cell.kelvin));
        }
        for n in 1..count {
            let share = between[n - 1] / diagonal[n - 1];
            diagonal[n] -= share * between[n - 1];
            rise[n] += share * rise[n - 1];
        }
        rise[count - 1] /= diagonal[count - 1];
        for n in (0..count - 1).rev() {
            rise[n] = (rise[n] + between[n] * rise[n + 1]) / diagonal[n];
        }
        for (cell, rise) in self.cells.iter().zip(&rise) {
            in_range(cell.kelvin + rise)?;
        }
        let through = |(conductance, beyond): (f64, f64), n: usize| {
            seconds * conductance * (beyond - self.cells[n].kelvin - rise[n])
        };
        let from_inside = through(inner, 0);
        let from_outside = through(outer, count - 1);
        let stored: f64 = self
            .cells
            .iter()
            .zip(&rise)
            .map(|(cell, rise)| cell.capacity * rise)
            .sum();
        for (cell, rise) in self.cells.iter_mut().zip(rise) {
            cell.kelvin += rise;
        }
        Ok(WallStep {
            from_inside,
            from_outside,
            stored,
            leftover: stored - from_inside - from_outside,
        })
    }
}

fn heat(cells: &[Cell]) -> f64 {
    cells.iter().map(|cell| cell.capacity * cell.kelvin).sum()
}
