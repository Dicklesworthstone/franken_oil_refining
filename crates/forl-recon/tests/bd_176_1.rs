//! BD-176.1: the reconciliation engine as it was lifted from `fmine-recon@a99a6eccb5`. That it still gives mining's own answers is the business of
//! `bd_176_1_upstream.rs`, which is mining's test file. Here stand the two golden vectors as the plan prints them, the codes, where the code comes from, and what
//! FORL changed: a declared budget of work in place of a fixed size.

use forl_recon::base::{
    det,
    hash::{blake3_hash, sha256},
};
use forl_recon::bias::{FactorMultiplierAttempt, refuse_factor_multiplier_application};
use forl_recon::bilinear::{
    BilinearFlowRequest, BilinearStreamObservation, GradeValue, ObservedGrade, ObservedScalar,
    reconcile_bilinear_flow,
};
use forl_recon::codes::{Refusal, RefusalCode};
use forl_recon::graph::{FlowGraph, FlowNode, FlowStream, NodeClass};
use forl_recon::linear::{
    BiasIdentifiabilityReport, BiasIdentifiabilityRequest, BiasLinearObservation, BiasPriorSpec,
    ExtensiveChannel, LinearReconResult, MeasuredVariable, NamedLinearConstraint,
    NamedLinearRequest, VariableKey, analyze_bias_identifiability, reconcile_named_system,
    require_identifiable_attribution,
};
use forl_recon::{Budget, ReconError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn key(name: &str) -> VariableKey {
    VariableKey::Named {
        name: name.to_owned(),
        channel: ExtensiveChannel::DryMass,
    }
}

/// Its name, its value and its standard deviation.
type Meter = (String, f64, f64);

/// The balances name the meters.
fn reconcile(
    meters: &[Meter],
    balances: &[Vec<(String, f64)>],
    budget: Option<u64>,
) -> Result<LinearReconResult, ReconError> {
    let measurements = meters
        .iter()
        .map(|(name, observed, std_dev)| MeasuredVariable {
            key: key(name),
            observed: *observed,
            std_dev: *std_dev,
        });
    let constraints = balances
        .iter()
        .enumerate()
        .map(|(i, terms)| NamedLinearConstraint {
            label: format!("balance {i}"),
            terms: terms
                .iter()
                .map(|(name, factor)| (key(name), *factor))
                .collect(),
            target: 0.0,
        });
    reconcile_named_system(&NamedLinearRequest {
        measurements: measurements.collect(),
        off_diagonal_covariances: Vec::new(),
        constraints: constraints.collect(),
        budget: budget.map(|multiplications| Budget { multiplications }),
    })
}

fn named(rows: &[(&str, f64)]) -> Vec<(String, f64)> {
    rows.iter()
        .map(|(name, factor)| ((*name).to_owned(), *factor))
        .collect()
}

/// A month at a mill: what the trucks brought is what the mill took and what the stockpile grew by.
#[test]
fn gb24_exact() {
    let meters = [
        ("trucks".to_owned(), 1_000_000.0, 30_000.0),
        ("mill".to_owned(), 960_000.0, 9_600.0),
        ("stockpile".to_owned(), 25_000.0, 15_000.0),
    ];
    let balance = [named(&[
        ("trucks", 1.0),
        ("mill", -1.0),
        ("stockpile", -1.0),
    ])];
    let result = reconcile(&meters, &balance, Some(1_000)).unwrap();
    for (name, printed) in [
        ("trucks", 988_909.0),
        ("mill", 961_136.0),
        ("stockpile", 27_773.0),
    ] {
        let found = result.estimate_for(&key(name)).unwrap();
        assert_eq!(found.round(), printed, "{name}");
    }
    assert_eq!((result.chi_square * 1_000.0).round(), 185.0);
    // By hand: 15,000 t are missing, and the variances add up to 1.21716e9 t².
    let missing = 15_000.0;
    let variance = 9.0e8 + 9.216e7 + 2.25e8;
    assert!((result.chi_square - missing * missing / variance).abs() < 1e-12);
    let trucks = 1_000_000.0 - missing * 9.0e8 / variance;
    assert!((result.estimate_for(&key("trucks")).unwrap() - trucks).abs() < 1e-6);
}

/// A model that says 9.6% too much, and two meters that may be to blame.
fn two_suspects(audited: bool) -> BiasIdentifiabilityReport {
    let prior = |name: &str| BiasPriorSpec {
        name: name.to_owned(),
        prior_mean: 0.0,
        prior_sd: 5.0,
    };
    let seen = |label: &str, design_row: [f64; 2], observed, obs_sd| BiasLinearObservation {
        label: label.to_owned(),
        design_row: design_row.to_vec(),
        observed,
        obs_sd,
    };
    let mut observations = vec![seen("ratio", [1.0, -1.0], -9.6, 1.5)];
    if audited {
        observations.push(seen("audit of the mill", [0.0, 1.0], 1.0, 2.0));
    }
    analyze_bias_identifiability(&BiasIdentifiabilityRequest {
        priors: vec![prior("b_gc"), prior("b_mill")],
        observations,
        determined_contrast: Some(("b_gc - b_mill".to_owned(), vec![1.0, -1.0])),
        confidence_level: 0.95,
    })
    .unwrap()
}

/// As it is printed: one decimal.
fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[test]
fn gb25_refuses_205() {
    let report = two_suspects(false);
    let [gc, mill] = &report.estimates[..] else {
        panic!("two suspects")
    };
    assert_eq!(
        (tenths(gc.posterior_mean), tenths(gc.posterior_sd)),
        (-4.6, 3.6)
    );
    assert_eq!(
        (tenths(mill.posterior_mean), tenths(mill.posterior_sd)),
        (4.6, 3.6)
    );
    let (_, _, correlation) = &report.confounded_pairs[0];
    assert_eq!((correlation * 100.0).round(), 92.0);

    let refusal = require_identifiable_attribution(&report)
        .unwrap_err()
        .to_refusal();
    assert_eq!(refusal.code, "FORL-REF-205");
    let registered = refusal.registered().unwrap();
    assert_eq!(registered.key(), "reconciliation_unidentifiable");
    // What the two together are off by is known well, and the refusal does not take that away.
    let together = report.determined_contrast.unwrap();
    assert!(
        (together.mean + 9.19).abs() < 0.01 && together.sd < 1.5,
        "{together:?}"
    );
}

#[test]
fn gb25_post_audit() {
    let report = two_suspects(true);
    require_identifiable_attribution(&report).unwrap();
    let gc = &report.estimates[0];
    assert_eq!(
        (tenths(gc.posterior_mean), tenths(gc.posterior_sd)),
        (-7.1, 2.2)
    );
    assert!(gc.excludes_zero);
}

/// The table of §27.9, each code with its exit from the catalogue, and the two codes that only FORL needs.
#[test]
fn code_map_complete() {
    use RefusalCode as Code;
    let table = [
        (Code::Conservation101, 210, 3),
        (Code::SupportMismatch102, 201, 3),
        (Code::NonAdditiveAverage103, 114, 3),
        (Code::NonIdentifiableAttribution104, 205, 3),
        (Code::UndeclaredUnitBasisOrTz107, 506, 5),
        (Code::OutsidePhysicalDomain109, 115, 3),
        (Code::NoClaimInDomain201, 201, 3),
        (Code::NumericalCertificateFailed207, 107, 3),
        (Code::DigestMismatch505, 505, 8),
        (Code::BudgetExhausted, 903, 4),
        (Code::BudgetUndeclared, 919, 2),
    ];
    assert_eq!(table.map(|(code, ..)| code), Code::ALL);
    for (code, number, exit) in table {
        let refusal = Refusal::new(code, "why");
        assert_eq!(refusal.to_string(), format!("FORL-REF-{number}: why"));
        let registered = refusal.registered().unwrap();
        assert_eq!(registered.code().value(), number);
        assert_eq!(registered.exit().value(), exit, "{number}");
    }

    // A refusal of each kind that the lifted code makes, none of which names a code of mining's.
    let plug = refuse_factor_multiplier_application(&FactorMultiplierAttempt {
        target_context: "next month".to_owned(),
        factor_name: "F2".to_owned(),
        multiplier: 0.9,
    });
    let said = [
        plug.unwrap_err(),
        reconcile(&[], &[], Some(1)).unwrap_err(),
        reconcile(
            &[("a".to_owned(), 1.0, -1.0)],
            &[named(&[("a", 1.0)])],
            Some(1_000),
        )
        .unwrap_err(),
    ];
    let codes = said.map(|error| {
        let refusal = error.to_refusal();
        assert!(
            !format!("{refusal} {error}").contains("FMINE"),
            "{refusal} {error}"
        );
        refusal.code
    });
    assert_eq!(codes, ["FORL-REF-115", "FORL-REF-201", "FORL-REF-115"]);
}

#[test]
fn no_fmine_numerics_or_flow() {
    for path in ["Cargo.lock", "crates/forl-recon/Cargo.toml"] {
        assert!(
            !read(path).contains("fmine"),
            "{path} names a crate of mining's"
        );
    }
}

/// One flow through many meters in a row: every two neighbours have to agree. What they then say is the mean of all, each weighted by its accuracy, which needs no
/// matrix. The chain is longer than mining's code would take.
fn chain(n: usize) -> (Vec<Meter>, Vec<Vec<(String, f64)>>) {
    let name = |i: usize| format!("meter {i:03}");
    let meter = |i: usize| {
        let sd = 1.0 + (i * 7 % 5) as f64;
        (name(i), 1_000.0 + (i * 13 % 11) as f64 - 5.0, sd)
    };
    let same = |i: usize| vec![(name(i), 1.0), (name(i + 1), -1.0)];
    ((0..n).map(meter).collect(), (0..n - 1).map(same).collect())
}

#[test]
fn cap_not_carried_over_known_answer() {
    let (meters, balances) = chain(150);
    assert!(meters.len() > 128 && balances.len() > 64);
    let result = reconcile(&meters, &balances, Some(40_000_000)).unwrap();
    let weight: f64 = meters.iter().map(|(_, _, sd)| 1.0 / (sd * sd)).sum();
    let mean = meters.iter().map(|(_, v, sd)| v / (sd * sd)).sum::<f64>() / weight;
    let chi_square: f64 = meters
        .iter()
        .map(|(_, v, sd)| ((v - mean) / sd).powi(2))
        .sum();
    assert_eq!(result.estimates.len(), 150);
    for (estimate, sd) in result.estimates.iter().zip(&result.posterior_std_devs) {
        assert!((estimate - mean).abs() < 1e-9 * mean, "{estimate} {mean}");
        assert!((sd - weight.sqrt().recip()).abs() < 1e-9, "{sd}");
    }
    assert!((result.chi_square - chi_square).abs() < 1e-8 * chi_square);
    assert_eq!(result.degrees_of_freedom, 149);
    let solve = result.solve;
    assert_eq!(
        (solve.observations, solve.constraints, solve.backend),
        (150, 149, "dense LDL^T")
    );
    println!(
        "case {{\"observations\": 150, \"balances\": 149, \"multiplications\": {}}}",
        solve.multiplications
    );
}

#[test]
fn over_budget_903() {
    let (meters, balances) = chain(150);
    let needed = reconcile(&meters, &balances, Some(u64::MAX))
        .unwrap()
        .solve
        .multiplications;
    assert!(reconcile(&meters, &balances, Some(needed)).is_ok());
    let error = reconcile(&meters, &balances, Some(needed - 1)).unwrap_err();
    let refusal = error.to_refusal();
    assert_eq!(refusal.code, "FORL-REF-903");
    for said in [
        "150 observations",
        "149 balances",
        "dense LDL^T",
        &needed.to_string(),
    ] {
        assert!(refusal.what.contains(said), "{said}: {}", refusal.what);
    }
    let error = reconcile(&meters, &balances, None).unwrap_err();
    assert_eq!(error.to_refusal().code, "FORL-REF-919");
    // 2 n³ + 4 n² m + 2 n m² + m³, which is more than 32 bits hold.
    let declared = Some(Budget {
        multiplications: u64::from(u32::MAX),
    });
    let refused = Budget::admit(declared, 2_000, 1_000, 1).unwrap_err();
    assert_eq!(refused.code, "FORL-REF-903");
    assert!(refused.what.contains("37000000000"), "{}", refused.what);
    // A size that no number of multiplications can hold is refused too, and nothing overflows.
    let refused = Budget::admit(
        Some(Budget {
            multiplications: u64::MAX,
        }),
        usize::MAX,
        usize::MAX,
        usize::MAX,
    );
    assert_eq!(refused.unwrap_err().code, "FORL-REF-903");
}

/// A mill that makes a concentrate and tailings out of its feed, weighed and assayed for copper.
fn mill_with_grades(max_iterations: usize, budget: Option<u64>) -> Result<(f64, u64), ReconError> {
    let node = |id: &str, class| FlowNode::new(id, id, class, false, None);
    let stream = |id: &str, from: &str, to: &str| FlowStream::new(id, from, to, false, ["Cu"]);
    let nodes = vec![
        node("bin", NodeClass::Transport)?,
        node("mill", NodeClass::PlantUnit)?,
        node("concentrate", NodeClass::ProductMarket)?,
        node("tailings", NodeClass::WasteAndTailings)?,
    ];
    let streams = vec![
        stream("feed", "bin", "mill")?,
        stream("good", "mill", "concentrate")?,
        stream("rest", "mill", "tailings")?,
    ];
    let graph = FlowGraph::build(nodes, streams)?;
    let seen = |id: &str, tonnes: f64, percent: f64| BilinearStreamObservation {
        stream_id: id.to_owned(),
        dry_mass: Some(ObservedScalar {
            observed: tonnes,
            std_dev: 0.01 * tonnes,
        }),
        element_grades: BTreeMap::from([(
            "Cu".to_owned(),
            ObservedGrade {
                grade: GradeValue::Percent(percent),
                std_dev: GradeValue::Percent(0.02 * percent),
            },
        )]),
    };
    let result = reconcile_bilinear_flow(&BilinearFlowRequest {
        graph: &graph,
        elements: vec!["Cu".to_owned()],
        stream_observations: vec![
            seen("feed", 1_000.0, 1.0),
            seen("good", 40.0, 22.0),
            seen("rest", 950.0, 0.1),
        ],
        observation_correlations: Vec::new(),
        max_iterations,
        relative_closure_tolerance: 1e-10,
        budget: budget.map(|multiplications| Budget { multiplications }),
    })?;
    let mass = |id: &str| result.streams[id].dry_mass;
    Ok((
        mass("feed") - mass("good") - mass("rest"),
        result.solve.multiplications,
    ))
}

/// A search that may go round 64 times has to be able to pay for 64 rounds before the first.
#[test]
fn a_search_pays_for_every_round_it_may_take() {
    let (open, sixty_four) = mill_with_grades(64, Some(u64::MAX)).unwrap();
    assert!(open.abs() < 1e-6, "{open}");
    let (_, thirty_two) = mill_with_grades(32, Some(u64::MAX)).unwrap();
    assert!(
        sixty_four > thirty_two + thirty_two / 2,
        "{sixty_four} {thirty_two}"
    );
    assert!(mill_with_grades(64, Some(sixty_four)).is_ok());
    for (budget, code) in [
        (Some(sixty_four - 1), "FORL-REF-903"),
        (None, "FORL-REF-919"),
    ] {
        let error = mill_with_grades(64, budget).unwrap_err();
        assert_eq!(error.to_refusal().code, code);
    }
}

/// What FORL wrote or took over in parts, against published values.
#[test]
fn digests_and_the_normal_law_are_the_published_ones() {
    let sha = sha256(b"abc").to_string(); // FIPS 180-4, its first example
    assert_eq!(
        sha,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let blake = blake3_hash(b"").to_string(); // BLAKE3's own test vectors
    assert_eq!(
        blake,
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    // One number of each branch, from tables of the normal law.
    for (p, z) in [
        (0.975, 1.959_963_985),
        (0.001, -3.090_232_306),
        (0.999, 3.090_232_306),
    ] {
        assert!((det::norm_ppf(p) - z).abs() < 1e-8, "{p}");
        assert!((det::norm_cdf(z) - p).abs() < 1e-9, "{p}");
    }
}

/// A row of `registries/lifts.toml`, and its file as mining has it: the declared changes, taken back.
fn taken_back(
    row: &toml::Value,
    renames: &[(String, String)],
    read: &dyn Fn(&str) -> String,
) -> Result<String, String> {
    let text = |key: &str| row.get(key).and_then(toml::Value::as_str);
    // The first two lines are the head that the lift put there.
    let body = |path: &str| {
        let whole = read(path);
        let (_, rest) = whole.split_once('\n').unwrap_or_default();
        rest.split_once('\n').unwrap_or_default().1.to_owned()
    };
    let mut file = body(text("file").unwrap());
    if let Some(tests) = text("tests") {
        let (before, _) = file
            .split_once("#[cfg(test)]\n#[path = ")
            .ok_or("its tests are not where they were put")?;
        let tests = body(tests);
        let tests = tests
            .strip_prefix("use super::*;\n\n")
            .ok_or("the tests begin otherwise")?;
        file = format!("{before}#[cfg(test)]\n{tests}");
    }
    let list = |key: &str| {
        row.get(key)
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
    };
    let added: Vec<&str> = list("added").filter_map(toml::Value::as_str).collect();
    if !added.is_empty() {
        let lines = file
            .split('\n')
            .filter(|line| !added.contains(&line.trim()));
        file = lines.collect::<Vec<_>>().join("\n");
    }
    for swap in list("swap") {
        let (old, new) = (
            swap["upstream"].as_str().unwrap(),
            swap["here"].as_str().unwrap(),
        );
        if file.matches(new).count() != 1 {
            return Err(format!("{} places say:\n{new}", file.matches(new).count()));
        }
        file = file.replace(new, old);
    }
    if row.get("renames").and_then(toml::Value::as_bool) != Some(false) {
        for (old, new) in renames.iter().rev() {
            file = file.replace(new, old);
        }
    }
    Ok(file)
}

#[test]
fn upstream_diff() {
    let table: toml::Value = toml::from_str(&read("registries/lifts.toml")).unwrap();
    let both = |row: &toml::Value| {
        let text = |key: &str| row[key].as_str().unwrap().to_owned();
        (text("upstream"), text("here"))
    };
    let renames: Vec<_> = table["rename"]
        .as_array()
        .unwrap()
        .iter()
        .map(both)
        .collect();
    let rows: Vec<&toml::Value> = table["lift"].as_array().unwrap().iter().collect();
    assert_eq!(rows.len(), 18);
    let same = |row: &toml::Value, read: &dyn Fn(&str) -> String| {
        let digest = |text: String| forl_types::Digest32::of_content(text.as_bytes()).to_string();
        taken_back(row, &renames, read).map(digest)
            == Ok(row["digest"].as_str().unwrap().replace("blake3:", ""))
    };
    let mut lines = BTreeMap::new();
    for row in rows {
        let file = row["file"].as_str().unwrap();
        assert!(
            same(row, &read),
            "{file} is more than the declared changes away from its origin"
        );
        // One letter more, anywhere below the head, is a change that nobody declared.
        let more = |path: &str| {
            let text = read(path);
            if path != file {
                return text;
            }
            let at = text
                .match_indices('\n')
                .nth(text.lines().count() / 2)
                .unwrap()
                .0;
            format!("{}~{}", &text[..at], &text[at..])
        };
        assert!(!same(row, &more), "{file} may change without notice");
        lines.insert(file, read(file).lines().count());
    }
    println!(
        "case {{\"lifted_files\": {}, \"lines\": {}}}",
        lines.len(),
        lines.values().sum::<usize>()
    );
}
