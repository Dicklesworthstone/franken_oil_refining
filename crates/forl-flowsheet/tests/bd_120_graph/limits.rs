//! The plant's own limits stand in one list with those of its units (BD-111).

use super::utilities::{Duty, service};
use super::*;
use forl_flowsheet::network::limits::{LimitUse, Origin};
use forl_flowsheet::{FeedFloor, UtilityKind};

/// Kilograms in so many of the fixture's moles: one carbon and two hydrogens of 14 g, a micromole each.
fn kilograms(moles: i64) -> f64 {
    moles as f64 * 14e-9
}

#[test]
fn floor_capacity_and_shared_service_are_told_with_the_nearest_first() {
    let f = Fixture::new();
    let duty = Duty::new(&f, "heat", 90, 0);
    let mut unit = node("A", &duty);
    unit.max_feed_mass_fg = Some(400 * 14_000_000_000);
    let floor = FeedFloor {
        unit: id("A"),
        passport: PassportId::parse("PP-SITE-000001-CDU-1-minimum-charge").unwrap(),
        inlets: vec![0],
        minimum_mass_fg: 60 * 14_000_000_000,
    };
    let steam = service("steam", UtilityKind::Heating, &["A"], 100);
    let graph = f
        .graph(vec![unit], vec![], vec![port("A", 0)], vec![port("A", 0)])
        .unwrap()
        .with_feed_floors(vec![floor.clone()])
        .unwrap()
        .with_utility_capacities(vec![steam.clone()])
        .unwrap();
    let kernels = BTreeMap::from([(
        id("A"),
        &duty as &dyn UnitKernel<Error = NetworkKernelError>,
    )]);
    let feeds = BTreeMap::from([(port("A", 0), f.stream(100, 0))]);
    let state = FlowsheetState::default();
    let result = f
        .run(&graph, &state, &feeds, &kernels, 1, &mut Meter(10))
        .unwrap();

    let told = result.limits();
    let names: Vec<_> = told.iter().map(|one| one.used.name).collect();
    assert_eq!(names, ["service", "least-feed", "most-feed"]);
    // 90 of 100 J; 100 moles where 60 are the least, and 400 the most.
    for (one, room) in told.iter().zip([0.1, 40.0 / 60.0, 0.75]) {
        assert!((one.used.room() - room).abs() < 1e-12, "{one:?}");
        assert_eq!(one.used.origin, Origin::Physical);
        assert!(one.used.holds());
    }
    assert_eq!(told[0].unit, None);
    assert_eq!(told[0].passport(), Some(steam.passport));
    assert_eq!(told[1].unit, Some(id("A")));
    assert_eq!(told[1].passport(), Some(floor.passport));
    assert!((told[1].used.value() - kilograms(100)).abs() < 1e-20);
    assert!((told[2].used.supported()[1] - kilograms(400)).abs() < 1e-20);
}

/// What a unit says of itself arrives unchanged. It says it in its output, which is the run's own.
#[test]
fn a_units_own_limit_stands_among_those_of_the_plant() {
    struct Near(Duty);
    impl UnitKernel for Near {
        type Error = NetworkKernelError;

        fn spec(&self) -> &KernelSpec {
            self.0.spec()
        }

        fn evaluate(
            &self,
            layout: &ComponentLayout,
            inputs: &[ProcessStream],
            holdups: &[ProcessHoldup],
        ) -> Result<KernelOutput, Self::Error> {
            let mut output = self.0.evaluate(layout, inputs, holdups)?;
            output.limits = vec![LimitUse::of_model(
                "outlet",
                "outlet (K)",
                399.0,
                [300.0, 400.0],
            )];
            Ok(output)
        }
    }

    let f = Fixture::new();
    let [near, plain] = ["near", "plain"].map(|name| Duty::new(&f, name, 0, 0));
    let near = Near(near);
    let graph = f
        .graph(
            vec![node("A", &near), node("B", &plain)],
            vec![],
            vec![port("A", 0), port("B", 0)],
            vec![port("A", 0), port("B", 0)],
        )
        .unwrap();
    let kernels = BTreeMap::from([
        (
            id("A"),
            &near as &dyn UnitKernel<Error = NetworkKernelError>,
        ),
        (
            id("B"),
            &plain as &dyn UnitKernel<Error = NetworkKernelError>,
        ),
    ]);
    let feeds = BTreeMap::from([
        (port("A", 0), f.stream(1, 0)),
        (port("B", 0), f.stream(1, 0)),
    ]);
    let state = FlowsheetState::default();
    let result = f
        .run(&graph, &state, &feeds, &kernels, 1, &mut Meter(10))
        .unwrap();
    let told = result.limits();
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].unit, Some(id("A")));
    assert_eq!(told[0].used, result.units[&id("A")].limits[0]);
    assert!((told[0].used.room() - 0.02).abs() < 1e-12);
}
