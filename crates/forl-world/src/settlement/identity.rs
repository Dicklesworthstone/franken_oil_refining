use super::{
    ChargeReceipt, IntervalOperation, ProductDestination, RundownReceipt, SettlementContext,
    SettlementReceipt,
};
use forl_flowsheet::network::{
    Digest32, Encoder, EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort,
    ProcessStream,
};
use forl_flowsheet::{FlowsheetSequence, Port};
use forl_tankage::{ReferenceKind, TankFarm};
use std::collections::BTreeMap;

pub(super) fn port(bytes: &mut Encoder, port: &Port) {
    bytes.field(port.unit.as_str().as_bytes());
    bytes.field(&(port.index as u64).to_le_bytes());
}

/// The sequence already binds its validated state, reference, pins, cumulative
/// totals and accepted history. Reuse that identity instead of reimplementing
/// stored-energy projection or process checkpoint serialization here.
pub(super) fn state(farm: &TankFarm<'_>, process: &FlowsheetSequence) -> Digest32 {
    let mut bytes = Encoder::new();
    bytes.field(farm.digest().as_bytes());
    bytes.field(process.digest().as_bytes());
    Digest32::of(
        "forl.world.operational-checkpoint.provisional.v1",
        &bytes.into_bytes(),
    )
}

pub(super) fn operation(
    operation: &IntervalOperation,
    context: &SettlementContext<'_>,
    reference: EnthalpyReferenceId,
) -> Result<Digest32, EnergyReferenceMismatch> {
    let mut bytes = Encoder::new();
    bytes.field(&operation.start.0.to_le_bytes());
    bytes.field(&operation.end.0.to_le_bytes());
    bytes.field(operation.enthalpy_model.as_bytes());
    bytes.field(context.graph.digest().as_bytes());
    bytes.field(context.graph.kernel_digest().as_bytes());
    bytes.field(context.layout.digest().as_bytes());
    bytes.field(context.weights.digest().as_bytes());
    bytes.field(reference.0.as_bytes());
    bytes.field(&context.max_passes.to_le_bytes());
    bytes.field(&context.energy_budget.max_abs_residual_j.to_le_bytes());
    bytes.field(
        &context.energy_budget.max_cumulative_abs_residual_j.to_le_bytes(),
    );
    // The executor canonicalizes these request vectors before calling here.
    bytes.field(&(operation.charges.len() as u64).to_le_bytes());
    for charge in &operation.charges {
        port(&mut bytes, &charge.feed);
        bytes.field(charge.tank.as_str().as_bytes());
        bytes.field(&charge.fraction.withdraw_weight().to_le_bytes());
        bytes.field(&charge.fraction.retained_weight().to_le_bytes());
        match charge.required_spec {
            None => bytes.field(&[0]),
            Some(digest) => {
                bytes.field(&[1]);
                bytes.field(digest.as_bytes());
            }
        }
    }
    bytes.field(&(operation.external_feeds.len() as u64).to_le_bytes());
    for (feed, stream) in &operation.external_feeds {
        port(&mut bytes, feed);
        bytes.field(stream.inventory.digest().as_bytes());
        bytes.field(&stream.flow_enthalpy_on(reference)?.to_le_bytes());
    }
    bytes.field(&(operation.product_routes.len() as u64).to_le_bytes());
    for route in &operation.product_routes {
        port(&mut bytes, &route.product);
        match &route.destination {
            ProductDestination::Export => bytes.field(&[0]),
            ProductDestination::Tank { tank, segregation } => {
                bytes.field(&[1]);
                bytes.field(tank.as_str().as_bytes());
                bytes.field(segregation.as_str().as_bytes());
            }
        }
    }
    Ok(Digest32::of(
        "forl.world.interval-operation.provisional.v1",
        &bytes.into_bytes(),
    ))
}

pub(super) fn rundown_input(operation: Digest32, product: &Port) -> ReferenceKind {
    let mut bytes = Encoder::new();
    bytes.field(operation.as_bytes());
    port(&mut bytes, product);
    let digest = Digest32::of(
        "forl.world.rundown-input.provisional.v1",
        &bytes.into_bytes(),
    );
    // Fixed ASCII prefix plus 64 hexadecimal digits meets the ReferenceKind
    // grammar and its 128-byte limit. No caller-controlled text is interpolated.
    ReferenceKind::parse(&format!("rundown-{digest}"))
        .expect("fixed prefix and digest form a valid reference")
}

pub(super) fn receipt(
    receipt: &SettlementReceipt,
    reference: EnthalpyReferenceId,
    charges: &[ChargeReceipt],
    rundowns: &[RundownReceipt],
    exports: &BTreeMap<Port, ProcessStream>,
) -> Result<Digest32, EnergyReferenceMismatch> {
    let mut bytes = Encoder::new();
    bytes.field(&receipt.start.0.to_le_bytes());
    bytes.field(&receipt.end.0.to_le_bytes());
    bytes.field(&receipt.sequence.to_le_bytes());
    for digest in [
        receipt.previous,
        receipt.before_state,
        receipt.after_state,
        receipt.operation,
        receipt.flowsheet,
        receipt.boundary,
        receipt.enthalpy_model,
        reference.0,
    ] {
        bytes.field(digest.as_bytes());
    }
    bytes.field(&(charges.len() as u64).to_le_bytes());
    for charge in charges {
        port(&mut bytes, &charge.feed);
        bytes.field(charge.tank.as_str().as_bytes());
        bytes.field(charge.withdrawal.receipt.digest().as_bytes());
        bytes.field(charge.withdrawal.contents.digest().as_bytes());
        bytes.field(&charge.enthalpy.flow_enthalpy_on(reference)?.to_le_bytes());
        for proofs in [
            &charge.withdrawal.material_receipts,
            &charge.withdrawal.origin_receipts,
        ] {
            bytes.field(&(proofs.len() as u64).to_le_bytes());
            for proof in proofs {
                bytes.field(proof.digest().as_bytes());
            }
        }
    }
    bytes.field(&(rundowns.len() as u64).to_le_bytes());
    for rundown in rundowns {
        bytes.field(rundown.tank.as_str().as_bytes());
        bytes.field(&(rundown.products.len() as u64).to_le_bytes());
        for product in &rundown.products {
            port(&mut bytes, product);
        }
        bytes.field(rundown.movement.digest().as_bytes());
    }
    bytes.field(&(exports.len() as u64).to_le_bytes());
    for (product, stream) in exports {
        port(&mut bytes, product);
        bytes.field(stream.inventory.digest().as_bytes());
        bytes.field(&stream.flow_enthalpy_on(reference)?.to_le_bytes());
    }
    Ok(Digest32::of(
        "forl.world.interval-settlement.provisional.v1",
        &bytes.into_bytes(),
    ))
}
