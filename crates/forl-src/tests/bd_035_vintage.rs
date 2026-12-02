//! BD-035's source vintages: the live catalogue gates and labels each vintage that forl-store records (§49.6, §49.9,
//! INV-DATA-06). Each test works in its own scratch journal.

use forl_src::{LicenceObligation, RightsRefusal, SourceCatalog, VintageError};
use forl_store::{Journal, Vintage, installed_phase};
use forl_types::{
    AsOf, AxisAsOf, AxisStamp, Digest32, QuadTemporalStamp, SourceId, TimeAxis, UtcInstant,
    VintageId,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let p = std::env::temp_dir().join(format!(
                "forl-src-vintage-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&p) {
                Ok(()) => return Self(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{e}"),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn catalogue() -> SourceCatalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let installed = installed_phase(&dir).expect("milestones.toml");
    SourceCatalog::load(&dir, installed).unwrap_or_else(|e| panic!("{e}"))
}

fn stamp(t: i64) -> AxisStamp {
    AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(1)),
            None,
            UtcInstant(t),
            UtcInstant(t),
            None,
        )
        .unwrap(),
    )
}

fn src(id: &str) -> SourceId {
    SourceId::parse(id).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn vintage(j: &Journal, source: &SourceId, bytes: &[u8]) -> Vintage {
    Vintage {
        source: source.clone(),
        vintage: VintageId::parse("2024-annual.r2025-03").unwrap(),
        payload: j.blobs().put(bytes).unwrap(),
    }
}

fn everything(j: &mut Journal) -> forl_store::VintageIndex {
    let head = j.head();
    let all = AxisAsOf::Utc(
        AsOf::new(TimeAxis::Utc, UtcInstant(i64::MAX), UtcInstant(i64::MAX)).unwrap(),
    );
    j.vintages_as_of(head, &all).unwrap()
}

#[test]
fn a_catalogued_vintage_carries_its_rows_rights() {
    let catalogue = catalogue();
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    // A TIER-A federal row, and a `tu` row (ST-01, one of BD-375's P0 unknown-terms rows).
    let mut head = j.head();
    for id in ["SRC:EIA-01", "SRC:ST-01"] {
        let v = vintage(&j, &src(id), id.as_bytes());
        head = catalogue
            .append_vintage(&mut j, head, &v, stamp(10))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
    }
    let index = everything(&mut j);
    assert_eq!(index.len(), 2);
    for record in index.iter() {
        let source = &record.vintage.source;
        let expected = catalogue.row(source).unwrap().rights().unwrap().label();
        assert_eq!(record.rights, expected, "{source}");
        assert!(record.rights.sources.contains(source), "{source}");
    }
    let st01 = index.of_source(&src("SRC:ST-01")).next().unwrap().1;
    assert!(
        st01[0]
            .rights
            .licences
            .contains(&LicenceObligation::TermsUnverified.id()),
        "a tu row's vintage stays in quarantine"
    );
    let eia01 = index.of_source(&src("SRC:EIA-01")).next().unwrap().1;
    assert!(
        !eia01[0]
            .rights
            .licences
            .contains(&LicenceObligation::TermsUnverified.id())
    );
}

#[test]
fn an_uncatalogued_vintage_is_508_and_not_recorded() {
    let catalogue = catalogue();
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    let v = vintage(&j, &src("SRC:EPA-99"), b"no row");
    let error = catalogue
        .append_vintage(&mut j, genesis, &v, stamp(10))
        .unwrap_err();
    assert!(
        matches!(
            &error,
            VintageError::Rights(RightsRefusal::UncataloguedSource { source }) if *source == src("SRC:EPA-99")
        ),
        "{error:?}"
    );
    let refusal = error.to_refusal().unwrap().expect("508 is registered");
    assert_eq!(
        (
            refusal.code().value(),
            refusal.exit().value(),
            refusal.raised_by()
        ),
        (508, 7, "forl-src")
    );
    assert_eq!(j.head(), genesis);
}

#[test]
fn a_no_data_row_records_no_vintage() {
    let catalogue = catalogue();
    let no_data = catalogue
        .iter()
        .find(|row| row.tier.is_none())
        .expect("Appendix I has no-data rows")
        .source_id
        .clone();
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    let v = vintage(&j, &no_data, b"no rights");
    let error = catalogue
        .append_vintage(&mut j, genesis, &v, stamp(10))
        .unwrap_err();
    assert!(
        matches!(&error, VintageError::NoData { source } if *source == no_data),
        "{error:?}"
    );
    assert!(error.to_refusal().is_err(), "a defect, not a code");
    assert_eq!(j.head(), genesis);
}

#[test]
fn store_refusals_are_relayed() {
    let catalogue = catalogue();
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    let absent = Vintage {
        source: src("SRC:EIA-01"),
        vintage: VintageId::parse("r1").unwrap(),
        payload: forl_store::CasRef {
            digest: Digest32::from_bytes([9; 32]),
            len: 3,
        },
    };
    let error = catalogue
        .append_vintage(&mut j, genesis, &absent, stamp(10))
        .unwrap_err();
    let refusal = error.to_refusal().unwrap().expect("506 is registered");
    assert_eq!(
        (refusal.code().value(), refusal.raised_by()),
        (506, "forl-store")
    );
    assert_eq!(j.head(), genesis);
}
