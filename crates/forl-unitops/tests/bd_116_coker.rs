//! BD-116 acceptance tests for delayed coker L1 Volk card, L0 G&H worked case (G-PS-06),
//! RCR-from-CCR transform, exact `i128` element closure, `DrumPhase` / `ClockDecl` timing,
//! cycle-averaged Planning/Capital envelope, and EPA Subpart Y Eq Y-18 decoking CH₄.

use forl_types::ClockPeriod;
use forl_unitops::coker::{
    COKE_BULK_DENSITY_TONNES_PER_FT3, CokerElementsUmol, CokerError, CokerStepInput,
    DelayedCokerL1Card, DrumCycleSchedule, DrumPhase, NS_PER_HOUR, gary_handwerk_yields,
    rcr_from_ccr, subpart_y_decoking_ch4_tonnes, volk_2002_yields,
};

fn nominal_input() -> CokerStepInput {
    CokerStepInput {
        feed_kg_s: 35.0,
        ccr_wt_pct: 20.0,
        fot_k: 769.15, // 496 °C
        drum_pressure_barg: 1.5,
        recycle_frac: 0.10,
        drum_pairs: 2,
        fill_hours: 16,
        step_seconds: 1.0,
        // ~35 kg/s vacuum residue step (~85 wt% C, ~10.5 wt% H, ~3.5 wt% S, ~0.8 wt% N)
        feed_c_umol: 2_476_800_000,
        feed_h_umol: 3_645_800_000,
        feed_s_umol: 38_200_000,
        feed_n_umol: 19_985_000,
    }
}

#[test]
fn gary_handwerk_worked_case_g_ps_06_and_rcr_transform() {
    // §17.5 worked example: CCR 20 wt% -> coke 32.0, gas 10.68, naphtha 18.15, gas oil 39.17 wt%.
    let y = gary_handwerk_yields(20.0).unwrap();
    assert!((y.coke - 32.0).abs() < 1e-12);
    assert!((y.gas - 10.68).abs() < 1e-12);
    assert!((y.naphtha - 18.15).abs() < 1e-12);
    assert!((y.gas_oil - 39.17).abs() < 1e-12);
    assert!((y.coke + y.gas + y.naphtha + y.gas_oil - 100.0).abs() < 1e-12);

    // RCR from CCR: exp(-0.236 + 0.883*ln(20) + 0.0657*ln(20)^2) ≈ 20.04 wt%.
    let rcr = rcr_from_ccr(20.0).unwrap();
    assert!((rcr - 20.04).abs() < 0.2, "unexpected RCR(20) = {rcr}");

    // Volk sensitivity: higher pressure & recycle increase coke; higher T lowers coke.
    let base = volk_2002_yields(20.0, 769.15, 1.5, 0.10).unwrap();
    let high_p = volk_2002_yields(20.0, 769.15, 2.8, 0.10).unwrap();
    let high_r = volk_2002_yields(20.0, 769.15, 1.5, 0.20).unwrap();
    let high_t = volk_2002_yields(20.0, 777.15, 1.5, 0.10).unwrap();
    assert!(high_p.coke > base.coke);
    assert!(high_r.coke > base.coke);
    assert!(high_t.coke < base.coke);
}

#[test]
fn l1_coker_closes_exact_elements_and_exposes_integer_clock_decls() {
    let card = DelayedCokerL1Card::default();
    let input = nominal_input();
    let out = card.solve(&input).expect("nominal coker step converges");

    // 1. Exact i128 C, H, S, N closure across coke lump + gas + naphtha + gas oil (INV-PS-05).
    let expected = CokerElementsUmol {
        c: input.feed_c_umol,
        h: input.feed_h_umol,
        s: input.feed_s_umol,
        n: input.feed_n_umol,
    };
    assert_eq!(out.total_elements(), expected);
    assert!(out.coke_lump.c > 0 && out.coke_lump.s > 0 && out.coke_lump.n > 0);
    assert!(out.gas.c > 0 && out.naphtha.c > 0 && out.gas_oil.c > 0);

    // 2. Drum cycle timing is an exact integer ClockDecl (never a float!).
    assert_eq!(out.schedule.fill_ns, 16 * NS_PER_HOUR);
    assert_eq!(out.schedule.total_cycle_ns(), 32 * NS_PER_HOUR);
    assert_eq!(
        out.schedule.fill_clock.period(),
        &ClockPeriod::fixed(16 * NS_PER_HOUR).unwrap()
    );
    assert_eq!(
        out.schedule.full_cycle_clock.period(),
        &ClockPeriod::fixed(32 * NS_PER_HOUR).unwrap()
    );

    // 3. All 9 DrumPhases cycle cleanly and sum exactly to total_cycle_ns.
    let mut phase = DrumPhase::Fill;
    let mut sum_ns = 0i64;
    for expected_phase in DrumPhase::SEQUENCE {
        assert_eq!(phase, expected_phase);
        sum_ns += out.schedule.phase_duration_ns(phase);
        phase = phase.next();
    }
    assert_eq!(phase, DrumPhase::Fill);
    assert_eq!(sum_ns, out.schedule.total_cycle_ns());

    // 4. Cycle-average envelope exposes switch clock, availability, surge bound, and furnace duty.
    assert_eq!(out.cycle_average.drum_switch_clock, out.schedule.fill_clock);
    assert!((out.cycle_average.switches_per_day_per_pair - 1.5).abs() < 1e-12);
    assert!(out.cycle_average.furnace_duty_kw > 30_000.0);

    // 5. EPA Subpart Y Eq Y-18 decoking CH4 uses pinned bulk density 0.0191 t/ft³.
    assert!((COKE_BULK_DENSITY_TONNES_PER_FT3 - 0.0191).abs() < 1e-12);
    let ch4_t = subpart_y_decoking_ch4_tonnes(90.0, 26.0, 0.35, 35.0, 900.0, 0.25).unwrap();
    assert!(
        ch4_t > 0.01 && ch4_t < 2.0,
        "unexpected CH4 tonnes/cycle: {ch4_t}"
    );
}

#[test]
fn l1_coker_refuses_110_iow_and_111_capacity() {
    let card = DelayedCokerL1Card::default();

    // Fill cycle below 12 h refuses 110.
    assert_eq!(
        DrumCycleSchedule::new(2, 8).unwrap_err().refusal_code(),
        Some(110)
    );

    // Furnace outlet T above envelope refuses 110.
    let mut hot = nominal_input();
    hot.fot_k = 800.0; // 527 °C > 510 °C
    let err = card.solve(&hot).unwrap_err();
    assert_eq!(err.refusal_code(), Some(110));
    assert_eq!(err.raised_by(), "forl-unitops");

    // Coke handling pit limit exceeded refuses 111.
    let mut small_pit = card.clone();
    small_pit.max_coke_handling_kg_s = 2.0;
    let err = small_pit.solve(&nominal_input()).unwrap_err();
    assert_eq!(err.refusal_code(), Some(111));
    assert!(matches!(err, CokerError::CapacityExceeded { .. }));

    // Regression: NaN feed or geometry inputs refuse cleanly; zero sulfur_to_coke puts 0 S in coke.
    let mut nan_feed = nominal_input();
    nan_feed.feed_kg_s = f64::NAN;
    assert!(matches!(
        card.solve(&nan_feed),
        Err(CokerError::InvalidCard { .. })
    ));
    assert!(subpart_y_decoking_ch4_tonnes(f64::NAN, 26.0, 0.5, 25.0, 750.0, 0.25).is_err());

    let mut zero_s_card = card.clone();
    zero_s_card.coke_composition.sulfur_to_coke_frac = 0.0;
    let out = zero_s_card.solve(&nominal_input()).unwrap();
    assert_eq!(out.coke_lump.s, 0);
    assert_eq!(out.total_elements().s, nominal_input().feed_s_umol);
}
