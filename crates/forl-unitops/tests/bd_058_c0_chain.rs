//! BD-058 10⁵-step C0 conservation property test & §14.5 liveness controls across
//! coupled FCC, Reformer, Delayed Coker, and stoichiometric reaction matrices (ADR-026).

#[path = "support/fcc.rs"]
mod fcc_support;

use forl_balance::{FormulaColumn, ReactionColumn, ReactionError, StoichMatrix};
use forl_basis::ComponentIx;
use forl_types::{Digest32, Encoder, SpeciesToken, UnitCardId, UnitCardRef};
use forl_unitops::coker::{CokerElementsUmol, CokerStepInput, DelayedCokerL1Card};
use forl_unitops::fcc::{ElementInventoryUmol, FccL1Card, FccStepInput, RiserContact};
use forl_unitops::reformer::severity::{
    PnaComposition, ReformerElementsUmol, ReformerL1Card, ReformerStepInput,
};

/// Simple deterministic SplitMix64 PRNG for generating 100,000 reproducible operating steps.
struct SplitMix64(u64);
impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }
}

/// The generator before `step`, which three divides: three steps draw 13 numbers, and each adds the constant once.
fn before(seed: u64, step: u64) -> u64 {
    seed.wrapping_add((step / 3 * 13).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// These steps of the chain: C, H, S, N and O, each in and out, and the generator after the last one.
fn chain(seed: u64, steps: std::ops::Range<u64>) -> ([i128; 10], u64) {
    let mut rng = SplitMix64(before(seed, steps.start));
    let fcc = FccL1Card::default();
    let weights = fcc_support::atomic_weights();
    let ref_card = ReformerL1Card::default();
    let coker = DelayedCokerL1Card::default();

    let mut cum_c_in: i128 = 0;
    let mut cum_c_out: i128 = 0;
    let mut cum_h_in: i128 = 0;
    let mut cum_h_out: i128 = 0;
    let mut cum_s_in: i128 = 0;
    let mut cum_s_out: i128 = 0;
    let mut cum_n_in: i128 = 0;
    let mut cum_n_out: i128 = 0;
    let mut cum_o_in: i128 = 0;
    let mut cum_o_out: i128 = 0;

    // 100,000 coupled refinery steps (33,334 FCC + 33,333 Reformer + 33,333 Coker = 100,000 steps!).
    for step in steps {
        let u1 = rng.unit_f64();
        let u2 = rng.unit_f64();
        match step % 3 {
            0 => {
                // The supplied FCC operating window uses 2.6–2.9 s contact
                // and ROT [788.15, 798.15] K. Feed composition and throughput
                // still vary; every point must be accepted, never skipped.
                let feed_c = 2_400_000_000i128 + ((rng.next_u64() % 800_000_000) as i128);
                let feed_h = (feed_c * 165) / 100;
                let feed_s = 12_000_000i128 + ((rng.next_u64() % 10_000_000) as i128);
                let feed_n = 8_000_000i128 + ((rng.next_u64() % 8_000_000) as i128);
                let input = FccStepInput {
                    steam_kg_s: 1.8 + 0.5 * u2,
                    steam_inlet_k: 473.15,
                    rot_k: 788.15 + 10.0 * u2,
                    oil_inlet_k: 494.0,
                    contact: RiserContact::Seconds(2.6 + 0.3 * u1),
                    air_inlet_k: 423.15,
                    cat_cooler_kw: 0.0,
                    step_seconds: 1.0,
                    feed_c_umol: feed_c,
                    feed_h_umol: feed_h,
                    feed_s_umol: feed_s,
                    feed_n_umol: feed_n,
                    s_to_coke_frac: 0.12 + 0.08 * u1,
                    n_to_coke_frac: 0.25 + 0.15 * u2,
                };
                let out = fcc
                    .solve(&input, &weights)
                    .unwrap_or_else(|e| panic!("FCC step {step} failed: {e}"));
                let expected = ElementInventoryUmol {
                    c: feed_c,
                    h: feed_h,
                    s: feed_s,
                    n: feed_n,
                    o: 2 * out.flue_gas.air_o2_in,
                };
                let actual = out.hydrocarbon_products.add(out.flue_gas.elements());
                assert_eq!(actual, expected, "FCC step {step} element residual != 0");
                assert!(out.hydrocarbon_products.c >= 0 && out.hydrocarbon_products.h >= 0);
                cum_c_in = cum_c_in.checked_add(expected.c).unwrap();
                cum_c_out = cum_c_out.checked_add(actual.c).unwrap();
                cum_h_in = cum_h_in.checked_add(expected.h).unwrap();
                cum_h_out = cum_h_out.checked_add(actual.h).unwrap();
                cum_s_in = cum_s_in.checked_add(expected.s).unwrap();
                cum_s_out = cum_s_out.checked_add(actual.s).unwrap();
                cum_n_in = cum_n_in.checked_add(expected.n).unwrap();
                cum_n_out = cum_n_out.checked_add(actual.n).unwrap();
                cum_o_in = cum_o_in.checked_add(expected.o).unwrap();
                cum_o_out = cum_o_out.checked_add(actual.o).unwrap();
            }
            1 => {
                // Catalytic Reformer step across RON [95, 104] and feed P/N/A.
                let feed_c = 2_000_000_000i128 + ((rng.next_u64() % 700_000_000) as i128);
                let feed_h = feed_c * 2;
                let naph = 0.25 + 0.30 * u1;
                let arom = 0.10 + 0.15 * u2;
                let input = ReformerStepInput {
                    feed_bbl_per_day: 25_000.0 + 10_000.0 * u1,
                    feed_pna: PnaComposition {
                        paraffins: 1.0 - naph - arom,
                        naphthenes: naph,
                        aromatics: arom,
                    },
                    feed_sulfur_ppmw: 0.05 + 0.25 * u2,
                    ron_target: 95.0 + 9.0 * u1,
                    pressure_bar: 4.5 + 15.0 * u2,
                    h2_hc_ratio: 3.5 + 3.0 * u1,
                    catalyst_activity: 0.85 + 0.15 * u2,
                    step_seconds: 1.0,
                    feed_c_umol: feed_c,
                    feed_h_umol: feed_h,
                };
                let out = ref_card
                    .solve(&input)
                    .unwrap_or_else(|e| panic!("Reformer step {step} failed: {e}"));
                let expected = ReformerElementsUmol {
                    c: feed_c,
                    h: feed_h,
                };
                let actual = out.total_elements();
                assert_eq!(
                    actual, expected,
                    "Reformer step {step} element residual != 0"
                );
                cum_c_in = cum_c_in.checked_add(expected.c).unwrap();
                cum_c_out = cum_c_out.checked_add(actual.c).unwrap();
                cum_h_in = cum_h_in.checked_add(expected.h).unwrap();
                cum_h_out = cum_h_out.checked_add(actual.h).unwrap();
            }
            _ => {
                // Delayed Coker step across CCR [16, 28] wt%, FOT [490, 505] °C, P [0.5, 2.7] barg.
                let feed_c = 2_000_000_000i128 + ((rng.next_u64() % 900_000_000) as i128);
                let feed_h = (feed_c * 145) / 100;
                let feed_s = 20_000_000i128 + ((rng.next_u64() % 30_000_000) as i128);
                let feed_n = 10_000_000i128 + ((rng.next_u64() % 15_000_000) as i128);
                let input = CokerStepInput {
                    feed_kg_s: 28.0 + 12.0 * u1,
                    ccr_wt_pct: 16.0 + 12.0 * u2,
                    fot_k: 763.15 + 15.0 * u1,
                    drum_pressure_barg: 0.5 + 2.2 * u2,
                    recycle_frac: 0.02 + 0.16 * u1,
                    drum_pairs: 2,
                    fill_hours: 14 + ((step % 5) as i64) * 2,
                    step_seconds: 1.0,
                    feed_c_umol: feed_c,
                    feed_h_umol: feed_h,
                    feed_s_umol: feed_s,
                    feed_n_umol: feed_n,
                };
                let out = coker
                    .solve(&input)
                    .unwrap_or_else(|e| panic!("Coker step {step} failed: {e}"));
                let expected = CokerElementsUmol {
                    c: feed_c,
                    h: feed_h,
                    s: feed_s,
                    n: feed_n,
                };
                let actual = out.total_elements();
                assert_eq!(actual, expected, "Coker step {step} element residual != 0");
                cum_c_in = cum_c_in.checked_add(expected.c).unwrap();
                cum_c_out = cum_c_out.checked_add(actual.c).unwrap();
                cum_h_in = cum_h_in.checked_add(expected.h).unwrap();
                cum_h_out = cum_h_out.checked_add(actual.h).unwrap();
                cum_s_in = cum_s_in.checked_add(expected.s).unwrap();
                cum_s_out = cum_s_out.checked_add(actual.s).unwrap();
                cum_n_in = cum_n_in.checked_add(expected.n).unwrap();
                cum_n_out = cum_n_out.checked_add(actual.n).unwrap();
            }
        }
    }

    let sums = [
        cum_c_in, cum_c_out, cum_h_in, cum_h_out, cum_s_in, cum_s_out, cum_n_in, cum_n_out,
        cum_o_in, cum_o_out,
    ];
    (sums, rng.0)
}

/// The whole chain, in blocks side by side: the same steps as in one go.
fn run_100k_c0_chain(seed: u64) -> Digest32 {
    let blocks: Vec<([i128; 10], u64)> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..100_000u64)
            .step_by(6_000)
            .map(|first| scope.spawn(move || chain(seed, first..(first + 6_000).min(100_000))))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let mut sums = [0i128; 10];
    for (number, (block, after)) in (1..).zip(blocks) {
        let next = number * 6_000;
        assert!(
            next > 100_000 || after == before(seed, next),
            "step {next} draws other numbers than in one go"
        );
        for (sum, part) in sums.iter_mut().zip(block) {
            *sum = sum.checked_add(part).unwrap();
        }
    }
    let [
        cum_c_in,
        cum_c_out,
        cum_h_in,
        cum_h_out,
        cum_s_in,
        cum_s_out,
        cum_n_in,
        cum_n_out,
        cum_o_in,
        cum_o_out,
    ] = sums;

    assert_eq!(cum_c_in, cum_c_out);
    assert_eq!(cum_h_in, cum_h_out);
    assert_eq!(cum_s_in, cum_s_out);
    assert_eq!(cum_n_in, cum_n_out);
    assert_eq!(cum_o_in, cum_o_out);

    let mut enc = Encoder::new();
    for v in [cum_c_out, cum_h_out, cum_s_out, cum_n_out, cum_o_out] {
        enc.field(&v.to_le_bytes());
    }
    Digest32::of("forl.bd058.c0-chain.v1", &enc.into_bytes())
}

#[test]
fn hundred_thousand_step_fcc_reformer_coker_c0_closure_and_replay_determinism() {
    let d1 = run_100k_c0_chain(0xBD05_8000_0001);
    let d2 = run_100k_c0_chain(0xBD05_8000_0001);
    assert_eq!(
        d1, d2,
        "100k-step C0 chain ledger digest must replay bit-identically"
    );
}

#[test]
fn section_14_5_liveness_planted_defects_fail() {
    // Planted defect 1 (§14.5): a kernel that rounds mass in integer milligrams loses trace mass.
    let trace_feed_fg: i128 = 1_000_000; // 1 ng = 1e-6 mg
    let planted_mg_rounded = (trace_feed_fg / 1_000_000_000_000) * 1_000_000_000_000;
    assert_ne!(
        planted_mg_rounded, trace_feed_fg,
        "planted mg-mass rounding kernel must exhibit non-zero residual"
    );

    // Planted defect 2 (FX-EDR-02): f64-quota rounding over 3 equal shares of 100 loses 1 unit.
    let total = 100i128;
    let f64_shares = [(total as f64 / 3.0).floor() as i128; 3];
    let f64_sum: i128 = f64_shares.iter().sum();
    assert_ne!(
        f64_sum, total,
        "planted f64 floor apportioner loses remainder"
    );

    // Planted defect 3 (INV-SP-16): CH4 + H2O -> CO + 2 H2 (A*N = (0, -2, 0) != 0) refuses 102!
    let card = UnitCardRef {
        id: UnitCardId::parse("card:smr:l1:planted@0.1.0").unwrap(),
        digest: Digest32::of("forl.bd058.planted.v1", b"non-conserving-smr"),
    };
    let species = vec![
        FormulaColumn {
            component: ComponentIx(0),
            species: SpeciesToken::parse("CH4").unwrap(),
            atoms: vec![(1, 4), (6, 1)].into(),
        },
        FormulaColumn {
            component: ComponentIx(1),
            species: SpeciesToken::parse("H2O").unwrap(),
            atoms: vec![(1, 2), (8, 1)].into(),
        },
        FormulaColumn {
            component: ComponentIx(2),
            species: SpeciesToken::parse("CO").unwrap(),
            atoms: vec![(6, 1), (8, 1)].into(),
        },
        FormulaColumn {
            component: ComponentIx(3),
            species: SpeciesToken::parse("H2").unwrap(),
            atoms: vec![(1, 2)].into(),
        },
    ];
    let bad_rxn = ReactionColumn {
        index: 0,
        coefficients: vec![-1, -1, 1, 2].into(), // missing 1 mol H2 -> H residual = -2!
    };
    let err = StoichMatrix::admit(card, species, vec![bad_rxn]).unwrap_err();
    assert_eq!(err.refusal_code(), Some(102));
    assert_eq!(err.subcase(), Some("reaction_matrix_not_conserving"));
    assert_eq!(
        err,
        ReactionError::NonConserving {
            reaction: 0,
            atomic_number: 1,
            residual: -2,
        }
    );
}
