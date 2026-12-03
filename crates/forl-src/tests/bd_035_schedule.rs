//! BD-035 tests for §49.2 typed cadence, publication lag, history start, access declarations,
//! and §49.6 `VintageKind` across all 242 live rows of `registries/sources.toml`.

use forl_src::{AccessProtocol, CadenceKind, LagBound, SourceCatalog, VintageKind};
use forl_store::installed_phase;
use forl_types::SourceId;
use std::path::Path;

fn live_catalogue() -> SourceCatalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let installed = installed_phase(&dir).expect("milestones.toml");
    SourceCatalog::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn all_242_live_sources_decode_lossless_schedule_and_access() {
    let cat = live_catalogue();
    assert_eq!(cat.len(), 242);

    let mut typed_cadence = 0usize;
    let mut typed_protocol = 0usize;
    let mut typed_year = 0usize;

    for row in cat.iter() {
        let cadence = row.cadence();
        assert_eq!(cadence.raw, row.csv("frequency").unwrap_or(""));
        if cadence.primary != CadenceKind::Unknown {
            typed_cadence += 1;
        }

        let lag = row.publication_lag();
        assert_eq!(lag.raw, row.csv("publication_lag").unwrap_or(""));

        let hist = row.history_start();
        assert_eq!(hist.raw, row.csv("history_start").unwrap_or(""));
        if let Some(y) = hist.earliest_year {
            assert!((1700..=2100).contains(&y));
            typed_year += 1;
        }

        let access = row.access();
        assert_eq!(access.url, row.csv("url").unwrap_or(""));
        assert_eq!(access.route, row.csv("api_or_download_route").unwrap_or(""));
        if access.primary_protocol != AccessProtocol::Unknown {
            typed_protocol += 1;
        }
    }

    // Majority of the 242 rows must classify cleanly into typed cadence, protocol, and year.
    assert!(
        typed_cadence >= 200,
        "only {typed_cadence}/242 cadences typed"
    );
    assert!(
        typed_protocol >= 220,
        "only {typed_protocol}/242 access protocols typed"
    );
    assert!(
        typed_year >= 150,
        "only {typed_year}/242 history start years parsed"
    );
}

#[test]
fn spot_check_p0_sources_and_vintage_kind() {
    let cat = live_catalogue();

    let eia01 = cat.row(&SourceId::parse("SRC:EIA-01").unwrap()).unwrap();
    let eia01_access = eia01.access();
    assert_eq!(eia01_access.primary_protocol, AccessProtocol::RestApi);
    assert!(eia01_access.requires_key);

    let eia03 = cat.row(&SourceId::parse("SRC:EIA-03").unwrap()).unwrap();
    assert_eq!(eia03.cadence().primary, CadenceKind::Weekly);
    assert_ne!(eia03.publication_lag().upper_bound, LagBound::Unstated);

    let eia25 = cat.row(&SourceId::parse("SRC:EIA-25").unwrap()).unwrap();
    assert_eq!(
        eia25.access().primary_protocol,
        AccessProtocol::ArcGisFeatureServer
    );

    assert!(VintageKind::ObservedPayload.is_point_in_time_observed());
    assert!(!VintageKind::ReconstructedLatest.is_point_in_time_observed());

    // Regression checks on tricky live catalogue lag strings (decimal, '+', quarters, multi-clause).
    let st32 = cat.row(&SourceId::parse("SRC:ST-32").unwrap()).unwrap();
    assert_eq!(st32.publication_lag().upper_bound, LagBound::Months(6));

    let ca05 = cat.row(&SourceId::parse("SRC:CA-05").unwrap()).unwrap();
    assert_eq!(ca05.publication_lag().upper_bound, LagBound::Months(2));

    let ca25 = cat.row(&SourceId::parse("SRC:CA-25").unwrap()).unwrap();
    assert_eq!(ca25.publication_lag().upper_bound, LagBound::Months(6));

    let geo09 = cat.row(&SourceId::parse("SRC:GEO-09").unwrap()).unwrap();
    assert_eq!(geo09.publication_lag().upper_bound, LagBound::Hours(3));
}
