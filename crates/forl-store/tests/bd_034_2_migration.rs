//! BD-034.2's migration lock: §62.1's registry lock (ADR-017) over durable schemas, 304 `freeze_without_ruling` and
//! 502 `schema_change_without_migration` (§60.9). Each test works in its own scratch journal. The rulings are the live
//! `registries/owner_rulings.toml`, where OPEN-OWN-18 and OPEN-R1-04 are still `Default`; a test that needs them ruled
//! marks them `Ruled` in its own copy of the rows, a fixture ruling, never in the file.

use forl_registry::schemas::{OwnerRulings, OwnerRulingsRows, RulingStatus};
use forl_store::{
    Anchor, CasRef, FieldKind, Journal, MIGRATION_SCHEMA, Metadata, RECORD_SCHEMAS,
    REGISTRY_LOCK_RULINGS, RegistryLoad, SchemaStatus, StoreError, installed_phase, load_registry,
    record_layouts,
};
use forl_types::{
    AxisStamp, Decoder, Digest32, Encoder, FixKind, QuadTemporalStamp, RightsLabel, SchemaId,
    TimeAxis, UtcInstant, refusal_catalogue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let p = std::env::temp_dir().join(format!(
                "forl-store-migration-{}-{}",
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

fn stamp() -> AxisStamp {
    AxisStamp::Utc(
        QuadTemporalStamp::new(
            TimeAxis::Utc,
            (UtcInstant(0), UtcInstant(1)),
            None,
            UtcInstant(10),
            UtcInstant(10),
            None,
        )
        .unwrap(),
    )
}

/// The fixture schema's domain, and the schema id its version-`v` records carry.
fn widget() -> SchemaId {
    SchemaId::parse("forl.fixture.widget").unwrap()
}
fn widget_v(v: u32) -> SchemaId {
    SchemaId::parse(&format!("forl.fixture.widget.v{v}")).unwrap()
}

/// Two layouts of the fixture schema: v1 is (name), v2 is (name, unit).
fn layout(v: u32) -> Digest32 {
    Digest32::of_content(format!("forl.fixture.widget layout v{v}").as_bytes())
}

fn live_rulings() -> OwnerRulingsRows {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let installed = installed_phase(&dir).unwrap();
    match load_registry::<OwnerRulings>(&dir, installed).unwrap() {
        RegistryLoad::Loaded(loaded) => loaded.rows,
        RegistryLoad::NotInstalled { .. } => panic!("owner_rulings.toml is a WK0 registry"),
    }
}

/// The live rows with `ruled` marked `Ruled` and given an ADR: a fixture ruling.
fn ruled(ruled: &[(&str, Option<&str>)]) -> OwnerRulingsRows {
    let mut rows = live_rulings();
    for (id, adr) in ruled {
        let row = rows.rulings.get_mut(*id).unwrap_or_else(|| panic!("{id}"));
        row.status = RulingStatus::Ruled;
        row.adr = adr.map(str::to_owned);
    }
    rows
}

fn all_ruled() -> OwnerRulingsRows {
    ruled(&[
        ("OPEN-OWN-18", Some("ADR-017")),
        ("OPEN-R1-04", Some("ADR-005")),
    ])
}

fn declare(
    j: &mut Journal,
    at: Anchor,
    v: u32,
    migration: Option<CasRef>,
) -> Result<Anchor, StoreError> {
    j.declare_schema(
        at,
        &widget(),
        layout(v),
        migration,
        stamp(),
        RightsLabel::default(),
    )
}

fn freeze(j: &mut Journal, at: Anchor, rulings: &OwnerRulingsRows) -> Result<Anchor, StoreError> {
    j.freeze_schema(at, &widget(), rulings, stamp(), RightsLabel::default())
}

/// A fixture-lane record: one widget under the version-`v` layout.
fn widget_record(j: &mut Journal, at: Anchor, v: u32, name: &str) -> Anchor {
    let mut e = Encoder::new();
    e.field(name.as_bytes());
    if v >= 2 {
        e.field(b"kg");
    }
    let meta = Metadata {
        schema: widget_v(v),
        stamp: stamp(),
        rights: RightsLabel::default(),
        corrects: None,
    };
    j.append(at, meta, &e.into_bytes()).unwrap()
}

fn status(j: &mut Journal) -> SchemaStatus {
    let head = j.head();
    j.migration_lock(head)
        .unwrap()
        .schema(&widget())
        .expect("declared")
        .status
        .clone()
}

#[test]
fn migration_lock_provisional() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    // A new schema enters the lock as version 1, provisional; the same layout again appends nothing.
    let genesis = j.head();
    let a = declare(&mut j, genesis, 1, None).unwrap();
    assert_eq!(declare(&mut j, a, 1, None).unwrap(), a);
    assert_eq!(j.head(), a);
    // Before the freeze a layout may change: the change is version 2, still provisional, and needs no migration record.
    let b = declare(&mut j, a, 2, None).unwrap();
    let lock = j.migration_lock(b).unwrap();
    let schema = lock.schema(&widget()).unwrap();
    assert_eq!(schema.status, SchemaStatus::Provisional);
    assert_eq!(
        schema.versions,
        BTreeMap::from([(1, layout(1)), (2, layout(2))])
    );
    assert_eq!(schema.current(), (2, layout(2)));
    // A lock decision on a stale view refuses 502, even one that would append nothing.
    for error in [
        declare(&mut j, a, 2, None).unwrap_err(),
        freeze(&mut j, a, &all_ruled()).unwrap_err(),
    ] {
        assert_eq!(error.refusal_code(), Some(502), "{error}");
    }
    assert_eq!(j.head(), b);

    // Freezing under the live rulings refuses 304 freeze_without_ruling, naming both pending rulings.
    let error = freeze(&mut j, b, &live_rulings()).unwrap_err();
    let StoreError::FreezeWithoutRuling { domain, pending } = &error else {
        panic!("{error}");
    };
    assert_eq!(domain, &widget());
    assert_eq!(pending, &REGISTRY_LOCK_RULINGS.map(str::to_owned).to_vec());
    let refusal = error.to_refusal().unwrap().expect("304 is registered");
    assert_eq!(
        (
            refusal.code().value(),
            refusal.subcase(),
            refusal.exit().value(),
            refusal.raised_by()
        ),
        (304, Some("freeze_without_ruling"), 7, "forl-store")
    );
    assert!(
        matches!(refusal.fix(), FixKind::HumanAct { .. }),
        "{:?}",
        refusal.fix()
    );
    for ruling in REGISTRY_LOCK_RULINGS {
        assert!(refusal.what().contains(ruling), "{}", refusal.what());
    }
    assert_eq!(j.head(), b);
    assert_eq!(status(&mut j), SchemaStatus::Provisional);

    // One ruling is not enough, and a `Ruled` row without its ADR does not count.
    for (rows, still) in [
        (
            ruled(&[("OPEN-OWN-18", Some("ADR-017"))]),
            vec!["OPEN-R1-04"],
        ),
        (
            ruled(&[("OPEN-OWN-18", Some("ADR-017")), ("OPEN-R1-04", None)]),
            vec!["OPEN-R1-04"],
        ),
        (
            ruled(&[("OPEN-R1-04", Some("ADR-005"))]),
            vec!["OPEN-OWN-18"],
        ),
    ] {
        match freeze(&mut j, b, &rows) {
            Err(StoreError::FreezeWithoutRuling { pending, .. }) => assert_eq!(pending, still),
            other => panic!("{other:?}"),
        }
        assert_eq!(j.head(), b);
    }

    // With both ruled (a fixture ruling), the freeze is admitted at the current version and cites both ADRs.
    let c = freeze(&mut j, b, &all_ruled()).unwrap();
    assert_eq!(
        status(&mut j),
        SchemaStatus::Frozen {
            version: 2,
            rulings: vec![
                ("OPEN-OWN-18".to_owned(), "ADR-017".to_owned()),
                ("OPEN-R1-04".to_owned(), "ADR-005".to_owned())
            ],
            at: c,
        }
    );
    // Freezing a frozen schema appends nothing.
    assert_eq!(freeze(&mut j, c, &all_ruled()).unwrap(), c);
    assert_eq!(j.head(), c);
}

#[test]
fn post_freeze_change_502() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    let a = declare(&mut j, genesis, 1, None).unwrap();
    let a = widget_record(&mut j, a, 1, "first");
    let b = freeze(&mut j, a, &all_ruled()).unwrap();
    let b = widget_record(&mut j, b, 1, "second");

    // A changed layout after the freeze, without a migration record, refuses 502 schema_change_without_migration.
    let error = declare(&mut j, b, 2, None).unwrap_err();
    assert!(
        matches!(&error, StoreError::SchemaChangeWithoutMigration { domain, frozen: 1, current: 1 } if *domain == widget()),
        "{error}"
    );
    let refusal = error.to_refusal().unwrap().expect("502 is registered");
    assert_eq!(
        (
            refusal.code().value(),
            refusal.subcase(),
            refusal.exit().value(),
            refusal.raised_by()
        ),
        (
            502,
            Some("schema_change_without_migration"),
            6,
            "forl-store"
        )
    );
    assert_eq!(
        refusal.fix(),
        &FixKind::SupplyInput {
            field: "migration_record"
        }
    );
    assert_eq!(j.head(), b);

    // A migration record must be in CAS: an absent one refuses 506 and appends nothing.
    let absent = CasRef {
        digest: Digest32::from_bytes([7; 32]),
        len: 9,
    };
    let error = declare(&mut j, b, 2, Some(absent)).unwrap_err();
    assert_eq!(error.refusal_code(), Some(506), "{error}");
    assert_eq!(j.head(), b);

    // With its migration record the change is admitted as version 2; the schema stays frozen and keeps version 1.
    let migration = j
        .blobs()
        .put(b"widget v1 -> v2: add unit, default kg")
        .unwrap();
    let c = declare(&mut j, b, 2, Some(migration)).unwrap();
    let c = widget_record(&mut j, c, 2, "third");
    let lock = j.migration_lock(c).unwrap();
    let schema = lock.schema(&widget()).unwrap();
    assert!(schema.is_frozen());
    assert_eq!(
        schema.versions,
        BTreeMap::from([(1, layout(1)), (2, layout(2))])
    );
    assert_eq!(schema.migrations, BTreeMap::from([(2, migration)]));
    // The same layout again is no change.
    assert_eq!(declare(&mut j, c, 2, None).unwrap(), c);

    // Old records still decode: every record's version is one the lock retains, and each decodes with its version's
    // decoder (v1: name; v2: name, unit).
    let mut decoded = Vec::new();
    j.project_as_of(
        c,
        &forl_types::AxisAsOf::Utc(
            forl_types::AsOf::new(TimeAxis::Utc, UtcInstant(i64::MAX), UtcInstant(i64::MAX))
                .unwrap(),
        ),
        (),
        |_, _, meta, bytes| {
            let Some(v) = (1..=2).find(|v| meta.schema == widget_v(*v)) else {
                return Ok(());
            };
            assert!(schema.versions.contains_key(&v), "v{v} retained");
            let mut d = Decoder::new("forl.fixture.widget", &bytes);
            let name = d.text().unwrap().to_owned();
            let unit = (v >= 2).then(|| d.text().unwrap().to_owned());
            d.finish().unwrap();
            decoded.push((v, name, unit));
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        decoded,
        [
            (1, "first".to_owned(), None),
            (1, "second".to_owned(), None),
            (2, "third".to_owned(), Some("kg".to_owned()))
        ]
    );
}

#[test]
fn freeze_alias_spellings() {
    // §60.9: registry_lock_unratified and migration_lock_held are exact aliases of 304 freeze_without_ruling.
    let catalogue = refusal_catalogue().unwrap();
    for alias in ["registry_lock_unratified", "migration_lock_held"] {
        let (code, subcase) = catalogue
            .canonical_alias(alias)
            .unwrap_or_else(|| panic!("{alias} is registered"));
        assert_eq!(
            (code.value(), subcase),
            (304, Some("freeze_without_ruling")),
            "{alias}"
        );
        // An alias is read compatibility only; it is never emitted as a key.
        assert!(
            catalogue
                .resolve_key(alias, "forl-store", "fixture".into())
                .is_err()
        );
    }
    // While the lock holds, the fixture lane keeps running: a refused freeze leaves provisional writes open.
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    let a = declare(&mut j, genesis, 1, None).unwrap();
    let error = freeze(&mut j, a, &live_rulings()).unwrap_err();
    let refusal = error.to_refusal().unwrap().unwrap();
    assert!(refusal.what().contains("OPEN-OWN-18"), "{}", refusal.what());
    let b = widget_record(&mut j, a, 1, "fixture lane");
    assert_eq!(b.seq, a.seq + 1);
}

#[test]
fn the_lock_replays_after_reopen() {
    let s = Scratch::new();
    let before = {
        let mut j = Journal::create(&s.0).unwrap();
        let genesis = j.head();
        let a = declare(&mut j, genesis, 1, None).unwrap();
        let b = freeze(&mut j, a, &all_ruled()).unwrap();
        let migration = j.blobs().put(b"v1 -> v2").unwrap();
        let c = declare(&mut j, b, 2, Some(migration)).unwrap();
        j.migration_lock(c).unwrap()
    };
    let mut j = Journal::open(&s.0).unwrap();
    let head = j.head();
    assert_eq!(j.migration_lock(head).unwrap(), before);
    assert_eq!(before.len(), 1);
}

#[test]
fn an_undeclared_schema_cannot_freeze() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let genesis = j.head();
    let error = freeze(&mut j, genesis, &all_ruled()).unwrap_err();
    assert!(
        matches!(&error, StoreError::UndeclaredSchema { domain } if *domain == widget()),
        "{error}"
    );
    assert_eq!(error.refusal_code(), None, "a caller defect, not a code");
    assert_eq!(j.head(), genesis);
}

#[test]
fn planted_lock_records_refuse() {
    let meta = || Metadata {
        schema: SchemaId::parse(MIGRATION_SCHEMA).unwrap(),
        stamp: stamp(),
        rights: RightsLabel::default(),
        corrects: None,
    };
    // A body that does not decode refuses 902.
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let head = j.append(j.head(), meta(), b"not a lock record").unwrap();
    let error = j.migration_lock(head).unwrap_err();
    assert_eq!(error.refusal_code(), Some(902), "{error}");

    // A well-formed record that contradicts the lock (a freeze of a schema never declared) is rejected on replay.
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let mut e = Encoder::new();
    e.field(b"freeze");
    e.field(widget().as_str().as_bytes());
    e.field(&1u32.to_le_bytes());
    e.field(&0u32.to_le_bytes());
    let head = j.append(j.head(), meta(), &e.into_bytes()).unwrap();
    let error = j.migration_lock(head).unwrap_err();
    assert!(
        matches!(error, StoreError::LockRecordRejected { seq: 1, .. }),
        "{error}"
    );
    assert_eq!(
        error.refusal_code(),
        None,
        "a contradiction, not a decode failure"
    );
}

#[test]
fn the_stores_own_schemas_stand_in_its_lock() {
    let s = Scratch::new();
    let mut j = Journal::create(&s.0).unwrap();
    let ids: BTreeSet<&str> = RECORD_SCHEMAS.iter().map(|row| row.id).collect();
    let layouts = record_layouts(RECORD_SCHEMAS);
    assert!(layouts.keys().eq(ids.iter()));
    let head = j.head();
    let head = j
        .declare_record_schemas(head, &stamp(), &RightsLabel::default())
        .unwrap();
    assert_eq!(head.seq, ids.len() as u64);
    let lock = j.migration_lock(head).unwrap();
    assert!(
        lock.iter()
            .map(|(id, _)| id.as_str())
            .eq(ids.iter().copied())
    );
    for (id, schema) in lock.iter() {
        assert_eq!(schema.status, SchemaStatus::Provisional, "{id}");
        assert_eq!(schema.current(), (1, layouts[id.as_str()]), "{id}");
    }
    // The same build again appends nothing, frozen or not.
    let own = SchemaId::parse(MIGRATION_SCHEMA).unwrap();
    let head = j
        .freeze_schema(head, &own, &all_ruled(), stamp(), RightsLabel::default())
        .unwrap();
    let again = j.declare_record_schemas(head, &stamp(), &RightsLabel::default());
    assert_eq!(again.unwrap(), head);

    // One field of the frozen schema renamed, retyped, moved or left out, or one variant left out, is another layout; it
    // is refused under a log that froze this one, and it leaves every other schema's layout alone.
    let at = RECORD_SCHEMAS
        .iter()
        .position(|row| row.id == MIGRATION_SCHEMA)
        .unwrap();
    let changed = |fields: &'static [(&'static str, FieldKind)]| {
        let mut rows = RECORD_SCHEMAS.to_vec();
        rows[at].fields = fields;
        rows
    };
    let held = RECORD_SCHEMAS[at].fields;
    let with = |change: fn(&mut Vec<(&'static str, FieldKind)>)| {
        let mut fields = held.to_vec();
        change(&mut fields);
        changed(fields.leak())
    };
    let mut one_variant_less = RECORD_SCHEMAS.to_vec();
    one_variant_less.remove(at);
    for rows in [
        with(|fields| fields[1].0 = "schema"),
        with(|fields| fields[2].1 = FieldKind::U64),
        with(|fields| fields.swap(1, 0)),
        with(|fields| fields.truncate(3)),
        one_variant_less,
    ] {
        let other = record_layouts(&rows);
        let differing: Vec<&str> = other
            .iter()
            .filter(|(id, layout)| layouts[**id] != **layout)
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(differing, [MIGRATION_SCHEMA]);
        let error = j
            .declare_schema(
                head,
                &own,
                other[MIGRATION_SCHEMA],
                None,
                stamp(),
                RightsLabel::default(),
            )
            .unwrap_err();
        assert_eq!(error.refusal_code(), Some(502), "{error}");
    }
}
