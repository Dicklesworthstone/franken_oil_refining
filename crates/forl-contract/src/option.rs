//! What it is worth to choose (plan §29.3, INV-MKT-06). A contract that lets one side choose gives it something, and equal averages do not show it.

use crate::price::{Micro, PriceError, Window};
use forl_qty::Rational;
use forl_types::KeyToken;
use std::num::NonZeroU128;

/// `EmbeddedOption` of plan §29.2. The file has to say what its holder pays for it, and nothing is an answer that somebody has to write down.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmbeddedOption {
    /// The buyer holds it. Otherwise the seller does.
    pub holder_buys: bool,
    /// In dollars a barrel.
    pub premium: Micro,
    pub right: Right,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Right {
    /// Which of these windows counts instead of the one of the formula.
    Window(Vec<Window>),
    /// So many hundredths of a percent more or less.
    Volume(u16),
    /// When to deliver, until so many days before.
    Timing(u16),
    /// To say no to a price that was agreed.
    LastLook(KeyToken),
    /// To cancel, for so many dollars.
    Cancel(Micro),
}

impl Right {
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Window(_) => "window_choice",
            Self::Volume(_) => "volume_tolerance",
            Self::Timing(_) => "nomination_timing",
            Self::LastLook(_) => "last_look",
            Self::Cancel(_) => "cancellation",
        }
    }
}

/// What the buyer is expected to pay for a barrel, without the choice and with it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Choice {
    pub bound: Rational,
    pub free: Rational,
    /// How much better the holder does by choosing. Never less than nothing.
    pub worth: Rational,
}

/// What a choice is worth to its holder. Each world says what its holder knows when they choose, as a number, and what the buyer would pay for a barrel under
/// each alternative, in millionths of a dollar. The first alternative is what holds if nobody chooses.
///
/// Worlds with the same number look the same to the holder, so in all of them they take the alternative that is best on average. If all have one number, the holder
/// chooses before anything is seen. If each has its own, they choose once everything is. The worlds have to come in the order of these numbers: otherwise one
/// number could stand for two choices, and the holder would seem to know more than they do.
pub fn worth<const N: usize>(
    holder_buys: bool,
    worlds: impl IntoIterator<Item = (u64, [i64; N])>,
) -> Result<Choice, PriceError> {
    let best = |sums: &[i128; N]| {
        let sums = sums.iter().copied();
        if holder_buys { sums.min() } else { sums.max() }.unwrap_or(0)
    };
    let (mut count, mut bound, mut free) = (0_u64, 0_i128, 0_i128);
    let mut group: Option<(u64, [i128; N])> = None;
    for (knows, usd) in worlds {
        let same = match group {
            Some((before, _)) if knows < before => {
                return Err(PriceError::Worlds(
                    "the worlds do not come in the order of what the holder knows",
                ));
            }
            Some((before, _)) => knows == before,
            None => false,
        };
        if !same {
            free += group.map_or(0, |(_, sums)| best(&sums));
            group = Some((knows, [0; N]));
        }
        if let Some((_, sums)) = &mut group {
            for (sum, usd) in sums.iter_mut().zip(usd) {
                *sum += i128::from(usd);
            }
        }
        bound += usd.first().copied().map_or(0, i128::from);
        count += 1;
    }
    free += group.map_or(0, |(_, sums)| best(&sums));
    let den = NonZeroU128::new(u128::from(count) * 1_000_000);
    let den = den.ok_or(PriceError::Worlds("an option was valued in no world"))?;
    let gain = if holder_buys {
        bound - free
    } else {
        free - bound
    };
    Ok(Choice {
        bound: Rational::new(bound, den),
        free: Rational::new(free, den),
        worth: Rational::new(gain, den),
    })
}

impl EmbeddedOption {
    /// INV-MKT-06: the holder pays what the option is worth, up to this tolerance. More is a matter between the two sides.
    pub fn paid(&self, choice: &Choice, tolerance: Micro) -> Result<(), PriceError> {
        let short_usd = choice.worth.checked_sub(self.premium.exact())?;
        if short_usd.checked_sub(tolerance.exact())?.num() > 0 {
            return Err(PriceError::FreeOption { short_usd });
        }
        Ok(())
    }
}
