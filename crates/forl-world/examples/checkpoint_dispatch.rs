//! Trusted in-memory scenario comparison over actual native production.
//!
//! All properties and operating modes in this example are explicitly synthetic.
//! The checkpoint is evaluator-only and is never delivered to an actor.
#[allow(dead_code)]
#[path = "scheduled_dispatch.rs"]
mod plant;

use forl_clock::{Digest32, PriorityClass, SimTimeNs};
use forl_world::scheduling::AdvanceReport;
use plant::{
    event, generous_budget, simulation, tank, Action, Materials, Meter, StorageLimits,
    FG_PER_GRAM, HOUR_NS,
};

fn receipts<E>(report: &AdvanceReport<E>) -> Vec<Digest32> {
    report
        .boundaries
        .iter()
        .map(|boundary| boundary.receipt.digest())
        .collect()
}

fn main() {
    let materials = Materials::new();
    let mut parent = simulation(&materials, StorageLimits::default(), Vec::new());
    let mut meter = Meter(10_000);
    let prefix = parent.advance_until(SimTimeNs(HOUR_NS), generous_budget(), &mut meter);
    assert!(prefix.is_complete(), "{:?}", prefix.halt);
    let saved = parent.snapshot();
    let parent_digest = parent.digest();
    let parent_head = parent.head();

    let mut reference = saved.fork().expect("valid accepted checkpoint");
    let mut alternative = parent.fork().expect("valid accepted checkpoint");
    alternative
        .enqueue(vec![event(
            HOUR_NS,
            PriorityClass::Commit,
            "checkpoint-alternative-mode",
            Action::Mode { distillate: true },
        )])
        .expect("admissible branch-only operating change");

    let end = SimTimeNs(2 * HOUR_NS);
    let reference_report = reference.advance_until(end, generous_budget(), &mut meter);
    assert!(reference_report.is_complete(), "{:?}", reference_report.halt);
    let alternative_report = alternative.advance_until(end, generous_budget(), &mut meter);
    assert!(alternative_report.is_complete(), "{:?}", alternative_report.halt);
    let reference_mass = reference.state().farm().tank(&tank(3)).unwrap().mass_fg();
    let alternative_mass = alternative.state().farm().tank(&tank(3)).unwrap().mass_fg();
    assert_eq!(reference_mass, 1028 * FG_PER_GRAM);
    assert_eq!(alternative_mass, 1026 * FG_PER_GRAM);
    assert_eq!((parent.digest(), parent.head()), (parent_digest, parent_head));
    assert_eq!(parent.now(), SimTimeNs(HOUR_NS));

    let accepted_reference = (reference.digest(), reference.head());
    let charged = meter.0;
    reference.restore(&saved).expect("same admitted simulation lineage");
    assert_eq!(meter.0, charged, "restore must not refund attempted work");
    let replay = reference.advance_until(end, generous_budget(), &mut meter);
    assert!(replay.is_complete(), "{:?}", replay.halt);
    assert_eq!((reference.digest(), reference.head()), accepted_reference);
    assert_eq!(receipts(&replay), receipts(&reference_report));
    assert!(meter.0 < charged);

    println!("lane=synthetic gate_eligible=false evaluator_only=true");
    println!("checkpoint_hour=1 horizon_hour=2 parent_unchanged=true");
    println!(
        "reference_product_g={} alternative_product_g={}",
        reference_mass / FG_PER_GRAM,
        alternative_mass / FG_PER_GRAM,
    );
    println!("replay_state_and_receipts_identical=true work_remaining={}", meter.0);
}
