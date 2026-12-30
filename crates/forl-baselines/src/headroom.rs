//! How much of the way a player went from the reference planner to the one that is told the real prices and ships of the days it plans (§36.3 of the plan).

/// A mean of paired differences and half the width of its interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paired {
    pub mean: f64,
    pub half: f64,
}

impl Paired {
    /// `ours` less `theirs`, season by season. `quantile` is Student's, two-sided, for one season fewer than there are.
    #[must_use]
    pub fn of(ours: &[i128], theirs: &[i128], quantile: f64) -> Option<Self> {
        if ours.len() != theirs.len() || ours.len() < 2 {
            return None;
        }
        let apart = || ours.iter().zip(theirs).map(|(a, b)| (a - b) as f64);
        let seasons = ours.len() as f64;
        let mean = apart().sum::<f64>() / seasons;
        let spread = apart().map(|one| (one - mean).powi(2)).sum::<f64>() / (seasons - 1.0);
        let half = quantile * (spread / seasons).sqrt();
        Some(Self { mean, half })
    }
}

/// What can be said of a player's headroom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Headroom {
    /// A ratio of the two means, not a mean of ratios: 0 is the reference planner and 1 BL-ORACLE.
    Share(f64),
    /// BL-ORACLE is not surely better than the reference, so there is nothing to divide by.
    Undefined,
    /// Nobody proved a ceiling over what it earned. Then it is only a planner with a good memory for the future ("budgeted clairvoyant").
    Unproven,
}

/// `most` holds what a certificate allows anybody in each season, if there is one for every season.
///
/// # Errors
/// If a season's ceiling lies below what somebody earned in it, one of the two is wrong.
pub fn headroom(
    player: &[i128],
    reference: &[i128],
    knows: &[i128],
    most: Option<&[i128]>,
    quantile: f64,
) -> Result<Headroom, String> {
    let Some(most) = most.filter(|most| most.len() == knows.len()) else {
        return Ok(Headroom::Unproven);
    };
    for earned in [player, reference, knows] {
        let over = earned.iter().zip(most).position(|(is, most)| is > most);
        if let Some(season) = over {
            return Err(format!("season {season} earned more than its ceiling"));
        }
    }
    let ways = [
        Paired::of(player, reference, quantile),
        Paired::of(knows, reference, quantile),
    ];
    let [Some(went), Some(whole)] = ways else {
        return Ok(Headroom::Undefined);
    };
    Ok(if whole.mean > whole.half {
        Headroom::Share(went.mean / whole.mean)
    } else {
        Headroom::Undefined
    })
}
