//! The records of a step, a settled interval and a boundary, written a second time from what a caller gets back. The digests must be those of the
//! results (RC-18.6). The results are taken apart field by field, so a new field does not compile here until somebody decides about it.
#![allow(dead_code)]

use forl_flowsheet::network::{Digest32, Encoder, EnthalpyReferenceId, FlowEnthalpyPort, ProcessStream};
use forl_flowsheet::settlement::ApportionmentReceipt;
use forl_flowsheet::{FlowsheetResult, Port, UtilityKind};
use forl_tankage::Withdrawal;
use forl_world::{BoundaryDestination, BoundaryDrawReceipt, BoundaryFillReceipt, BoundaryResult, ChargeReceipt, RundownReceipt, SettlementResult};
use std::collections::BTreeMap;

fn port(record: &mut Encoder, port: &Port) {
    record.field(port.unit.as_str().as_bytes());
    record.field(&(port.index as u64).to_le_bytes());
}

fn count<T>(record: &mut Encoder, list: impl IntoIterator<Item = T>) {
    record.field(&(list.into_iter().count() as u64).to_le_bytes());
}

fn stream(record: &mut Encoder, at: &Port, stream: &ProcessStream, reference: EnthalpyReferenceId) {
    port(record, at);
    record.field(stream.inventory.digest().as_bytes());
    record.field(&stream.flow_enthalpy_on(reference).unwrap().to_le_bytes());
}

/// What was drawn, its enthalpy if it feeds a unit, and then both kinds of receipt, each in a place of its own.
fn withdrawal(record: &mut Encoder, drawn: &Withdrawal<ApportionmentReceipt>, enthalpy_j: Option<i64>) {
    let Withdrawal { contents, receipt, material_receipts, origin_receipts } = drawn;
    record.field(receipt.digest().as_bytes());
    record.field(contents.digest().as_bytes());
    if let Some(joules) = enthalpy_j {
        record.field(&joules.to_le_bytes());
    }
    record.field(ApportionmentReceipt::digest_all(material_receipts).as_bytes());
    record.field(ApportionmentReceipt::digest_all(origin_receipts).as_bytes());
}

/// A step over an interval, without steps back. `opening` are the guesses it began with.
pub fn step(result: &FlowsheetResult, opening: &BTreeMap<Port, ProcessStream>, max_passes: u32, reference: EnthalpyReferenceId) -> Digest32 {
    let receipt = &result.receipt;
    assert_eq!(receipt.retreats, 0, "this writer does not know them");
    let mut record = Encoder::new();
    record.field(receipt.graph.as_bytes());
    record.field(receipt.kernels.as_bytes());
    record.field(&receipt.host_scope.encode());
    record.field(&receipt.step.0.to_le_bytes());
    record.field(&receipt.passes.to_le_bytes());
    record.field(&max_passes.to_le_bytes());
    record.field(receipt.material.digest.as_bytes());
    record.field(receipt.energy.digest.as_bytes());
    count(&mut record, &receipt.units);
    for (id, unit) in &receipt.units {
        record.field(id.as_str().as_bytes());
        record.field(unit.digest().as_bytes());
        record.field(ApportionmentReceipt::digest_all(&result.units[id].apportionment_receipts).as_bytes());
    }
    for tears in [opening, &result.state.tears] {
        count(&mut record, tears);
        tears.iter().for_each(|(at, tear)| stream(&mut record, at, tear, reference));
    }
    if !receipt.utilities.is_empty() {
        record.field(b"utility-usage-v1");
        count(&mut record, &receipt.utilities);
        for usage in &receipt.utilities {
            record.field(usage.passport.as_str().as_bytes());
            record.field(match usage.kind {
                UtilityKind::Heating => b"heating",
                UtilityKind::Cooling => b"cooling",
                UtilityKind::ShaftWorkInput => b"shaft-work-input",
                UtilityKind::ShaftWorkOutput => b"shaft-work-output",
            });
            record.field(&usage.used_j.to_le_bytes());
            record.field(&usage.maximum_j.to_le_bytes());
        }
    }
    // A unit has a row here only if its gross demands are other than its net heat and work.
    let mut gross = Vec::new();
    for (id, demand) in &receipt.unit_utilities {
        let (heat, work) = (result.units[id].heat_into_unit_j, result.units[id].shaft_work_by_unit_j);
        let joules = [demand.heating_j, demand.cooling_j, demand.shaft_work_input_j, demand.shaft_work_output_j];
        if joules != [heat, -heat, -work, work].map(|net| net.max(0) as u64) {
            gross.push((id, joules));
        }
    }
    if !gross.is_empty() {
        record.field(b"gross-unit-utilities-v1");
        count(&mut record, &gross);
        for (id, joules) in gross {
            record.field(id.as_str().as_bytes());
            joules.iter().for_each(|joules| record.field(&joules.to_le_bytes()));
        }
    }
    let interval = receipt.interval.unwrap();
    record.field(b"physical-interval-v1");
    record.field(&interval.start.0.to_le_bytes());
    record.field(&interval.end.0.to_le_bytes());
    if let Some(rates) = &receipt.rate_envelopes {
        record.field(b"evaluated-rate-envelopes-v1");
        record.field(rates.digest().as_bytes());
    }
    Digest32::of("forl.flowsheet.step.provisional.v2", &record.into_bytes())
}

pub fn interval(result: &SettlementResult, reference: EnthalpyReferenceId) -> Digest32 {
    let SettlementResult { flowsheet, exports, charges, rundowns, boundary, receipt } = result;
    assert_eq!((receipt.flowsheet(), receipt.boundary()), (flowsheet.receipt.digest(), boundary.digest));
    let mut record = Encoder::new();
    record.field(&receipt.start().0.to_le_bytes());
    record.field(&receipt.end().0.to_le_bytes());
    record.field(&receipt.sequence().to_le_bytes());
    for digest in [receipt.previous(), receipt.before_state(), receipt.after_state(), receipt.operation(), receipt.flowsheet(), receipt.boundary(),
        receipt.enthalpy_model(), reference.0] {
        record.field(digest.as_bytes());
    }
    count(&mut record, charges);
    for ChargeReceipt { feed, tank, withdrawal: drawn, enthalpy } in charges {
        port(&mut record, feed);
        record.field(tank.as_str().as_bytes());
        withdrawal(&mut record, drawn, Some(enthalpy.flow_enthalpy_on(reference).unwrap()));
    }
    count(&mut record, rundowns);
    for RundownReceipt { tank, products, movement } in rundowns {
        record.field(tank.as_str().as_bytes());
        count(&mut record, products);
        products.iter().for_each(|product| port(&mut record, product));
        record.field(movement.digest().as_bytes());
    }
    count(&mut record, exports);
    exports.iter().for_each(|(at, export)| stream(&mut record, at, export, reference));
    Digest32::of("forl.world.interval-settlement.provisional.v2", &record.into_bytes())
}

pub fn boundary(result: &BoundaryResult) -> Digest32 {
    let BoundaryResult { draws, receipts, exports, boundary, receipt } = result;
    assert_eq!(receipt.boundary(), boundary.digest);
    let mut record = Encoder::new();
    record.field(&receipt.at().0.to_le_bytes());
    for digest in [receipt.previous(), receipt.before_state(), receipt.after_state(), receipt.operation(), receipt.boundary()] {
        record.field(digest.as_bytes());
    }
    count(&mut record, draws);
    for BoundaryDrawReceipt { id, source, destination, withdrawal: drawn } in draws {
        record.field(id.as_str().as_bytes());
        record.field(source.as_str().as_bytes());
        match destination {
            BoundaryDestination::Tank(tank) => {
                record.field(&[0]);
                record.field(tank.as_str().as_bytes());
            }
            BoundaryDestination::Export => record.field(&[1]),
        }
        withdrawal(&mut record, drawn, None);
    }
    count(&mut record, receipts);
    for BoundaryFillReceipt { tank, inputs, movement } in receipts {
        record.field(tank.as_str().as_bytes());
        count(&mut record, inputs);
        inputs.iter().for_each(|input| record.field(input.as_str().as_bytes()));
        record.field(movement.digest().as_bytes());
    }
    count(&mut record, exports);
    for (id, contents) in exports {
        record.field(id.as_str().as_bytes());
        record.field(contents.digest().as_bytes());
    }
    let mut tag = "forl.world.boundary-settlement.provisional.v2";
    if let Some(screens) = receipt.crude_screens() {
        tag = "forl.world.screened-boundary-settlement.provisional.v2";
        count(&mut record, screens);
        for (tank, evidence) in screens {
            record.field(tank.as_str().as_bytes());
            record.field(evidence.as_bytes());
        }
    }
    Digest32::of(tag, &record.into_bytes())
}
