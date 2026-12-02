use super::*;

fn graph_spec(f: &Fixture, units: Vec<UnitNode>, links: Vec<Link>) -> GraphSpec {
    GraphSpec {
        site: id("SITE"),
        closure_card: f.card("site-closure").unit_card().clone(),
        reference: f.reference,
        units,
        links,
        feeds: vec![],
        products: vec![],
    }
}

fn unit(f: &Fixture, name: &str, count: usize) -> UnitNode {
    UnitNode {
        id: id(name),
        spec: f.spec("tear-fixture", count, count, 0),
        max_feed_mass_fg: None,
    }
}

fn link(from: &str, from_port: usize, to: &str, to_port: usize) -> Link {
    Link {
        outlet: port(from, from_port),
        inlet: port(to, to_port),
        tear: false,
    }
}

fn overlapping_cycles(f: &Fixture) -> GraphSpec {
    graph_spec(
        f,
        vec![
            unit(f, "A", 2),
            unit(f, "B", 1),
            unit(f, "C", 2),
            unit(f, "D", 1),
            unit(f, "E", 1),
        ],
        vec![
            link("A", 0, "B", 0),
            link("B", 0, "C", 0),
            link("C", 0, "A", 0),
            link("A", 1, "D", 0),
            link("D", 0, "C", 1),
            link("C", 1, "A", 1),
            link("E", 0, "E", 0),
        ],
    )
}

#[test]
fn automatic_tears_break_overlapping_cycles_and_disconnected_self_loop() {
    let f = Fixture::new();
    let (graph, selection) = FlowsheetGraph::with_automatic_tears(overlapping_cycles(&f)).unwrap();
    assert!(selection.explicit.is_empty());
    assert_eq!(
        selection
            .automatic
            .iter()
            .map(|l| l.outlet.clone())
            .collect::<Vec<_>>(),
        vec![port("C", 0), port("C", 1), port("E", 0)]
    );
    assert!(selection.automatic.iter().all(|l| l.tear));
    assert_eq!(
        graph.evaluation_order(),
        &[id("A"), id("B"), id("D"), id("C"), id("E")]
    );
    assert_eq!(graph.tear_outlets().len(), 3);
}

#[test]
fn automatic_tears_and_graph_identity_ignore_input_order() {
    let f = Fixture::new();
    let (a, selection_a) = FlowsheetGraph::with_automatic_tears(overlapping_cycles(&f)).unwrap();
    let mut reordered = overlapping_cycles(&f);
    reordered.units.reverse();
    reordered.links.reverse();
    let (b, selection_b) = FlowsheetGraph::with_automatic_tears(reordered).unwrap();
    assert_eq!(selection_a, selection_b);
    assert_eq!(a.digest(), b.digest());
    assert_eq!(a.kernel_digest(), b.kernel_digest());
    assert_eq!(a.evaluation_order(), b.evaluation_order());

    let mut explicit = overlapping_cycles(&f);
    for l in &mut explicit.links {
        l.tear = a.tear_outlets().contains(&l.outlet);
    }
    let manual = FlowsheetGraph::new(explicit).unwrap();
    assert_eq!(manual.digest(), a.digest());
}

#[test]
fn explicit_tears_are_preserved_and_only_unbroken_cycles_get_new_cuts() {
    let f = Fixture::new();
    let mut spec = overlapping_cycles(&f);
    spec.links[2].tear = true;
    let preserved = spec.links[2].clone();
    let (graph, selection) = FlowsheetGraph::with_automatic_tears(spec).unwrap();
    assert_eq!(selection.explicit, vec![preserved]);
    assert_eq!(
        selection
            .automatic
            .iter()
            .map(|l| l.outlet.clone())
            .collect::<Vec<_>>(),
        vec![port("C", 1), port("E", 0)]
    );
    assert_eq!(graph.tear_outlets().len(), 3);
}

#[test]
fn acyclic_parallel_paths_are_not_mistaken_for_recycles() {
    let f = Fixture::new();
    let make = || {
        let mut spec = graph_spec(
            &f,
            vec![unit(&f, "A", 2), unit(&f, "B", 2)],
            vec![link("A", 0, "B", 0), link("A", 1, "B", 1)],
        );
        spec.feeds = vec![port("A", 0), port("A", 1)];
        spec.products = vec![port("B", 0), port("B", 1)];
        spec
    };
    let (graph, selection) = FlowsheetGraph::with_automatic_tears(make()).unwrap();
    assert_eq!(selection, forl_flowsheet::TearSelection::default());
    assert!(graph.tear_outlets().is_empty());
    assert_eq!(
        graph.digest(),
        FlowsheetGraph::new(make()).unwrap().digest()
    );

    let mut explicit = make();
    explicit.links[0].tear = true;
    let (_, selection) = FlowsheetGraph::with_automatic_tears(explicit).unwrap();
    assert_eq!(selection.explicit.len(), 1);
    assert!(selection.automatic.is_empty());
}

#[test]
fn automatic_selection_keeps_all_graph_validation_and_strict_constructor() {
    let f = Fixture::new();
    assert!(matches!(
        FlowsheetGraph::new(overlapping_cycles(&f)),
        Err(GraphError::UnbrokenCycle { .. })
    ));
    let mut unknown = overlapping_cycles(&f);
    unknown.links[0].inlet.unit = id("UNKNOWN");
    assert!(matches!(
        FlowsheetGraph::with_automatic_tears(unknown),
        Err(GraphError::UnknownUnit(_))
    ));
    let mut duplicate = overlapping_cycles(&f);
    duplicate.units.push(duplicate.units[0].clone());
    assert!(matches!(
        FlowsheetGraph::with_automatic_tears(duplicate),
        Err(GraphError::DuplicateUnit(_))
    ));
    let mut invalid = overlapping_cycles(&f);
    invalid.links[0].inlet.index = 99;
    assert!(matches!(
        FlowsheetGraph::with_automatic_tears(invalid),
        Err(GraphError::InvalidPort { inlet: true, .. })
    ));
    let mut unowned = overlapping_cycles(&f);
    unowned.links.pop();
    assert!(matches!(
        FlowsheetGraph::with_automatic_tears(unowned),
        Err(GraphError::UnconnectedPort { .. })
    ));
}

#[test]
fn long_recycle_uses_an_iterative_walk() {
    let f = Fixture::new();
    let count = 4096;
    let names: Vec<_> = (0..count).map(|i| format!("U{i:04}")).collect();
    let spec = graph_spec(
        &f,
        names.iter().map(|name| unit(&f, name, 1)).collect(),
        (0..count)
            .map(|i| link(&names[i], 0, &names[(i + 1) % count], 0))
            .collect(),
    );
    let (graph, selection) = FlowsheetGraph::with_automatic_tears(spec).unwrap();
    assert_eq!(selection.automatic.len(), 1);
    assert_eq!(selection.automatic[0].outlet, port(&names[count - 1], 0));
    assert_eq!(graph.evaluation_order().len(), count);
}

#[test]
fn automatically_cut_material_recycle_closes_and_replays_like_explicit_graph() {
    let c = Recycle::new();
    let mut spec = graph_spec(
        &c.fixture,
        vec![node("SPLIT", &c.splitter), node("MIX", &c.mixer)],
        vec![link("MIX", 0, "SPLIT", 0), link("SPLIT", 1, "MIX", 1)],
    );
    spec.feeds = vec![port("MIX", 0)];
    spec.products = vec![port("SPLIT", 0)];
    let (graph, selection) = FlowsheetGraph::with_automatic_tears(spec).unwrap();
    assert_eq!(selection.automatic.len(), 1);
    assert_eq!(graph.digest(), c.graph.digest());
    let state = FlowsheetState {
        tears: graph
            .tear_outlets()
            .iter()
            .map(|p| (p.clone(), c.fixture.stream(0, 0)))
            .collect(),
        ..Default::default()
    };
    let result = c
        .fixture
        .run(&graph, &state, &c.feeds, &c.kernels(), 32, &mut Meter(128))
        .unwrap();
    let manual = c
        .fixture
        .run(
            &c.graph,
            &c.state,
            &c.feeds,
            &c.kernels(),
            32,
            &mut Meter(128),
        )
        .unwrap();
    assert_eq!(result.products[&port("SPLIT", 0)], c.feeds[&port("MIX", 0)]);
    assert_eq!(result.receipt.energy.residual_j, 0);
    assert_eq!(result.receipt.digest(), manual.receipt.digest());
    assert_eq!(result.state, manual.state);
    let before = state.clone();
    let error = c
        .fixture
        .run(&graph, &state, &c.feeds, &c.kernels(), 1, &mut Meter(10))
        .unwrap_err();
    assert_eq!(error.refusal_code(), Some(107));
    assert_eq!(state, before);
}
