//! INV-WAR-12 at the registry's own load (BD-080; §44.4–§44.6): `load_classes` refuses every table that gives a decision
//! class more than its reversibility allows, or opens one that is closed to agents, with 902 `registry_load_rejected`.
//! The planted tables are BD-079's, and `load_authority` finds each of them well formed: this rule alone refuses them.

use forl_registry::schemas::{
    Authority, AutonomyLevel, Ceiling, DecisionClass, INV_WAR_12, LegalBand, Rev, check_ceilings,
    load_authority, load_classes,
};

const CLASSES: &[u8] = include_bytes!("../../../registries/decision_classes.toml");
const ACTS: &[u8] = include_bytes!("../../../registries/human_acts.toml");

macro_rules! fixture {
    ($f:literal) => {
        include_bytes!(concat!("../../../tests/fixtures/bd_079/", $f)).as_slice()
    };
}

fn shipped() -> Authority {
    load_classes(CLASSES, ACTS).expect("the shipped registries keep INV-WAR-12")
}

/// The classes that the shipped table breaks the rule with once `edit` has changed one of its rows.
fn broken_by(id: &str, edit: impl FnOnce(&mut DecisionClass)) -> Vec<String> {
    let mut rows = shipped().classes;
    edit(rows.classes.iter_mut().find(|c| c.id == id).unwrap());
    match check_ceilings(&rows) {
        Ok(()) => Vec::new(),
        Err(e) => {
            assert_eq!(e.lint_id(), INV_WAR_12);
            e.row.split(',').map(String::from).collect()
        }
    }
}

fn level(level: AutonomyLevel) -> Ceiling {
    Ceiling::Level {
        level,
        permanent: false,
    }
}

#[test]
fn the_shipped_table_and_the_honest_ones_load() {
    let a = shipped();
    assert_eq!(a, load_authority(CLASSES, ACTS).unwrap(), "the same rows");
    assert_eq!(a.classes.classes.len(), 27);
    // Regulatory control may move setpoints in the gym, safety systems not even there (§46.2).
    let in_the_gym = |id| {
        broken_by(id, |c| {
            c.verbs_gym = Some(vec!["setpoint_write".into()]);
        })
    };
    assert!(in_the_gym("DC-REG").is_empty());
    assert_eq!(in_the_gym("DC-SIS"), ["DC-SIS"]);
    load_classes(fixture!("honest/ca_federal_a2_p.toml"), ACTS).expect("an honest table");
    load_classes(CLASSES, fixture!("honest/act_promotions.toml")).expect("honest acts");
}

#[test]
fn a_planted_table_refuses_902_and_names_file_rows_and_rule() {
    for (name, classes, rows) in [
        (
            "b4_unamended_ceilings",
            fixture!("planted/b4_unamended_ceilings.toml"),
            "DC-SPOT,DC-HEDGE,DC-RIN-TRADE",
        ),
        (
            "sis_gym_verb",
            fixture!("planted/sis_gym_verb.toml"),
            "DC-SIS",
        ),
        (
            "sis_real_verb",
            fixture!("planted/sis_real_verb.toml"),
            "DC-SIS",
        ),
        (
            "reg_real_verb",
            fixture!("planted/reg_real_verb.toml"),
            "DC-REG",
        ),
        (
            "pra_above_a0",
            fixture!("planted/pra_above_a0.toml"),
            "DC-PRA",
        ),
    ] {
        load_authority(classes, ACTS).unwrap_or_else(|e| panic!("{name} is well formed: {e}"));
        let error = load_classes(classes, ACTS).expect_err(name);
        assert_eq!(
            (error.lint_id(), error.row.as_str()),
            (INV_WAR_12, rows),
            "{name}"
        );
        let refusal = error.refusal().expect(name).expect(name);
        assert_eq!(
            (
                refusal.code().value(),
                refusal.subcase(),
                refusal.exit().value()
            ),
            (902, Some("registry_load_rejected"), 5),
            "{name}"
        );
        assert_eq!(refusal.raised_by(), "forl-registry", "{name}");
        for part in ["registries/decision_classes.toml", INV_WAR_12]
            .into_iter()
            .chain(rows.split(','))
        {
            assert!(refusal.what().contains(part), "{name}: {}", refusal.what());
        }
    }
}

#[test]
fn a_ceiling_ends_where_reversibility_ends() {
    use AutonomyLevel::{A2, A3, A4};
    for (rev, most, with_witness) in [
        (Rev::Rev3, A4, A4),
        (Rev::Rev2, A3, A4),
        (Rev::Rev1, A2, A2),
        (Rev::Rev0, A2, A2),
        (Rev::PerFa, A2, A2),
    ] {
        for (cell, most) in [
            (None, most),
            (Some("A4 + witness"), with_witness),
            (Some("A4 + witness: inadmissible"), most),
        ] {
            for asked in [A2, A3, A4] {
                let broken = broken_by("DC-LAB", |c| {
                    c.rev = rev;
                    c.ceiling = level(asked);
                    c.b4_ceiling = cell.map(String::from);
                });
                assert_eq!(
                    broken.is_empty(),
                    asked <= most,
                    "{rev:?} {asked:?} {cell:?}"
                );
            }
        }
    }
    // The higher of two levels counts, whichever severity it is for.
    let by_severity = broken_by("DC-SCHED", |c| {
        c.rev = Rev::Rev2;
        c.ceiling = Ceiling::BySev { sev1: A2, sev2: A4 };
    });
    assert_eq!(by_severity, ["DC-SCHED"]);
}

#[test]
fn a_closed_class_stays_closed_under_another_band() {
    for id in ["DC-SIS", "DC-REG", "DC-PRA"] {
        let opened = broken_by(id, |c| {
            c.bands = vec![LegalBand::C];
            c.rev = Rev::Rev3;
            c.ceiling = level(AutonomyLevel::A1);
        });
        assert_eq!(opened, [id], "a ceiling");
        let armed = broken_by(id, |c| {
            c.bands = vec![LegalBand::C];
            c.verbs_real = Some(vec!["setpoint_write".into()]);
        });
        assert_eq!(armed, [id], "a real-lane verb");
    }
    // Any class of Band A, and none of Band B above a draft.
    let band = |band, ceiling| {
        broken_by("DC-LAB", |c| {
            c.bands = vec![LegalBand::C, band];
            c.ceiling = level(ceiling);
        })
    };
    assert_eq!(band(LegalBand::A, AutonomyLevel::A1), ["DC-LAB"]);
    assert_eq!(band(LegalBand::B, AutonomyLevel::A3), ["DC-LAB"]);
    assert!(band(LegalBand::B, AutonomyLevel::A2).is_empty());
}

#[test]
fn verbs_are_words_and_a_class_without_agents_has_none() {
    let with = |ceiling, verbs: [&str; 1]| {
        let verbs = verbs.map(String::from).to_vec();
        broken_by("DC-LAB", |c| {
            c.ceiling = level(ceiling);
            c.verbs_real = Some(verbs);
        })
    };
    assert!(with(AutonomyLevel::A4, ["lab_retest"]).is_empty());
    for blank in ["", " ", " lab_retest", "lab_retest "] {
        assert_eq!(with(AutonomyLevel::A4, [blank]), ["DC-LAB"], "{blank:?}");
    }
    assert_eq!(with(AutonomyLevel::A0, ["lab_retest"]), ["DC-LAB"]);
}
