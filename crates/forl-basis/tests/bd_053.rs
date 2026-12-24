//! BD-053 acceptance and property tests for FORL-qualified non-formula IDs for C4+ isomers
//! and the R-ST-6 byte-equality collision guard (FE-07; plan §53.2, §54.1–§54.2).
//!
//! IO-free K0 test suite (`include_bytes!` fixtures only, zero `std::fs` so L-2 stays clean).

use forl_basis::{
    BANNED_PREFIX_STEMS, CatalogueEntry, CollisionSource, FS_CORPUS_SPECIES_IDS, FS_REV_PINNED,
    FixtureStoreId, ForlCatalogue, FsIdInventory, FsSpeciesIdText, IsomerClass, IsomerError,
    OwnerRulingRef, PrefixScope, SpeciesOrigin, TbpLump, TbpSpecies, UNIQUE_FORMULA_TOKENS,
    guard_bind, is_banned_prefix, is_forbidden_multi_isomer_formula,
    is_rejected_r1_formula_spelling, lump_isomer_class, parse_catalogue_tsv_bytes, qualify,
    qualify_mint_token, reject_lump_as_species, slot_isomer_class,
};
use forl_types::{Digest32, FixKind, SpeciesToken, refusal_catalogue};
use std::collections::BTreeSet;

const FS_IDS_BYTES: &[u8] = include_bytes!("../../../tests/fixtures/bd_053/fs_ids.txt");
const HONEST_ISOLATED_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/bd_053/honest/isolated_fixture_catalogue.tsv");
const PLANTED_COLLIDING_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/bd_053/planted/colliding_catalogue.tsv");
const PLANTED_SHARED_MINT_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/bd_053/planted/shared_store_mint.tsv");

fn fixture_scope(prefix: &str) -> PrefixScope {
    PrefixScope::IsolatedFixture {
        store: FixtureStoreId::new("fixture-bd053"),
        prefix: prefix.to_string(),
    }
}

fn load_fs_inventory() -> FsIdInventory {
    let inv = FsIdInventory::from_tsv_bytes(FS_REV_PINNED, FS_IDS_BYTES)
        .expect("pinned 819d36bd96 FS inventory must parse");
    assert_eq!(inv.len(), 12);
    for id in FS_CORPUS_SPECIES_IDS {
        let tok = SpeciesToken::parse(id).expect("FS id passes R-ST-1");
        assert!(inv.get(&tok).is_some(), "missing FS id `{id}`");
    }
    inv
}

#[test]
fn fs_c4h10_is_n_butane() {
    let inv = load_fs_inventory();
    // Reading FS C4H10 requires NO prefix ruling and resolves to NormalButane (nC4), FsDefined.
    let q = inv
        .read_fs_species("C4H10")
        .expect("reading FS C4H10 needs no prefix ruling");
    assert_eq!(q.slot, TbpSpecies::NormalButane);
    assert_eq!(q.token.as_str(), "C4H10");
    assert_eq!(q.class, IsomerClass::FsDefined);
    assert!(matches!(
        q.origin,
        SpeciesOrigin::FsRead { ref id, ref fs_rev, ref pack }
            if id.as_str() == "C4H10"
                && fs_rev == FS_REV_PINNED
                && pack == "kitchen-v1/lpg-n-butane"
    ));

    // Also via qualify() under an unratified shared scope: FsDefined reads never need OPEN-OWN-02!
    let unratified = PrefixScope::UnratifiedShared {
        prefix: "forl-".into(),
        store: "shared-matdb".into(),
    };
    let q2 = qualify(TbpSpecies::NormalButane, &unratified)
        .expect("FsDefined slot reads cleanly even before OPEN-OWN-02");
    assert_eq!(q2.slot, TbpSpecies::NormalButane);
    assert_eq!(q2.token.as_str(), "C4H10");
    assert_eq!(q2.class, IsomerClass::FsDefined);
}

#[test]
fn isobutane_forl_qualified() {
    let scope = fixture_scope("fixture-px");
    let q = qualify(TbpSpecies::Isobutane, &scope).expect("isolated fixture iC4 allowed");
    assert_eq!(q.slot, TbpSpecies::Isobutane);
    assert_eq!(q.token.as_str(), "fixture-px.isobutane");
    assert_eq!(q.class, IsomerClass::ForlQualified);
    assert!(q.origin.is_fixture_only());

    // Trailing-dash prefix renders cleanly without double delimiter (`forl-` -> `forl.isobutane`).
    let q_dash = qualify(TbpSpecies::Isobutane, &fixture_scope("forl-"))
        .expect("isolated fixture prefix with trailing dash");
    assert_eq!(q_dash.token.as_str(), "forl.isobutane");
}

#[test]
fn never_mint_c4h10_and_multi_isomer_formulas() {
    let scope = fixture_scope("fixture-px");
    // Requesting a FORL mint of C4H10 must refuse (for Isobutane or NormalButane).
    for slot in [TbpSpecies::Isobutane, TbpSpecies::NormalButane] {
        let err = qualify_mint_token("C4H10", slot, &scope).unwrap_err();
        assert!(matches!(err, IsomerError::ForbiddenFormulaMint { .. }));
        let r = err.to_refusal().expect("911 refusal");
        assert_eq!(r.code().value(), 911);
        assert_eq!(r.exit().value(), 8);
        assert_eq!(r.raised_by(), "forl-basis");
    }

    // R-ST-4 multi-isomer formulas (C4+ plus C3H6, C6H6, C7H8, C2H6O) never yield formula tokens.
    let forbidden = [
        ("C3H6", TbpSpecies::Propene),
        ("C4H10", TbpSpecies::Isobutane),
        ("C4H8", TbpSpecies::Isobutane),
        ("C5H12", TbpSpecies::Isopentane),
        ("C5H12", TbpSpecies::NormalPentane),
        ("C6H6", TbpSpecies::Benzene),
        ("C7H8", TbpSpecies::Toluene),
        ("C5H12O", TbpSpecies::Mtbe),
        ("C2H6O", TbpSpecies::Ethanol),
        ("C8H18", TbpSpecies::Isobutane),
    ];
    for (formula, slot) in forbidden {
        assert!(
            is_forbidden_multi_isomer_formula(formula),
            "`{formula}` must be classified as forbidden multi-isomer formula"
        );
        let err = qualify_mint_token(formula, slot, &scope).unwrap_err();
        assert!(
            matches!(err, IsomerError::ForbiddenFormulaMint { .. }),
            "minting `{formula}` must refuse, got {err:?}"
        );
    }

    // R1 rejected formula-qualified spellings (`forl.i-C4H10`, `forl.n-C4H10`, nested dot) and empty suffix must refuse!
    for r1_bad in [
        "forl.i-C4H10",
        "forl.n-C4H10",
        "fixture-px.C4H10",
        "fixture.v1.i-C4H10",
        "fixture-px.",
        "fixture-px.-isobutane",
    ] {
        let err = qualify_mint_token(r1_bad, TbpSpecies::Isobutane, &scope).unwrap_err();
        assert!(
            matches!(err, IsomerError::ForbiddenFormulaMint { .. }),
            "`{r1_bad}` must refuse, got {err:?}"
        );
    }
    assert!(is_rejected_r1_formula_spelling("fixture.v1.i-C4H10"));
    for allowed_non_multi in [
        "H2",
        "H2S",
        "NH3",
        "C2H6",
        "C2H4",
        "C3H8",
        "CH4",
        "C4Olefins",
    ] {
        assert!(
            !is_forbidden_multi_isomer_formula(allowed_non_multi),
            "`{allowed_non_multi}` must not be misclassified as a forbidden multi-isomer formula"
        );
    }

    // Honest name-based token for Isobutane under the same scope succeeds.
    let ok = qualify_mint_token("fixture-px.isobutane", TbpSpecies::Isobutane, &scope)
        .expect("name-based <px>.isobutane must pass");
    assert_eq!(ok.token.as_str(), "fixture-px.isobutane");
    assert_eq!(ok.class, IsomerClass::ForlQualified);
}

#[test]
fn unique_formula_tokens() {
    let scope = fixture_scope("fixture-px");
    let mut minted_bare_formulas = BTreeSet::new();
    for slot in TbpSpecies::ALL {
        match slot_isomer_class(slot) {
            IsomerClass::UniqueFormula => {
                let q = qualify(slot, &scope).expect("UniqueFormula mints under isolated fixture");
                minted_bare_formulas.insert(q.token.as_str().to_string());
            }
            IsomerClass::ForlQualified => {
                let q = qualify(slot, &scope).expect("ForlQualified mints under isolated fixture");
                assert!(
                    q.token.as_str().starts_with("fixture-px."),
                    "ForlQualified slot `{slot:?}` must be qualified, got `{}`",
                    q.token.as_str()
                );
            }
            IsomerClass::FsDefined | IsomerClass::MaterialState | IsomerClass::Lump => {}
        }
    }
    let expected: BTreeSet<String> = UNIQUE_FORMULA_TOKENS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    assert_eq!(
        minted_bare_formulas, expected,
        "H2, H2S, NH3, C2H6, C2H4 must be the ONLY FORL bare formula tokens (R-ST-3)"
    );
}

#[test]
fn collision_identical_bytes_ok() {
    let inv = load_fs_inventory();
    let mut cat = ForlCatalogue::new();

    // Load honest isolated-fixture catalogue containing C4H10 with identical n-butane bytes.
    let entries =
        parse_catalogue_tsv_bytes(HONEST_ISOLATED_BYTES).expect("honest fixture TSV must parse");
    assert!(entries.iter().any(|e| e.id.as_str() == "C4H10"));
    for entry in &entries {
        cat.insert_checked(entry, &inv)
            .unwrap_or_else(|e| panic!("honest entry `{}` failed: {e}", entry.id.as_str()));
    }
    // Idempotent re-registration of identical bytes in the FORL catalogue passes cleanly.
    for entry in &entries {
        guard_bind(entry, &inv, &cat).expect("identical re-registration must be idempotent");
    }
}

#[test]
fn collision_different_bytes_911() {
    let inv = load_fs_inventory();
    let mut cat = ForlCatalogue::new();

    // 1. Planted fixture: C4H10 with differing isobutane bytes -> 911 against FS corpus!
    let planted = parse_catalogue_tsv_bytes(PLANTED_COLLIDING_BYTES)
        .expect("planted colliding TSV must parse");
    assert_eq!(planted.len(), 1);
    let err = guard_bind(&planted[0], &inv, &cat).unwrap_err();
    match &err {
        IsomerError::Collision {
            id,
            existing_digest,
            candidate_digest,
            source,
        } => {
            assert_eq!(id.as_str(), "C4H10");
            assert_ne!(existing_digest, candidate_digest);
            assert_eq!(*source, CollisionSource::FsCorpus);
        }
        other => panic!("expected Collision, got {other:?}"),
    }
    let refusal = err.to_refusal().expect("911 refusal must resolve");
    assert_eq!(refusal.code().value(), 911);
    assert_eq!(refusal.key(), "matdb_id_collision");
    assert_eq!(refusal.exit().value(), 8);
    assert_eq!(refusal.raised_by(), "forl-basis");
    assert_eq!(
        refusal.fix(),
        &FixKind::None {
            why: "supply identical bytes or a FORL-qualified id (R-ST-6)"
        }
    );

    // 2. Cross-store collision inside ForlCatalogue: two FORL entries with same ID and different bytes -> 911!
    let e1 = CatalogueEntry {
        id: SpeciesToken::parse("fixture-px.isobutane").unwrap(),
        slot: Some(TbpSpecies::Isobutane),
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("fixture-a"),
            prefix: "fixture-px".into(),
        },
        payload_bytes: b"store=fixture-a;isobutane=v1".to_vec(),
    };
    let e2 = CatalogueEntry {
        id: SpeciesToken::parse("fixture-px.isobutane").unwrap(),
        slot: Some(TbpSpecies::Isobutane),
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("fixture-b"),
            prefix: "fixture-px".into(),
        },
        payload_bytes: b"store=fixture-b;isobutane=v2-DIFFERENT".to_vec(),
    };
    cat.insert_checked(&e1, &inv).unwrap();
    let err2 = guard_bind(&e2, &inv, &cat).unwrap_err();
    assert!(matches!(
        err2,
        IsomerError::Collision {
            source: CollisionSource::ForlCatalogue,
            ..
        }
    ));
    assert_eq!(err2.to_refusal().unwrap().code().value(), 911);
}

#[test]
fn case_not_folded() {
    let inv = load_fs_inventory();
    let cat = ForlCatalogue::new();

    // `c4h10` (lowercase) is a distinct token from `C4H10` — byte-compared, never case-folded!
    let lower = CatalogueEntry {
        id: SpeciesToken::parse("c4h10").unwrap(),
        slot: None,
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("fixture-case"),
            prefix: "fixture-px".into(),
        },
        payload_bytes: b"distinct-lowercase-token".to_vec(),
    };
    assert_ne!(lower.id, SpeciesToken::parse("C4H10").unwrap());
    guard_bind(&lower, &inv, &cat)
        .expect("case variant `c4h10` must NOT collide with `C4H10` (R-ST-1: never case-folded)");
    // And reading `c4h10` from the FS inventory does NOT match `C4H10`!
    assert!(matches!(
        inv.read_fs_species("c4h10"),
        Err(IsomerError::CrosswalkUnresolved { .. })
    ));
}

#[test]
fn mint_shared_unratified_914_and_banned_prefixes() {
    let inv = load_fs_inventory();
    let cat = ForlCatalogue::new();

    // 1. Direct qualify() into shared store before OPEN-OWN-02 -> 914!
    let unratified = PrefixScope::UnratifiedShared {
        prefix: "forl-".into(),
        store: "shared-matdb".into(),
    };
    for slot in [TbpSpecies::Isobutane, TbpSpecies::Hydrogen] {
        let err = qualify(slot, &unratified).unwrap_err();
        assert!(matches!(err, IsomerError::PrefixUnratified { .. }));
        let r = err.to_refusal().expect("914 refusal");
        assert_eq!(r.code().value(), 914);
        assert_eq!(r.key(), "pack_prefix_unratified");
        assert_eq!(r.exit().value(), 7);
        assert_eq!(r.raised_by(), "forl-basis");
        assert!(
            r.what().contains("OPEN-OWN-02"),
            "914 payload must name OPEN-OWN-02, got: {}",
            r.what()
        );
        assert_eq!(
            r.fix(),
            &FixKind::None {
                why: "prefix awaits OPEN-OWN-02"
            }
        );
    }

    // 2. Planted shared_store_mint.tsv -> guard_bind refuses 914 (exit 7)!
    let planted = parse_catalogue_tsv_bytes(PLANTED_SHARED_MINT_BYTES)
        .expect("planted shared_store_mint TSV must parse");
    let err = guard_bind(&planted[0], &inv, &cat).unwrap_err();
    let r = err.to_refusal().unwrap();
    assert_eq!(r.code().value(), 914);
    assert_eq!(r.exit().value(), 7);
    assert!(r.what().contains("OPEN-OWN-02"));

    // 3. Banned §54.1 prefixes ALWAYS refuse 914 even on isolated fixture or ratified ruling!
    for stem in BANNED_PREFIX_STEMS {
        for px in [stem.to_string(), format!("{stem}-")] {
            assert!(is_banned_prefix(&px), "`{px}` must be banned");
            let err_fix = qualify(TbpSpecies::Isobutane, &fixture_scope(&px)).unwrap_err();
            assert_eq!(err_fix.to_refusal().unwrap().code().value(), 914);
            let err_rat = qualify(
                TbpSpecies::Isobutane,
                &PrefixScope::Ratified(OwnerRulingRef {
                    ruling_id: "OPEN-OWN-02".into(),
                    prefix: px.clone(),
                    adr_digest: Digest32::of_content(b"test-adr"),
                }),
            )
            .unwrap_err();
            assert_eq!(err_rat.to_refusal().unwrap().code().value(), 914);
        }
    }
}

#[test]
fn mint_isolated_fixture_allowed_and_mint_shared_with_ruling_ref() {
    let inv = load_fs_inventory();
    let mut cat = ForlCatalogue::new();

    // 1. Isolated fixture store is allowed at M0 and tagged fixture-only.
    let q_iso = qualify(TbpSpecies::Isobutane, &fixture_scope("fixture-px"))
        .expect("isolated fixture allowed");
    assert!(q_iso.origin.is_fixture_only());
    let entry_iso = CatalogueEntry {
        id: q_iso.token.clone(),
        slot: Some(q_iso.slot),
        origin: q_iso.origin.clone(),
        payload_bytes: b"fixture-only-isobutane".to_vec(),
    };
    cat.insert_checked(&entry_iso, &inv).unwrap();

    // 2. Fixture ruling ref for OPEN-OWN-02 (test-only) is accepted, proving the guard is the only gate.
    let ratified = PrefixScope::Ratified(OwnerRulingRef {
        ruling_id: "OPEN-OWN-02".into(),
        prefix: "forl-".into(),
        adr_digest: Digest32::of_content(b"fixture-test-only-adr"),
    });
    let q_rat =
        qualify(TbpSpecies::Isobutane, &ratified).expect("ratified OPEN-OWN-02 fixture allowed");
    assert_eq!(q_rat.token.as_str(), "forl.isobutane");
    assert!(!q_rat.origin.is_fixture_only());
    let entry_rat = CatalogueEntry {
        id: q_rat.token.clone(),
        slot: Some(q_rat.slot),
        origin: q_rat.origin.clone(),
        payload_bytes: b"ratified-fixture-isobutane".to_vec(),
    };
    guard_bind(&entry_rat, &inv, &cat).unwrap();

    // 3. A ruling ref naming some other ruling (not OPEN-OWN-02) is still refused 914!
    let wrong_ruling = PrefixScope::Ratified(OwnerRulingRef {
        ruling_id: "OPEN-OWN-09".into(),
        prefix: "forl-".into(),
        adr_digest: Digest32::of_content(b"wrong-ruling"),
    });
    let err = qualify(TbpSpecies::Isobutane, &wrong_ruling).unwrap_err();
    assert_eq!(err.to_refusal().unwrap().code().value(), 914);
}

#[test]
fn grammar_r_st_1_10k_property_and_129_byte_refusal() {
    fn oracle_r_st_1(s: &str) -> bool {
        let b = s.as_bytes();
        !b.is_empty()
            && b.len() <= 128
            && b[0].is_ascii_alphanumeric()
            && b.iter()
                .all(|&c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
    }

    // Explicit edge cases: empty, leading punctuation, spaces, slashes, Unicode, 128 ok, 129 fail.
    let max_ok = "A".repeat(128);
    let too_long = "A".repeat(129);
    assert!(FsSpeciesIdText::parse(&max_ok).is_ok());
    let err_129 = FsSpeciesIdText::parse(&too_long).unwrap_err();
    assert_eq!(err_129.code, 511);
    assert_eq!(err_129.subcase, "strict_string_parse");
    assert_eq!(err_129.raised_by(), "forl-types");
    assert_eq!(err_129.exit_code, 5);

    // Relayed through IsomerError::to_refusal() -> 511 strict_string_parse, raised_by = "forl-types", exit 5!
    let relayed = IsomerError::from(err_129).to_refusal().unwrap();
    assert_eq!(relayed.code().value(), 511);
    assert_eq!(relayed.subcase(), Some("strict_string_parse"));
    assert_eq!(relayed.raised_by(), "forl-types");
    assert_eq!(relayed.exit().value(), 5);

    for bad in [
        "",
        "-bad",
        ".bad",
        "_bad",
        "bad space",
        "bad/slash",
        "bad+plus",
        "C4H10\n",
        "café",
    ] {
        let err = FsSpeciesIdText::parse(bad).unwrap_err();
        assert_eq!(err.code, 511);
        assert_eq!(err.subcase, "strict_string_parse");
        assert_eq!(err.raised_by(), "forl-types");
    }

    // 10,000 deterministic pseudo-random strings: accepted iff R-ST-1 regex matches!
    let alphabet: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._- /+():[]@!#$";
    let mut state: u64 = 0x53BD_0053_9E37_79B9;
    let mut accepted = 0usize;
    let mut rejected = 0usize;
    for case in 0..10_000usize {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let len = if case % 200 == 0 {
            129
        } else if case % 200 == 1 {
            0
        } else {
            ((state >> 32) as usize % 36) + 1
        };
        let mut s = String::with_capacity(len);
        let strict_bias = (case % 3) == 0;
        let pool = if strict_bias {
            &alphabet[..65] // strictly inside [A-Za-z0-9._-]
        } else {
            alphabet
        };
        for _ in 0..len {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let ch = pool[((state >> 40) as usize) % pool.len()] as char;
            s.push(ch);
        }
        let expected = oracle_r_st_1(&s);
        let res = FsSpeciesIdText::parse(&s);
        assert_eq!(
            res.is_ok(),
            expected,
            "R-ST-1 mismatch on case {case}: `{s:?}`"
        );
        if expected {
            accepted += 1;
            assert_eq!(res.unwrap().as_str(), s, "token must never be altered");
        } else {
            rejected += 1;
            let err = res.unwrap_err();
            assert_eq!(err.code, 511);
            assert_eq!(err.subcase, "strict_string_parse");
            assert_eq!(err.raised_by(), "forl-types");
        }
    }
    assert!(accepted > 1_000 && rejected > 1_000);
}

#[test]
fn slot_class_table_and_lumps_never_species() {
    use TbpSpecies::*;
    let mut fs_cnt = 0;
    let mut unique_cnt = 0;
    let mut qual_cnt = 0;
    let mut mat_cnt = 0;
    for slot in TbpSpecies::ALL {
        match slot_isomer_class(slot) {
            IsomerClass::FsDefined => fs_cnt += 1,
            IsomerClass::UniqueFormula => unique_cnt += 1,
            IsomerClass::ForlQualified => qual_cnt += 1,
            IsomerClass::MaterialState => mat_cnt += 1,
            IsomerClass::Lump => panic!("TbpSpecies must not be Lump"),
        }
    }
    assert_eq!(fs_cnt, 8);
    assert_eq!(unique_cnt, 5);
    assert_eq!(qual_cnt, 9);
    assert_eq!(mat_cnt, 1);

    // Spot-check key §54.2 table rows.
    assert_eq!(slot_isomer_class(NormalButane), IsomerClass::FsDefined);
    assert_eq!(slot_isomer_class(Isobutane), IsomerClass::ForlQualified);
    assert_eq!(slot_isomer_class(Propene), IsomerClass::ForlQualified);
    assert_eq!(slot_isomer_class(Hydrogen), IsomerClass::UniqueFormula);
    assert_eq!(
        slot_isomer_class(ElementalSulfur),
        IsomerClass::MaterialState
    );

    // Elemental sulfur refuses minting as a gas species (917).
    let s_err = qualify(ElementalSulfur, &fixture_scope("fixture-px")).unwrap_err();
    assert_eq!(s_err.to_refusal().unwrap().code().value(), 917);

    // All 6 TbpLump slots are IsomerClass::Lump and refuse 917 `lump_bound_as_molecule`.
    assert_eq!(TbpLump::ALL.len(), 6);
    for lump in TbpLump::ALL {
        assert_eq!(lump_isomer_class(lump), IsomerClass::Lump);
        let err = reject_lump_as_species(lump);
        let r = err.to_refusal().unwrap();
        assert_eq!(r.code().value(), 917);
        assert_eq!(r.subcase(), Some("lump_bound_as_molecule"));
        assert_eq!(r.raised_by(), "forl-basis");
    }

    // Unmapped FS species (e.g. Ar / He / Ne / SF6 in seed-v1 not in refining tbp5c-v1) -> CrosswalkUnresolved.
    let inv = load_fs_inventory();
    assert!(matches!(
        inv.read_fs_species("SF6"),
        Err(IsomerError::CrosswalkUnresolved { .. })
    ));
}

#[test]
fn refusal_rows_list_raise_site_and_exact_fixes() {
    let cat = refusal_catalogue().expect("installed refusal catalogue must load");

    let r911 = cat
        .row(911)
        .expect("911 matdb_id_collision must be registered");
    assert_eq!(r911.key, "matdb_id_collision");
    assert_eq!(r911.exit, 8);
    assert!(r911.raised_by.contains(&"forl-basis"));
    assert!(r911.raised_by.contains(&"forl-matdb"));
    assert_eq!(
        r911.fix,
        FixKind::None {
            why: "supply identical bytes or a FORL-qualified id (R-ST-6)"
        }
    );

    let r914 = cat
        .row(914)
        .expect("914 pack_prefix_unratified must be registered");
    assert_eq!(r914.key, "pack_prefix_unratified");
    assert_eq!(r914.exit, 7);
    assert!(r914.raised_by.contains(&"forl-basis"));
    assert!(r914.raised_by.contains(&"forl-matdb"));
    assert_eq!(
        r914.fix,
        FixKind::None {
            why: "prefix awaits OPEN-OWN-02"
        }
    );

    let r916 = cat
        .row(916)
        .expect("916 species_crosswalk_unresolved must be registered");
    assert_eq!(r916.key, "species_crosswalk_unresolved");
    assert_eq!(r916.exit, 5);
    assert!(r916.raised_by.contains(&"forl-matdb"));
    assert!(r916.raised_by.contains(&"forl-thermo-bridge"));
    assert!(
        !r916.raised_by.contains(&"forl-basis"),
        "§60.9 assigns 916 to forl-matdb & forl-thermo-bridge only"
    );
}

#[test]
fn namespace_rename_preserves_lineage_digest() {
    // §54.1 Namespace independence: renaming `forl-` to `frefine-` re-renders IDs and raw content hashes
    // while `lineage_digest` and `source_lineage_digest` stay bit-for-bit identical!
    let q_forl = qualify(TbpSpecies::Isobutane, &fixture_scope("forl-")).unwrap();
    let q_frefine = qualify(TbpSpecies::Isobutane, &fixture_scope("frefine-")).unwrap();
    assert_eq!(q_forl.token.as_str(), "forl.isobutane");
    assert_eq!(q_frefine.token.as_str(), "frefine.isobutane");
    assert_eq!(q_forl.lineage_digest, q_frefine.lineage_digest);

    let e_forl = CatalogueEntry {
        id: q_forl.token.clone(),
        slot: Some(TbpSpecies::Isobutane),
        origin: q_forl.origin.clone(),
        payload_bytes: b"pack=forl-refining-v1-species;id=forl.isobutane;cas=75-28-5".to_vec(),
    };
    let e_frefine = CatalogueEntry {
        id: q_frefine.token.clone(),
        slot: Some(TbpSpecies::Isobutane),
        origin: q_frefine.origin.clone(),
        payload_bytes: b"pack=frefine-refining-v1-species;id=frefine.isobutane;cas=75-28-5"
            .to_vec(),
    };
    assert_ne!(e_forl.content_digest(), e_frefine.content_digest());
    assert_eq!(
        e_forl.source_lineage_digest(Some("forl-")),
        e_frefine.source_lineage_digest(Some("frefine-"))
    );
}

#[test]
fn round5_guard_bind_hardening_and_tbp_refinery_wiring() {
    use forl_basis::{TbpBasisPair, TbpBindingError, TbpSpeciesBinding};
    use forl_types::{DependencyRef, ReferenceKind};

    let inv = load_fs_inventory();
    let cat = ForlCatalogue::new();

    // 1. Spoofed FsRead provenance (token not in FS corpus or mismatched origin.id) MUST fail closed!
    let spoof_missing = CatalogueEntry {
        id: SpeciesToken::parse("forl.sneaky").unwrap(),
        slot: Some(TbpSpecies::Isobutane),
        origin: SpeciesOrigin::FsRead {
            id: FsSpeciesIdText::parse("forl.sneaky").unwrap(),
            fs_rev: FS_REV_PINNED.into(),
            pack: "fake".into(),
        },
        payload_bytes: b"spoofed".to_vec(),
    };
    assert!(matches!(
        guard_bind(&spoof_missing, &inv, &cat),
        Err(IsomerError::CrosswalkUnresolved { .. })
    ));
    let spoof_mismatch = CatalogueEntry {
        id: SpeciesToken::parse("C4H10").unwrap(),
        slot: Some(TbpSpecies::NormalButane),
        origin: SpeciesOrigin::FsRead {
            id: FsSpeciesIdText::parse("N2").unwrap(),
            fs_rev: FS_REV_PINNED.into(),
            pack: "seed-v1/n2".into(),
        },
        payload_bytes: b"fs_rev=819d36bd96;pack=kitchen-v1/lpg-n-butane;manifest=data/matdb/kitchen-v1/gases/lpg-n-butane-species/manifest.tsv;species=C4H10;name=n-butane;cas=106-97-8".to_vec(),
    };
    assert!(matches!(
        guard_bind(&spoof_mismatch, &inv, &cat),
        Err(IsomerError::CrosswalkUnresolved { .. })
    ));

    // 2. guard_bind refuses bare multi-isomer formulas, R1 hyphen/dot spellings, and invalid prefix grammar!
    for bad_id in ["C5H12", "forl.i-C4H10", "forl-i-C4H10", "forl-C4H10"] {
        let entry = CatalogueEntry {
            id: SpeciesToken::parse(bad_id).unwrap(),
            slot: Some(TbpSpecies::Isobutane),
            origin: SpeciesOrigin::FixtureOnly {
                store: FixtureStoreId::new("fixture-r5"),
                prefix: "forl".into(),
            },
            payload_bytes: b"bad-formula".to_vec(),
        };
        let err = guard_bind(&entry, &inv, &cat).unwrap_err();
        assert!(
            matches!(err, IsomerError::ForbiddenFormulaMint { .. }),
            "`{bad_id}` must fail R-ST-4 in guard_bind, got {err:?}"
        );
    }
    assert!(!is_forbidden_multi_isomer_formula("C4He"));
    assert!(is_rejected_r1_formula_spelling("forl-i-C4H10"));

    let bad_px = CatalogueEntry {
        id: SpeciesToken::parse("fixture.isobutane").unwrap(),
        slot: Some(TbpSpecies::Isobutane),
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("fixture-r5"),
            prefix: "bad/prefix".into(),
        },
        payload_bytes: b"x".to_vec(),
    };
    let err_px = guard_bind(&bad_px, &inv, &cat).unwrap_err();
    assert_eq!(err_px.to_refusal().unwrap().code().value(), 511);

    // 3. source_lineage_digest uses word-boundary prefix stripping (doesn't corrupt `normal-butane` when prefix=`al`).
    let e_mid = CatalogueEntry {
        id: SpeciesToken::parse("al.isobutane").unwrap(),
        slot: Some(TbpSpecies::Isobutane),
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("fixture-r5"),
            prefix: "al-".into(),
        },
        payload_bytes: b"kind=normal-butane;id=al.isobutane".to_vec(),
    };
    let e_other = CatalogueEntry {
        id: SpeciesToken::parse("zz.isobutane").unwrap(),
        slot: Some(TbpSpecies::Isobutane),
        origin: SpeciesOrigin::FixtureOnly {
            store: FixtureStoreId::new("fixture-r5"),
            prefix: "zz-".into(),
        },
        payload_bytes: b"kind=normal-butane;id=zz.isobutane".to_vec(),
    };
    assert_eq!(
        e_mid.source_lineage_digest(Some("al-")),
        e_other.source_lineage_digest(Some("zz-"))
    );

    // 4. TbpBasisPair::refinery (BD-052) is wired to reject R1 spellings, C4+ formulas, and banned §54.1 prefixes!
    let dep = |k: &str| DependencyRef {
        kind: ReferenceKind::parse(k).unwrap(),
        digest: Digest32::of_content(k.as_bytes()),
    };
    let std_ref = ReferenceKind::parse("std-gas-298k").unwrap();
    let scope = fixture_scope("fixture-px");
    for rejected in ["forl.i-C4H10", "C4H8", "fchem.isobutane", "foil.isobutane"] {
        let res = TbpBasisPair::refinery(
            &dep("tbp5c-v1"),
            |slot| {
                let tok = if slot == TbpSpecies::Isobutane {
                    SpeciesToken::parse(rejected).unwrap()
                } else if slot == TbpSpecies::ElementalSulfur {
                    SpeciesToken::parse("S").unwrap()
                } else {
                    qualify(slot, &scope).unwrap().token
                };
                Some(TbpSpeciesBinding {
                    token: tok,
                    standard_state: std_ref.clone(),
                })
            },
            |lump| Some(dep(&format!("lump-{lump:?}"))),
        );
        assert!(
            matches!(res, Err(TbpBindingError::ReservedSpecies(ref t)) if t.as_str() == rejected),
            "TbpBasisPair::refinery must reject `{rejected}` on Isobutane, got {:?}",
            res.err()
        );
    }
    // Honest control: qualifying every TbpSpecies through BD-053's qualify() admits TbpBasisPair::refinery cleanly!
    let honest = TbpBasisPair::refinery(
        &dep("tbp5c-v1"),
        |slot| {
            let tok = if slot == TbpSpecies::ElementalSulfur {
                SpeciesToken::parse("S").unwrap()
            } else {
                qualify(slot, &scope).unwrap().token
            };
            Some(TbpSpeciesBinding {
                token: tok,
                standard_state: std_ref.clone(),
            })
        },
        |lump| Some(dep(&format!("lump-{lump:?}"))),
    );
    assert!(
        honest.is_ok(),
        "BD-053 qualified species must admit TbpBasisPair::refinery cleanly: {:?}",
        honest.err()
    );
}

/// A lump has no molecule to give, coke on its way to elemental carbon least of all. The way out is to keep it as a lump.
#[test]
fn a_lump_asked_for_its_molecule_exits_with_five() {
    for lump in TbpLump::ALL {
        let refusal = reject_lump_as_species(lump).to_refusal().unwrap();
        assert_eq!(refusal.code().value(), 917, "{lump:?}");
        assert_eq!(refusal.subcase(), Some("lump_bound_as_molecule"));
        assert_eq!(refusal.exit().value(), 5, "{lump:?}");
        assert_eq!(
            refusal.fix(),
            &FixKind::NarrowClaim {
                class: "attributed_lump"
            }
        );
    }
}
