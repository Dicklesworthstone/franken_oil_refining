//! INV-RET-04, INV-DATA-07: 10,000 random histories of claims, over all seven edges. Whatever a claim was made from, however far
//! back, its rights are in the claim.
//!
//! The crate works from claim to claim. `leak` does not repeat that: it walks back to everything that a claim was made from
//! and adds up what each of those said of itself.

use crate::scene::{says, site};
use forl_claim::{Claim, ClaimKind, ClaimOrigin, EdgeKind, EvidenceLane, LaneSet, Nobody, Parent};
use forl_src::{DerivationKind, RightsOps};
use forl_types::{LicenceObligationId, RightsLabel, SourceId, TenantId, WallId};
use std::collections::{BTreeMap, BTreeSet};

const CASES: usize = 10_000;
const SEED: u64 = 0x5249_4748_5453_3438;

/// `SplitMix64`.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        usize::try_from((z ^ (z >> 31)) % n as u64).unwrap()
    }

    /// Each of these with a chance of one in four.
    fn some<T: Ord>(&mut self, all: &[&str], parse: fn(&str) -> T) -> BTreeSet<T> {
        let kept = all.iter().filter(|_| self.below(4) == 0);
        kept.map(|id| parse(id)).collect()
    }

    fn label(&mut self) -> RightsLabel {
        const LICENCES: [&str; 6] = ["at:EIA", "sa:ODbL-1.0", "nr", "nd", "nf", "tu"];
        RightsLabel {
            tenants: self.some(&["t1", "t2", "t3"], |id| TenantId::parse(id).unwrap()),
            walls: self.some(&["w1", "w2", "w3"], |id| WallId::parse(id).unwrap()),
            licences: self.some(&LICENCES, |id| LicenceObligationId::parse(id).unwrap()),
            sources: self.some(&["SRC:EIA-03", "SRC:ASY-04", "SRC:GEO-04"], |id| {
                SourceId::parse(id).unwrap()
            }),
        }
    }
}

/// What each claim says of itself, and which earlier ones it is made from.
struct History {
    own: Vec<RightsLabel>,
    from: Vec<Vec<(EdgeKind, usize)>>,
}

impl History {
    fn random(random: &mut Random) -> Self {
        let claims = 2 + random.below(7);
        let own = (0..claims).map(|_| random.label()).collect();
        let edges = |i: usize| {
            let n = if i == 0 { 0 } else { random.below(4) };
            let edge = |_| (EdgeKind::ALL[random.below(7)], random.below(i));
            (0..n).map(edge).collect()
        };
        let from = (0..claims).map(edges).collect();
        Self { own, from }
    }

    fn build(&self) -> Vec<Claim<i64>> {
        let mut all: Vec<Claim<i64>> = Vec::new();
        for (own, from) in self.own.iter().zip(&self.from) {
            let inputs: Vec<Parent> = from.iter().map(|(edge, j)| all[*j].parent(*edge)).collect();
            let trained = |edge| matches!(edge, EdgeKind::ModelTraining | EdgeKind::Calibration);
            let computed = from
                .iter()
                .any(|(edge, _)| edge.propagates_epistemic_floor())
                && !from.iter().any(|(edge, _)| trained(*edge));
            let subject = site();
            let origin = if computed {
                ClaimOrigin::DeterministicTransform {
                    parents: inputs,
                    subject,
                }
            } else {
                ClaimOrigin::ModelKernel {
                    inputs,
                    subject,
                    lanes: LaneSet::singleton(EvidenceLane::PublicObserved),
                    kind: ClaimKind::Forecast,
                    pilot_tenant: None,
                }
            };
            all.push(Claim::from_origin(origin, says(1, own.clone()), None, &Nobody).unwrap());
        }
        all
    }

    /// The claim itself and all that it was made from.
    fn reach(&self, claim: usize) -> BTreeSet<usize> {
        let (mut found, mut next) = (BTreeSet::from([claim]), vec![claim]);
        while let Some(i) = next.pop() {
            next.extend(
                self.from[i]
                    .iter()
                    .filter(|(_, j)| found.insert(*j))
                    .map(|e| e.1),
            );
        }
        found
    }

    /// The first claim whose rights lack something, or hold something that nobody said, and in which field.
    fn leak(&self, rights: &[RightsLabel]) -> Option<(usize, &'static str)> {
        rights.iter().enumerate().find_map(|(i, has)| {
            let due = RightsLabel::union(self.reach(i).into_iter().map(|j| &self.own[j]));
            let fields = [
                ("tenants", has.tenants == due.tenants),
                ("walls", has.walls == due.walls),
                ("licences", has.licences == due.licences),
                ("sources", has.sources == due.sources),
            ];
            let wrong = fields.into_iter().find(|(_, same)| !same);
            wrong.map(|(field, _)| (i, field))
        })
    }

    /// The planted defect: whoever cites a document forgets the walls that it stands behind.
    fn without_the_walls_of_documents(&self) -> Vec<RightsLabel> {
        let mut all: Vec<RightsLabel> = Vec::new();
        for (own, from) in self.own.iter().zip(&self.from) {
            let mut handed_on = vec![own.clone()];
            for (edge, j) in from {
                let mut label = all[*j].clone();
                if *edge == EdgeKind::OriginDocumentation {
                    label.walls.clear();
                }
                handed_on.push(label);
            }
            all.push(RightsLabel::union(&handed_on));
        }
        all
    }
}

#[test]
fn rights_monotone_10k() {
    let mut random = Random(SEED);
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut claims, mut caught) = (0, 0);
    for case in 0..CASES {
        let history = History::random(&mut random);
        let built = history.build();
        let rights: Vec<RightsLabel> = built.iter().map(|c| c.body().rights.clone()).collect();
        let leak = history.leak(&rights);
        assert_eq!(
            leak, None,
            "seed {SEED:#x}, case {case}: {:?}",
            history.from
        );

        for (i, from) in history.from.iter().enumerate() {
            let inputs: Vec<Parent> = from.iter().map(|(e, j)| built[*j].parent(*e)).collect();
            let labels: Vec<&RightsLabel> = inputs.iter().map(Parent::rights).collect();
            // The catalogue's own rule for a computation gives the same, beside what the claim says of itself.
            let derived = RightsLabel::derive(DerivationKind::Transform, &labels).unwrap();
            assert_eq!(rights[i], RightsLabel::union([&derived, &history.own[i]]));
            for (edge, _) in from {
                *used.entry(edge.as_str()).or_default() += 1;
            }
        }
        claims += built.len();
        let planted = history.leak(&history.without_the_walls_of_documents());
        assert!(planted.is_none_or(|(_, field)| field == "walls"));
        caught += usize::from(planted.is_some());
    }
    assert!(
        used.len() == 7 && used.values().all(|n| *n > 1_000),
        "{used:?}"
    );
    assert!(
        caught > 1_000,
        "the planted defect shows in {caught} histories"
    );
    println!(
        "HISTORIES {{\"seed\": {SEED}, \"cases\": {CASES}, \"claims\": {claims}, \"leaks\": 0, \"planted_caught\": {caught}, \"edges\": {used:?}}}"
    );
}
