//! What can be wrong with a graph of flows. Parts lifted from fmine-flow@a99a6eccb5, `crates/fmine-flow/src/lib.rs` (MIT with the OpenAI/Anthropic rider): the four
//! errors that the graph itself can make.

use crate::codes::{Refusal, RefusalCode};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FlowError {
    DuplicateId {
        kind: &'static str,
        id: String,
    },
    InvalidGraph {
        detail: String,
    },
    UnknownNode {
        node_id: String,
    },
    /// A ratio of two flows with a stock between them.
    StockpileDecouplingViolation {
        source_node: String,
        target_node: String,
        intervening_stockpiles: Vec<String>,
    },
}

impl FlowError {
    pub fn to_refusal(&self) -> Refusal {
        let code = match self {
            Self::StockpileDecouplingViolation { .. } => RefusalCode::SupportMismatch102,
            Self::DuplicateId { .. } | Self::InvalidGraph { .. } | Self::UnknownNode { .. } => {
                RefusalCode::UndeclaredUnitBasisOrTz107
            }
        };
        Refusal::new(code, self.to_string())
    }
}

impl fmt::Display for FlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId { kind, id } => write!(f, "duplicate {kind} id '{id}'"),
            Self::InvalidGraph { detail } => write!(f, "invalid flow graph: {detail}"),
            Self::UnknownNode { node_id } => write!(f, "unknown flow node '{node_id}'"),
            Self::StockpileDecouplingViolation {
                source_node,
                target_node,
                intervening_stockpiles,
            } => write!(
                f,
                "no direct ratio of a period between '{source_node}' and '{target_node}': stocks lie between them [{}]",
                intervening_stockpiles.join(", ")
            ),
        }
    }
}

impl std::error::Error for FlowError {}
