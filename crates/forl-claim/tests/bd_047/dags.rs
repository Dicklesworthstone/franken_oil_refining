//! PO-RET-01: the laws hold over 100,000 random histories of claims, and a law that is broken in one is named.
//!
//! The crate works from claim to claim: each takes over from its direct inputs. `broken` does not repeat that. It walks
//! back to all claims that a claim was made from and holds the laws of §8.4 to what those said when they were made.

use super::*;

const HISTORIES: u64 = 100_000;
const SEED: u64 = 0x4e4c_2d31_2e2e_3821;

/// Best known first (§8.4, NL-5).
const STATES: [EpistemicTag; 10] = [
    EpistemicTag::Known,
    EpistemicTag::Estimated,
    EpistemicTag::Stale,
    EpistemicTag::Pending,
    EpistemicTag::Unknown,
    EpistemicTag::NotObservable,
    EpistemicTag::Indeterminate,
    EpistemicTag::Conflicted,
    EpistemicTag::NotApplicable,
    EpistemicTag::Redacted,
];

/// The table of §7.3: what limits the evidence, and what also brings its lanes along. Rights take every edge.
const EVIDENCE: [EdgeKind; 3] = [
    EdgeKind::NumericDependency,
    EdgeKind::ObservationSupport,
    EdgeKind::ModelTraining,
];
const LANES: [EdgeKind; 5] = [
    EdgeKind::NumericDependency,
    EdgeKind::ObservationSupport,
    EdgeKind::ModelTraining,
    EdgeKind::Calibration,
    EdgeKind::Supersession,
];

/// `SplitMix64`.
struct Random(u64);

impl Random {
    const fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    fn of<T: Clone>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())].clone()
    }
}

/// What a claim said of itself when it was made, beside its inputs.
#[derive(Clone, Debug)]
struct Own {
    class: EvidenceClass,
    kind: ClaimKind,
    world: SubjectWorld,
    lane: EvidenceLane,
    state: EpistemicTag,
    rights: RightsLabel,
    tenant: Option<TenantId>,
    observation: Option<EventObservationClass>,
    refused: bool,
    calibrated: bool,
    /// A validation that is current and covers this claim.
    transfer: bool,
}

#[derive(Clone, Debug)]
struct Node {
    own: Own,
    from: Vec<(EdgeKind, usize)>,
    claim: Claim<Value>,
    // What the laws look at. A planted defect changes these.
    body: Body,
    colour: ClaimColor,
    eligible: bool,
}

/// The claim itself and all that it was made from along such edges.
fn reach(all: &[Node], from: usize, edges: &[EdgeKind]) -> BTreeSet<usize> {
    let (mut found, mut next) = (BTreeSet::from([from]), vec![from]);
    while let Some(i) = next.pop() {
        for (edge, j) in &all[i].from {
            if edges.contains(edge) && found.insert(*j) {
                next.push(*j);
            }
        }
    }
    found
}

/// The classes that no other one lies below (§7.4), told by number: the higher, the better.
fn lowest(classes: &BTreeSet<EvidenceClass>) -> BTreeSet<EvidenceClass> {
    let worth = |class: &EvidenceClass| match class {
        EvidenceClass::Measured => 6,
        EvidenceClass::Derived => 5,
        EvidenceClass::ModelledCalibrated => 4,
        EvidenceClass::ModelledUncalibrated
        | EvidenceClass::Transferred { .. }
        | EvidenceClass::Elicited => 3,
        EvidenceClass::Assumed => 2,
        EvidenceClass::Assertion => 1,
    };
    let least = classes.iter().map(worth).min();
    let is_least = |class: &&EvidenceClass| Some(worth(class)) == least;
    classes.iter().filter(is_least).cloned().collect()
}

const fn of_the_site(kind: ClaimKind) -> bool {
    matches!(
        kind,
        ClaimKind::Observation | ClaimKind::AdministrativeRecord
    )
}

/// The laws that this claim breaks.
fn broken(all: &[Node], i: usize) -> BTreeSet<&'static str> {
    let (node, body) = (&all[i], &all[i].body);
    let evidence = reach(all, i, &EVIDENCE);
    let inputs = || evidence.iter().filter(|j| **j != i).map(|j| &all[*j]);
    let lanes: BTreeSet<EvidenceLane> = reach(all, i, &LANES)
        .into_iter()
        .map(|j| all[j].own.lane)
        .collect();
    let everything = reach(all, i, &EdgeKind::ALL);
    let classes = evidence.iter().map(|j| all[*j].own.class.clone()).collect();
    let state = |state: EpistemicTag| STATES.iter().position(|s| *s == state);
    let mut rights = RightsLabel::union(everything.iter().map(|j| &all[*j].own.rights));
    let tenants: BTreeSet<&TenantId> = everything
        .iter()
        .filter_map(|j| all[*j].own.tenant.as_ref())
        .collect();
    rights.tenants.extend(tenants.iter().copied().cloned());
    let real = body.subject_world.is_real();
    let from_a_world = lanes.iter().any(|lane| lane.is_world_lane());
    let number_of_a_world = |(edge, j): &(EdgeKind, usize)| {
        matches!(
            edge,
            EdgeKind::NumericDependency | EdgeKind::ObservationSupport
        ) && !all[*j].own.world.is_real()
    };
    let eligible = real
        && !node.own.refused
        && evidence
            .iter()
            .all(|j| all[*j].own.class != EvidenceClass::Assertion)
        && (!from_a_world || (!of_the_site(body.kind) && node.own.transfer));
    let holds = [
        ("NL-1", inputs().all(|input| node.colour <= input.colour)),
        ("NL-2", *body.evidence.members() == lowest(&classes)),
        (
            "NL-4",
            body.scope.calibration.is_some() == node.own.calibrated,
        ),
        (
            "NL-5",
            state(body.epistemic)
                == evidence
                    .iter()
                    .map(|j| state(all[*j].own.state))
                    .max()
                    .flatten(),
        ),
        ("NL-6", inputs().all(|input| !input.own.refused)),
        ("NL-7", body.rights == rights),
        (
            "LN-1",
            EvidenceLane::ALL
                .iter()
                .all(|lane| body.lanes.contains(*lane) == lanes.contains(lane))
                && !(real && node.from.iter().any(number_of_a_world))
                && node.eligible == eligible,
        ),
        ("LN-2", !(real && from_a_world && of_the_site(body.kind))),
        ("LN-2a", body.scope.transfer.is_some() == node.own.transfer),
        ("LN-4", body.observation == node.own.observation),
        (
            "LN-5",
            body.pilot_tenant.iter().collect::<BTreeSet<_>>() == tenants
                && (tenants.len() == 1 || !lanes.contains(&EvidenceLane::PilotObserved)),
        ),
    ];
    let broken = holds.into_iter().filter(|(_, holds)| !holds);
    broken.map(|(law, _)| law).collect()
}

/// What is known before the crate is asked: may a claim with this origin and these inputs be built?
fn allowed(all: &[Node], own: &Own, computed: bool, from: &[(EdgeKind, usize)]) -> bool {
    let along = |edges: &[EdgeKind]| -> Vec<&Node> {
        let mut nodes = Vec::new();
        for (_, j) in from.iter().filter(|(edge, _)| edges.contains(edge)) {
            nodes.extend(reach(all, *j, edges).into_iter().map(|j| &all[j]));
        }
        nodes
    };
    let mut lanes: Vec<EvidenceLane> = along(&LANES).iter().map(|n| n.own.lane).collect();
    lanes.push(own.lane);
    let mut tenants: BTreeSet<TenantId> = along(&EdgeKind::ALL)
        .iter()
        .filter_map(|n| n.own.tenant.clone())
        .collect();
    tenants.extend(own.tenant.clone());
    let trains = |(edge, _): &(EdgeKind, usize)| {
        matches!(edge, EdgeKind::ModelTraining | EdgeKind::Calibration)
    };
    let of_a_world = |(edge, j): &(EdgeKind, usize)| {
        matches!(
            edge,
            EdgeKind::NumericDependency | EdgeKind::ObservationSupport
        ) && !all[*j].own.world.is_real()
    };
    let real = own.world.is_real();
    !(along(&EVIDENCE).iter().any(|n| n.own.refused)
        || (computed && (from.iter().any(trains) || along(&EVIDENCE).is_empty()))
        || (real && from.iter().any(of_a_world))
        || (real && of_the_site(own.kind) && lanes.iter().any(|lane| lane.is_world_lane()))
        || tenants.len() > 1
        || (lanes.contains(&EvidenceLane::PilotObserved) && tenants.is_empty()))
}

/// The labels, built once.
struct Labels {
    rights: Vec<RightsLabel>,
    here: TransferValidation,
    elsewhere: TransferValidation,
    refusal: Refusal,
}

/// Makes a claim up, asks for it, and adds it to the history if there is such a claim. The crate has to agree with `allowed`.
fn add(all: &mut Vec<Node>, random: &mut Random, labels: &Labels) {
    let mut from: Vec<(EdgeKind, usize)> = Vec::new();
    let computed = !all.is_empty() && random.one_in(2);
    let modelled = !computed && random.one_in(2);
    if computed || (modelled && !all.is_empty()) {
        for _ in 0..=random.below(3) {
            // Mostly the edges that carry evidence.
            let edge = if random.one_in(3) {
                random.of(&EdgeKind::ALL)
            } else {
                random.of(&EVIDENCE[..2])
            };
            from.push((edge, random.below(all.len())));
        }
    }
    let world = match random.below(8) {
        0 => SubjectWorld::Archetype("PADD3-COKER".into()),
        1 => SubjectWorld::Synthetic("world-7".into()),
        _ => real(),
    };
    let lane = match &world {
        SubjectWorld::Archetype(_) => EvidenceLane::ArchetypeSimulated,
        SubjectWorld::Synthetic(_) => EvidenceLane::SyntheticTruth,
        SubjectWorld::Real(_) if random.one_in(2) => EvidenceLane::PublicObserved,
        SubjectWorld::Real(_) => random.of(&EvidenceLane::ALL),
    };
    let named = lane == EvidenceLane::PilotObserved && !random.one_in(8);
    let tenant = named.then(|| TenantId::parse(random.of(&["pilot-1", "pilot-1", "pilot-2"])));
    let mut own = Own {
        class: EvidenceClass::Derived,
        kind: ClaimKind::Forecast,
        world,
        lane,
        state: STATES[random.below(3) * random.below(4)],
        rights: random.of(&labels.rights),
        tenant: tenant.map(Result::unwrap),
        observation: None,
        refused: random.one_in(16),
        calibrated: false,
        transfer: false,
    };
    let (subject, pilot_tenant) = (own.world.clone(), own.tenant.clone());
    let lanes = LaneSet::singleton(lane);
    let parents = |all: &[Node]| -> Vec<Parent> {
        let parent = |(edge, j): &(EdgeKind, usize)| all[*j].claim.parent(*edge);
        from.iter().map(parent).collect()
    };
    let forecast = random.of(&[ClaimKind::Forecast, ClaimKind::Counterfactual]);
    let origin = if computed {
        // It takes its kind, its lanes and its tenant from its inputs, so it says nothing of the last two itself.
        let order = [
            ClaimKind::Counterfactual,
            ClaimKind::Forecast,
            ClaimKind::Observation,
            ClaimKind::AdministrativeRecord,
        ];
        let kinds: Vec<ClaimKind> = from
            .iter()
            .filter(|(edge, _)| EVIDENCE.contains(edge))
            .map(|(_, j)| all[*j].body.kind)
            .collect();
        let kind = order.into_iter().find(|kind| kinds.contains(kind));
        own.kind = kind.unwrap_or(ClaimKind::ArithmeticIdentity);
        own.tenant = None;
        if own.world.is_real() {
            let first = from.iter().find(|(edge, _)| EVIDENCE.contains(edge));
            own.lane = first.map_or(EvidenceLane::PublicObserved, |(_, j)| all[*j].own.lane);
        }
        let parents = parents(all);
        ClaimOrigin::DeterministicTransform { parents, subject }
    } else if modelled {
        own.class = EvidenceClass::ModelledUncalibrated;
        own.kind = forecast;
        let (inputs, kind) = (parents(all), forecast);
        ClaimOrigin::ModelKernel {
            inputs,
            subject,
            lanes,
            kind,
            pilot_tenant,
        }
    } else {
        own.kind = forecast;
        let kind = forecast;
        match random.below(8) {
            0 => {
                own.class = EvidenceClass::Assertion;
                own.kind = ClaimKind::Observation;
                let kind = own.kind;
                ClaimOrigin::UnreviewedAssertion {
                    subject,
                    lanes,
                    kind,
                    pilot_tenant,
                }
            }
            1 => {
                own.class = EvidenceClass::Assumed;
                ClaimOrigin::DeclaredPremise {
                    subject,
                    lanes,
                    kind,
                    pilot_tenant,
                }
            }
            2 => {
                own.class = EvidenceClass::Elicited;
                ClaimOrigin::Elicitation {
                    subject,
                    lanes,
                    kind,
                    pilot_tenant,
                }
            }
            3 => {
                let aoa: String = random.of(&["padd3-coker", "padd2-sour"]).into();
                own.class = EvidenceClass::Transferred { aoa: aoa.clone() };
                ClaimOrigin::Analogue {
                    aoa,
                    subject,
                    lanes,
                    kind,
                    pilot_tenant,
                }
            }
            _ => {
                own.class = EvidenceClass::Measured;
                own.kind = ClaimKind::Observation;
                let classes = EventObservationClass::ALL.map(Some);
                own.observation = random.one_in(2).then(|| random.of(&classes)).flatten();
                ClaimOrigin::InstrumentOrLabQa {
                    record: digest("bench sheet"),
                    lane,
                    subject,
                    observation_class: own.observation,
                    pilot_tenant,
                }
            }
        }
    };

    // Half of the forecasts for the site ask for a validation: a current one or an expired one, for this unit or another.
    let mut statement = says(if own.refused {
        Representation::Refused(labels.refusal.clone())
    } else {
        number(i64::try_from(all.len()).unwrap())
    });
    let mut citation = None;
    if modelled && own.world.is_real() && random.one_in(2) {
        let (current, covered) = (!random.one_in(4), !random.one_in(4));
        let mut request = request(if current { 100 } else { 900 });
        request.kind = own.kind;
        statement.time = request.at.clone();
        let validation = if covered {
            &labels.here
        } else {
            &labels.elsewhere
        };
        citation = validation.admits(&request, &[]).ok();
        own.transfer = current && covered;
        assert_eq!(citation.is_some(), own.transfer);
    }
    statement.epistemic = own.state;
    statement.rights = own.rights.clone();
    let signed = random.one_in(8).then(|| {
        let mut signed = statement.clone();
        signed.authority = "Attested: laboratory supervisor".into();
        Claim::from_origin(origin.clone(), signed, citation.as_ref(), &Store::default())
    });
    let built = Claim::from_origin(origin, statement, citation.as_ref(), &Store::default());
    assert_eq!(
        built.is_ok(),
        allowed(all, &own, computed, &from),
        "{built:?} of {own:?} from {from:?}"
    );
    let Ok(mut claim) = built else { return };
    // NL-3: whoever signs it, all but the authority is the same.
    if let Some(signed) = signed {
        let mut same = signed.unwrap().body().clone();
        same.authority = claim.body().authority.clone();
        assert_eq!(same, *claim.body());
    }
    // Some models were calibrated before they went into this history.
    if modelled && from.is_empty() && random.one_in(3) {
        claim = calibrated(&claim);
        own.calibrated = true;
        own.class = EvidenceClass::ModelledCalibrated;
    }
    all.push(Node {
        own,
        from,
        body: claim.body().clone(),
        colour: claim.color(),
        eligible: claim.gate_eligible_for_site_claim(),
        claim,
    });
}

/// Breaks this law at this claim, if the claim gives occasion to.
fn plant(all: &mut [Node], i: usize, law: &str) -> bool {
    let refused = all[..i].iter().position(|node| node.own.refused);
    let has_input = reach(all, i, &EVIDENCE).len() > 1;
    let node = &mut all[i];
    let body = &mut node.body;
    let best = EvidenceFloor::singleton(EvidenceClass::Measured);
    let world = body.lanes.contains_world_lane();
    let real = body.subject_world.is_real();
    let occasion = match law {
        "NL-1" => has_input,
        "NL-2" => body.evidence != best,
        "NL-4" => body.scope.calibration.is_none(),
        "NL-5" => body.epistemic != EpistemicTag::Known,
        "NL-6" => refused.is_some(),
        "NL-7" => body.rights != RightsLabel::default(),
        "LN-1" => world,
        "LN-2" => world && real && !of_the_site(body.kind),
        "LN-2a" => world && real && body.scope.transfer.is_none(),
        "LN-4" => body.observation != Some(EventObservationClass::ObservedRegulatorOrSatellite),
        "LN-5" => body.pilot_tenant.is_some(),
        _ => unreachable!("{law}"),
    };
    if !occasion {
        return false;
    }
    match law {
        "NL-1" => node.colour = ClaimColor::Verified,
        "NL-2" => body.evidence = best,
        "NL-4" => body.scope.calibration = Some(digest("calibration record")),
        "NL-5" => body.epistemic = EpistemicTag::Known,
        "NL-6" => node
            .from
            .push((EdgeKind::NumericDependency, refused.unwrap())),
        "NL-7" => body.rights = RightsLabel::default(),
        "LN-1" => body.lanes = LaneSet::singleton(EvidenceLane::PublicObserved),
        "LN-2" => body.kind = ClaimKind::Observation,
        "LN-2a" => body.scope.transfer = Some(digest("validation")),
        "LN-4" => {
            body.observation = Some(EventObservationClass::ObservedRegulatorOrSatellite);
        }
        _ => body.pilot_tenant = None,
    }
    true
}

const PLANTED: [&str; 11] = [
    "NL-1", "NL-2", "NL-4", "NL-5", "NL-6", "NL-7", "LN-1", "LN-2", "LN-2a", "LN-4", "LN-5",
];

/// Counts of one part of the histories: claims, claims refused, claims for the gate, and planted defects by law.
#[derive(Default)]
struct Counts {
    claims: u64,
    refused: u64,
    eligible: u64,
    planted: BTreeMap<&'static str, u64>,
}

fn histories(numbers: impl Iterator<Item = u64>, labels: &Labels) -> Counts {
    let mut counts = Counts::default();
    for history in numbers {
        let mut random = Random(SEED ^ history.wrapping_mul(0xd134_2543_de82_ef95));
        let (mut all, tries) = (Vec::new(), 3 + random.below(6));
        for _ in 0..tries {
            add(&mut all, &mut random, labels);
        }
        counts.claims += all.len() as u64;
        counts.refused += (tries - all.len()) as u64;
        for (i, node) in all.iter().enumerate() {
            let broken = broken(&all, i);
            assert!(
                broken.is_empty(),
                "history {history}, claim {i} breaks {broken:?}: {all:#?}"
            );
            counts.eligible += u64::from(node.eligible);
        }
        // One defect at the first claim that gives occasion to it, from a random one on.
        let law = PLANTED[usize::try_from(history % 11).unwrap()];
        let start = random.below(all.len().max(1));
        let claims = (start..all.len()).chain(0..start);
        let honest: Vec<Claim<Value>> = all.iter().map(|node| node.claim.clone()).collect();
        for i in claims {
            if !plant(&mut all, i, law) {
                continue;
            }
            assert!(
                broken(&all, i).contains(law),
                "history {history}: nobody saw that claim {i} breaks {law}"
            );
            // Sent back in, it is refused, or it is taken as the bare word of a stranger.
            let body = &all[i].body;
            if *body != *honest[i].body() {
                let back: Built = Claim::from_wire(&send(body), &Store::with(&honest));
                assert!(
                    back.is_err() || back.is_ok_and(|claim| !claim.gate_eligible_for_site_claim()),
                    "history {history}: claim {i} came back with {law} broken"
                );
            }
            *counts.planted.entry(law).or_default() += 1;
            break;
        }
    }
    counts
}

#[test]
fn po_ret_01_no_random_history_breaks_a_law() {
    let labels = Labels {
        rights: vec![
            RightsLabel::default(),
            RightsLabel::default(),
            rights("pilot-1", "wall-mnpi", "attribution"),
            rights("pilot-2", "wall-trading", "no-raw-redistribution"),
        ],
        here: validation(&["FCC-1"]),
        elsewhere: validation(&["COKER-1"]),
        refusal: Refusal::new(106, None, "forl-thermo-bridge", "outside the box".into()).unwrap(),
    };
    let labels = &labels;
    let parts: Vec<Counts> = std::thread::scope(|scope| {
        let part = |k| scope.spawn(move || histories((k..HISTORIES).step_by(8), labels));
        let running: Vec<_> = (0..8).map(part).collect();
        running.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let sum = |of: fn(&Counts) -> u64| parts.iter().map(of).sum::<u64>();
    let planted: BTreeMap<&str, u64> = PLANTED
        .into_iter()
        .map(|law| {
            (
                law,
                parts.iter().filter_map(|part| part.planted.get(law)).sum(),
            )
        })
        .collect();
    let (claims, refused) = (sum(|c| c.claims), sum(|c| c.refused));
    let eligible = sum(|c| c.eligible);
    println!(
        "HISTORIES {{\"histories\": {HISTORIES}, \"seed\": \"{SEED:#x}\", \"claims\": {claims}, \"refused\": {refused}, \
         \"eligible\": {eligible}, \"planted_and_named\": {planted:?}}}"
    );
    // The histories are rich enough to mean something: every law was broken and named a thousand times or more.
    assert!(claims > 300_000 && refused > 50_000 && eligible > 50_000);
    assert!(planted.values().all(|n| *n > 1_000), "{planted:?}");
}
