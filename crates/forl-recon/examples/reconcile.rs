//! Makes the meters of a file agree with its balances, and prints what they then say.
//!
//! ```text
//! cargo run -p forl-recon --example reconcile -- FILE
//! ```
//!
//! FILE is JSON: `budget` in multiplications, `meters` with a `name`, a `value` and a standard deviation `sd` each, and `balances` with a `name`, the `terms` by the
//! meter's name and, if it is not zero, a `target`. Exit 0 says that the meters agree within their errors, and any other exit is the refusal's.

use forl_recon::gross_error::{GrossErrorPolicy, enforce_commit_gate, evaluate_gross_errors};
use forl_recon::linear::{
    ExtensiveChannel, LinearReconResult, MeasuredVariable, NamedLinearConstraint,
    NamedLinearRequest, VariableKey, reconcile_named_system,
};
use forl_recon::{Budget, ReconError};
use serde_json::{Value, json};
use std::process::ExitCode;

fn key(name: &str) -> VariableKey {
    VariableKey::Named {
        name: name.to_owned(),
        channel: ExtensiveChannel::DryMass,
    }
}

fn request(file: &Value) -> Option<NamedLinearRequest> {
    let meter = |m: &Value| {
        Some(MeasuredVariable {
            key: key(m["name"].as_str()?),
            observed: m["value"].as_f64()?,
            std_dev: m["sd"].as_f64()?,
        })
    };
    let balance = |b: &Value| {
        let terms = b["terms"].as_object()?;
        let term = |(name, factor): (&String, &Value)| Some((key(name), factor.as_f64()?));
        Some(NamedLinearConstraint {
            label: b["name"].as_str()?.to_owned(),
            terms: terms.iter().map(term).collect::<Option<_>>()?,
            target: b.get("target").map_or(Some(0.0), Value::as_f64)?,
        })
    };
    Some(NamedLinearRequest {
        measurements: file["meters"]
            .as_array()?
            .iter()
            .map(meter)
            .collect::<Option<_>>()?,
        off_diagonal_covariances: Vec::new(),
        constraints: file["balances"]
            .as_array()?
            .iter()
            .map(balance)
            .collect::<Option<_>>()?,
        budget: file["budget"]
            .as_u64()
            .map(|multiplications| Budget { multiplications }),
    })
}

fn reconcile(request: &NamedLinearRequest) -> Result<LinearReconResult, ReconError> {
    let result = reconcile_named_system(request)?;
    for (i, meter) in request.measurements.iter().enumerate() {
        let VariableKey::Named { name, .. } = &meter.key else {
            continue;
        };
        let at = result
            .variables
            .iter()
            .position(|v| *v == meter.key)
            .unwrap_or(i);
        println!(
            "{}",
            json!({
                "meter": name,
                "read": meter.observed,
                "reconciled": result.estimates[at],
                "sd_before": meter.std_dev,
                "sd_after": result.posterior_std_devs[at],
            })
        );
    }
    let errors = evaluate_gross_errors(&result, &GrossErrorPolicy::default())?;
    println!(
        "{}",
        json!({
            "chi_square": result.chi_square,
            "degrees_of_freedom": result.degrees_of_freedom,
            "chance_of_more": errors.global_p_value,
            "meters": result.solve.observations,
            "balances": result.solve.constraints,
            "multiplications": result.solve.multiplications,
            "solved_by": result.solve.backend,
        })
    );
    enforce_commit_gate(&errors)?;
    Ok(result)
}

fn main() -> ExitCode {
    let path = std::env::args().nth(1).unwrap_or_default();
    let read = std::fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let Some(request) = read.as_ref().and_then(request) else {
        eprintln!(
            "{path:?} is no file of meters and balances: see the head of examples/reconcile.rs"
        );
        return ExitCode::from(5);
    };
    let Err(error) = reconcile(&request) else {
        return ExitCode::SUCCESS;
    };
    match error.to_refusal().registered() {
        Ok(refusal) => {
            eprintln!("{refusal}");
            ExitCode::from(refusal.exit().value())
        }
        Err(unknown) => {
            eprintln!("{error}: {unknown}");
            ExitCode::FAILURE
        }
    }
}
