//! Divides the residue of an assay, which was measured as one, into pieces that boil one after another.
//!
//! What boils just above the last cut is more like that cut than like the residue. So a piece gets its density from the last cut's Watson factor, and what
//! it holds from the straight line through the last two cuts. The last piece is what is left, and the pieces always add up to the residue.
//!
//! **How good.** On crudes that were measured further up, the next 50 °C were foretold from the two cuts below: sulfur within 9% of itself (36 crudes) and
//! density within 0.0063 g/cm³ (37), root mean square. The line leans low, by 6.7% of the sulfur on average. Nitrogen, hydrogen and metals follow the same
//! line, and nothing has checked them (RC-33.54, `docs/twin.md`).

use forl_qty::det;

/// What boils between two temperatures. `N` things are known of what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece<const N: usize> {
    pub from_k: f64,
    pub to_k: f64,
    /// In any unit, the same for all pieces.
    pub weight: f64,
    pub gravity: f64,
    /// In 100 of the weight.
    pub holds: [f64; N],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResidueError {
    /// Cuts, residue and dividing temperatures must follow one another.
    Unordered,
    /// Not finite, or not above zero where it has to be.
    OutsideRange,
    /// More of something would have to boil in a piece than the residue has: of its volume or weight (`None`), or of what it holds.
    NothingLeft { what: Option<usize> },
}

impl ResidueError {
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::Unordered | Self::NothingLeft { .. } => Some(105),
            Self::OutsideRange => None,
        }
    }
}

impl std::fmt::Display for ResidueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ResidueError {}

impl<const N: usize> Piece<N> {
    fn middle(&self) -> f64 {
        (self.from_k + self.to_k) / 2.0
    }

    fn check(&self) -> Result<(), ResidueError> {
        let positive = [self.from_k, self.to_k, self.weight, self.gravity]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0);
        if !(positive && self.holds.iter().all(|v| v.is_finite() && *v >= 0.0)) {
            return Err(ResidueError::OutsideRange);
        }
        if self.from_k < self.to_k {
            Ok(())
        } else {
            Err(ResidueError::Unordered)
        }
    }
}

/// Gravity and contents of what boils around a temperature above the last of two neighboring cuts.
pub fn beyond<const N: usize>(
    cuts: [&Piece<N>; 2],
    kelvin: f64,
) -> Result<(f64, [f64; N]), ResidueError> {
    let [before, last] = cuts;
    before.check()?;
    last.check()?;
    if !(before.to_k <= last.from_k && kelvin.is_finite() && kelvin > last.middle()) {
        return Err(ResidueError::Unordered);
    }
    let gravity = last.gravity * det::exp(det::ln(kelvin / last.middle()) / 3.0);
    let further = (kelvin - last.middle()) / (last.middle() - before.middle());
    let mut holds = [0.0; N];
    for (what, value) in holds.iter_mut().enumerate() {
        *value = last.holds[what] + further * (last.holds[what] - before.holds[what]);
        if *value < 0.0 {
            return Err(ResidueError::NothingLeft { what: Some(what) });
        }
    }
    Ok((gravity, holds))
}

/// The residue in one piece more than there are dividing temperatures. `below`: the share of the crude's volume that boils below a temperature in K. Only
/// how it divides the residue counts.
pub fn divide<const N: usize>(
    cuts: [&Piece<N>; 2],
    residue: &Piece<N>,
    below: impl Fn(f64) -> f64,
    ends_k: &[f64],
) -> Result<Vec<Piece<N>>, ResidueError> {
    residue.check()?;
    if cuts[1].to_k > residue.from_k {
        return Err(ResidueError::Unordered);
    }
    let start = below(residue.from_k);
    let all = 1.0 - start;
    if !(all.is_finite() && all > 0.0) {
        return Err(ResidueError::OutsideRange);
    }
    let mut left = [1.0, residue.weight];
    let mut held = residue.holds.map(|percent| percent * residue.weight);
    let (mut from_k, mut under) = (residue.from_k, start);
    let mut pieces = Vec::with_capacity(ends_k.len() + 1);
    for &to_k in ends_k {
        if !(to_k > from_k && to_k < residue.to_k) {
            return Err(ResidueError::Unordered);
        }
        let (gravity, holds) = beyond(cuts, (from_k + to_k) / 2.0)?;
        let volume = (below(to_k) - under) / all;
        let piece = Piece {
            from_k,
            to_k,
            weight: volume * gravity / residue.gravity * residue.weight,
            gravity,
            holds,
        };
        piece.check()?;
        left[0] -= volume;
        left[1] -= piece.weight;
        for (sum, percent) in held.iter_mut().zip(holds) {
            *sum -= percent * piece.weight;
        }
        (from_k, under) = (to_k, below(to_k));
        pieces.push(piece);
    }
    let [volume, weight] = left;
    if !(volume > 0.0 && weight > 0.0) {
        return Err(ResidueError::NothingLeft { what: None });
    }
    if let Some(what) = held.iter().position(|sum| *sum < 0.0) {
        return Err(ResidueError::NothingLeft { what: Some(what) });
    }
    pieces.push(Piece {
        from_k,
        to_k: residue.to_k,
        weight,
        gravity: weight / residue.weight * residue.gravity / volume,
        holds: held.map(|sum| sum / weight),
    });
    Ok(pieces)
}
