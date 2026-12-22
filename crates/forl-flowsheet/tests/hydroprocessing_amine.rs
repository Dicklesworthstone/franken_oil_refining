//! Once-through MEA contact of actual assay-derived wash residue gas.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;
#[allow(dead_code)]
#[path = "../examples/hydroprocessing_sulfur.rs"]
mod train;

use assays::{parcel, parcel_at};
use forl_emissions::{EmissionError, InventoryError};
use forl_flowsheet::RunError;
use forl_flowsheet::network::amine::AmineKernelError;
use forl_unitops::amine::AmineError;
use train::{
    CaseError, ExampleError, H2, H2S, MEA, N2, NH3, SO2, SULFUR, Settings, WATER, id,
    parcel_emissions, port, run_parcel, run_polished, species_nmol,
};

#[test]
fn both_grades_export_captured_sulfur_and_solvent_without_changing_the_stack() {
    for heavy in [false, true] {
        let feed = parcel(heavy);
        for hydrogen_umol in [1_500_000, 2_500_000] {
            let s = Settings {
                hydrogen_umol,
                ..Settings::default()
            };
            let bare = run_parcel(&feed, s).unwrap();
            let case = run_polished(&feed, s, 100_000).unwrap();
            let plant = &case.plant;
            assert_eq!(bare.plant.receipt.units.len(), 11);
            assert_eq!(plant.receipt.units.len(), 12);
            assert_eq!(plant.products.len(), 7);
            assert!(!plant.products.contains_key(&port("WASH", 0)));
            assert_ne!(bare.plant.receipt.graph, plant.receipt.graph);
            assert_ne!(
                bare.emissions.layout_digest(),
                case.emissions.layout_digest()
            );
            assert_eq!(bare.emissions.total(), case.emissions.total());
            assert_eq!(case.emissions.sources().len(), 1);
            assert_eq!(
                case.emissions.sources().keys().next().unwrap().unit,
                id("INCINERATOR")
            );
            assert_eq!(bare.nmol("CLAUS", 1, SULFUR), case.nmol("CLAUS", 1, SULFUR));
            assert_eq!(plant.receipt.energy.residual_j, 0);
            assert_eq!(plant.receipt.energy.cumulative_abs_residual_j, 0);

            let gas = |ix| species_nmol(&plant.products[&port("AMINE", 0)], ix);
            let rich = |ix| species_nmol(&plant.products[&port("AMINE", 1)], ix);
            let untreated = bare.nmol("WASH", 0, H2S);
            assert_eq!(untreated, case.nmol("WASH", 0, H2S));
            assert!(rich(H2S) > 0 && rich(H2S) <= 45_000_000);
            assert_eq!(untreated, gas(H2S) + rich(H2S));
            for ix in [H2, NH3] {
                assert_eq!(gas(ix), bare.nmol("WASH", 0, ix));
                assert_eq!(rich(ix), 0);
            }
            if heavy && hydrogen_umol == 1_500_000 {
                assert_eq!(gas(H2), 0);
                assert!(gas(NH3) > 0);
            }
            assert_eq!(gas(MEA) + gas(WATER), 0);
            assert_eq!(rich(MEA), 100_000_000);
            assert_eq!(rich(WATER), 1_000_000_000);
            // MEA = C2H7NO. The only extra feed is 0.1 mol MEA + 1 mol H2O.
            assert_eq!(
                plant.receipt.material.feed_mass_fg - bare.plant.receipt.material.feed_mass_fg,
                61_000_000 * rich(MEA) + 18_000_000 * rich(WATER)
            );
            let sum = |ix| {
                plant
                    .products
                    .values()
                    .map(|p| species_nmol(p, ix))
                    .sum::<i128>()
            };
            let charge = feed.overhead().bulk_umol;
            let oil = case.oil_atoms();
            let air_n = 2000 * i128::from(s.oxygen_umol * 79 / 21);
            assert_eq!(
                1000 * i128::from(charge[3] - oil[3]) + air_n + 100_000_000,
                sum(NH3) + 2 * sum(N2) + sum(MEA)
            );
            assert_eq!(
                1000 * i128::from(charge[2] - oil[2]),
                sum(H2S) + sum(SO2) + sum(SULFUR)
            );
        }
    }
}

#[test]
fn zero_lean_bypasses_and_scarce_lean_hits_the_molecular_loading_limit() {
    let feed = parcel(true);
    let s = Settings {
        hydrogen_umol: 1_500_000,
        ..Settings::default()
    };
    let dry = run_polished(&feed, s, 0).unwrap();
    let scarce = run_polished(&feed, s, 1_000).unwrap();
    let ample = run_polished(&feed, s, 100_000).unwrap();
    assert_eq!(dry.nmol("AMINE", 0, H2S), dry.nmol("WASH", 0, H2S));
    assert_eq!(dry.nmol("AMINE", 1, H2S), 0);
    assert_eq!(scarce.nmol("AMINE", 1, H2S), 450_000);
    assert!(ample.nmol("AMINE", 0, H2S) < scarce.nmol("AMINE", 0, H2S));
    assert_eq!(scarce.plant.receipt.graph, ample.plant.receipt.graph);
    assert_ne!(scarce.plant.receipt.digest(), ample.plant.receipt.digest());
    let replay = run_polished(&feed, s, 100_000).unwrap();
    assert_eq!(replay.plant.receipt.digest(), ample.plant.receipt.digest());
    assert!(matches!(
        parcel_emissions(&parcel_at(true, 2), &ample.plant),
        Err(EmissionError::Inventory {
            source: InventoryError::LayoutMismatch,
            ..
        })
    ));
}

#[test]
fn neat_acid_gas_does_not_get_an_invented_carrier() {
    let feed = parcel(true);
    let s = Settings {
        hydrogen_umol: 800_000,
        ..Settings::default()
    };
    let CaseError::Plant(error) = run_polished(&feed, s, 100_000).unwrap_err() else {
        panic!("expected amine contact refusal");
    };
    assert_eq!(
        error.refusal_code_with(ExampleError::refusal_code),
        Some(106)
    );
    assert!(matches!(error, RunError::Kernel {
        unit, source: ExampleError::Amine(AmineKernelError::Amine(AmineError::MissingGasCarrier)),
    } if unit == id("AMINE")));
    for invalid in [-1, 1_000_001, i64::MAX] {
        assert!(matches!(
            run_polished(&feed, s, invalid),
            Err(CaseError::InvalidSettings)
        ));
    }
}
