//! The draws of a set of scenarios, keyed by the design and never by the battery (§63.6), and trial paths of a law.

use crate::path::{PathError, Stretch, Watched, per};
use forl_gym_contract::canon::Canon;
use forl_gym_contract::{
    AxisId, AxisKey, DesignId, HazardForm, HazardLawDecl, IndexError, RepairRule, SeedBlockId,
    SimTimeNs, StreamKey, WorldIndex, det,
};
use forl_runtime::{PhiloxStream, RootSeed, SeedTree};

/// The seed tree of one seed block of a design. It gives its seed to nobody and cannot be printed:
///
/// ```compile_fail,E0277
/// fn planted(draws: &forl_scenario::SetDraws) { println!("{draws:?}"); }
/// ```
///
/// A battery is no design, so its commitments cannot move a draw:
///
/// ```compile_fail,E0308
/// use forl_gym_contract::{BatteryId, SeedBlockId};
/// fn planted(root: forl_runtime::RootSeed, battery: &BatteryId, block: &SeedBlockId) {
///     forl_scenario::SetDraws::new(root, battery, block);
/// }
/// ```
pub struct SetDraws {
    tree: SeedTree,
    design: DesignId,
    block: SeedBlockId,
}

impl SetDraws {
    pub fn new(root: RootSeed, design: &DesignId, block: &SeedBlockId) -> Self {
        Self {
            tree: SeedTree::new(root),
            design: design.clone(),
            block: block.clone(),
        }
    }

    /// The draws of one key in one season. They do not depend on who asks, when or what was drawn before.
    pub fn draws(&self, axis: AxisId, key: AxisKey, season: u32) -> Result<Draws, IndexError> {
        let index = WorldIndex::new(self.design.clone(), axis, key)?;
        let block = self.block.clone();
        let key = StreamKey {
            index,
            block,
            season,
        };
        Ok(Draws(self.tree.stream(&key.canonical_bytes())))
    }
}

/// One stream of draws. Nobody can print it:
///
/// ```compile_fail,E0277
/// fn planted(draws: &forl_scenario::Draws) { println!("{draws:?}"); }
/// ```
pub struct Draws(PhiloxStream);

impl Draws {
    /// A number between 0 and 1 that is neither.
    fn part(&mut self) -> f64 {
        const STEP: f64 = 1.0 / (1_u64 << 53) as f64;
        ((self.0.next_u64() >> 11) as f64 + 0.5) * STEP
    }

    /// A path that the law gives on a planned exposure. A repair takes no time. A law of years does not say when in a year, so the failure stands at its end.
    ///
    /// This is for trying a tilt before a season is spent on it. The failures of a sealed world are drawn by `forl-events` (INV-OWN-04).
    pub fn path(&mut self, law: &HazardLawDecl, plan: &Watched) -> Result<Watched, PathError> {
        if !plan.failures.is_empty() {
            return Err(PathError::Planned);
        }
        let mut path = plan.clone();
        if let HazardForm::Chance { chance } = law.form() {
            plan.years(law)?;
            for span in &plan.spans {
                let years = (span.to.0 - span.from.0) / law.per().0;
                for year in 1..=years {
                    if self.part() < chance.value() {
                        path.failures
                            .push(SimTimeNs(span.from.0 + year * law.per().0));
                    }
                }
            }
            return Ok(path);
        }
        let mut since = None;
        while let Some(at) = self.next_failure(law, &path, since)? {
            path.failures.push(at);
            since = Some(at);
            if law.repair() == RepairRule::FirstFailure {
                path.spans.retain(|span| span.from < at);
                path.spans.last_mut().expect("it was at risk").to = at;
                path.replaced.retain(|t| *t < at);
                break;
            }
        }
        Ok(path)
    }

    fn next_failure(
        &mut self,
        law: &HazardLawDecl,
        path: &Watched,
        since: Option<SimTimeNs>,
    ) -> Result<Option<SimTimeNs>, PathError> {
        let mut left = -det::ln(self.part());
        let later = |s: &Stretch| since.is_none_or(|t| s.begins >= t);
        for s in path.stretches([law, law])?.iter().filter(|s| later(s)) {
            let expected = s.laws[0].expected(s.from, s.to);
            if left < expected {
                let age = s.laws[0].age_at(s.from, left);
                let after = ((age - s.from) * per(law)) as i64;
                let at = s.begins.0.saturating_add(after.max(1));
                return Ok(Some(SimTimeNs(at.min(s.ends.0))));
            }
            left -= expected;
        }
        Ok(None)
    }
}
