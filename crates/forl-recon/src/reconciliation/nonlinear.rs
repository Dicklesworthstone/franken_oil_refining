//! Lifted from fmine-numerics@a99a6eccb5, `crates/fmine-numerics/src/reconciliation/nonlinear.rs` (MIT with the OpenAI/Anthropic rider). Changed: the paths of crates; a declared budget of work in place of the 128 observations and 64 constraints; its tests stand apart.
//!
//! DESIGN: nonlinear measurement likelihood with linear conserved quantities.
//! Adjusted coordinates are extensive states, never measured grades. Each
//! Gauss-Newton subproblem uses the analytic measurement Jacobian and the full
//! declared raw-error correlation. An l1 merit line search respects the physical
//! domain. No rank dropping, clipping or regularized fallback occurs.
//! Reference: Gill and Wong, Sequential quadratic programming methods, section 4,
//! https://www.ccom.ucsd.edu/~peg/papers/sqpReview.pdf
//! Determinism: DeterministicPerIsa

use super::{ScaledSpd, covariance_congruence, dot};
use crate::codes::{Refusal, RefusalCode};

type Result<T> = std::result::Result<T, Refusal>;
const KKT_TOLERANCE: f64 = 1e-9;
const MAX_BACKTRACKS: usize = 48;

/// Conditional stationary candidate, not a certified global nonlinear optimum.
/// Covariance is the local Gauss-Newton tangent approximation, not a nonlinear
/// posterior or a calibrated confidence region.
#[derive(Debug, Clone, PartialEq)]
pub struct NonlinearReconciliation {
    pub estimates: Vec<f64>,
    pub standardized_measurement_residuals: Vec<f64>,
    pub local_covariance: Vec<f64>,
    pub residuals: Vec<f64>,
    pub multipliers: Vec<f64>,
    /// Full squared Mahalanobis adjustment, without an exact chi-square claim.
    pub objective: f64,
    pub relative_stationarity: f64,
    pub relative_step: f64,
    pub iterations: usize,
    pub backtracks: usize,
}

/// Numerical coordinates only: the domain owner supplies units and sources.
pub struct NonlinearProblem<'a> {
    pub initial: &'a [f64],
    pub correlation: &'a [f64],
    pub observation_count: usize,
    pub constraints: &'a [f64],
    pub targets: &'a [f64],
    pub tolerances: &'a [f64],
    pub max_iterations: usize,
}

fn refuse(what: &str) -> Refusal {
    Refusal::new(
        RefusalCode::NumericalCertificateFailed207,
        format!("nonlinear reconciliation: {what}"),
    )
}

fn norm(values: &[f64]) -> f64 {
    values.iter().fold(0.0_f64, |a, b| a.max(b.abs()))
}

fn evaluate_checked(
    evaluate: &impl Fn(&[f64], &mut [f64], &mut [f64]) -> Result<()>,
    point: &[f64],
    observations: usize,
) -> Result<(Vec<f64>, Vec<f64>)> {
    let mut values = vec![f64::NAN; observations];
    let mut jacobian = vec![f64::NAN; observations * point.len()];
    evaluate(point, &mut values, &mut jacobian)?;
    if values.iter().chain(&jacobian).any(|v| !v.is_finite()) {
        return Err(refuse(
            "nonfinite or incomplete measurement residuals/Jacobian",
        ));
    }
    Ok((values, jacobian))
}

struct KktEvaluation {
    measurement_residuals: Vec<f64>,
    objective: f64,
    proposal: Vec<f64>,
    covariance: Vec<f64>,
    residuals: Vec<f64>,
    multipliers: Vec<f64>,
    direction: Vec<f64>,
    quad_d: f64,
    relative_stationarity: f64,
    relative_step: f64,
}

#[allow(clippy::too_many_arguments, reason = "mining wrote it so")]
fn evaluate_kkt_from_raw(
    x: &[f64],
    measurement_residuals: Vec<f64>,
    jacobian: &[f64],
    factor: &ScaledSpd,
    constraints: &[f64],
    targets: &[f64],
    n: usize,
    m: usize,
    p: usize,
) -> Result<KktEvaluation> {
    let weighted = factor.solve(&measurement_residuals)?;
    let objective = dot(&measurement_residuals, &weighted)?;
    let columns = (0..n)
        .map(|i| (0..p).map(|r| jacobian[r * n + i]).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let weighted_columns = columns
        .iter()
        .map(|c| factor.solve(c))
        .collect::<Result<Vec<_>>>()?;
    let gradient = columns
        .iter()
        .map(|c| dot(c, &weighted))
        .collect::<Result<Vec<_>>>()?;
    let mut hessian = vec![0.0; n * n];
    for i in 0..n {
        for j in i..n {
            let value = dot(&columns[i], &weighted_columns[j])?;
            hessian[i * n + j] = value;
            hessian[j * n + i] = value;
        }
    }
    let hessian_factor = ScaledSpd::new(&hessian, n)?;
    let unconstrained_step = hessian_factor.solve(&gradient)?;
    let proposal = x
        .iter()
        .zip(&unconstrained_step)
        .map(|(xi, d)| xi - d)
        .collect::<Vec<_>>();
    let mut covariance = vec![0.0; n * n];
    for j in 0..n {
        let mut unit = vec![0.0; n];
        unit[j] = 1.0;
        let column = hessian_factor.solve(&unit)?;
        for i in 0..n {
            covariance[i * n + j] = column[i];
        }
    }
    // A true zero cross-covariance can leave ULP-level cancellation noise
    // in H^-1[i, j] when coupled Hessian blocks cancel analytically. Judge
    // symmetry against the marginal scale sqrt(H^-1[i,i] * H^-1[j,j]) (as
    // `partial.rs` does), not against a roundoff cross-term alone.
    for i in 0..n {
        let var_i = covariance[i * n + i];
        if !var_i.is_finite() || var_i <= 0.0 {
            return Err(refuse(
                "inverse measurement information has non-positive variance",
            ));
        }
        let sigma_i = var_i.sqrt();
        for j in i + 1..n {
            let var_j = covariance[j * n + j];
            if !var_j.is_finite() || var_j <= 0.0 {
                return Err(refuse(
                    "inverse measurement information has non-positive variance",
                ));
            }
            let marginal_scale = sigma_i * var_j.sqrt();
            super::audit(
                covariance[i * n + j] - covariance[j * n + i],
                (covariance[i * n + j].abs() + covariance[j * n + i].abs()).max(marginal_scale),
                "inverse measurement information symmetry",
            )?;
            let value = 0.5 * covariance[i * n + j] + 0.5 * covariance[j * n + i];
            covariance[i * n + j] = value;
            covariance[j * n + i] = value;
        }
    }
    let residuals = (0..m)
        .map(|r| Ok(dot(&constraints[r * n..(r + 1) * n], x)? - targets[r]))
        .collect::<Result<Vec<_>>>()?;
    // Solve the KKT step directly in delta coordinates without forming
    // (x - H^-1 g) - H^-1 A^T lam - x, preserving precision when ||d|| << ||x||.
    let raw_d = (0..m)
        .map(|r| Ok(residuals[r] - dot(&constraints[r * n..(r + 1) * n], &unconstrained_step)?))
        .collect::<Result<Vec<_>>>()?;
    let normal = covariance_congruence(&covariance, constraints, n, m)?;
    let normal_factor = ScaledSpd::new(&normal, m)?;
    let mut multipliers = normal_factor.solve(&raw_d)?;
    let mut dual = (0..n)
        .map(|i| {
            dot(
                &(0..m).map(|r| constraints[r * n + i]).collect::<Vec<_>>(),
                &multipliers,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    let grad_plus_dual = gradient
        .iter()
        .zip(&dual)
        .map(|(g, d)| g + d)
        .collect::<Vec<_>>();
    let mut direction = hessian_factor
        .solve(&grad_plus_dual)?
        .into_iter()
        .map(|v| -v)
        .collect::<Vec<_>>();
    // One iterative feasibility projection ensures A(x + d) = b to machine precision.
    // Keep multipliers and dual = A^T multipliers algebraically consistent with the
    // refined step so H d + g + A^T lam = 0 and the exact merit slope match identically.
    let feas_residual = (0..m)
        .map(|r| Ok(dot(&constraints[r * n..(r + 1) * n], &direction)? + residuals[r]))
        .collect::<Result<Vec<_>>>()?;
    let delta_lam = normal_factor.solve(&feas_residual)?;
    for (lam, dlam) in multipliers.iter_mut().zip(&delta_lam) {
        *lam += *dlam;
    }
    let corr_rhs = (0..n)
        .map(|i| {
            dot(
                &(0..m).map(|r| constraints[r * n + i]).collect::<Vec<_>>(),
                &delta_lam,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    for (di, ci) in dual.iter_mut().zip(&corr_rhs) {
        *di += *ci;
    }
    let corr = hessian_factor.solve(&corr_rhs)?;
    for (di, ci) in direction.iter_mut().zip(&corr) {
        *di -= *ci;
    }

    // Exact quadratic form d^T H d = (J d)^T R^-1 (J d) >= 0 avoids catastrophic
    // cancellation in g^T d when gradient and A^T lam cancel near the optimum.
    let jd = (0..p)
        .map(|r| dot(&jacobian[r * n..(r + 1) * n], &direction))
        .collect::<Result<Vec<_>>>()?;
    let quad_d = dot(&jd, &factor.solve(&jd)?)?;

    // Coordinate-wise information scales prevent a large carrier mass from
    // hiding an unresolved trace-element step or stationarity component.
    let mut relative_stationarity = 0.0_f64;
    let mut relative_step = 0.0_f64;
    for i in 0..n {
        let information_scale = hessian[i * n + i].sqrt();
        let g = gradient[i] / information_scale;
        let d = dual[i] / information_scale;
        let step = direction[i] * information_scale;
        if !g.is_finite() || !d.is_finite() || !step.is_finite() {
            return Err(refuse(
                "information-scaled convergence audit exceeds numerical range",
            ));
        }
        let scale = 1.0_f64.max(g.abs()).max(d.abs());
        let error =
            (g / scale + d / scale).abs() / (1.0 / scale + (g / scale).abs() + (d / scale).abs());
        relative_stationarity = relative_stationarity.max(error);
        relative_step = relative_step.max(step.abs());
    }
    if !objective.is_finite()
        || objective < 0.0
        || !quad_d.is_finite()
        || quad_d < 0.0
        || !relative_step.is_finite()
        || !relative_stationarity.is_finite()
    {
        return Err(refuse("unrepresentable objective or stationarity audit"));
    }
    Ok(KktEvaluation {
        measurement_residuals,
        objective,
        proposal,
        covariance,
        residuals,
        multipliers,
        direction,
        quad_d,
        relative_stationarity,
        relative_step,
    })
}

/// Minimize r(x)'R^-1 r(x) subject to the linear extensive balances A x=b.
/// The callback fills standardized raw residuals h(x)-y and their row-major
/// analytic Jacobian. Physical admissibility includes cross-coordinate bounds,
/// such as elemental mass <= dry mass; invalid trials are never evaluated.
/// At most 128 iterations and 48 halvings per step are allowed. Boundary optima
/// needing active inequality multipliers, unresolved rank and exhausted work
/// refuse. No active-set or global-optimum fallback is supplied.
pub fn reconcile_nonlinear(
    problem: NonlinearProblem<'_>,
    evaluate: impl Fn(&[f64], &mut [f64], &mut [f64]) -> Result<()>,
    admissible: impl Fn(&[f64]) -> bool,
) -> Result<NonlinearReconciliation> {
    let NonlinearProblem {
        initial,
        correlation,
        observation_count: p,
        constraints,
        targets,
        tolerances,
        max_iterations,
    } = problem;
    let n = initial.len();
    let m = targets.len();
    if n == 0
        || p < n
        || !(1..=n).contains(&m)
        || correlation.len() != p * p
        || constraints.len() != m * n
        || tolerances.len() != m
        || !(1..=128).contains(&max_iterations)
        || tolerances.iter().any(|t| !t.is_finite() || *t <= 0.0)
        || initial
            .iter()
            .chain(constraints)
            .chain(targets)
            .any(|x| !x.is_finite())
        || !admissible(initial)
        || (0..p).any(|i| correlation[i * p + i] != 1.0)
    {
        return Err(refuse(
            "invalid dimensions, physical initial state, tolerances, correlation or iteration budget",
        ));
    }
    let factor = ScaledSpd::new(correlation, p)?;
    let mut x = initial.to_vec();
    let mut penalty = 1.0_f64;
    let mut backtracks = 0;
    let (init_res, init_jac) = evaluate_checked(&evaluate, &x, p)?;
    let mut cur = evaluate_kkt_from_raw(
        &x,
        init_res,
        &init_jac,
        &factor,
        constraints,
        targets,
        n,
        m,
        p,
    )?;
    for iteration in 0..=max_iterations {
        let on_manifold = cur
            .residuals
            .iter()
            .zip(tolerances)
            .all(|(r, t)| r.abs() <= *t);
        if cur.relative_stationarity <= KKT_TOLERANCE
            && cur.relative_step <= KKT_TOLERANCE
            && on_manifold
        {
            let tangent =
                super::reconcile_linear(&cur.proposal, &cur.covariance, constraints, targets)?;
            return Ok(NonlinearReconciliation {
                estimates: x,
                standardized_measurement_residuals: cur.measurement_residuals,
                local_covariance: tangent.posterior_covariance,
                residuals: cur.residuals,
                multipliers: cur.multipliers,
                objective: cur.objective,
                relative_stationarity: cur.relative_stationarity,
                relative_step: cur.relative_step,
                iterations: iteration,
                backtracks,
            });
        }
        if iteration == max_iterations {
            return Err(refuse(
                "iteration budget exhausted before extensive closure and KKT convergence",
            ));
        }
        penalty = penalty.max(2.0 * norm(&cur.multipliers) + 1.0);
        let violation = cur.residuals.iter().map(|v| v.abs()).sum::<f64>();
        let merit = 0.5 * cur.objective + penalty * violation;
        // Exact l1 merit directional derivative:
        // g^T d - penalty * ||Ax - b||_1 = -d^T H d + lam^T (Ax - b) - penalty * ||Ax - b||_1.
        let slope = -cur.quad_d + dot(&cur.multipliers, &cur.residuals)? - penalty * violation;
        if !merit.is_finite() || !slope.is_finite() || slope >= 0.0 {
            return Err(refuse(
                "no resolved descent direction for the nonlinear merit function",
            ));
        }
        let cur_kkt = cur.relative_stationarity.max(cur.relative_step);
        let mut alpha = 1.0;
        enum StepAccept {
            RawEval(Vec<f64>, Vec<f64>, Vec<f64>),
            FullKkt(Vec<f64>, KktEvaluation),
        }
        let mut accepted: Option<StepAccept> = None;
        for bt in 0..MAX_BACKTRACKS {
            let candidate = x
                .iter()
                .zip(&cur.direction)
                .map(|(xi, d)| xi + alpha * d)
                .collect::<Vec<_>>();
            if candidate.iter().all(|v| v.is_finite()) && admissible(&candidate) {
                let (values, cand_jac) = evaluate_checked(&evaluate, &candidate, p)?;
                // Exact difference of squares (r_c - r)^T R^-1 (r_c + r) avoids
                // catastrophic subtraction when |delta_obj| << objective.
                let diff = values
                    .iter()
                    .zip(&cur.measurement_residuals)
                    .map(|(a, b)| a - b)
                    .collect::<Vec<_>>();
                let sum = values
                    .iter()
                    .zip(&cur.measurement_residuals)
                    .map(|(a, b)| a + b)
                    .collect::<Vec<_>>();
                let delta_obj = dot(&diff, &factor.solve(&sum)?)?;
                let next_residuals = (0..m)
                    .map(|r| Ok(dot(&constraints[r * n..(r + 1) * n], &candidate)? - targets[r]))
                    .collect::<Result<Vec<_>>>()?;
                let next_violation = next_residuals.iter().map(|v| v.abs()).sum::<f64>();
                let delta_merit = 0.5 * delta_obj + penalty * (next_violation - violation);
                if delta_merit.is_finite() && delta_merit <= 1e-4 * alpha * slope {
                    accepted = Some(StepAccept::RawEval(candidate, values, cand_jac));
                    break;
                }
                // Near IEEE-754 f64 evaluation noise of 0.5 * r^T R^-1 r, the true
                // quadratic decrease -0.5 * d^T H d (~1e-16) of a full feasible
                // Gauss-Newton step can fall below roundoff in r(x). Accept alpha = 1
                // only when feasibility is maintained, objective does not increase
                // beyond roundoff, and the full KKT residual strictly contracts.
                let next_on_manifold = next_residuals
                    .iter()
                    .zip(tolerances)
                    .all(|(r, t)| r.abs() <= *t);
                if bt == 0
                    && on_manifold
                    && next_on_manifold
                    && cur_kkt <= 1e-4
                    && delta_obj.is_finite()
                    && 0.5 * delta_obj <= 1e-10 * (1.0 + cur.objective)
                    && let Ok(cand_kkt) = evaluate_kkt_from_raw(
                        &candidate,
                        values,
                        &cand_jac,
                        &factor,
                        constraints,
                        targets,
                        n,
                        m,
                        p,
                    )
                {
                    let next_kkt_metric =
                        cand_kkt.relative_stationarity.max(cand_kkt.relative_step);
                    if next_kkt_metric <= 0.5 * cur_kkt
                        || (cand_kkt.relative_stationarity <= KKT_TOLERANCE
                            && cand_kkt.relative_step <= KKT_TOLERANCE)
                    {
                        accepted = Some(StepAccept::FullKkt(candidate, cand_kkt));
                        break;
                    }
                }
            }
            backtracks += 1;
            alpha *= 0.5;
        }
        match accepted.ok_or_else(|| {
            refuse("physical-domain merit line search exhausted; no values were clamped")
        })? {
            StepAccept::FullKkt(next_x, eval) => {
                x = next_x;
                cur = eval;
            }
            StepAccept::RawEval(next_x, next_res, next_jac) => {
                x = next_x;
                cur = evaluate_kkt_from_raw(
                    &x,
                    next_res,
                    &next_jac,
                    &factor,
                    constraints,
                    targets,
                    n,
                    m,
                    p,
                )?;
            }
        }
    }
    Err(refuse("unreachable iteration state"))
}

#[cfg(test)]
#[path = "../../tests/unit/nonlinear.rs"]
mod unit;
