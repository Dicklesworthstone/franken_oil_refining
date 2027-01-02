//! Lifted from fmine-numerics@a99a6eccb5, `crates/fmine-numerics/src/reconciliation/nonlinear.rs` (MIT with the OpenAI/Anthropic rider). Changed: only its tests, in a file of their own.
//!
use super::*;

mod tests {
    use super::*;

    fn measurement(x: &[f64], r: &mut [f64], j: &mut [f64]) -> Result<()> {
        r[0] = x[0] * x[0] - 1.0;
        r[1] = x[1] * x[1] - 9.0;
        j.copy_from_slice(&[2.0 * x[0], 0.0, 0.0, 2.0 * x[1]]);
        Ok(())
    }

    #[test]
    fn nonlinear_likelihood_recovers_independent_known_answer_and_tangent_covariance() {
        // x=y>0: (x²-1)²+(x²-9)² = 2(x²-5)²+32.
        // Thus x=y=sqrt(5), objective 32. H=20I gives covariance 1/40 in every entry.
        let r = reconcile_nonlinear(
            NonlinearProblem {
                initial: &[1.0, 3.0],
                correlation: &[1.0, 0.0, 0.0, 1.0],
                observation_count: 2,
                constraints: &[1.0, -1.0],
                targets: &[0.0],
                tolerances: &[1e-10],
                max_iterations: 64,
            },
            measurement,
            |x| x.iter().all(|v| *v > 0.0),
        )
        .unwrap();
        for x in &r.estimates {
            assert!((x - 5.0_f64.sqrt()).abs() < 1e-9);
        }
        assert!((r.objective - 32.0).abs() < 1e-9);
        for actual in &r.local_covariance {
            assert!((actual - 0.025).abs() < 1e-10);
        }
        assert!(r.relative_stationarity < 1e-9 && r.relative_step < 1e-9);
        // Actual Lagrangian stationarity at the accepted point, independent of
        // the implementation's scaled convergence statistic.
        let g0 = 2.0 * r.estimates[0] * (r.estimates[0] * r.estimates[0] - 1.0);
        let g1 = 2.0 * r.estimates[1] * (r.estimates[1] * r.estimates[1] - 9.0);
        assert!((g0 + r.multipliers[0]).abs() < 1e-7);
        assert!((g1 - r.multipliers[0]).abs() < 1e-7);
        assert!(
            r.estimates
                .iter()
                .chain(&r.local_covariance)
                .chain(&r.standardized_measurement_residuals)
                .chain(&r.residuals)
                .chain(&r.multipliers)
                .all(|v| v.is_finite())
        );
        assert!(r.iterations > 1);
    }

    #[test]
    fn full_correlation_changes_joint_objective_and_row_scaling_preserves_fit() {
        let correlation = [1.0, 0.5, 0.5, 1.0];
        let run = |scale: f64| {
            reconcile_nonlinear(
                NonlinearProblem {
                    initial: &[1.0, 3.0],
                    correlation: &correlation,
                    observation_count: 2,
                    constraints: &[scale, -scale],
                    targets: &[0.0],
                    tolerances: &[1e-10 * scale],
                    max_iterations: 64,
                },
                measurement,
                |x| x.iter().all(|v| *v > 0.0),
            )
            .unwrap()
        };
        let a = run(1.0);
        let b = run(1e8);
        assert!((a.objective - 64.0).abs() < 1e-9);
        // H^-1 = R/20 at sqrt(5); on x=y the common variance is
        // (1 + rho)/40 = 3/80, derived directly from the joint likelihood.
        for covariance in a.local_covariance.iter().chain(&b.local_covariance) {
            assert!((covariance - 0.0375).abs() < 1e-10);
        }
        assert!((a.multipliers[0] - 1e8 * b.multipliers[0]).abs() < 1e-7);
        for (x, y) in a.estimates.iter().zip(&b.estimates) {
            assert!((x - y).abs() < 1e-9);
        }
    }

    #[test]
    fn infeasible_domain_singular_covariance_and_work_exhaustion_refuse() {
        let run = |budget, target| {
            reconcile_nonlinear(
                NonlinearProblem {
                    initial: &[1.0, 3.0],
                    correlation: &[1.0, 0.0, 0.0, 1.0],
                    observation_count: 2,
                    constraints: &[1.0, 1.0],
                    targets: &[target],
                    tolerances: &[1e-10],
                    max_iterations: budget,
                },
                measurement,
                |x| x.iter().all(|v| *v > 0.0),
            )
        };
        assert!(run(64, -1.0).is_err());
        assert!(run(1, 2.0).is_err());
        assert!(
            reconcile_nonlinear(
                NonlinearProblem {
                    initial: &[1.0, 3.0],
                    correlation: &[1.0, 1.0, 1.0, 1.0],
                    observation_count: 2,
                    constraints: &[1.0, -1.0],
                    targets: &[0.0],
                    tolerances: &[1e-10],
                    max_iterations: 64,
                },
                measurement,
                |_| true,
            )
            .is_err()
        );
    }

    #[test]
    fn active_inequality_boundary_requires_refusal_instead_of_clamping() {
        // The unconstrained equality optimum is (-1,2); the physical optimum
        // under x,y>=0, x+y=1 is (0,1). Its active inequality multiplier is
        // essential, so this equality-only kernel must not certify it.
        let result = reconcile_nonlinear(
            NonlinearProblem {
                initial: &[0.5, 0.5],
                correlation: &[1.0, 0.0, 0.0, 1.0],
                observation_count: 2,
                constraints: &[1.0, 1.0],
                targets: &[1.0],
                tolerances: &[1e-10],
                max_iterations: 64,
            },
            |x, r, j| {
                r.copy_from_slice(&[x[0] + 1.0, x[1] - 2.0]);
                j.copy_from_slice(&[1.0, 0.0, 0.0, 1.0]);
                Ok(())
            },
            |x| x.iter().all(|v| *v >= 0.0),
        );
        assert!(result.is_err());
    }

    #[test]
    fn incomplete_or_nonfinite_measurement_callbacks_refuse() {
        let result = reconcile_nonlinear(
            NonlinearProblem {
                initial: &[1.0, 3.0],
                correlation: &[1.0, 0.0, 0.0, 1.0],
                observation_count: 2,
                constraints: &[1.0, -1.0],
                targets: &[0.0],
                tolerances: &[1e-10],
                max_iterations: 64,
            },
            |_, r, _| {
                r.copy_from_slice(&[0.0, f64::INFINITY]);
                Ok(())
            },
            |_| true,
        );
        assert!(result.is_err());
    }

    #[test]
    fn information_scaled_convergence_survives_twelve_orders_of_coordinate_scale() {
        let scales = [1e6, 1e-6];
        let r = reconcile_nonlinear(
            NonlinearProblem {
                initial: &[scales[0], 3.0 * scales[1]],
                correlation: &[1.0, 0.0, 0.0, 1.0],
                observation_count: 2,
                constraints: &[1.0 / scales[0], -1.0 / scales[1]],
                targets: &[0.0],
                tolerances: &[1e-10],
                max_iterations: 64,
            },
            |x, r, j| {
                let physical = [x[0] / scales[0], x[1] / scales[1]];
                measurement(&physical, r, j)?;
                j[0] /= scales[0];
                j[3] /= scales[1];
                Ok(())
            },
            |x| x.iter().all(|v| *v > 0.0),
        )
        .unwrap();
        for (x, s) in r.estimates.iter().zip(scales) {
            assert!((x / s - 5.0_f64.sqrt()).abs() < 1e-9);
        }
        assert!((r.objective - 32.0).abs() < 1e-9);
    }

    #[test]
    fn coupled_hessian_with_analytically_zero_cross_covariance_passes_symmetry_audit() {
        // Two-product concentrator structure with unweighed tails M_T = M_F - M_C:
        // H = J^T J couples M_C to M_F (via M_T) and M_F to m_F (via g_F = m_F / M_F),
        // while analytically H^-1[M_C, m_F] = 0. ULP cancellation in LDLT solves must
        // be audited against sqrt(H^-1[i,i] * H^-1[j,j]), not the ~1e-16 roundoff term.
        let r = reconcile_nonlinear(
            NonlinearProblem {
                initial: &[100_000.0, 3_000.0, 850.0, 765.0, 85.0],
                correlation: &[
                    1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
                    0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
                ],
                observation_count: 5,
                constraints: &[0.0, 0.0, 1.0, -1.0, -1.0],
                targets: &[0.0],
                tolerances: &[1e-10],
                max_iterations: 64,
            },
            |x, r, j| {
                j.fill(0.0);
                let (mf, mc, emf, emc, emt) = (x[0], x[1], x[2], x[3], x[4]);
                let mt = mf - mc;
                let (smf, smc, sgf, sgc, sgt) = (1500.0, 15.0, 0.00017, 0.0013, 0.00002);
                r[0] = (mf - 100_000.0) / smf;
                j[0] = 1.0 / smf;
                r[1] = (mc - 3_000.0) / smc;
                j[5 + 1] = 1.0 / smc;
                r[2] = (emf / mf - 0.0085) / sgf;
                j[10] = -(emf / (mf * mf)) / sgf;
                j[10 + 2] = (1.0 / mf) / sgf;
                r[3] = (emc / mc - 0.255) / sgc;
                j[15 + 1] = -(emc / (mc * mc)) / sgc;
                j[15 + 3] = (1.0 / mc) / sgc;
                r[4] = (emt / mt - (85.0 / 97_000.0)) / sgt;
                j[20] = -(emt / (mt * mt)) / sgt;
                j[20 + 1] = (emt / (mt * mt)) / sgt;
                j[20 + 4] = (1.0 / mt) / sgt;
                Ok(())
            },
            |x| {
                let mt = x[0] - x[1];
                x[0] > 0.0 && x[1] > 0.0 && mt > 0.0 && x[2] > 0.0 && x[3] > 0.0 && x[4] > 0.0
            },
        )
        .expect("concentrator nonlinear balance converges");
        assert!(r.objective < 1e-18);
        assert!((r.estimates[0] - 100_000.0).abs() < 1e-6);
        assert!((r.estimates[2] - 850.0).abs() < 1e-9);
    }

    #[test]
    fn noisy_multi_element_bilinear_sqp_converges_past_objective_roundoff_floor() {
        // Two-node rougher-cleaner Cu (%) + Au (g/t) circuit with nonzero measurement
        // residuals (objective ~ O(5)). Near KKT convergence (rel_step ~ 1e-8), true
        // quadratic merit decrease -0.5 d^T H d (~1e-16) sits below f64 evaluation noise
        // in 0.5 ||r(x)||^2 (~1e-13); exact slope + KKT-contraction acceptance reaches
        // rel_stat <= 1e-9 and rel_step <= 1e-9 without weakening KKT_TOLERANCE.
        let ym = [1018.4, 39.82, 163.5];
        let sd_m = [15.0, 0.20, 3.2];
        let ycu = [0.00985, 0.0468, 0.00104, 0.2108, 0.00491];
        let sd_cu = [0.0002, 0.00092, 0.00003, 0.00105, 0.000125];
        let yau = [2.04e-6, 8.32e-6, 0.386e-6, 37.3e-6, 1.28e-6];
        let sd_au = [0.05e-6, 0.2125e-6, 0.01125e-6, 0.1875e-6, 0.03125e-6];
        // M_s = ME * [M_feed, M_final_conc, M_c_tail]
        let me = [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 1.0],
            [1.0, -1.0, -1.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let mut initial = vec![0.0; 13];
        initial[..3].copy_from_slice(&ym);
        let ms0: Vec<f64> = me
            .iter()
            .map(|row| row[0] * ym[0] + row[1] * ym[1] + row[2] * ym[2])
            .collect();
        for s in 0..5 {
            initial[3 + s] = ms0[s] * ycu[s];
            initial[8 + s] = ms0[s] * yau[s];
        }
        let mut constraints = vec![0.0; 4 * 13];
        let raw_rows = [
            (0usize, [3usize, 4, 5]),
            (1, [4, 6, 7]),
            (2, [8, 9, 10]),
            (3, [9, 11, 12]),
        ];
        for (r, cols) in raw_rows {
            let scale = initial[cols[0]].abs() + initial[cols[1]].abs() + initial[cols[2]].abs();
            constraints[r * 13 + cols[0]] = 1.0 / scale;
            constraints[r * 13 + cols[1]] = -1.0 / scale;
            constraints[r * 13 + cols[2]] = -1.0 / scale;
        }
        let mut correlation = vec![0.0; 13 * 13];
        for i in 0..13 {
            correlation[i * 13 + i] = 1.0;
        }
        let res = reconcile_nonlinear(
            NonlinearProblem {
                initial: &initial,
                correlation: &correlation,
                observation_count: 13,
                constraints: &constraints,
                targets: &[0.0; 4],
                tolerances: &[5e-11; 4],
                max_iterations: 64,
            },
            |x, r, j| {
                j.fill(0.0);
                for k in 0..3 {
                    r[k] = (x[k] - ym[k]) / sd_m[k];
                    j[k * 13 + k] = 1.0 / sd_m[k];
                }
                let ms: Vec<f64> = me
                    .iter()
                    .map(|row| row[0] * x[0] + row[1] * x[1] + row[2] * x[2])
                    .collect();
                for s in 0..5 {
                    let row = 3 + s;
                    r[row] = (x[row] / ms[s] - ycu[s]) / sd_cu[s];
                    let dg_dm = -(x[row] / (ms[s] * ms[s])) / sd_cu[s];
                    for k in 0..3 {
                        j[row * 13 + k] = dg_dm * me[s][k];
                    }
                    j[row * 13 + row] = (1.0 / ms[s]) / sd_cu[s];
                }
                for s in 0..5 {
                    let row = 8 + s;
                    r[row] = (x[row] / ms[s] - yau[s]) / sd_au[s];
                    let dg_dm = -(x[row] / (ms[s] * ms[s])) / sd_au[s];
                    for k in 0..3 {
                        j[row * 13 + k] = dg_dm * me[s][k];
                    }
                    j[row * 13 + row] = (1.0 / ms[s]) / sd_au[s];
                }
                Ok(())
            },
            |x| {
                for (s, row) in me.iter().enumerate() {
                    let m_s = row[0] * x[0] + row[1] * x[1] + row[2] * x[2];
                    if !(m_s > 0.0 && x[3 + s] > 0.0 && x[8 + s] > 0.0 && x[3 + s] + x[8 + s] < m_s)
                    {
                        return false;
                    }
                }
                true
            },
        )
        .expect("noisy multi-element rougher-cleaner SQP converges cleanly");
        assert!(res.relative_stationarity <= KKT_TOLERANCE);
        assert!(res.relative_step <= KKT_TOLERANCE);
        assert!(res.residuals.iter().all(|v| v.abs() <= 5e-11));
        assert!(res.objective > 0.5 && res.iterations <= 16);
    }
}
