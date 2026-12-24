#![cfg(feature = "domain-types")]

use forl_types::*;
use std::str::FromStr;

fn catalogue_parts() -> (Vec<RefusalRow>, Vec<RefusalAlias>, Vec<RefusalTombstone>) {
    let catalogue = refusal_catalogue().expect("the authored catalogue must validate");
    (
        catalogue.rows().cloned().collect(),
        catalogue.aliases().cloned().collect(),
        catalogue.tombstones().cloned().collect(),
    )
}

fn fields(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut d = Decoder::new("test.refusal.fields", bytes);
    let mut result = Vec::new();
    while !d.is_empty() {
        result.push(d.field().unwrap().to_vec());
    }
    d.finish().unwrap();
    result
}

fn encode_fields(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut e = Encoder::new();
    for field in fields {
        e.field(field);
    }
    e.into_bytes()
}

#[test]
fn code_exit_and_registry_reference_spellings_are_strict() {
    assert_eq!(RefusalCode::new(109).unwrap().to_string(), "FORL-REF-109");
    assert_eq!(
        RefusalCode::from_str("FORL-REF-109").unwrap().family(),
        Family::Law
    );
    for value in [
        "109",
        "forl-ref-109",
        "FORL-REF-0109",
        "FORL-REF-099",
        "FORL-REF-109 ",
        "FORL-REF-+109",
    ] {
        assert!(value.parse::<RefusalCode>().is_err(), "{value}");
    }
    for value in [0, 1, 99, 1000, u16::MAX] {
        assert!(RefusalCode::new(value).is_err());
    }
    for value in [0, 2, 3, 4, 5, 6, 7, 8, 9] {
        assert_eq!(ExitCode::new(value).unwrap().value(), value);
    }
    for value in [1, 10, u8::MAX] {
        assert!(ExitCode::new(value).is_err());
    }
    let reference: RegistryRef = "refusals.toml#109/as_of_cross_world".parse().unwrap();
    assert_eq!(reference.code().value(), 109);
    assert_eq!(reference.subcase(), Some("as_of_cross_world"));
    assert_eq!(reference.to_string(), "refusals.toml#109/as_of_cross_world");
    for value in [
        "refusals.toml#0109/as_of_cross_world",
        "refusals.toml#109/",
        "refusals.toml#109/as_of_cross_world/extra",
        "refusals.toml#109/Upper",
        "refusals.toml#109/double__underscore",
        "refusals.toml#109/trailing_",
        "refusals.toml#109/a-b",
        "refusals.toml#FORL-REF-109",
    ] {
        assert!(value.parse::<RegistryRef>().is_err(), "{value}");
    }
}

#[test]
fn required_names_have_registered_owners_and_typed_remedies() {
    let catalogue = refusal_catalogue().unwrap();
    let cases = [
        (
            "uncited_number_in_agent_text",
            214,
            "forl-claim",
            FixKind::AttachAdmissibleClaimOrRemoveDecisiveness,
        ),
        (
            "pack_unacknowledged_gap",
            215,
            "forl-warrant",
            FixKind::ResolveOrAcknowledgeGap,
        ),
        (
            "confirmation_entropy_not_os",
            719,
            "forl-arena",
            FixKind::UseAttestedOsEntropy,
        ),
        (
            "binary_interaction_unsourced",
            927,
            "forl-thermo-bridge",
            FixKind::SourceBinaryInteraction,
        ),
    ];
    for (key, code, owner, fix) in cases {
        let refusal = catalogue
            .resolve_key(key, owner, format!("fixture for {key}"))
            .unwrap();
        assert_eq!(refusal.code().value(), code);
        assert_eq!(refusal.key(), key);
        assert_eq!(refusal.owner(), owner);
        assert_eq!(refusal.raised_by(), owner);
        assert_eq!(refusal.fix(), &fix);
    }
    assert_eq!(FixKind::ReplanAfter.required_arguments(), &["winner", "at"]);
    assert_eq!(
        FixKind::SourceBinaryInteraction.required_arguments(),
        &["pair"]
    );
}

#[test]
fn a_unit_that_does_not_converge_is_infeasible_or_leaves_its_envelope_refuses_under_the_law() {
    let catalogue = refusal_catalogue().unwrap();
    let units = [
        (107, "nonconvergence_within_budget"),
        (108, "unit_infeasible"),
        (110, "mv_outside_envelope_or_iow"),
    ];
    for (code, key) in units {
        // The code and the key name one refusal, and it means the same whether a unit or the flowsheet raises it.
        for raiser in ["forl-unitops", "forl-flowsheet"] {
            let refusal = Refusal::new(code, None, raiser, "fixture".into()).unwrap();
            assert_eq!(
                catalogue.resolve_key(key, raiser, "fixture".into()),
                Ok(refusal.clone())
            );
            assert_eq!(refusal.key(), key);
            assert_eq!(refusal.class(), RefusalClass::Law);
            assert_eq!(refusal.code().family(), Family::Law);
            assert_eq!(refusal.exit().value(), 3);
            assert_eq!(refusal.owner(), "forl-unitops");
            assert_eq!(refusal.raised_by(), raiser);
        }
    }
    // A work budget that runs out is none of them: it is no law of the plant, and it exits differently.
    let budget = Refusal::new(903, None, "forl-flowsheet", "fixture".into()).unwrap();
    assert_eq!(budget.key(), "work_budget_exhausted");
    assert_eq!(budget.class(), RefusalClass::Substrate);
    assert_eq!(budget.exit().value(), 4);
    assert!(units.iter().all(|(_, key)| *key != budget.key()));
}

#[test]
fn installed_type_refusals_preserve_subcase_fixes_exits_and_raisers() {
    for (subcase, fix) in [
        ("sim_time_overflow", FixKind::NarrowDomain),
        ("non_integral_period", FixKind::DeclareIntegralPeriod),
        ("non_positive_period", FixKind::DeclareIntegralPeriod),
        (
            "as_of_axis_mismatch",
            FixKind::SupplyInput { field: "as_of" },
        ),
        ("as_of_cross_world", FixKind::SupplyInput { field: "as_of" }),
    ] {
        let refusal = Refusal::new(
            109,
            Some(subcase),
            "forl-types",
            "the original diagnostic".into(),
        )
        .unwrap();
        assert_eq!(refusal.subcase(), Some(subcase));
        assert_eq!(refusal.exit().value(), 3);
        assert_eq!(refusal.fix(), &fix);
        assert_eq!(refusal.raised_by(), "forl-types");
        assert_eq!(refusal.what(), "the original diagnostic");
        assert_eq!(
            refusal.registry_ref().to_string(),
            format!("refusals.toml#109/{subcase}")
        );
    }
    for (code, subcase, exit) in [
        (112, "grade_token_bare_name", 3),
        (505, "derived_id_mismatch", 8),
        (511, "strict_string_parse", 5),
        (902, "canonical_decode_rejected", 5),
    ] {
        let refusal = Refusal::new(
            code,
            Some(subcase),
            "forl-types",
            "original detailed failure".into(),
        )
        .unwrap();
        assert_eq!(refusal.exit().value(), exit);
        assert_eq!(refusal.subcase(), Some(subcase));
    }
    let strict = Refusal::new(
        511,
        Some("strict_string_parse"),
        "forl-types",
        "integer(17) is not a text cell".into(),
    )
    .unwrap();
    assert_eq!(
        strict.fix(),
        &FixKind::SupplyInput {
            field: "original_text_cell"
        }
    );
    let entropy = Refusal::new(
        719,
        Some("runtime_entropy_mismatch"),
        "forl-runtime",
        "profile/source mismatch".into(),
    )
    .unwrap();
    assert_eq!(entropy.exit().value(), 3);
    assert_eq!(entropy.fix(), &FixKind::UseAttestedOsEntropy);
}

/// BD-031: round-trip the 201, 211, 212, 302, 403, 405 (`simulate_skipped_with_effect`, `loss_matrix_unsimulated`)
/// and 106 (`credit_price_outside_domain`) subcases and their typed remedies. A subcase with no fix of its own takes
/// its row's.
#[test]
fn the_named_subcases_round_trip_with_their_typed_remedies() {
    let unproved = FixKind::None {
        why: "optimality is claimed only with a verified bound; the certificate records why this one is unproved",
    };
    let cases = [
        (
            201,
            "zero_testable_redundancy",
            "forl-recon",
            3,
            FixKind::AddMeasurement,
        ),
        (211, "dual_unproved", "forl-opt", 3, unproved),
        (211, "mip_gap_open", "forl-opt", 3, unproved),
        (
            211,
            "canonical_feasible_witness_missing",
            "forl-opt",
            3,
            FixKind::SupplyInput {
                field: "canonical_feasible_witness",
            },
        ),
        (
            212,
            "assay_missing",
            "forl-claim",
            3,
            FixKind::SupplyInput { field: "assay" },
        ),
        (
            302,
            "class_misdeclared",
            "forl-warrant",
            7,
            FixKind::SupplyInput { field: "class" },
        ),
        (
            302,
            "class_misdeclared",
            "forl-warrantd",
            7,
            FixKind::SupplyInput { field: "class" },
        ),
        (
            403,
            "stale_quality_generation",
            "forl-warrant",
            7,
            FixKind::AddMeasurement,
        ),
        (
            403,
            "coverage_exhausted",
            "forl-warrant",
            7,
            FixKind::AddMeasurement,
        ),
        (
            405,
            "simulate_skipped_with_effect",
            "forl-warrant",
            7,
            FixKind::RunSimulation,
        ),
        (
            405,
            "loss_matrix_unsimulated",
            "forl-warrant",
            7,
            FixKind::RunSimulation,
        ),
        (
            106,
            "credit_price_outside_domain",
            "forl-rulebook",
            3,
            FixKind::SupplyInput { field: "price" },
        ),
    ];
    for (code, subcase, raiser, exit, fix) in cases {
        let refusal =
            Refusal::new(code, Some(subcase), raiser, format!("{code}/{subcase}")).unwrap();
        assert_eq!(refusal.code().value(), code);
        assert_eq!(refusal.subcase(), Some(subcase));
        assert_eq!(refusal.raised_by(), raiser);
        assert_eq!(refusal.exit().value(), exit, "{code}/{subcase}");
        assert_eq!(refusal.fix(), &fix, "{code}/{subcase}");
        assert_eq!(
            refusal.registry_ref().to_string(),
            format!("refusals.toml#{code}/{subcase}")
        );
        assert_eq!(Refusal::decode(&refusal.encode()).unwrap(), refusal);
    }
    // The simulation-skip guard is forl-warrant's card guard; the gym does not raise it.
    assert!(
        Refusal::new(
            405,
            Some("simulate_skipped_with_effect"),
            "forl-gym",
            "x".into()
        )
        .is_err()
    );
    // A subcase resolves under its own code only.
    assert!(Refusal::new(403, Some("dual_unproved"), "forl-warrant", "x".into()).is_err());
}

/// BD-031: the P1 and P3R raise sites outside their codes' Owner cells are registered with their own raisers, and
/// the row's raisers cannot raise them. xtask's `check-licence` raises the 508, 509 and 512 subcases and its archive
/// verifier 601 `same_machine_rehash`; forl-store's append hook raises 304 `key_class_not_durable`.
#[test]
fn raise_sites_outside_the_owner_cell_are_registered() {
    let cases = [
        (
            508,
            "check_licence_taint",
            "xtask",
            "forl-src",
            7,
            FixKind::ObtainRights,
        ),
        (
            509,
            "check_licence_no_fit",
            "xtask",
            "forl-src",
            7,
            FixKind::None {
                why: "the input's licence forbids this derivation; use a source whose obligations admit it",
            },
        ),
        (
            512,
            "check_licence_pack_refused",
            "xtask",
            "forl-matdb",
            7,
            FixKind::ObtainRights,
        ),
        (
            601,
            "same_machine_rehash",
            "xtask",
            "forl-vv",
            8,
            FixKind::None {
                why: "re-run the re-hash on a second machine",
            },
        ),
        (
            304,
            "key_class_not_durable",
            "forl-store",
            "forl-warrant",
            7,
            FixKind::None {
                why: "a dev-key record never becomes durable; durable keys await OPEN-OWN-19",
            },
        ),
    ];
    for (code, subcase, raiser, row_owner, exit, fix) in cases {
        let refusal =
            Refusal::new(code, Some(subcase), raiser, format!("{code}/{subcase}")).unwrap();
        assert_eq!(refusal.owner(), row_owner);
        assert_eq!(refusal.raised_by(), raiser);
        assert_eq!(refusal.exit().value(), exit, "{code}/{subcase}");
        assert_eq!(refusal.fix(), &fix, "{code}/{subcase}");
        assert!(
            Refusal::new(code, Some(subcase), row_owner, "x".into()).is_err(),
            "{row_owner} does not raise {code}/{subcase}"
        );
        // The row itself stays its owner's: xtask raises only the subcase.
        assert!(Refusal::new(code, None, raiser, "x".into()).is_err());
    }
}

#[test]
fn subcase_overrides_do_not_mutate_the_base_row() {
    let base = Refusal::new(702, None, "forl-gym", "move precheck failed".into()).unwrap();
    let conflict = Refusal::new(
        702,
        Some("same_tick_conflict"),
        "forl-gym",
        "move lost a same-tick resource claim".into(),
    )
    .unwrap();
    assert_eq!(base.exit().value(), 2);
    assert_eq!(conflict.exit().value(), 6);
    assert_eq!(conflict.fix(), &FixKind::ReplanAfter);
    assert_eq!(
        Refusal::new(702, None, "forl-gym", "independent request".into())
            .unwrap()
            .exit()
            .value(),
        2
    );
    assert_eq!(refusal_catalogue().unwrap().row(702).unwrap().exit, 2);
    assert_ne!(base.encode(), conflict.encode());
}

#[test]
fn missing_inputs_digest_failures_stale_anchors_and_schema_failures_stay_distinct() {
    for (code, raiser, exit, fix) in [
        (502, "forl-store", 6, FixKind::Reanchor),
        (
            505,
            "forl-store",
            8,
            FixKind::SupplyInput {
                field: "canonical_body",
            },
        ),
        (
            506,
            "forl-store",
            5,
            FixKind::SupplyInput { field: "input" },
        ),
        (
            902,
            "forl-runtime",
            5,
            FixKind::SupplyInput { field: "input" },
        ),
        (903, "forl-runtime", 4, FixKind::RaiseWorkBudget),
    ] {
        let refusal = Refusal::new(code, None, raiser, "preserved failure context".into()).unwrap();
        assert_eq!(refusal.exit().value(), exit);
        assert_eq!(refusal.fix(), &fix);
    }
    let corruption = Refusal::new(
        505,
        Some("mid_log_corruption"),
        "forl-store",
        "bad digest at offset 8192".into(),
    )
    .unwrap();
    assert_eq!(
        corruption.fix(),
        &FixKind::None {
            why: "restore from a verified backup; never truncate"
        }
    );
    assert_eq!(corruption.exit().value(), 8);
}

#[test]
fn unknown_subcases_wrong_raisers_and_nonemittable_codes_are_rejected() {
    for code in [503, 504, 507, 604, 708, 811] {
        assert_eq!(
            Refusal::new(code, None, "forl-types", "fixture".into())
                .unwrap_err()
                .kind,
            RegistryErrorKind::NonEmittable
        );
    }
    assert_eq!(
        Refusal::new(999, None, "forl-runtime", "fixture".into())
            .unwrap_err()
            .kind,
        RegistryErrorKind::UnknownCode
    );
    assert_eq!(
        Refusal::new(
            109,
            Some("misspelled_subcase"),
            "forl-types",
            "fixture".into()
        )
        .unwrap_err()
        .kind,
        RegistryErrorKind::UnknownSubcase
    );
    assert_eq!(
        Refusal::new(
            109,
            Some("as_of_cross_world"),
            "forl-store",
            "fixture".into()
        )
        .unwrap_err()
        .kind,
        RegistryErrorKind::UnregisteredRaiser
    );
    assert_eq!(
        Refusal::new(109, Some("as_of_cross_world"), "forl-types", " ".into())
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidWhat
    );
    let catalogue = refusal_catalogue().unwrap();
    assert_eq!(
        catalogue.canonical_alias("FORL-REF-604").unwrap().0.value(),
        715
    );
    assert_eq!(
        catalogue.canonical_alias("FORL-REF-708").unwrap().0.value(),
        510
    );
    assert_eq!(
        catalogue.canonical_alias("FORL-REF-811").unwrap(),
        (RefusalCode::new(510).unwrap(), Some("rule_edition"))
    );
    assert!(
        catalogue
            .resolve_key("FORL-REF-604", "forl-arena", "legacy emission".into())
            .is_err()
    );
}

#[test]
fn catalogue_rejects_exit_drift_and_unlisted_subcase_exceptions() {
    // 511 and the two Rights rows of P1 ruling G02-9, each planted at the 5xx default.
    for code in [511, 513, 514] {
        let (mut rows, aliases, tombstones) = catalogue_parts();
        rows.iter_mut().find(|r| r.code == code).unwrap().exit = 8;
        assert_eq!(
            RefusalCatalogue::new(rows, aliases, tombstones)
                .unwrap_err()
                .kind,
            RegistryErrorKind::InvalidExit,
            "{code}"
        );
    }

    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows.iter_mut()
        .find(|r| r.code == 109)
        .unwrap()
        .subcases
        .iter_mut()
        .find(|s| s.key == "sim_time_overflow")
        .unwrap()
        .exit = Some(4);
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidExit
    );

    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows.iter_mut()
        .find(|r| r.code == 702)
        .unwrap()
        .subcases
        .iter_mut()
        .find(|s| s.key == "same_tick_conflict")
        .unwrap()
        .exit = None;
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidExit
    );
}

#[test]
fn catalogue_checks_uniqueness_and_the_registered_owner_set() {
    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows.push(rows[0].clone());
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::DuplicateCode
    );

    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows[1].key = rows[0].key;
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::DuplicateKey
    );

    let (mut rows, aliases, tombstones) = catalogue_parts();
    let subcase = rows.iter().find(|r| r.code == 109).unwrap().subcases[0].clone();
    rows.iter_mut()
        .find(|r| r.code == 112)
        .unwrap()
        .subcases
        .push(subcase);
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::DuplicateSubcase
    );

    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows[0].owner = "forl-types";
    rows[0].raised_by = &["forl-store", "forl-types"];
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidOwner
    );

    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows[0].raised_by = &[];
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidOwner
    );

    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows[0].fix = FixKind::None {
        why: "clamp the value",
    };
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidFix
    );
}

#[test]
fn catalogue_cannot_reassign_tombstones_or_aliases() {
    for code in [503, 504, 507, 604, 708, 811] {
        let (mut rows, aliases, tombstones) = catalogue_parts();
        let mut planted = rows[0].clone();
        planted.code = code;
        planted.key = "planted_reissue";
        planted.status = RowStatus::Active;
        rows.push(planted);
        assert_eq!(
            RefusalCatalogue::new(rows, aliases, tombstones)
                .unwrap_err()
                .kind,
            RegistryErrorKind::InvalidStatus
        );
    }

    let (rows, mut aliases, tombstones) = catalogue_parts();
    aliases
        .iter_mut()
        .find(|a| a.source == "FORL-REF-604")
        .unwrap()
        .target = 510;
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidAlias
    );

    let (rows, mut aliases, tombstones) = catalogue_parts();
    aliases
        .iter_mut()
        .find(|a| a.source == "FORL-REF-811")
        .unwrap()
        .subcase = None;
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidAlias
    );

    let (rows, mut aliases, tombstones) = catalogue_parts();
    aliases.push(RefusalAlias {
        source: "FREF-INVALID",
        target: 999,
        subcase: None,
    });
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::InvalidAlias
    );
}

/// §60.9: the absorbed keys and the pass-local spellings are exact read aliases, never keys of their own. The families
/// `REF-CON/ACC/FIN/CAP` have no spelling printed in §60.9, so none is registered.
#[test]
fn absorbed_keys_and_pass_local_spellings_are_exact_aliases() {
    let catalogue = refusal_catalogue().unwrap();
    let mut want: Vec<(String, u16, Option<&str>)> = [
        (
            "registry_lock_unratified",
            304,
            Some("freeze_without_ruling"),
        ),
        ("migration_lock_held", 304, Some("freeze_without_ruling")),
        (
            "oc_undeclared",
            715,
            Some("operating_characteristic_undeclared"),
        ),
        (
            "study_value_undeclared",
            715,
            Some("study_parameter_undeclared"),
        ),
        ("FORL-REF-604", 715, None),
        ("FORL-REF-708", 510, None),
        ("FORL-REF-811", 510, Some("rule_edition")),
        ("FORL-CLK-401", 109, None),
        ("FORL-ACT-201", 110, None),
        ("FORL-ACT-202", 111, None),
        ("FORL-OBS-301", 510, None),
        ("FORL-OBS-302", 314, None),
        ("FREF-REF-108", 510, None),
        ("FREF-REF-202", 202, None),
        ("FREF-REF-305", 508, None),
        ("FREF-REF-306", 509, None),
        ("FREF-REF-506", 511, None),
        ("REF-104", 205, None),
        ("FMINE-REF-104", 205, None),
        ("REF-REG-001", 510, Some("rule_edition")),
        ("REF-REG-002", 812, None),
        ("PROPERTY_OUTSIDE_VALIDITY", 106, None),
        ("OPT_DUAL_UNPROVED", 211, Some("dual_unproved")),
        ("MIP_GAP_OPEN", 211, Some("mip_gap_open")),
        ("CORPUS_CHANGED", 915, None),
        ("FLASH_WORK_CAP", 903, None),
        ("OPT_NOT_CONVERGED", 931, None),
        ("OPT_TOO_LARGE", 932, None),
        ("OPT_PRIMAL_INVALID", 933, None),
        ("PLAN_STALE", 934, None),
    ]
    .map(|(s, c, k)| (s.to_owned(), c, k))
    .into();
    // 701–714 and 801–804 keep their mining numbers; 708 is an alias of 510.
    want.extend((1..=14).map(|n| {
        let code = if n == 8 { 510 } else { 700 + n };
        (format!("REF-GYM-{n:03}"), code, None)
    }));
    want.extend((1..=4).map(|n| (format!("REF-MKT-{n:03}"), 800 + n, None)));
    for (source, code, subcase) in &want {
        assert_eq!(
            catalogue.canonical_alias(source),
            Some((RefusalCode::new(*code).unwrap(), *subcase)),
            "{source}"
        );
    }
    assert_eq!(
        catalogue.aliases().count(),
        want.len(),
        "no alias is untested"
    );

    // An absorbed key registered as a subcase of its own is refused.
    let (mut rows, aliases, tombstones) = catalogue_parts();
    let subcases = &mut rows.iter_mut().find(|r| r.code == 506).unwrap().subcases;
    let mut own = subcases[0].clone();
    own.key = "registry_lock_unratified";
    subcases.push(own);
    assert_eq!(
        RefusalCatalogue::new(rows, aliases, tombstones)
            .unwrap_err()
            .kind,
        RegistryErrorKind::DuplicateAlias
    );
}

#[test]
fn every_installed_row_and_subcase_round_trips_with_its_effective_metadata() {
    let catalogue = refusal_catalogue().unwrap();
    for row in catalogue.rows() {
        let mut cases = vec![(None, row.raised_by[0])];
        cases.extend(
            row.subcases
                .iter()
                .map(|s| (Some(s.key), s.raised_by.unwrap_or(row.raised_by)[0])),
        );
        for (subcase, raiser) in cases {
            let refusal = catalogue
                .resolve(
                    row.code,
                    subcase,
                    raiser,
                    format!("row {} / {subcase:?}", row.code),
                )
                .unwrap();
            let bytes = refusal.encode();
            assert_eq!(Refusal::decode(&bytes).unwrap(), refusal);
            // The `refusal` log profile: one JSON line per row and subcase (§72.3).
            println!(
                r#"{{"log_profile":"refusal","code":{},"key":"{}","subcase":"{}","class":"{:?}","exit":{},"owner":"{}","raiser":"{raiser}","fix":{:?},"input":{:?}}}"#,
                row.code,
                row.key,
                subcase.unwrap_or(""),
                row.class,
                refusal.exit().value(),
                row.owner,
                format!("{:?}", refusal.fix()),
                refusal.what(),
            );
            let verified = Verified::new(refusal.clone());
            assert_eq!(
                Verified::<Refusal>::from_wire(verified.id(), verified.canonical_bytes())
                    .unwrap()
                    .body()
                    .unwrap(),
                refusal
            );
        }
    }
}

#[test]
fn canonical_decode_rechecks_all_derived_metadata_even_with_a_matching_hash() {
    let refusal = Refusal::new(
        109,
        Some("as_of_cross_world"),
        "forl-types",
        "world fixture-a differs from fixture-b".into(),
    )
    .unwrap();
    let original = fields(&refusal.encode());
    assert_eq!(original.len(), 12);
    for (index, replacement) in [
        (0, vec![2]),
        (1, 503u16.to_le_bytes().to_vec()),
        (2, b"unregistered_key".to_vec()),
        (3, b"evidence".to_vec()),
        (4, vec![2]),
        (5, b"as_of_unregistered".to_vec()),
        (6, vec![8]),
        (7, b"forl-types".to_vec()),
        (8, b"forl-store".to_vec()),
        (9, b"fake remedy".to_vec()),
        (10, Vec::new()),
        (11, b"refusals.toml#109/as_of_axis_mismatch".to_vec()),
    ] {
        let mut edited = original.clone();
        edited[index] = replacement;
        let bytes = encode_fields(&edited);
        assert!(Refusal::decode(&bytes).is_err(), "metadata field {index}");
        let id = Digest32::of(Refusal::SCHEMA, &bytes);
        assert!(
            matches!(
                Verified::<Refusal>::from_wire(id, &bytes),
                Err(EnvelopeError::Decode(_))
            ),
            "matching digest must not bless metadata field {index}"
        );
    }
}

#[test]
fn malformed_canonical_frames_never_bypass_registry_validation() {
    let refusal = Refusal::new(
        505,
        Some("derived_id_mismatch"),
        "forl-types",
        "asserted and computed ids differ".into(),
    )
    .unwrap();
    let bytes = refusal.encode();
    for prefix in 0..bytes.len() {
        assert!(
            Refusal::decode(&bytes[..prefix]).is_err(),
            "prefix {prefix}"
        );
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(Refusal::decode(&trailing).is_err());
    let mut nonminimal = vec![0x81, 0x00];
    nonminimal.extend_from_slice(&bytes[1..]);
    assert!(Refusal::decode(&nonminimal).is_err());
    for index in 0..bytes.len() {
        let mut mutant = bytes.clone();
        mutant[index] ^= 1;
        if let Ok(decoded) = Refusal::decode(&mutant) {
            assert_eq!(
                decoded.encode(),
                mutant,
                "accepted mutation {index} must already be canonical"
            );
        }
    }
}

#[test]
fn class_exceptions_are_specific_and_proposed_rows_are_not_schema_freezes() {
    for (code, wrong_class) in [
        (505, RefusalClass::Inputs),
        (719, RefusalClass::Verification),
    ] {
        let (mut rows, aliases, tombstones) = catalogue_parts();
        rows.iter_mut().find(|r| r.code == code).unwrap().class = wrong_class;
        assert_eq!(
            RefusalCatalogue::new(rows, aliases, tombstones)
                .unwrap_err()
                .kind,
            RegistryErrorKind::InvalidClass
        );
    }
    let (mut rows, aliases, tombstones) = catalogue_parts();
    rows.iter_mut().find(|r| r.code == 109).unwrap().status = RowStatus::Proposed;
    let catalogue = RefusalCatalogue::new(rows, aliases, tombstones).unwrap();
    let refusal = catalogue
        .resolve(
            109,
            Some("sim_time_overflow"),
            "forl-types",
            "fixture before registry freeze".into(),
        )
        .unwrap();
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.fix(), &FixKind::NarrowDomain);
}

#[test]
fn hostile_identifier_lengths_do_not_expand_decoder_error_diagnostics() {
    let huge = "a".repeat(100_000);
    for error in [
        Refusal::new(109, Some(&huge), "forl-types", "fixture".into()).unwrap_err(),
        Refusal::new(109, Some("as_of_cross_world"), &huge, "fixture".into()).unwrap_err(),
        refusal_catalogue()
            .unwrap()
            .resolve_key(&huge, "forl-types", "fixture".into())
            .unwrap_err(),
        format!("refusals.toml#109/{huge}")
            .parse::<RegistryRef>()
            .unwrap_err(),
    ] {
        assert!(error.detail.len() < 512);
    }
    let original = Refusal::new(
        109,
        Some("as_of_cross_world"),
        "forl-types",
        "fixture".into(),
    )
    .unwrap();
    for index in [5, 8] {
        let mut edited = fields(&original.encode());
        edited[index] = huge.as_bytes().to_vec();
        match Refusal::decode(&encode_fields(&edited)).unwrap_err() {
            RefusalDecodeError::Registry(error) => assert!(error.detail.len() < 512),
            error => panic!("expected bounded typed registry error, got {error}"),
        }
    }
}
