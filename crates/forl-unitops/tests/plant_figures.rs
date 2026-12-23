//! Every plant figure names a unit, a kind, a page and a source whose bytes are recorded. Whether the digits are the
//! source's own is checked by `scripts/plant/check_figures.py`, which reads the documents.
mod plant;

use std::collections::BTreeSet;

const KINDS: [&str; 9] = [
    "measured",
    "design",
    "correlation",
    "predicted by the authors",
    "derived by the authors",
    "simulated by the authors",
    "fitted by the authors",
    "entered by the authors in a simulator",
    "default of the authors' simulator",
];

#[test]
fn every_figure_has_a_unit_a_kind_a_page_and_a_recorded_source() {
    let sources = plant::sources();
    let ids: BTreeSet<_> = sources.iter().map(|s| s[0]).collect();
    assert_eq!(ids.len(), sources.len(), "a source id is used twice");
    for [id, title, identifier, address, licence, bytes, sha256] in &sources {
        assert!(
            !title.is_empty() && !identifier.is_empty() && !licence.is_empty(),
            "{id}"
        );
        assert!(address.starts_with("https://"), "{id}: {address}");
        // An archive that prints the time of the download into the document never serves the same bytes twice.
        if [bytes, sha256] != [&"varies", &"varies"] {
            assert!(bytes.parse::<u64>().is_ok_and(|n| n > 0), "{id}: {bytes}");
            assert!(
                sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit()),
                "{id}: {sha256}"
            );
        }
    }

    let figures = plant::figures();
    let mut seen = BTreeSet::new();
    let mut used = BTreeSet::new();
    for f in &figures {
        assert!(f.value().is_finite(), "{f:?}");
        assert!(!f.unit.is_empty(), "{f:?}");
        assert!(KINDS.contains(&f.kind), "{f:?}");
        assert!(ids.contains(f.source), "{f:?}");
        // "image 316": the number stands in a picture on that page.
        let page = f.page.strip_prefix("image ").unwrap_or(f.page);
        assert!(
            f.page == "-" || page.parse::<u32>().is_ok_and(|p| p > 0),
            "{f:?}"
        );
        assert!(seen.insert((f.case, f.quantity)), "twice: {f:?}");
        used.insert(f.source);
    }
    for point in plant::solubility() {
        let [role, .., source, page] = point;
        assert!(["fit", "check"].contains(&role), "{point:?}");
        assert!(page == "-" || page.parse::<u32>().is_ok(), "{point:?}");
        used.insert(source);
    }
    // The other way round, a figure or a solubility point without a recorded source fails here as well.
    assert_eq!(used, ids, "a source without figures");
}
