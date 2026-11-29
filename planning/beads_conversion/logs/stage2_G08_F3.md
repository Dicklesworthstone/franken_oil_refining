# Stage 2 · G08 fork F3 (gym gates and BET-03) · report saved by the lead

| BD | br id | lines | children | structural |
|---|---|---|---|---|
| BD-168 | forl-g-gym02-wb1q | 233 | — | none |
| BD-341 | forl-coa-igfe | 157 | 2 | stays the gate step (acceptance, gate:G-TANK-05); blocks on both children; label crate:forl-tankage added |
| BD-341.1 | forl-coa-1-3ho0 | 121 | — | new: CoA state machine, lifting check, 403 subcases, OffSpecCase remedies (forl-tankage) |
| BD-341.2 | forl-coa-2-gsc0 | 119 | — | new: HA-COA-RELEASE gym principal, 309, lever disablement (forl-gym) |
| BD-169 | forl-g-gym03-u82k | 193 | — | none |
| BD-170 | forl-g-gym01-nvji | 143 | — | none |
| BD-171 | forl-g-gym06-l2lg | 138 | — | none |
| BD-172 | forl-g-gym07-n83u | 131 | — | none |
| BD-175 | forl-bet03-ussr | 142 | — | none |

## Plan inconsistencies
1. G-GYM-02 (§66.4) needs "every applicable foil passes G-GYM-03", yet BD-169 (G-GYM-03) depends on BD-168 (G-GYM-02).
   BD-168 reads BD-169's run and stays Pending until it exists; BD-169 re-checks G-GYM-02's verdict.
2. G-TANK-05's remedy list (§66.9: reblend, downgrade, hold and retest) lacks §20.6's fourth, reprocess (slop to the
   crude unit). All four are tested.
3. BD-341's labels lacked G-TANK-05's owner forl-tankage (§66.9 owners: forl-tankage, forl-warrant, forl-gym); added.
4. G-GYM-01 phasing: §34.8 "M1; latency arm M2", no phase for the two-host arm; §66.4 puts both "From M2". BD-170 runs
   the M1 worker-invariance arm and registers the others as M2 Pending.
5. G-GYM-07 enthalpy: §34.8 counts enthalpy balance failures, §27.2 says the energy residual (103) is not C0. Mass and
   element exact; enthalpy against each card's band plus the cycle budget; a 103 outside band makes the season invalid.
6. G-VV-RGX-03's false-promotion-rate clause belongs to G-GYM-05's campaign audit (BD-215), not upstream of BD-171;
   recorded Pending.
7. G-GYM-01's "100 seasons × 3 seat casts" never names the three casts; the StudyDecl must.

## Open questions
- BD-168: with no certified BL-ORACLE bound (labelled "budgeted clairvoyant"), is the ordering arm unmet (strict
  reading, battery does not publish)?
- BD-175: the price-driven planning class has no member list; two TOY contrasts are already < 20× (naive − BL-LP 9.34×,
  LP − Max-Light 11.9×). Point ratio or interval bound for the 20× test?
- BD-341.1: no transition to `Withdrawn` is defined.
- TARGETs: CoA approver error model and latency law; foil margins m_f and δ_f; FOIL-7's ε per battery; perturbation sizes.
- BD-151's description gives 903 for budget exhaustion; 903 is the fork-budget refusal (§24.9). Check in polishing.
