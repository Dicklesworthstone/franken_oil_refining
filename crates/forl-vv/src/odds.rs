//! How often a statistical gate passes a subject that deserves it, and one that does not (§66.1; EDR GA-14).
//!
//! The register states both chances. For a gate that counts hits they follow from its rule, so they are worked out here and
//! compared. A gate that passes a bad subject more than one time in ten, or a good one less than eight times in ten, has to
//! be redesigned before it may judge.

use crate::Fault;
use forl_registry::schemas::{CountedRule, GateRow, GatesRows, OperatingCharacteristic};
use forl_types::{Digest32, JsonValue, Refusal};

/// The chance that independent trials with this hit rate, in parts of ten thousand, land inside the rule's range.
pub fn chance(rule: &CountedRule, rate: u16) -> f64 {
    if rate == 0 || rate >= 10_000 {
        let hits = if rate == 0 { 0 } else { rule.trials };
        return f64::from(u8::from((rule.at_least..=rule.at_most).contains(&hits)));
    }
    let p = f64::from(rate) / 10_000.0;
    let (hit, miss) = (p.ln(), (1.0 - p).ln());
    let mut ways = 0.0; // ln of the number of ways to choose `hits` among the trials
    let mut sum = 0.0;
    for hits in 0..=rule.at_most.min(rule.trials) {
        if hits > 0 {
            ways += f64::from(rule.trials - hits + 1).ln() - f64::from(hits).ln();
        }
        if hits >= rule.at_least {
            sum += (ways + f64::from(hits) * hit + f64::from(rule.trials - hits) * miss).exp();
        }
    }
    sum
}

/// Hold every stated chance against its rule, and every rule against the two limits.
pub fn check(gates: &GatesRows) -> Vec<Fault> {
    let mut out = Vec::new();
    for row in gates.gates.values() {
        let Some(OperatingCharacteristic::Counted(rule)) = &row.oc else {
            continue;
        };
        for (side, said) in [("good", Some(rule.good)), ("bad", rule.bad)] {
            let Some((rate, stated)) = said else { continue };
            let found = chance(rule, rate);
            let stated = f64::from(stated) / 10_000.0;
            // The plan rounds to three or four places.
            if (found - stated).abs() > 0.000_6 {
                out.push(Fault::new(
                    "odds/not-the-rule",
                    &row.id,
                    format!("states P(pass) {stated} at p_{side}, and its rule gives {found:.4}"),
                ));
            }
            let sound = if side == "good" {
                found >= 0.8
            } else {
                found <= 0.1
            };
            if !sound {
                out.push(Fault::new(
                    "odds/redesign",
                    &row.id,
                    format!("P(pass) is {found:.4} at p_{side}; §66.1 asks for 0.80 or more at p_good and 0.10 or less at p_bad"),
                ));
            }
        }
    }
    out
}

/// Whether a run's record names the study that declared the gate's chances: the digest of its `StudyDecl`, as `study_decl`.
pub fn declared(record: &str) -> bool {
    let study = JsonValue::parse(record).ok();
    let digest = study.as_ref().and_then(|r| r.get("study_decl")?.as_str());
    digest.is_some_and(|d| d.parse::<Digest32>().is_ok())
}

/// Whether a run of this gate may start. The run of a statistical gate states its chances first: in the register's row, or
/// in the study's own declaration. Without them it is refused with 715 `operating_characteristic_undeclared`.
pub fn may_run(row: &GateRow, declared_by_study: bool) -> Result<(), Box<Refusal>> {
    let open = match &row.oc {
        None => false,
        Some(OperatingCharacteristic::InStudyDecl) => true,
        Some(OperatingCharacteristic::Counted(rule)) => rule.bad.is_none(),
    };
    if !open || declared_by_study {
        return Ok(());
    }
    let what = format!(
        "{} is statistical, and neither its row nor the study says how often it passes at p_good and at p_bad",
        row.id
    );
    Err(Box::new(
        Refusal::new(
            715,
            Some("operating_characteristic_undeclared"),
            "forl-vv",
            what,
        )
        .expect("715 operating_characteristic_undeclared is registered for forl-vv"),
    ))
}
