//! What holds the refinery back in its usual hour (BD-111).

use forl_archetype::choice::{Built, refusal};
use forl_archetype::limits::{Origin, PlantLimit, nearest};
use forl_archetype::planner;
use forl_archetype::site::refinery::{self, Basis, Site};
use forl_archetype::site::{self, alkylation, isomerization, own_gas, polymerization, vectors};
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{UnitCardRef, UnitId};
use forl_unitops::kind::UnitKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const USUAL: [u32; 3] = [1000; 3];

struct Usual {
    basis: Basis,
    site: Site,
    told: Vec<PlantLimit>,
    /// Of every unit in the balance, by its receipt.
    cards: BTreeMap<UnitId, UnitCardRef>,
}

/// All tests look at one hour.
fn usual() -> &'static Usual {
    static USUAL_HOUR: OnceLock<Usual> = OnceLock::new();
    USUAL_HOUR.get_or_init(|| {
        let built = Built::for_leona().expect("the usual hour settles");
        let (basis, site) = built.takes(0).expect("Leona alone");
        let told = nearest(&basis, &site, USUAL).expect("the usual hour settles");
        let cards = cards_of(&basis, &site);
        Usual {
            basis,
            site,
            told,
            cards,
        }
    })
}

fn cards_of(basis: &Basis, site: &Site) -> BTreeMap<UnitId, UnitCardRef> {
    let whole = site::run_in(basis, forl_archetype::choice::hour(USUAL), site);
    let whole = whole.map_err(refusal).expect("the usual hour settles");
    let own = own_gas::run(basis, &whole, &site::parted(basis, &whole)).map_err(refusal);
    let own = own.expect("its gas burns");
    let results = [
        &whole.first,
        &whole.rest.result,
        &*whole.rest.columns,
        &whole.rest.fire,
        &own.washed,
        &own.burnt,
        &own.naphtha.ledger,
    ];
    let units = results.iter().flat_map(|result| &result.receipt.units);
    units
        .map(|(unit, receipt)| (unit.clone(), receipt.energy().card.clone()))
        .collect()
}

fn name(one: &PlantLimit) -> String {
    let unit = one.unit.as_ref().map_or("shared", |unit| unit.as_str());
    format!("{unit} {}", one.used.name)
}

/// A unit that only mixes, or that divides by a fixed rule, has nothing that can stop it. Every other unit tells of at least one limit.
#[test]
fn every_unit_but_mixers_and_splitters_tells_what_can_stop_it() {
    let Usual { told, cards, .. } = usual();
    let units: BTreeSet<_> = cards.keys().collect();
    let tell: BTreeSet<_> = told.iter().filter_map(|one| one.unit.as_ref()).collect();
    for one in told {
        println!(
            "told {} ({}): {} {} of {:?}, room {:.3}",
            name(one),
            one.used.origin.as_str(),
            one.used.variable,
            one.used.value(),
            one.used.supported(),
            one.used.room()
        );
    }
    let silent: Vec<_> = units
        .difference(&tell)
        .map(|unit| unit.as_str().trim_start_matches("refinery/"))
        .collect();
    println!("silent {silent:?}");
    assert_eq!(silent, SILENT, "these tell nothing");
}

/// Six mixers, three splitters, the step that sets the oil in a gas aside before the absorber, and two drums that part gas from liquid perfectly and may give
/// away any heat.
const SILENT: [&str; 12] = [
    "BURNERS-1",
    "DIESELS-1",
    "FUELGAS-1",
    "GASOILS-1",
    "HTGAS-1",
    "HTSEP-1",
    "KNOCKOUT-1",
    "NAPHTHA-1",
    "OILVAPOR-1",
    "PURGE-1",
    "REFOIL-1",
    "REFSPLIT-1",
];

/// The receipts name `registries/unit_cards.toml`, for every unit that is one of the plan's 25 kinds, and no row there is without a unit. Some units stand
/// alone and not in the refinery, and `tests/bd_119.rs` runs each of them.
#[test]
fn every_unit_of_a_kind_runs_on_a_card_of_the_table() {
    let mut used = BTreeSet::new();
    for (unit, card) in &usual().cards {
        let Some(kind) = UnitKind::of_card(&card.id) else {
            continue;
        };
        let row = refinery::cards().get(card.id.as_str());
        let row = row.unwrap_or_else(|error| panic!("{}: {error}", unit.as_str()));
        assert_eq!(row.kind(), kind);
        // The kernel has bound the row to the unit's own sizes.
        assert_ne!(row.card().digest, card.digest, "{}", unit.as_str());
        println!("{} {}", unit.as_str(), card.id.as_str());
        used.insert(card.id.as_str());
    }
    let all = refinery::cards().all().iter();
    let all: BTreeSet<_> = all.map(|one| one.card().id.as_str()).collect();
    let mut alone = BTreeSet::from(vectors::CARDS);
    alone.extend([alkylation::CARD, isomerization::CARD, polymerization::CARD]);
    // And these are what a planner has of the refinery's own units.
    alone.extend(planner::CARDS);
    assert!(used.is_disjoint(&alone));
    assert_eq!(&used | &alone, all);
}

#[test]
fn nothing_that_runs_is_beyond_its_limit_and_the_nearest_stands_first() {
    let Usual { told, .. } = usual();
    for one in told {
        assert!(one.used.holds(), "{one:?}");
        assert!((0.0..=1.0).contains(&one.used.room()), "{one:?}");
    }
    assert!(told.is_sorted_by(|a, b| a.used.room() <= b.used.room()));
    let mut names: Vec<_> = told.iter().map(|one| (name(one), one.passport())).collect();
    let all = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all, "a limit stands twice");
    for origin in [Origin::Physical, Origin::ModelAssumption] {
        assert!(
            told.iter().any(|one| one.used.origin == origin),
            "{origin:?}"
        );
    }
}

/// The limit that the hydrotreater tells is the one that refuses it: a bed smaller by the room that is left still runs, and one a little smaller does not.
#[test]
fn a_limit_that_is_told_is_where_the_unit_refuses() {
    let Usual {
        basis, site, told, ..
    } = usual();
    let one = told
        .iter()
        .find(|one| name(one) == "refinery/HYDROTREATER-1 space-velocity")
        .expect("the hydrotreater tells of it");
    let [_, most] = one.used.supported();
    let whole = site::run_in(basis, forl_archetype::choice::hour(USUAL), site).expect("as before");
    let inlets = whole.rest.inlets("HYDROTREATER");
    let with = |share: f64| {
        let mut small = site.clone();
        small.bed.bed_m3 *= share;
        refinery::hydrotreater(basis, &small).evaluate_with_report(&basis.layout, &inlets, &[])
    };
    let left = one.used.value() / most;
    let run = with(left * (1.0 + 1e-9)).expect("it fits");
    let limits = run.output.limits.iter();
    let mut limits = limits.filter(|used| used.name == "space-velocity");
    assert!(limits.next().is_some_and(|used| used.room() < 1e-6));
    match with(left * (1.0 - 1e-9)) {
        Err(ModelError::OutsideRange {
            variable,
            supported,
            ..
        }) => {
            assert_eq!(
                (variable, supported),
                (one.used.variable, one.used.supported())
            );
        }
        other => panic!("{:?}", other.map(|run| run.lhsv_per_hour)),
    }
}
