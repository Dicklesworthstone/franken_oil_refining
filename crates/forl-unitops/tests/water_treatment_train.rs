//! Actual desalter/SWS outlets feed the runnable wastewater composition.
#[allow(dead_code)]
#[path = "../examples/water_treatment.rs"]
mod train;

use forl_stream::{StreamInventory, TraceAccount};
use forl_unitops::wastewater::WastewaterError;
use train::{Controls, H2S, NH3, TreatmentTrain, nmol, run};

fn assert_closes(value: &TreatmentTrain) {
    let incoming = StreamInventory::mix(&value.layout, &value.feeds).unwrap();
    let outgoing = StreamInventory::mix(&value.layout, &value.external_products()).unwrap();
    // Full component, molecular-grain and trace equality is stronger than a
    // total-mass comparison and catches an internal outlet counted twice.
    assert_eq!(incoming, outgoing);
    assert_eq!(
        incoming.elements(&value.layout).unwrap(),
        outgoing.elements(&value.layout).unwrap()
    );
    assert_eq!(
        value
            .weights
            .mass_fg(&incoming.elements(&value.layout).unwrap())
            .unwrap(),
        value.receipts[3].closure.material.feed_mass_fg
    );
}

fn salt(stream: &StreamInventory) -> i64 {
    stream
        .traces()
        .get(&TraceAccount::SodiumChloride)
        .copied()
        .unwrap_or(0)
}

#[test]
fn actual_desalter_and_stripper_outputs_give_the_independent_train_answer() {
    let value = run(Controls::default()).unwrap();
    assert_eq!(salt(&value.desalter.brine), 4050); // 9000 nmol * 90% * (1 - exp(-ln(2))).
    assert_eq!(nmol(&value.sws.stripped_water, NH3), 20_000_000);
    assert_eq!(nmol(&value.sws.stripped_water, H2S), 10_000_000);
    assert_eq!(
        value.wastewater.report.feed_mass_fg,
        330_603_449_900_000_000
    );
    assert_eq!(
        value.wastewater.report.outlet_mass_fg,
        [
            318_123_793_200_000_000,
            11_340_056_700_000_000,
            1_139_600_000_000_000
        ]
    );
    assert_eq!(nmol(&value.wastewater.effluent, NH3), 2_000_000);
    assert_eq!(nmol(&value.wastewater.treatment_residue, NH3), 18_000_000);
    assert_eq!(nmol(&value.wastewater.effluent, H2S), 2_000_000);
    assert_eq!(nmol(&value.wastewater.treatment_residue, H2S), 8_000_000);
    assert_eq!(
        value.receipts[3].closure.material.feed_mass_fg,
        544_742_304_000_000_000
    );
    let external = StreamInventory::mix(&value.layout, &value.external_products()).unwrap();
    let atoms = external.elements(&value.layout).unwrap();
    for (atomic_number, &actual) in atoms.atoms_nmol.iter().enumerate() {
        let expected = match atomic_number {
            1 => 64_220_128_000,
            6 => 9_540_000_000,
            7 | 16 => 100_000_000,
            8 => 22_590_064_000,
            11 => 9000,
            17 => 27_000,
            _ => 0,
        };
        assert_eq!(
            actual, expected,
            "atomic number {atomic_number}"
        );
    }
    assert_eq!(atoms.ash_ug, 0);
    assert_closes(&value);
}

#[test]
fn downstream_inputs_and_receipt_ancestry_are_the_real_upstream_outlets() {
    let value = run(Controls::default()).unwrap();
    let actual_inputs = vec![
        value.desalter.brine.digest(),
        value.sws.stripped_water.digest(),
    ];
    assert_eq!(value.wastewater.report.inlet_digests, actual_inputs);
    assert_eq!(value.receipts[2].inputs, actual_inputs);
    assert_eq!(value.receipts[0].outputs[1], actual_inputs[0]);
    assert_eq!(value.receipts[1].outputs[0], actual_inputs[1]);
    assert_eq!(
        value.receipts[2].upstream,
        vec![value.receipts[0].digest, value.receipts[1].digest]
    );
    assert_eq!(
        value.receipts[3].upstream,
        value.receipts[..3]
            .iter()
            .map(|r| r.digest)
            .collect::<Vec<_>>()
    );
    for receipt in &value.receipts[..3] {
        assert!(!receipt.apportionments.is_empty());
    }
    assert_eq!(value.receipts[3].inputs.len(), 4);
    assert_eq!(value.receipts[3].outputs.len(), 5);
    assert_eq!(
        value.receipts[3].outputs,
        value
            .external_products()
            .iter()
            .map(StreamInventory::digest)
            .collect::<Vec<_>>()
    );
    assert_closes(&value);
}

#[test]
fn absent_real_stripping_steam_increases_ammonia_and_sulfur_in_treatment_products() {
    let normal = run(Controls::default()).unwrap();
    let dry = run(Controls {
        stripping_steam_umol: 0,
        ..Controls::default()
    })
    .unwrap();
    assert!(dry.sws.acid_gas.rows().is_empty());
    assert!(dry.sws.acid_gas.traces().is_empty());
    assert_eq!(nmol(&dry.sws.stripped_water, NH3), 100_000_000);
    assert_eq!(nmol(&dry.sws.stripped_water, H2S), 100_000_000);
    assert_eq!(nmol(&dry.wastewater.effluent, NH3), 10_000_000);
    assert_eq!(nmol(&dry.wastewater.treatment_residue, NH3), 90_000_000);
    assert_eq!(nmol(&dry.wastewater.effluent, H2S), 20_000_000);
    assert_eq!(nmol(&dry.wastewater.treatment_residue, H2S), 80_000_000);
    assert_eq!(dry.wastewater.report.feed_mass_fg, 335_023_449_900_000_000);
    assert!(dry.wastewater.report.outlet_mass_fg[2] > normal.wastewater.report.outlet_mass_fg[2]);
    assert_eq!(dry.receipts[0].digest, normal.receipts[0].digest);
    assert_ne!(dry.receipts[1].digest, normal.receipts[1].digest);
    assert_ne!(dry.receipts[2].digest, normal.receipts[2].digest);
    assert_closes(&normal);
    assert_closes(&dry);
}

#[test]
fn stronger_desalting_transfers_actual_salt_to_the_water_system() {
    for (limit, removed) in [(0, 0), (90, 4050), (99, 4455)] {
        let value = run(Controls {
            desalter_salt_limit_percent: limit,
            ..Controls::default()
        })
        .unwrap();
        assert_eq!(salt(&value.desalter.brine), removed);
        assert_eq!(salt(&value.desalter.desalted_crude), 9000 - removed);
        assert_eq!(salt(&value.wastewater.effluent), removed);
        assert_eq!(salt(&value.wastewater.recovered_oil), 0);
        assert_eq!(salt(&value.wastewater.treatment_residue), 0);
        assert_closes(&value);
    }
}

#[test]
fn upstream_steam_shortage_can_overload_actual_wastewater_capacity() {
    let control = Controls {
        wastewater_capacity_mg: 331_000,
        ..Controls::default()
    };
    assert_closes(&run(control).unwrap());
    let error = run(Controls {
        stripping_steam_umol: 0,
        ..control
    })
    .err()
    .expect("more retained material exceeds capacity");
    assert!(matches!(
        error,
        train::TrainError::Wastewater(WastewaterError::FeedCapacityExceeded {
            actual_fg: 335_023_449_900_000_000,
            maximum_fg: 331_000_000_000_000_000,
        })
    ));
    assert_eq!(error.refusal_code(), Some(111));
}

#[test]
fn repeated_receipts_are_stable_and_all_control_paths_are_bound() {
    let a = run(Controls::default()).unwrap();
    let b = run(Controls::default()).unwrap();
    assert_eq!(a.external_products(), b.external_products());
    assert_eq!(
        a.receipts.iter().map(|r| r.digest).collect::<Vec<_>>(),
        b.receipts.iter().map(|r| r.digest).collect::<Vec<_>>()
    );
    let capacity = run(Controls {
        wastewater_capacity_mg: 600_000,
        ..Controls::default()
    })
    .unwrap();
    assert_eq!(a.external_products(), capacity.external_products());
    assert_eq!(a.receipts[0].digest, capacity.receipts[0].digest);
    assert_eq!(a.receipts[1].digest, capacity.receipts[1].digest);
    assert_ne!(a.receipts[2].card.digest, capacity.receipts[2].card.digest);
    assert_ne!(a.receipts[3].digest, capacity.receipts[3].digest);
    for invalid in [
        Controls {
            desalter_salt_limit_percent: 100,
            ..Controls::default()
        },
        Controls {
            stripping_steam_umol: -1,
            ..Controls::default()
        },
    ] {
        assert!(matches!(
            run(invalid),
            Err(train::TrainError::InvalidControls)
        ));
    }
    let beyond_curve = run(Controls {
        stripping_steam_umol: 11_000_000,
        ..Controls::default()
    })
    .err()
    .unwrap();
    assert_eq!(beyond_curve.refusal_code(), Some(106));
}
