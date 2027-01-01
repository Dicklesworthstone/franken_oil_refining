//! Single functions of xtask's modules, each with a few lines of made-up input. They need nothing private, and the limit of xtask's size
//! counts only what stands in `src`.

mod lexer {
    use xtask::lexer::{Tok, lex};

    fn idents(src: &str) -> Vec<String> {
        lex(src)
            .unwrap()
            .into_iter()
            .filter_map(|t| match t.tok {
                Tok::Ident(s) => Some(s),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn comments_and_literals_hide_their_contents() {
        let src = "// unsafe\n/* unsafe /* nested unsafe */ */\nlet s = \"unsafe\"; let r = r#\"un\"safe\"#; let c = 'u'; let b = b\"unsafe\";\n";
        assert!(!idents(src).contains(&"unsafe".to_string()));
    }

    #[test]
    fn keyword_outside_literals_is_seen_with_its_line() {
        let toks = lex("fn f() {\n    unsafe { g() }\n}\n").unwrap();
        let at = toks
            .iter()
            .find(|t| t.tok == Tok::Ident("unsafe".into()))
            .unwrap();
        assert_eq!(at.line, 2);
    }

    #[test]
    fn lifetimes_and_chars_and_raw_idents() {
        let ids = idents("fn f<'a>(x: &'a str) -> char { let r#type = '\\''; 'z' }");
        assert!(ids.contains(&"type".to_string()));
        assert!(!ids.contains(&"a".to_string()));
    }

    #[test]
    fn unterminated_and_unbalanced_are_errors() {
        assert!(lex("/* never closed").is_err());
        assert!(lex("let s = \"never closed;").is_err());
        assert!(lex("fn f() { (]").is_err());
        assert!(lex("fn f() {").is_err());
    }

    #[test]
    fn shebang_is_skipped_but_inner_attribute_is_not() {
        assert!(idents("#!/usr/bin/env run\nfn main() {}").contains(&"main".to_string()));
        assert!(idents("#![forbid(unsafe_code)]").contains(&"forbid".to_string()));
    }
}

mod milestone {
    use std::collections::BTreeSet;
    use xtask::milestone::{name_of_package_id, parse};

    #[test]
    fn package_id_names() {
        assert_eq!(
            name_of_package_id("path+file:///w/crates/forl-types#0.0.0"),
            "forl-types"
        );
        assert_eq!(
            name_of_package_id("path+file:///w/crates/types#forl-types@0.0.0"),
            "forl-types"
        );
        assert_eq!(
            name_of_package_id(
                "registry+https://github.com/rust-lang/crates.io-index#blake3@1.8.2"
            ),
            "blake3"
        );
    }

    #[test]
    fn chains_keep_the_branches_apart() {
        let ms = parse(
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../registries/milestones.toml"
            ))
            .unwrap(),
        )
        .unwrap();
        let ids = |m: &str| -> Vec<String> { ms.chain(m).iter().map(|x| x.id.clone()).collect() };
        assert_eq!(ids("M2-PILOT"), ["WK0", "M0", "M1", "M2-PILOT"]);
        assert_eq!(ids("M2-PUBLIC"), ["WK0", "M0", "M1", "M2-PUBLIC"]);
        assert_eq!(
            ids("M3"),
            ["WK0", "M0", "M1", "M2-PILOT", "M2-PUBLIC", "M3"]
        );
        assert!(
            ms.features_upto("M2-PILOT")
                .contains(&("forl-recon".into(), "rcn0-parity".into()))
        );
        assert!(
            !ms.features_upto("M2-PUBLIC")
                .contains(&("forl-recon".into(), "rcn0-parity".into()))
        );
        assert_eq!(
            ms.ids_for_phase("M2"),
            BTreeSet::from(["M2-PILOT".to_string(), "M2-PUBLIC".to_string()])
        );
        assert_eq!(
            ms.ids_for_phase("M2-PILOT"),
            BTreeSet::from(["M2-PILOT".to_string()])
        );
        assert_eq!(ms.crates_upto("WK0").len(), 6);
        assert_eq!(ms.all_crates().len(), 75);
    }

    #[test]
    fn schema_is_strict() {
        let live = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../registries/milestones.toml"
        ))
        .unwrap();
        assert!(parse(&live).is_ok());
        assert!(parse(&live.replace("ordinal = 7", "ordinal = 8")).is_err());
        assert!(parse(&live.replace("current = \"WK0\"", "current = \"M9\"")).is_err());
        assert!(parse(&live.replacen("branch_of = \"M2\"\n", "", 1)).is_err());
        assert!(parse(&live.replace("\"forl-vv/vv-m0\"", "\"forl-vv\"")).is_err());
        assert!(parse(&live.replace("forl.milestones.v1", "forl.milestones.v0")).is_err());
    }
}

mod one_id {
    use serde_json::Value;
    use xtask::one_id::check_metadata;

    fn meta(pkgs: Value, members: Value, nodes: Value) -> Value {
        serde_json::json!({"packages": pkgs, "workspace_members": members, "resolve": {"nodes": nodes}})
    }

    const REG: &str = "registry+https://github.com/rust-lang/crates.io-index";

    #[test]
    fn honest_single_registry_id_passes() {
        let m = meta(
            serde_json::json!([
                {"name": "forl-runtime", "id": "rt", "version": "0.0.0", "source": null,
                 "dependencies": [{"name": "asupersync"}]},
                {"name": "asupersync", "id": "as", "version": "0.7.0", "source": REG, "dependencies": []}
            ]),
            serde_json::json!(["rt"]),
            serde_json::json!([{"id": "as", "features": ["std"]}]),
        );
        let r = check_metadata(&m).unwrap();
        assert_eq!(r.exit_code(), 0, "{:?}", r.problems);
    }

    #[test]
    fn duplicate_wrong_namer_and_sqlite_are_named() {
        let m = meta(
            serde_json::json!([
                {"name": "forl-types", "id": "ty", "version": "0.0.0", "source": null,
                 "dependencies": [{"name": "asupersync"}]},
                {"name": "asupersync", "id": "as1", "version": "0.7.0", "source": REG, "dependencies": []},
                {"name": "asupersync", "id": "as2", "version": "0.7.0", "source": null, "dependencies": []}
            ]),
            serde_json::json!(["ty"]),
            serde_json::json!([{"id": "as1", "features": ["sqlite"]}]),
        );
        let r = check_metadata(&m).unwrap();
        let all = r.problems.join("\n");
        assert!(all.contains("as1 | as2"), "{all}");
        assert!(all.contains("`forl-types` names asupersync"), "{all}");
        assert!(all.contains("`sqlite`"), "{all}");
        assert_eq!(r.exit_code(), 8);
    }
}

mod receipt {
    use serde_json::json;
    use std::collections::BTreeMap;
    use xtask::receipt::{
        PINNED_CHANNEL, REQUIRED_INPUTS, ReceiptSpec, blake3_hex, build, lock_packages, validate,
    };

    pub const RUSTC: &str = "rustc 1.93.0-nightly (0123456789 2026-08-30)\nbinary: rustc\ncommit-hash: 0123456789abcdef\n\
commit-date: 2026-08-30\nhost: aarch64-apple-darwin\nrelease: 1.93.0-nightly\nLLVM version: 21.1.0\n";

    fn spec() -> ReceiptSpec {
        let mut inputs = BTreeMap::new();
        let lock = "version = 4\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\n";
        for k in REQUIRED_INPUTS {
            inputs.insert(k.to_string(), blake3_hex(k.as_bytes()));
        }
        inputs.insert("Cargo.lock".into(), blake3_hex(lock.as_bytes()));
        let mut artifacts = BTreeMap::new();
        artifacts.insert("step_log".into(), blake3_hex(b"log"));
        ReceiptSpec {
            bead: "BD-021".into(),
            ts_utc: "2026-11-30T10:00:00Z".into(),
            rustc_vv: RUSTC.into(),
            cargo_v: "cargo 1.93.0-nightly (abc 2026-08-29)".into(),
            channel: PINNED_CHANNEL.into(),
            profile: "dev".into(),
            source_commit: "0".repeat(40),
            job_manifest: blake3_hex(b"job"),
            cargo_lock: lock.into(),
            host_scope: "native".into(),
            host_label: "test".into(),
            result: "pass".into(),
            failed_step: None,
            verified_by: "LocalSelfVerified".into(),
            cores: 1,
            mem_gb: 4.0,
            wall_min: 30.0,
            inputs,
            artifacts,
            input_root: blake3_hex(b"tree"),
            notes: vec![],
        }
    }

    #[test]
    fn built_receipt_validates() {
        let r = build(&spec()).unwrap();
        assert!(validate(&r).is_empty(), "{:?}", validate(&r));
    }

    #[test]
    fn lock_packages_sorted_and_complete() {
        let lock = "version = 4\n\n[[package]]\nname = \"b\"\nversion = \"2.0.0\"\nsource = \"registry+x\"\nchecksum = \"ff\"\n\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\n";
        assert_eq!(
            lock_packages(lock),
            vec!["a 1.0.0 - -", "b 2.0.0 registry+x ff"]
        );
    }

    #[test]
    fn tampering_is_caught() {
        let mut r = build(&spec()).unwrap();
        r["outputs"]["step_log"] = json!(blake3_hex(b"other"));
        assert!(validate(&r).iter().any(|m| m.contains("recompute")));
        let mut r = build(&spec()).unwrap();
        r["job_budget"]["cores"] = json!(0);
        assert!(validate(&r).iter().any(|m| m.contains("919")));
    }
}

mod unsafe_lint {
    use xtask::unsafe_lint::check_source;

    fn rules(src: &str, root: bool) -> Vec<&'static str> {
        check_source("forl-x", "src/lib.rs", src, root)
            .unwrap()
            .into_iter()
            .map(|f| f.rule)
            .collect()
    }

    #[test]
    fn honest_root_is_clean() {
        assert!(rules("//! docs\n#![forbid(unsafe_code)]\npub fn f() {}\n", true).is_empty());
        assert!(rules("#![forbid(missing_docs, unsafe_code)]\n", true).is_empty());
    }

    #[test]
    fn each_planted_variant_is_a_finding() {
        assert_eq!(
            rules("#![deny(unsafe_code)]\n", true),
            vec!["deny_is_not_forbid"]
        );
        assert_eq!(
            rules("#![cfg_attr(feature = \"x\", forbid(unsafe_code))]\n", true),
            vec!["forbid_behind_cfg_attr"]
        );
        assert_eq!(
            rules("pub fn f() {}\n", true),
            vec!["forbid_unsafe_code_missing"]
        );
        assert_eq!(
            rules(
                "#![forbid(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n",
                true
            ),
            vec!["unsafe_code_allowed"]
        );
        assert_eq!(
            rules("#![forbid(unsafe_code)]\nfn f() { unsafe { g() } }\n", true),
            vec!["unsafe_keyword"]
        );
        assert_eq!(
            rules("#![forbid(unsafe_code)]\nunsafe impl Send for X {}\n", true),
            vec!["unsafe_keyword"]
        );
    }

    #[test]
    fn inner_attribute_of_an_inline_module_does_not_count_for_the_root() {
        assert_eq!(
            rules("mod m {\n#![forbid(unsafe_code)]\n}\n", true),
            vec!["forbid_unsafe_code_missing"]
        );
    }

    #[test]
    fn non_root_files_need_no_forbid_but_are_still_scanned() {
        assert!(rules("pub fn f() {}\n", false).is_empty());
        assert_eq!(
            rules("#[expect(unsafe_code)]\nfn f() {}\n", false),
            vec!["unsafe_code_allowed"]
        );
    }

    #[test]
    fn mentions_in_comments_and_strings_are_ignored() {
        assert!(rules("#![forbid(unsafe_code)]\n// #[allow(unsafe_code)] unsafe\nconst S: &str = \"unsafe { }\";\n", true).is_empty());
    }
}
