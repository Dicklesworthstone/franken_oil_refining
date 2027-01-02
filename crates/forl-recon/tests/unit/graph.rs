//! Lifted from fmine-flow@a99a6eccb5, `crates/fmine-flow/src/graph.rs` (MIT with the OpenAI/Anthropic rider). Changed: only its tests, in a file of their own.
//!
use super::*;

mod tests {
    use super::*;

    #[test]
    fn test_flow_graph_invariants_and_g_touch_3_decoupling() {
        let nodes = vec![
            FlowNode::new(
                "pit",
                "Open Pit Ex-Pit",
                NodeClass::BlastedAndDug,
                false,
                None,
            )
            .expect("pit"),
            FlowNode::new(
                "rom",
                "ROM Stockpile",
                NodeClass::StockpileOrPad,
                true,
                Some(StockpileMixingModel::Fifo),
            )
            .expect("rom"),
            FlowNode::new("mill", "SAG/Ball Mill", NodeClass::PlantUnit, true, None).expect("mill"),
            FlowNode::new(
                "dore",
                "Refinery Dore",
                NodeClass::ProductMarket,
                false,
                None,
            )
            .expect("dore"),
            FlowNode::new(
                "tsf",
                "Tailings TSF",
                NodeClass::WasteAndTailings,
                false,
                None,
            )
            .expect("tsf"),
        ];
        let streams = vec![
            FlowStream::new("pit_to_rom", "pit", "rom", true, ["Au"]).expect("s1"),
            FlowStream::new("rom_to_mill", "rom", "mill", true, ["Au"]).expect("s2"),
            FlowStream::new("mill_to_dore", "mill", "dore", false, ["Au"]).expect("s3"),
            FlowStream::new("mill_to_tsf", "mill", "tsf", true, ["Au"]).expect("s4"),
        ];
        let g = FlowGraph::build(nodes, streams).expect("build graph");
        assert_eq!(g.nodes().len(), 5);
        assert_eq!(g.streams().len(), 4);
        assert_eq!(g.interior_nodes().len(), 2); // rom and mill

        // G-TOUCH-3: pit -> mill passes through ROM stockpile -> direct ratio refused!
        let err = g.check_direct_ratio_admissible("pit", "mill").unwrap_err();
        assert_eq!(err.to_refusal().code, "FORL-REF-201");
        assert!(matches!(
            err,
            FlowError::StockpileDecouplingViolation {
                ref intervening_stockpiles,
                ..
            } if intervening_stockpiles == &vec!["rom".to_string()]
        ));

        // Direct adjacent stream with no intervening inventory buffer (mill -> dore) is admissible.
        g.check_direct_ratio_admissible("mill", "dore")
            .expect("adjacent mill->dore");

        // Invalid graph checks: self-loop, missing mixing model on stockpile, dangling endpoint.
        assert!(FlowStream::new("bad", "pit", "pit", false, ["Au"]).is_err());
        assert!(
            FlowNode::new("bad_rom", "Bad ROM", NodeClass::StockpileOrPad, true, None).is_err()
        );
        assert!(
            FlowGraph::build(
                vec![FlowNode::new("a", "A", NodeClass::PlantUnit, false, None).unwrap()],
                vec![FlowStream::new("s", "a", "missing", false, ["Au"]).unwrap()]
            )
            .is_err()
        );
    }
}
