//! The ceiling of an oil pipeline's rate under the index of the Federal Energy Regulatory Commission (18 CFR 342.3; plan §29.4).

use super::{Figure, NoRule, Proposition, RuleEvaluationContext, RulePack, RuleValue};
use crate::day;
use forl_types::UtcInstant;

/// A ceiling for the next index year: the last one times the index, to the nearest hundredth of a cent (342.3(d)(1) and (3)). `None` if it cannot be counted.
///
/// A ceiling is a whole number of hundredths of a cent for each barrel: 100.00 cents are 10,000.
pub fn next_ceiling(ceiling: u64, index: &Figure) -> Option<u64> {
    let one = 10_i128.checked_pow(index.decimals)?;
    let product = i128::from(ceiling).checked_mul(i128::from(index.digits))?;
    u64::try_from((product + one / 2) / one).ok()
}

/// The ceiling on the day `ctx.valid_at`, if it was `ceiling` in the index year that began on 1 July of the year `since`.
///
/// Each index year after that takes the index that governs in it: in the year of `ctx.valid_at` on that day, and in one that is over on its last day. So an index that
/// is replaced within its year, as FERC did on 1 March 2022, changes the ceiling from that day on. Where one is missing, or was not yet known, there is no
/// answer: no year is passed over. Nor is there one for a day before the year `since`.
pub fn ceiling_on(
    pack: &RulePack,
    index: &Proposition,
    ceiling: u64,
    since: i64,
    ctx: &RuleEvaluationContext,
) -> Result<u64, NoRule> {
    let mut ceiling = ceiling;
    // The first index year began on 1 July 1995, and nanoseconds in 64 bits do not count much further than the last one here.
    let years = 1994..=2260;
    if !years.contains(&since) || ctx.valid_at < day(since, 7, 1) {
        return Err(NoRule::Missing(index.clone()));
    }
    for year in since + 1..=*years.end() {
        if day(year, 7, 1) > ctx.valid_at {
            break;
        }
        let last = UtcInstant(day(year + 1, 7, 1).0 - 1);
        let then = RuleEvaluationContext {
            valid_at: last.min(ctx.valid_at),
            ..ctx.clone()
        };
        let governing = pack.edition_at(index, &then)?;
        let next = match &governing.edition.value {
            RuleValue::Figure(figure) => next_ceiling(ceiling, figure),
            _ => None,
        };
        ceiling = next.ok_or_else(|| NoRule::Missing(index.clone()))?;
    }
    Ok(ceiling)
}
