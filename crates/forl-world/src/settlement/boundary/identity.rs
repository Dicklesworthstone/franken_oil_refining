use super::{
    BoundaryContext, BoundaryDestination, BoundaryDrawReceipt, BoundaryFillReceipt,
    BoundaryOperation, BoundaryReceipt,
};
use forl_flowsheet::network::{Digest32, Encoder};
use forl_tankage::{ReferenceKind, TankContents};
use std::collections::BTreeMap;

fn destination(bytes: &mut Encoder, destination: &BoundaryDestination) {
    match destination {
        BoundaryDestination::Tank(tank) => {
            bytes.field(&[0]);
            bytes.field(tank.as_str().as_bytes());
        }
        BoundaryDestination::Export => bytes.field(&[1]),
    }
}

pub(super) fn operation(operation: &BoundaryOperation, context: &BoundaryContext<'_>) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(&operation.at.0.to_le_bytes());
    bytes.field(operation.expected_head.as_bytes());
    for digest in [context.graph.digest(), context.graph.kernel_digest(),
        context.layout.digest(), context.weights.digest()]
    {
        bytes.field(digest.as_bytes());
    }
    // The executor canonicalizes both vectors and validates global uniqueness.
    bytes.field(&(operation.receipts.len() as u64).to_le_bytes());
    for arrival in &operation.receipts {
        bytes.field(arrival.id.as_str().as_bytes());
        bytes.field(arrival.tank.as_str().as_bytes());
        bytes.field(arrival.segregation.as_str().as_bytes());
        bytes.field(arrival.contents.digest().as_bytes());
    }
    bytes.field(&(operation.draws.len() as u64).to_le_bytes());
    for draw in &operation.draws {
        bytes.field(draw.id.as_str().as_bytes());
        bytes.field(draw.source.as_str().as_bytes());
        bytes.field(&draw.fraction.withdraw_weight().to_le_bytes());
        bytes.field(&draw.fraction.retained_weight().to_le_bytes());
        match draw.required_spec {
            None => bytes.field(&[0]),
            Some(spec) => { bytes.field(&[1]); bytes.field(spec.as_bytes()); }
        }
        destination(&mut bytes, &draw.destination);
    }
    Digest32::of("forl.world.boundary-operation.provisional.v1", &bytes.into_bytes())
}

pub(super) fn receipt(
    receipt: &BoundaryReceipt,
    draws: &[BoundaryDrawReceipt],
    fills: &[BoundaryFillReceipt],
    exports: &BTreeMap<ReferenceKind, TankContents>,
) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(&receipt.at.0.to_le_bytes());
    for digest in [receipt.previous, receipt.before_state, receipt.after_state,
        receipt.operation, receipt.boundary]
    {
        bytes.field(digest.as_bytes());
    }
    bytes.field(&(draws.len() as u64).to_le_bytes());
    for draw in draws {
        bytes.field(draw.id.as_str().as_bytes());
        bytes.field(draw.source.as_str().as_bytes());
        destination(&mut bytes, &draw.destination);
        bytes.field(draw.withdrawal.receipt.digest().as_bytes());
        bytes.field(draw.withdrawal.contents.digest().as_bytes());
        for proofs in [&draw.withdrawal.material_receipts, &draw.withdrawal.origin_receipts] {
            bytes.field(&(proofs.len() as u64).to_le_bytes());
            for proof in proofs { bytes.field(proof.digest().as_bytes()); }
        }
    }
    bytes.field(&(fills.len() as u64).to_le_bytes());
    for fill in fills {
        bytes.field(fill.tank.as_str().as_bytes());
        bytes.field(&(fill.inputs.len() as u64).to_le_bytes());
        for input in &fill.inputs { bytes.field(input.as_str().as_bytes()); }
        bytes.field(fill.movement.digest().as_bytes());
    }
    bytes.field(&(exports.len() as u64).to_le_bytes());
    for (id, contents) in exports {
        bytes.field(id.as_str().as_bytes());
        bytes.field(contents.digest().as_bytes());
    }
    if let Some(screens) = receipt.crude_screens() {
        bytes.field(&(screens.len() as u64).to_le_bytes());
        for (tank, evidence) in screens {
            bytes.field(tank.as_str().as_bytes());
            bytes.field(evidence.as_bytes());
        }
        Digest32::of("forl.world.screened-boundary-settlement.provisional.v1", &bytes.into_bytes())
    } else {
        Digest32::of("forl.world.boundary-settlement.provisional.v1", &bytes.into_bytes())
    }
}
