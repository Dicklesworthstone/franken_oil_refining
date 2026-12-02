//! BD-031: the §41.8 refusal payload (`RefusalPayload`, `SubcaseKey`, `Fix`, `ActionCall`, `NextAction`,
//! `RegistryRef`) as S0 plain data with no serde. Run: `cargo test -p forl-types --test bd_031_payload`.
//!
//! The four payloads of §41.8 are copied verbatim from the plan (`planning/plan_parts/09_partVI.md`, §41.8). S0
//! tests read no files (L-2), so they are inline.
#![cfg(feature = "domain-types")]

use forl_types::*;

/// §41.8's four payloads "an agent will meet early", verbatim.
const GOLDENS: [&str; 4] = [
    r#"{"code":"FORL-REF-112","key":"bare_grade_name","exit":3,
 "what":"card-0012 names crude 'medium sour' with no AssayRevision; grade names are not invariant assays (E066)",
 "fix":{"verb":"assay_show","args":{"grade":"medsour-17","as_of":"2025-03-14T06:00Z"},
        "cli":"forl observe assay-show --grade medsour-17 --as-of 2025-03-14T06:00Z"},
 "alternatives":[{"verb":"card_draft","args":{"assay":"medsour-17@rev3"},
                  "cli":"forl prepare card-draft --assay medsour-17@rev3 ...","why":"bind the batch's assay"}]}"#,
    r#"{"code":"FORL-REF-510","key":"lookahead_violation","exit":3,
 "what":"LIMS-HDS2-S42 (product S) collected 03:10, available 09:40; this wake is 06:00",
 "fix":{"verb":"lab_pending","args":{"unit":"HDS-2"},"cli":"forl observe lab-pending --unit HDS-2"},
 "alternatives":[{"verb":"ask","args":{"kind":"next_best_info","target":"hds2.product_s"},
                  "cli":"forl ask next-best-info --target hds2.product_s","why":"price a faster retest"}]}"#,
    r#"{"code":"FORL-REF-401","key":"isa_l0_l2_or_sis_write","exit":7,
 "what":"FCC-1/TIC-2101.SP is an ISA-L2 controller setpoint; FORL has no write path to ISA-L0..L2 or any SIS",
 "fix":{"verb":"policy_draft","args":{"class":"DC-APC","kind":"LimitSet","unit":"FCC-1"},
        "cli":"forl prepare policy-draft --class DC-APC --kind LimitSet --unit FCC-1"},
 "alternatives":[{"verb":"card_draft","args":{"class":"DC-OPS","unit":"FCC-1"},
                  "cli":"forl prepare card-draft --class DC-OPS --unit FCC-1","why":"advise the console operator (A2)"}]}"#,
    r#"{"code":"FORL-REF-311","key":"approver_budget_exhausted","exit":7,
 "what":"role Scheduler-Supervisor@SITE-000412 has 20/20 A2 reviews today (budget 2 h at 6 min each)",
 "fix":{"human_act":"HA-APPROVER-BUDGET","role":"OpsManager@SITE-000412"},
 "alternatives":[{"verb":"triage","args":{"class":"DC-SCHED"},"cli":"forl orient triage --class DC-SCHED",
                  "why":"rank queued cards by stake × p_flip"}]}"#,
];

/// The text with every whitespace character outside JSON strings removed.
fn minify(text: &str) -> String {
    let (mut out, mut in_string, mut escaped) = (String::new(), false, false);
    for c in text.chars() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

/// The JSON form and the canonical envelope both give back the same payload.
fn round_trips(payload: &RefusalPayload) {
    assert_eq!(
        RefusalPayload::from_json(&payload.to_json()).unwrap(),
        *payload
    );
    let snapshot = Verified::new(payload.clone());
    let wire =
        Verified::<RefusalPayload>::from_wire(snapshot.id(), snapshot.canonical_bytes()).unwrap();
    assert_eq!(wire.body().unwrap(), *payload);
}

fn call(verb: &str, args: &str, cli: &str) -> ActionCall {
    ActionCall::new(verb, JsonValue::parse(args).unwrap(), cli).unwrap()
}

#[test]
fn the_four_section_41_8_payloads_parse_and_render_as_written() {
    let want: [(&str, &str, u8, &str); 4] = [
        ("FORL-REF-112", "bare_grade_name", 3, "assay_show"),
        ("FORL-REF-510", "lookahead_violation", 3, "lab_pending"),
        ("FORL-REF-401", "isa_l0_l2_or_sis_write", 7, "policy_draft"),
        ("FORL-REF-311", "approver_budget_exhausted", 7, ""),
    ];
    for (golden, (code, key, exit, verb)) in GOLDENS.iter().zip(want) {
        let p = RefusalPayload::from_json(golden).unwrap_or_else(|e| panic!("{code}: {e}"));
        assert_eq!(p.code().to_string(), code);
        assert_eq!(p.key(), key);
        assert_eq!(p.subcase(), None);
        assert_eq!(p.exit().value(), exit);
        assert_eq!(
            p.registry_row().to_string(),
            format!("refusals.toml#{}", &code[9..])
        );
        assert_eq!(p.alternatives().len(), 1);
        assert!(p.next_actions().is_empty());
        match p.fix() {
            Fix::Verb(c) => assert_eq!(c.verb(), verb),
            Fix::HumanAct { act, role } => {
                assert_eq!(
                    (act.as_str(), role.as_str()),
                    ("HA-APPROVER-BUDGET", "OpsManager@SITE-000412")
                );
                assert_eq!(verb, "");
            }
            Fix::None { .. } => panic!("{code}: §41.8 gives a verb or a human act"),
        }
        assert_eq!(
            p.to_json(),
            minify(golden),
            "{code}: the compact rendering is the golden without its layout"
        );
        round_trips(&p);
    }
}

#[test]
fn the_catalogue_check_accepts_the_four_section_41_8_payloads() {
    let catalogue = refusal_catalogue().unwrap();
    for golden in &GOLDENS {
        RefusalPayload::from_json(golden)
            .unwrap()
            .check_registered(catalogue)
            .unwrap();
    }
    // Each payload's fix carries out its row's registered remedy: a verb for 112 (SupplyInput assay), 510 (Reanchor)
    // and 401 (NarrowDomain), none of them a host remedy or a human act, and 311's registered human act. Rebuilt from
    // a refusal raised by one of the row's raisers, each payload is the one §41.8 prints.
    for (golden, raiser) in [
        (GOLDENS[0], "forl-assay"),
        (GOLDENS[1], "forl-observe"),
        (GOLDENS[2], "forl-warrant"),
        (GOLDENS[3], "forl-warrantd"),
    ] {
        let payload = RefusalPayload::from_json(golden).unwrap();
        let refusal = Refusal::new(
            payload.code().value(),
            None,
            raiser,
            payload.what().to_owned(),
        )
        .unwrap();
        let rebuilt = RefusalPayload::from_refusal(
            &refusal,
            Some(payload.fix().clone()),
            payload.alternatives().to_vec(),
            payload.next_actions().to_vec(),
        )
        .unwrap();
        assert_eq!(rebuilt, payload);
    }
    // Another act is not 311's remedy, and a human act is not 401's.
    let other_act =
        RefusalPayload::from_json(&GOLDENS[3].replace("HA-APPROVER-BUDGET", "HA-DEFER-APPROVE"))
            .unwrap();
    let refusal_311 = Refusal::new(311, None, "forl-warrant", other_act.what().to_owned()).unwrap();
    assert!(matches!(
        RefusalPayload::from_refusal(&refusal_311, Some(other_act.fix().clone()), vec![], vec![]),
        Err(PayloadError::FixMismatch { .. })
    ));
    let refusal_401 = Refusal::new(401, None, "forl-warrant", "a setpoint write".into()).unwrap();
    assert!(matches!(
        RefusalPayload::from_refusal(&refusal_401, Some(other_act.fix().clone()), vec![], vec![]),
        Err(PayloadError::FixMismatch { .. })
    ));
    let check = |text: String| {
        RefusalPayload::from_json(&text)
            .unwrap()
            .check_registered(catalogue)
    };
    assert!(matches!(
        check(GOLDENS[0].replace(r#""exit":3"#, r#""exit":8"#)),
        Err(PayloadError::RowMismatch { field: "exit", .. })
    ));
    assert!(matches!(
        check(GOLDENS[0].replace("bare_grade_name", "grade_named_bare")),
        Err(PayloadError::RowMismatch { field: "key", .. })
    ));
    // 708 is an alias of 510: well formed, but never emitted.
    assert!(matches!(
        check(GOLDENS[1].replace("FORL-REF-510", "FORL-REF-708")),
        Err(PayloadError::Registry(e)) if e.kind == RegistryErrorKind::NonEmittable
    ));
}

#[test]
fn bd_029_errors_convert_into_payloads_with_their_registered_remedy() {
    let catalogue = refusal_catalogue().unwrap();
    let grade = GradeToken::parse("WCS").unwrap_err();
    let refusal = Refusal::try_from(&grade).unwrap();
    let p = RefusalPayload::try_from(&grade).unwrap();
    assert_eq!(
        p,
        RefusalPayload::from_refusal(&refusal, None, Vec::new(), Vec::new()).unwrap()
    );
    assert_eq!(
        (p.code().value(), p.subcase(), p.exit().value()),
        (112, Some("grade_token_bare_name"), 3)
    );
    assert_eq!(p.key(), "bare_grade_name");
    assert_eq!(
        p.fix(),
        &Fix::None {
            why: "name the grade as grade:<slug>".into()
        }
    );
    assert_eq!(p.what(), refusal.what());
    assert!(p.what().contains("\"WCS\""), "{}", p.what());
    assert_eq!(
        p.registry_row().to_string(),
        "refusals.toml#112/grade_token_bare_name"
    );
    p.check_registered(catalogue).unwrap();
    round_trips(&p);
    let json = p.to_json();
    assert!(
        json.contains(r#""key":"bare_grade_name","subcase":"grade_token_bare_name","exit":3"#),
        "{json}"
    );
    assert!(
        json.contains(r#""fix":{"why":"name the grade as grade:<slug>"},"alternatives":[]}"#),
        "{json}"
    );

    // The same grade through a canonical envelope converts to the same row, subcase and remedy.
    let mut bytes = Encoder::new();
    bytes.field(b"forl.id.v1");
    bytes.field(b"GradeToken");
    bytes.field(b"WCS");
    let bytes = bytes.into_bytes();
    let wrapped =
        Verified::<GradeToken>::from_wire(Digest32::of("forl.id.v1", &bytes), &bytes).unwrap_err();
    let via_envelope = RefusalPayload::try_from(&wrapped).unwrap();
    assert_eq!(
        (
            via_envelope.registry_row(),
            via_envelope.exit(),
            via_envelope.fix()
        ),
        (p.registry_row(), p.exit(), p.fix())
    );

    let mut decoder = Decoder::new("forl.probe.v1", &[1, 7, 0x80]);
    decoder.fixed::<1>().unwrap();
    let codec_error = decoder.field().unwrap_err();
    let codec = Refusal::try_from(&codec_error).unwrap();
    let body = GradeToken::parse("grade:wcs").unwrap();
    let forged =
        Verified::<GradeToken>::from_wire(Digest32::from_bytes([0x55; 32]), &body.encode())
            .unwrap_err();
    let identity = Refusal::try_from(&forged).unwrap();
    for (refusal, converted, code, subcase, exit) in [
        (
            &codec,
            RefusalPayload::try_from(&codec_error),
            902,
            "canonical_decode_rejected",
            5,
        ),
        (
            &identity,
            RefusalPayload::try_from(&forged),
            505,
            "derived_id_mismatch",
            8,
        ),
    ] {
        let p = converted.unwrap();
        assert_eq!(
            p,
            RefusalPayload::from_refusal(refusal, None, Vec::new(), Vec::new()).unwrap()
        );
        assert_eq!(
            (p.code().value(), p.subcase(), p.exit().value()),
            (code, Some(subcase), exit)
        );
        match (p.fix(), refusal.fix()) {
            (Fix::None { why }, FixKind::None { why: host }) => assert_eq!(why, host),
            other => panic!("{code}: {other:?}"),
        }
        assert_eq!(p.what(), refusal.what());
        p.check_registered(catalogue).unwrap();
        round_trips(&p);
    }

    // 511 strict_string_parse keeps its row's parameter-retry remedy, SupplyInput { original_text_cell }. The
    // payload needs the refusing verb's retry call, which only the caller (or BD-196.3's route resolver) can name;
    // `reread_cell` is a placeholder verb for this test.
    let strict_error = SecCik::parse(" 0000123456").unwrap_err();
    let strict = Refusal::try_from(&strict_error).unwrap();
    for unrouted in [
        RefusalPayload::try_from(&strict_error),
        RefusalPayload::from_refusal(&strict, None, Vec::new(), Vec::new()),
    ] {
        assert_eq!(
            unrouted,
            Err(PayloadError::FixNeedsRoute {
                kind: "supply_input"
            })
        );
    }
    let retry = call(
        "reread_cell",
        r#"{"field":"original_text_cell"}"#,
        "forl reread-cell --field original_text_cell",
    );
    let p = RefusalPayload::from_refusal(&strict, Some(Fix::Verb(retry)), Vec::new(), Vec::new())
        .unwrap();
    assert_eq!(
        (p.code().value(), p.subcase(), p.exit().value()),
        (511, Some("strict_string_parse"), 5)
    );
    assert_eq!(p.what(), strict.what());
    p.check_registered(catalogue).unwrap();
    round_trips(&p);

    // An error with no registered refusal never acquires a guessed code.
    let unregistered = TimeDecodeError::Stamp(StampError::AvailableBeforeCollection);
    assert!(matches!(
        RefusalPayload::try_from(&unregistered),
        Err(PayloadError::Adapter(RefusalAdapterError::Unregistered {
            kind: "StampError",
            ..
        }))
    ));
}

#[test]
fn a_supplied_fix_must_carry_out_the_registered_remedy() {
    let catalogue = refusal_catalogue().unwrap();
    // Placeholder verbs for this test only: a caller supplies the route.
    let verb = Fix::Verb(call(
        "reanchor",
        r#"{"anchor":"latest"}"#,
        "forl prepare reanchor --anchor latest",
    ));
    let owner_ruling = || Fix::HumanAct {
        act: "owner ruling".into(),
        role: "Owner".into(),
    };

    let grade = Refusal::try_from(&GradeToken::parse("WCS").unwrap_err()).unwrap();
    for (fix, why) in [
        (
            verb.clone(),
            "the registered remedy is a host remedy or a human act, not a verb",
        ),
        (
            Fix::None {
                why: "rename the grade".into(),
            },
            "the host remedy's text differs from the registry's",
        ),
        (
            owner_ruling(),
            "the registry names no human act for this refusal",
        ),
    ] {
        assert_eq!(
            RefusalPayload::from_refusal(&grade, Some(fix), Vec::new(), Vec::new()),
            Err(PayloadError::FixMismatch {
                registered: "none",
                why
            })
        );
    }
    let host = Fix::None {
        why: "name the grade as grade:<slug>".into(),
    };
    assert_eq!(
        RefusalPayload::from_refusal(&grade, Some(host), Vec::new(), Vec::new()).unwrap(),
        RefusalPayload::from_refusal(&grade, None, Vec::new(), Vec::new()).unwrap()
    );

    let freeze = Refusal::new(
        304,
        Some("freeze_without_ruling"),
        "forl-store",
        "freeze refused".into(),
    )
    .unwrap();
    assert_eq!(
        RefusalPayload::from_refusal(&freeze, None, Vec::new(), Vec::new()),
        Err(PayloadError::FixNeedsRoute { kind: "human_act" })
    );
    let wrong_act = Fix::HumanAct {
        act: "budget increase".into(),
        role: "Owner".into(),
    };
    for fix in [wrong_act, verb.clone()] {
        assert!(matches!(
            RefusalPayload::from_refusal(&freeze, Some(fix), Vec::new(), Vec::new()),
            Err(PayloadError::FixMismatch {
                registered: "human_act",
                ..
            })
        ));
    }
    let p = RefusalPayload::from_refusal(&freeze, Some(owner_ruling()), Vec::new(), Vec::new())
        .unwrap();
    assert_eq!(
        p.registry_row().to_string(),
        "refusals.toml#304/freeze_without_ruling"
    );
    assert_eq!(p.exit().value(), 7);
    p.check_registered(catalogue).unwrap();
    round_trips(&p);

    let stale = Refusal::new(502, None, "forl-store", "stale anchor".into()).unwrap();
    assert_eq!(stale.fix(), &FixKind::Reanchor);
    assert!(matches!(
        RefusalPayload::from_refusal(
            &stale,
            Some(Fix::None {
                why: "re-read".into()
            }),
            Vec::new(),
            Vec::new()
        ),
        Err(PayloadError::FixMismatch {
            registered: "reanchor",
            why: "Fix::None is only for a registered host remedy"
        })
    ));
    let next = NextAction::new(
        call("state_query", "{}", "forl observe state-query"),
        "re-read the anchor",
    )
    .unwrap();
    let p =
        RefusalPayload::from_refusal(&stale, Some(verb), vec![next.clone()], vec![next]).unwrap();
    assert!(p.to_json().contains(
        r#""next_actions":[{"verb":"state_query","args":{},"cli":"forl observe state-query","why":"re-read the anchor"}]"#
    ));
    p.check_registered(catalogue).unwrap();
    round_trips(&p);
}

#[test]
fn subcase_and_registry_row_must_agree() {
    let catalogue = refusal_catalogue().unwrap();
    let base = GOLDENS[0];
    let with = |extra: &str| base.replacen(r#""exit":3"#, &format!(r#"{extra}"exit":3"#), 1);
    let agreed = RefusalPayload::from_json(&with(
        r#""subcase":"grade_token_bare_name","registry_row":"refusals.toml#112/grade_token_bare_name","#,
    ))
    .unwrap();
    assert_eq!(agreed.subcase(), Some("grade_token_bare_name"));
    assert_eq!(
        agreed.subcase_key().map(SubcaseKey::as_str),
        Some("grade_token_bare_name")
    );
    let json = agreed.to_json();
    assert!(
        json.contains(r#""key":"bare_grade_name","subcase":"grade_token_bare_name","exit":3"#),
        "{json}"
    );
    assert!(!json.contains("registry_row"), "derived, so not rendered");
    agreed.check_registered(catalogue).unwrap();
    round_trips(&agreed);

    for extra in [
        r#""registry_row":"refusals.toml#112/grade_token_bare_name","#,
        r#""subcase":"grade_token_bare_name","registry_row":"refusals.toml#112","#,
        r#""registry_row":"refusals.toml#510","#,
    ] {
        assert!(
            matches!(
                RefusalPayload::from_json(&with(extra)),
                Err(PayloadError::RowMismatch {
                    field: "registry_row",
                    ..
                })
            ),
            "{extra}"
        );
    }
    assert!(matches!(
        RefusalPayload::from_json(&with(r#""registry_row":"refusals.toml#11","#)),
        Err(PayloadError::Registry(e)) if e.kind == RegistryErrorKind::InvalidReference
    ));
    assert!(matches!(
        RefusalPayload::from_json(&with(r#""subcase":null,"#)),
        Err(PayloadError::Invalid {
            field: "subcase",
            ..
        })
    ));
    assert!(matches!(
        RefusalPayload::from_json(&with(r#""subcase":"Bare","#)),
        Err(PayloadError::Registry(e)) if e.kind == RegistryErrorKind::InvalidReference
    ));
    assert!(SubcaseKey::new("grade_token_bare_name").is_ok());
    assert!("x".repeat(257).parse::<SubcaseKey>().is_err());
    assert!(
        !RefusalPayload::from_json(base)
            .unwrap()
            .to_json()
            .contains("subcase"),
        "a None subcase is absent"
    );
    // A well-formed subcase that its row does not register parses, and fails the catalogue check.
    let foreign = RefusalPayload::from_json(&with(r#""subcase":"strict_string_parse","#)).unwrap();
    assert!(matches!(
        foreign.check_registered(catalogue),
        Err(PayloadError::Registry(e)) if e.kind == RegistryErrorKind::UnknownSubcase
    ));
}

#[test]
fn malformed_payloads_are_refused_with_their_cause() {
    let base = GOLDENS[1];
    let what =
        r#""LIMS-HDS2-S42 (product S) collected 03:10, available 09:40; this wake is 06:00""#;
    for (text, check) in [
        (base.replace(r#""exit":3"#, r#""exit":"3""#), "exit"),
        (base.replace(r#""exit":3"#, r#""exit":0"#), "exit"),
        (base.replace(r#""exit":3"#, r#""exit":1"#), "registry"),
        (base.replace(r#""exit":3"#, r#""exit":3.0"#), "exit"),
        (base.replace(r#""exit":3"#, r#""exit":300"#), "exit"),
        (base.replace(r#""exit":3,"#, ""), "exit"),
        (base.replace("FORL-REF-510", "FORL-REF-51"), "registry"),
        (
            base.replace(r#""key":"lookahead_violation""#, r#""key":"Lookahead""#),
            "key",
        ),
        (base.replace(what, r#""   ""#), "what"),
        (
            base.replace("this wake is 06:00", r"this wake is \u0000"),
            "what",
        ),
        (
            base.replace(r#""args":{"unit":"HDS-2"}"#, r#""args":["HDS-2"]"#),
            "args",
        ),
        (
            base.replace(r#""verb":"lab_pending""#, r#""verb":"lab-pending""#),
            "verb",
        ),
        (
            base.replace(r#""why":"price a faster retest""#, r#""why":"""#),
            "why",
        ),
        (
            base.replace(r#""alternatives":["#, r#""alternatives":{"a":["#)
                .replace("]}", "]}}"),
            "alternatives",
        ),
        (
            base.replacen(r#""code""#, r#""colour":"red","code""#, 1),
            "unknown",
        ),
    ] {
        let err = RefusalPayload::from_json(&text).unwrap_err();
        let ok = match check {
            "registry" => matches!(err, PayloadError::Registry(_)),
            "unknown" => {
                matches!(&err, PayloadError::UnknownMember { name, .. } if name == "colour")
            }
            field => matches!(&err, PayloadError::Invalid { field: f, .. } if *f == field),
        };
        assert!(ok, "{check}: {err}");
    }

    let fixed = |fix: &str| {
        GOLDENS[3].replace(
            r#"{"human_act":"HA-APPROVER-BUDGET","role":"OpsManager@SITE-000412"}"#,
            fix,
        )
    };
    assert!(matches!(
        RefusalPayload::from_json(&fixed(r#"{"verb":"triage","human_act":"HA-X","role":"R"}"#)),
        Err(PayloadError::UnknownMember { object: "fix", .. })
    ));
    assert!(matches!(
        RefusalPayload::from_json(&fixed("{}")),
        Err(PayloadError::Invalid { field: "why", .. })
    ));
    assert!(matches!(
        RefusalPayload::from_json(&fixed(r#"{"human_act":"HA-X","role":"a\tb"}"#)),
        Err(PayloadError::Invalid { field: "role", .. })
    ));
    assert!(matches!(
        RefusalPayload::from_json(&fixed(r#"["HA-X"]"#)),
        Err(PayloadError::Invalid { field: "fix", .. })
    ));

    let empty = || JsonValue::Object(Vec::new());
    assert!(matches!(
        ActionCall::new("Lab", empty(), "forl lab"),
        Err(PayloadError::Invalid { field: "verb", .. })
    ));
    assert!(matches!(
        ActionCall::new(&"a".repeat(65), empty(), "forl lab"),
        Err(PayloadError::Invalid { field: "verb", .. })
    ));
    assert!(matches!(
        ActionCall::new("lab", JsonValue::Null, "forl lab"),
        Err(PayloadError::Invalid { field: "args", .. })
    ));
    assert!(matches!(
        ActionCall::new("lab", empty(), "forl\nlab"),
        Err(PayloadError::Invalid { field: "cli", .. })
    ));
    assert!(matches!(
        NextAction::new(call("lab", "{}", "forl lab"), ""),
        Err(PayloadError::Invalid { field: "why", .. })
    ));

    let next = NextAction::new(
        call("lab_pending", "{}", "forl observe lab-pending"),
        "wait",
    )
    .unwrap();
    let parts = |n: usize| PayloadParts {
        code: "FORL-REF-510".parse().unwrap(),
        key: "lookahead_violation".into(),
        subcase: None,
        exit: 3,
        what: "a sample is not yet available".into(),
        fix: Fix::None { why: "wait".into() },
        alternatives: vec![next.clone(); n],
        next_actions: Vec::new(),
    };
    assert!(RefusalPayload::new(parts(64)).is_ok());
    assert!(matches!(
        RefusalPayload::new(parts(65)),
        Err(PayloadError::Invalid {
            field: "alternatives",
            ..
        })
    ));
}

#[test]
fn the_canonical_form_is_the_compact_rendering_only() {
    let p = RefusalPayload::from_json(GOLDENS[1]).unwrap();
    let framed = |version: u8, json: &str, extra: Option<&[u8]>| {
        let mut e = Encoder::new();
        e.field(&[version]);
        e.field(json.as_bytes());
        if let Some(extra) = extra {
            e.field(extra);
        }
        e.into_bytes()
    };
    let compact = p.to_json();
    assert_eq!(p.encode(), framed(1, &compact, None));
    assert_eq!(
        <RefusalPayload as CanonicalRecord>::decode(&p.encode()).unwrap(),
        p
    );
    for (bytes, kind) in [
        (framed(1, GOLDENS[1], None), DecodeErrorKind::InvalidValue),
        (framed(2, &compact, None), DecodeErrorKind::UnknownVersion),
        (
            framed(1, &compact, Some(b"x".as_slice())),
            DecodeErrorKind::TrailingBytes,
        ),
    ] {
        assert!(
            matches!(
                <RefusalPayload as CanonicalRecord>::decode(&bytes),
                Err(PayloadError::Codec(e)) if e.kind == kind
            ),
            "{kind:?}"
        );
    }
    assert!(matches!(
        <RefusalPayload as CanonicalRecord>::decode(&framed(1, "{", None)),
        Err(PayloadError::Json(_))
    ));
}

#[test]
fn json_text_is_parsed_strictly() {
    let deep = format!(r#"{{"a":{}0{}}}"#, "[".repeat(70), "]".repeat(70));
    for (text, offset, what) in [
        (r#"{"a":1,}"#, 7, "expected a member name"),
        (r#"{"a":1,"a":2}"#, 7, "duplicate member name"),
        (r#"["\ud800"]"#, 4, "unpaired surrogate"),
        (r#"["\ud800A"]"#, 4, "unpaired surrogate"),
        (r#"["\udc00x"]"#, 4, "unpaired surrogate"),
        (r#"["\x"]"#, 3, "invalid escape"),
        (r#"["\u12"]"#, 4, "invalid \\u escape"),
        (r#""\u12"#, 3, "truncated \\u escape"),
        (r#"["abc"#, 5, "unterminated string"),
        ("[\"a\u{1}\"]", 3, "unescaped control character in a string"),
        ("[01]", 2, "expected `,` or `]`"),
        ("[1.]", 3, "invalid number"),
        ("[-]", 2, "invalid number"),
        ("[1e]", 3, "invalid number"),
        ("{} x", 3, "trailing characters after the value"),
        ("[nul]", 1, "expected a value"),
        ("// c\n{}", 0, "expected a value"),
        ("", 0, "expected a value"),
        (deep.as_str(), 68, "nesting deeper than 64 levels"),
    ] {
        assert_eq!(
            JsonValue::parse(text),
            Err(JsonError { offset, what }),
            "{text:?}"
        );
    }
    let huge = format!(r#"["{}"]"#, "x".repeat(1024 * 1024));
    assert_eq!(
        JsonValue::parse(&huge).unwrap_err().what,
        "the document exceeds 1 MiB"
    );
    let nested = format!(r#"{{"a":{}0{}}}"#, "[".repeat(62), "]".repeat(62));
    assert!(
        JsonValue::parse(&nested).is_ok(),
        "62 nested arrays inside an object parse"
    );
}

#[test]
fn json_strings_round_trip_escapes_and_astral_characters() {
    let text = r#"{"s":"q\" b\\ s\/ n\n t\t r\r b\b f\f u\u0001 é é 😀 😀","n":[-0,1.5e-3,10E+2,true,false,null]}"#;
    let v = JsonValue::parse(text).unwrap();
    assert_eq!(
        v.get("s").and_then(JsonValue::as_str),
        Some("q\" b\\ s/ n\n t\t r\r b\u{8} f\u{c} u\u{1} é é 😀 😀")
    );
    let rendered = v.render();
    assert_eq!(
        rendered,
        r#"{"s":"q\" b\\ s/ n\n t\t r\r b\b f\f u\u0001 é é 😀 😀","n":[-0,1.5e-3,10E+2,true,false,null]}"#
    );
    assert_eq!(JsonValue::parse(&rendered).unwrap(), v);
}
