# Round 5 integrator disposition — R5-A (files 01–11)

Integrator: R5-A (Claude). Scope: `planning/plan_parts/01_part0_partI.md` … `11_partVIII.md`. Inputs: all 12 of
`R5_cod_1.md`; the 01–11 portions of `R5_agy_1.md`, `R5_cc_J2.md` and `R5_cc_S2.md`; lead rulings 17–22 of
`INTEGRATOR_BRIEF_R5.md` (R4 rulings 1–15a stand). I also verified, and where they were compatible applied, the
cross-part follow-ups that R5-B's disposition addresses to files 01–11 (see "R5-B follow-ups into 01–11").

No file or directory was deleted. `PLAN_SPINE.md`, `check_gates.py`, `check_beads.py`, files 12–15 and `gen_partXI/`
were not edited (spine and 12–15 were only grepped). No refusal code, gate id, bead, crate, phase or feature tier was
minted. Every heading and every FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U] label is kept.

**Totals: 36 proposals touched. Accepted 27, adapted 9, rejected 0.** One R5-B follow-up portion (a §3 row for
BET-MKT-02) is declined, with the reason given. There are 8 cross-part follow-ups and 7 lead questions.

## The three contradictions

| # | Contradiction | Home | Resolution | Mirrors aligned |
|---|---|---|---|---|
| 1 | UTC instants stored in `SimTimeNs`, so INV-RET-10's `compile_fail` test could not exist (R5-cc_J2-01; ADR-024) | §9.1 (02) and §57.4 (12, R5-B) | Wall-clock UTC is the separate `UtcInstant`. `QuadTemporalStamp<T: AxisInstant>` is generic over a sealed `AxisInstant` (`SimTimeNs` ↔ `TimeAxis::Sim(WorldId)`, `UtcInstant` ↔ `TimeAxis::Utc`), and the tag is checked at construction and decode. A new erased `AxisStamp { Sim(..), Utc(..) }` is the stored form for records that exist on either axis (`Claim.time`; `FxRate`, `LogRecord` by follow-up). Mixing Sim with Utc fails to compile (INV-RET-10, INV-TIME-04). An as-of filter on an `AxisStamp` of the other axis, or across two worlds' Sim axes, refuses at run time. Nothing converts one into the other. `ForecastRegistration<T>` and `CalibRecord<T>` are generic. Public data (§49.4–§52.5) is typed `UtcInstant` throughout. `as_known_at` takes a `UtcInstant`: a gym or hindcast caller passes its declared UTC cutoff (713 if none) and world time is never converted. `ChannelValue`, `TimeTriad` and `Movement` are Sim-only, because `ActorPort::observe` takes `SimTimeNs` (§34.7). OPEN-RET-06's wall-clock half is closed. | §0.8 ADR-024; §9.1, §9.6, §10.x, §12.9 row, §12 note 4; §20.x `Movement`; §24.4 `ChannelValue`; §25.x `TimeTriad`; §49.4, §49.6, §49.7, §51.3, §52.4, §52.5. Follow-ups F1–F5 for 12 and the generator |
| 2 | §46.2 gives DC-SIS "no agent path in either universe", while §35.3 and §46.1 let a gym agent run "every class" (R5-cc_J2-02; ADR-020) | §46.2 (09) | §46.2's reading stands, in both universes. DC-SIS has no agent verb in the gym or in the real lane. The gym *simulates* trips, interlocks and relief as environment-owned outcomes that enter the verdict and the score, never as agent moves (E080; C095). A bypass risk review is a DC-MOC draft at A1. DC-REG is a gym-only class (setpoint moves inside limits) with no real-lane path. "Every class" becomes "every class that has an agent verb". INV-WAR-12 now also requires DC-SIS's gym verb set to be empty. Basis: §46.2, §35.2's UnitEngineer row, 05 §22 SIS row, E080, C095 and the spine §3 sentence on real-company classes. | §35.3; §46.1 Gym row; §44.6 DC-SIS row and the INV-WAR-12 sentence; §16.8 row; Part I §6 path step 7. Follow-ups F6–F8; lead question 1 (spine §3 line 89 says "DC-SIS and DC-REG have no agent path at all") |
| 3 | §8.3 admits public products on "Tier-A rights only"; §49.3 rule 5 / INV-DATA-08 admits Tier B-attribution with notices and Tier B-share-alike under the same licence (R5-cc_J2-03) | §49.3 rule 5 (10) | Rule 5 is the publication rule: Tier A; Tier B-attribution with its notices; Tier B-share-alike only under the same licence; never `tu`, Tier C or REF. Tier A only applies to EIA-derived market factors and Contango/M1 market acceptance (FE-09 as scoped, §49.3 rule 6). | §8.3 "Publish a public product" row; Part IV rights row, the "Public market promotion" bullet and the 508/509 bullet, now scoped to market artifacts. Lead question 2: spine FE-09 still reads "public promotion uses Tier-A rights only" |

## Proposals

| Id | Severity | Class | Verdict | Reason | Sections (file) |
|---|---|---|---|---|---|
| R5-cod_1-01 | High | STRUCTURAL | Accepted | Availability is a property of the release that contains the exact bytes, so a later revision under an earlier label is lookahead. I added the "Availability basis" paragraph, the TOY leak (2025-01-31 + 60 d = 2025-04-01; cutoff 2025-05-11; revision 2025-06-30) and the G-M0-INTEGRITY witness. The 510 refusal is an existing code. EIA PSM/PSA facts were web-verified (below) | §49.4, §49.6, §49.8 (10) |
| R5-cod_1-02 | High | STRUCTURAL | Accepted | Without opening cash, (37.1) scores a $100 opening decision cost then a $100 receipt one month later as +$99.33555, not −$0.664449. Added `C_init` (cash at t₀ after the common pre-action snapshot, D(t₀) = 1) to (37.1), "the pre-action V(s₀)" to (37.2), the cadence bullet and the drawn-horizon bullet (book C_init in r₀) | §37.2, §37.6 (08) |
| R5-cod_1-03 | High | STRUCTURAL | Accepted (ruling 17) | One rule: the one-sided exact 95% CP upper bound ≤ 2α over 400 campaigns (≤ 29/400 at α = .05). α stays the campaign's error-control target. OC 0.981 at α and 0.036 at 2α, against 55.91% for an observed-fraction reading; the 24/400 example; α = .01 needs its own sized sample (43.25% at target). Controls and the power arm are kept | §38.6, §38.8 row (08) |
| R5-cod_1-04 | High | STRUCTURAL | Accepted (ruling 18) | C_t ≥ 0. A dynamic card declares and qualifies a boundary law at zero for innovations and jumps (absorption or reflection) before feeding (30.7), (29.1), the CVC or a score, and G-MKT-05's RIN-timing search reruns at that boundary. One negative column makes the lower-bound LP unbounded (recomputed with HiGHS). `forl-rulebook` refuses with the existing 106 `outside_validity_box`, subcase `credit_price_outside_domain` (R5-B's §60.9 name), fix `SupplyInput`. M1's flat discounted default is unchanged | (28.6), (30.7), §30.4 (07) |
| R5-cod_1-05 | Medium | STRUCTURAL | Accepted | Extra parser cells must enter the denominator. Step 4: cells aligned by release, record and column key; matched over expected-after-exclusions plus extras; all counts reported. Negative control: 100/120 = 83.33%, in the existing 80–<90% band | §49.8 step 4 (10) |
| R5-cod_1-06 | Medium | STRUCTURAL | Accepted | δ is $/bbl and a hazard increment is not, so the old test depended on units. Δ_max now comes from a supported bound on the absolute change in expected discounted failure cost per frozen `StudyDecl` barrel, in both directions, as the largest contiguous symmetric band. TOY: Weibull β = 4, η = 5.5 yr, age 4.0 → 4.1 gives 2.8625% and $2.8625M at a $100M consequence; the verdict is unit-invariant | §21.11, §21.12 row, G-TA-01 row (05); §38.5 row (08); §44.6 row (09); Part I lever row (01) |
| R5-cod_1-07 | Medium | STRUCTURAL | Accepted | The ≤ 21-miss cap is sized for exactly 300 salts (0.9514 / 0.6459 / 0.0501 at 300 / 400 / 600, c = .95). So: one preregistered terminal 300-live-salt panel; incomplete = Pending; later salts diagnostic | §45.4 rule, §45 tables, G-WAR-04 row (09); §39.5 (08); §23.9 (05) |
| R5-cod_1-08 | Medium | STRUCTURAL | Accepted | For positive feed, a logistic split never reaches 0 or F (6.36×10⁻⁹ residual at c = ±20). Endpoints are routed exactly, D_k outside [0, F] refuses 110, interior solves use the card's registered mass-rate residual, and interior apportionment follows §14.11's bounded hierarchical split | §16.5, §16.9 G-PS-02 (04) |
| R5-cod_1-09 | Medium | STRUCTURAL | Accepted | §15.8 is the single home of exact values: $95.41357 − $6.51357 = $88.90; spot P\* $89.01 / $94.01; headrooms $7.11 / $8.31; lead $1.195765 = 4.783 δ. §8.6 shows rounded values and points to §15.8 | §15.8 (03); §8.6 (02) |
| R5-cod_1-10 | Low | MARGINAL | Accepted | Worked example with archived WPSR dates (2017-08-30 release, week ending 08-25, PADD 3 96.0%; 2017-09-07 Thursday release after Labor Day, week ending 09-01, 63.4%). Web-verified | §49.6 (10) |
| R5-cod_1-11 | Low | MARGINAL | Accepted | Arithmetic: 13.5^1.25 = 25.8772, blend 9.73 psi; 1,094.94 °R = 635.27 °F | §14.10, §15.4 (03) |
| R5-cod_1-12 | Low | MARGINAL | Accepted | The cap rationale's scale is the dollar spread e^{ξ}·[…]. TOY ratios 148.4 / 22,026 and spreads 0.006693 / 4.54×10⁻⁵ | §28 "Why the cap" (07) |
| R5-agy_1-01 | High | STRUCTURAL | Accepted | Company-scoped seats (`SeatScope::Company`, §33.2) cannot be expressed by `site: SiteUid`. `DecisionCard`, `HumanAuthorityToken` and `EffectIntent` carry `scope: SeatScope`, and §41.4 uses `prepare:{class}@{scope}`. Nothing reads the old field (grep) | §41.4, §43.3, §44.3 (09) |
| R5-agy_1-02 | High | STRUCTURAL | Adapted | Accepted `loss: Option<LossMatrix>` (Some iff Ran), 405 in the card-stage refusals, and `RunSimulation`, aligned with R5-B's §60.9 401–408 row. **Adaptation:** the pure `forl-warrant` guard reads a plain projection of the card, so `forl-warrant` gains no edge to `forl-gym-contract` (§60.3) | §43.2 row, §43.3, §43.4 guard row (09) |
| R5-agy_1-03 | Medium | STRUCTURAL | Accepted | `KnowledgeState` is non-generic (K0 `forl-claim`, ruling R4-9). FrankenSim's `PropertyKey` is replaced by FORL's `PropKey` (INV-OWN-08) in all six schemas; the one remaining `PropertyKey` (11:65) is the FS type itself | §49.4/§49.6, §51.3 (10); §22.5 (05); §29.7 (07) |
| R5-agy_1-05 | Medium | MARGINAL | Accepted | PO-RET-04's Statement uses proven commit time (INV-RET-06), and §52.4 tests registration strictly before valid start, frozen at admission | §12 PO-RET-04 (02); §52.4 (10) |
| R5-agy_1-06 | Low | MARGINAL | Accepted | ±$40–80M is per $10–20/bbl shock (4 MMbbl × $10–20), a sensitivity, not per year | §31.5 (07); §37.8 (08) |
| R5-agy_1-07 | Low | MARGINAL | Accepted (ruling 19) | "R4 §8" → "RR4 §8" (ADR-014), "R4 §6.5" → "RR4 §6.5" (§35.5), and all five "lead rationale recorded in R4" → "… in review round 4" (one wrapped across a line) | §0.8 (01); §35.5 (08) |
| R5-cc_J2-01 | Medium | STRUCTURAL | Adapted | Accepted the generic stamp and `UtcInstant`. **Adaptation:** added `AxisStamp`, because `Claim`, `FxRate` and `LogRecord` exist on both axes and cannot carry one fixed `T`. The [U] about gym callers of `as_known_at` is resolved: they pass the declared hindcast UTC cutoff, or get 713 | contradiction 1 above |
| R5-cc_J2-02 | Medium | STRUCTURAL | Adapted | Agreed it is a contradiction. Resolved toward §46.2: the gym simulates SIS dynamics as scored environment outcomes, and no gym verb is granted. INV-WAR-12 gains the empty gym verb set | contradiction 2 above |
| R5-cc_J2-03 | Medium | STRUCTURAL | Accepted | §8.3 now cites §49.3 rule 5. I also scoped Part IV's three "Tier-A only" sites to market artifacts (rule 6) | §8.3 (02); §28 header and bullets (07) |
| R5-cc_J2-04 | Low | STRUCTURAL | Accepted | `production_kbbl: i64` → `feed: Amount<MicroBbl<VolumeBasis>>` (§57.4: every volume carries its basis; no truncation). Which basis a permit states is [U]. Merged with agy-03's `PropKey` | §22.5 (05) |
| R5-cc_J2-05 | Low | MARGINAL | Accepted | The Water bullet now gives its reason (40 CFR 419, §22.2 FACT, RR6 §10.3): headroom moves with crude rate (DERIVED) | §22.5 (05) |
| R5-cc_J2-08 | Low | MARGINAL | Accepted (ruling 20) | ADR-018's grounding comes from B5 §7 (it takes "phases, never months" from chemistry:ADR-014, whose own reason stays [U]), B5 §9.1 (HYPOTHESIS: five calendar-bound governors) and App. L.1 E030 (FACT: mining's M0 unaccepted after 1,471 commits). All three were verified in the source files | §0.8 ADR-018 (01) |
| R5-cc_J2-09 | Low | MARGINAL | Accepted | 24 quarters cannot exist within ADR-018's calendar: about 8 by M4 and 12 by M6 (§70.14); 72 months are needed. Spine wording goes to the lead | §0.8 ADR-028 (01) |
| R5-cc_J2-10 | Low | MARGINAL | Accepted | FE-22's reason (FE_agy1 H-5, verified): `what_binds` was unreachable in flagged-off `ask`, moving it to `explain` alone breaks the ≤ 7 cap, and `warrant_show` was counted twice | §41.5 (09) |
| R5-cc_J2-11 | Low | MARGINAL | Accepted | γ = (1 + r_eff)^(−Δt) for a Δt-year period; 1/(1 + r) only for one year. $100 one month out at 8%: $92.59 against $99.34 / $99.36 (6.8% error). Spine FE-32 goes to the lead | §37.6 (08) |
| R5-cc_J2-12 | Low | MARGINAL | Accepted | Single importer: `fs-blake3` in `forl-types` only (FD-18, §59.2), supplied to `forl-matdb` through its existing `types` edge (§60.3 row verified); `Digest32` vs `ContentHash` [U] | §53.5 (11) |
| R5-cc_J2-13 | Low | MARGINAL | Accepted | §21.8 now states that the proportional form is OPEN-CLK-03's default ([U] on the form, §25.6), with the unmodulated-hazard `Estimated` fallback | §21.8 (05) |
| R5-cc_J2-14 | Low | MARGINAL | Accepted | `OPEN-SP-5` → `OPEN-SP-05` at all four sites (§20.1, §20.5, §20.12 and the 04 drafter-note id list) | 04, 05 |
| R5-cc_S2-02 | High | STRUCTURAL | Accepted (ruling 17) | Same fix as cod-03; §38.6 is the home R5-B's §66.5/BD-215 now mirror | §38.6, §38.8 (08) |
| R5-cc_S2-03 | High | STRUCTURAL | Adapted | 01–11 portion only. §52.6's M0 tags are phase targets; the delivery of three products is [U: executing WP and receipts] (R5-B follow-up text). The NRC/FED-26 bead is R5-B's | §52.6 (10) |
| R5-cc_S2-04 | High | STRUCTURAL | Adapted | BET-01 rule: preregister the case family by digest before any oracle run (BD-155); BD-328 reads only that digest; the count and both rates are [U]; with no design, the readout is `Untested`. TOY corrected to 0.075 / 0.794 and 0.011 / 0.994 (my earlier 0.076 / 0.012 was wrong). §13.8 points to it | §3 BET-01 (01); §13.8 (03) |
| R5-cc_S2-06 | Medium | STRUCTURAL | Adapted | 01–11 portion: §23.11's KILL-WF-01 names its decider BD-267 (matching R5-B's kill key) and freezes the seed-noise band before rankings are viewed [U: width] | §23.11 (05) |
| R5-cc_S2-07 | Medium | STRUCTURAL | Adapted | R5-B's follow-up applied: the M2′ lubes/asphalt cards are prerequisite evidence for BD-236 with producer placement [U]; G-M2PUB-SPEC stays Pending while case #8 or the solvent/anode-coke oracles are unidentified; the IW-30 type and owner come before the franchise-state arm | §17.13 (04); §20.7 (05) |
| R5-cc_S2-09 | Medium | STRUCTURAL | Adapted | BET-MKT-02 stays pass-local at §28.9, recorded at M3 by BD-251 (G-MKT-04's producer) and indexed in §67.4. Its consequence is now the §67.4 DESIGN (withhold the MX2 debottleneck valuation claim on the tested scope), and any further consequence is [U]. R5-B's proposed §3 row is declined: §3 holds meta/spine bets BET-01..20, and §67.4 itself says BET-MKT-02 "is defined in §28.9" | §28.9 (07) |

Not touched (no 01–11 portion): R5-agy_1-04 (§71.2 WP owners), R5-cc_J2-06 (§59.2/§61.1) and -07 (BD-061/BD-090),
and R5-cc_S2-01, -05, -08 and -10 through -16. R5-B integrated these.

## R5-B follow-ups into 01–11

| R5-B follow-up | Action |
|---|---|
| cc_S2-03 §52.6 delivery [U] | Applied (adapted wording; it also names the owned NRC/monitor path) |
| cc_S2-04 §3 BET-01 | Verified against my rule; added the "Untested until declared" clause |
| cc_S2-07 §17.12–§17.13, §20.7 | Applied |
| cc_S2-09 §3 BET-MKT-02 row | **Declined** (reason above); §28.9 aligned with §67.4 instead |
| cod-04 §30.4 / §28.5 wording | Verified: refusal, withholding of dependent results and the G-REG-05 control match. Added "G-MKT-05 reruns at the admitted boundary" |
| cod-09 §8.6 | Applied the exact lead ($1.195765 before rounding) beside the rounded summary |
| agy-07 / ruling 19 | Already applied; verified that 01–11 have no bare "R4 §" research citation |
| cc_J2-01 §10.2 and §12 note 4 | §10.2 already generic; note 4 kept as history, with the closure annotation extended in R5-B's words |

## Recomputations

Script: `<session-scratchpad>/r5a_recompute.py`
(python3 with scipy; HiGHS through `scipy.optimize.linprog`). Output, verbatim:

```text
cod-01 leak TOY: 2025-01-31 + 60 d = 2025-04-01
cod-02 opening cash: 100*e^(-0.08/12) = 99.33555 ; score with C_init = -0.664449
cod-03 alpha=0.05: max k=29, bound(k)=0.097539, bound(k+1)=0.100355, P(pass|a)=0.98097, P(pass|2a)=0.03566
cod-03 alpha=0.01: max k=3, bound(k)=0.019269, bound(k+1)=0.022737, P(pass|a)=0.43249, P(pass|2a)=0.04095
cod-03 observed-fraction reading at true .05: P(X<=20 of 400) = 0.55911
cod-03 24/400: observed 0.06 ; CP upper bound 0.083346
cod-04 nested-requirement LP with a -$0.01 column: status 3 - The problem is unbounded. (HiGHS Status 10: model_status is Unbounded; primal_status is Feasible)
cod-04 same LP at +$0.01: status 0 ; objective 0.505
cod-05 100/120 = 83.33 %
cod-06 Weibull beta=4 eta=5.5 age 4.0->4.1: 2.8625 %; x $100M = $ 2.8625 M
cod-06 integrated hazard, years vs days: 0.029042934225804062 0.029042934225804062
cod-07 n = 300 k <= 21, c = .95: P(pass) = 0.9514
cod-07 n = 400 k <= 21, c = .95: P(pass) = 0.6459
cod-07 n = 600 k <= 21, c = .95: P(pass) = 0.0501
cod-07 300/21 at c = .95/.93/.90: [0.951, 0.558, 0.046] ; 200/12: [0.796, 0.351, 0.032] ; .95^29 = 0.226
cod-08 two unit bins, offsets +-1, c = -20: draw = 6.361e-09 (residual to 0); symmetric at +20
cod-09 spot P*: 89.01357 94.009335 ; headrooms 7.11357 8.309335 ; lead 1.195765 = 4.783 delta ; 6.51357/delta = 26.05
cod-09 audit line: 95.41357 - 6.51357 = 88.9
cod-10 2017-08-25 Friday
cod-10 2017-08-30 Wednesday
cod-10 2017-09-01 Friday
cod-10 2017-09-04 Monday
cod-10 2017-09-07 Thursday
cod-11 8^1.25 = 13.4543 ; 13.5^1.25 = 25.8772 ; (0.7*13.454 + 0.3*25.877)^0.8 = 9.73 ; 1094.94 R = 635.27 F
cod-12 e^5 = 148.4 ; e^10 = 22026 ; 1/(1+e^5) = 0.006693 ; 1/(1+e^10) = 4.54e-05
cc_J2-11 $100 one month out at 8%: 1/(1+r) -> 92.59 ; continuous 99.34 ; effective 99.36 ; misprice 6.8 %
cc_J2-09 quarters resolved by M4 (24 mo) / M5 (30) / M6 (36): 8 10 12 ; months for 24 quarters: 72
cc_S2-04 BET-01 TOY (falsify if > 10% of n flip): [(20, [0.075, 0.794]), (100, [0.011, 0.994])]
agy-06 4 MMbbl x $10-20/bbl = $ 40 - 80 M per shock
O-12 PI (unchanged, checked): -0.791
```

**EIA web verification (cod-01, cod-10), 2026-11-28.**
- The PSM page (https://www.eia.gov/petroleum/supply/monthly/) states that monthly data are preliminary and are
  replaced by the final Petroleum Supply Annual, Vol. 2.
- The archived WPSR of 2017-08-30
  (https://www.eia.gov/petroleum/supply/weekly/archive/2017/2017_08_30/wpsr_2017_08_30.php) covers the week ending
  2017-08-25, with PADD 3 utilization at 96.0%.
- The archived WPSR of 2017-09-07, a Thursday after Labor Day (2017-09-04), covers the week ending 2017-09-01, with
  PADD 3 utilization at 63.4%
  (https://www.eia.gov/petroleum/supply/weekly/archive/2017/2017_09_07/wpsr_2017_09_07.php; series
  `W_NA_YUP_R30_PER`).

Nothing needed [U].

## Cross-part follow-ups

Every anchor below was copied from the current file. The lead applies these at close.

- **F1 · R5-cc_J2-01 (R5-A adaptation) · `12_partIX.md` §57.4.** Anchor:
  `// Check at construction and decode: Utc iff T = UtcInstant; Sim(WorldId) iff T = SimTimeNs.`
  Replace with:
  ```rust
  // Check at construction and decode: Utc iff T = UtcInstant; Sim(WorldId) iff T = SimTimeNs.
  pub enum AxisStamp { Sim(QuadTemporalStamp<SimTimeNs>), Utc(QuadTemporalStamp<UtcInstant>) }
                                      // stored form for records on either axis (Claim.time §9.1, FxRate, LogRecord §62.3);
                                      // an as-of filter on the other axis, or on two worlds' Sim axes, refuses at run time
  ```
- **F2 · R5-cc_J2-01 · `12_partIX.md` §57.4.** Anchor:
  `pub struct FxRate { num: i128, den: NonZeroU64, from: CurrencyId, to: CurrencyId, stamp: QuadTemporalStamp }`
  Replace with:
  `pub struct FxRate { num: i128, den: NonZeroU64, from: CurrencyId, to: CurrencyId, stamp: AxisStamp } // public FX on Utc, gym FX on Sim`
- **F3 · R5-cc_J2-01 · `12_partIX.md` §62.3.** Anchor:
  `pub struct LogRecord { seq: u64, prev: Digest32, schema: SchemaId, kind: RecordKind, stamp: QuadTemporalStamp,`
  Replace with:
  `pub struct LogRecord { seq: u64, prev: Digest32, schema: SchemaId, kind: RecordKind, stamp: AxisStamp,`
- **F4 · R5-cc_J2-01 · `12_partIX.md` §60.3, `forl-types` row.** Anchor:
  "`UtcInstant`, `QuadTemporalStamp`, **`AccessClass`**"
  Replace with:
  "`UtcInstant`, `AxisInstant`, `QuadTemporalStamp<T>`, `AxisStamp`, **`AccessClass`**"
- **F5 · R5-cc_J2-01 · `gen_partXI/beads_a.txt` line 132 (BD-030 `A` line), then regenerate `14_partXI.md`.** Anchor:
  "Sim stamps from distinct worlds retain §9.1's run-time axis check."
  Replace with:
  "Sim stamps from distinct worlds retain §9.1's run-time axis check. `AxisStamp` round-trips both variants through the
  canonical codec, and an as-of filter given an `AxisStamp` of the other axis refuses at run time."
- **F6 · R5-cc_J2-02 · `gen_partXI/beads_a.txt` line 401 (BD-080 `A` line), then regenerate `14_partXI.md`.** Anchor:
  "Liveness: B4's unamended ceiling table fails INV-WAR-12 at load;"
  Replace with:
  "Liveness: B4's unamended ceiling table fails INV-WAR-12 at load, and so does a registry row that gives DC-SIS a gym
  verb (§44.6, §46.2);"
- **F7 · R5-cc_J2-02 · `15_appendices.md` A.2 (A0–A4 entry).** Anchor:
  "capped at A1; DC-SIS and DC-REG have no agent path (spine §3; ADR-020)."
  Replace with:
  "capped at A1; DC-SIS has no agent path in either universe and DC-REG none in the Real universe (gym setpoints only,
  §46.2; spine §3; ADR-020)."
- **F8 · R5-cc_J2-02 · `15_appendices.md` E.6, the "Every class ships at L1" row.** Anchor:
  "DC-SIS and DC-REG have no agent path (spine §3; ADR-020) |"
  Replace with:
  "DC-SIS has no agent path in either universe and DC-REG none in the Real universe (gym setpoints only, §46.2; spine §3;
  ADR-020) |"

Grep checks found no follow-up needed in 12–15 for the following, because R5-B's text already matches:
- the 106 / 405 subcases and `RunSimulation` (§60.9);
- the G-GYM-05, G-TA-01 (d), G-WAR-04, G-PS-02, G-VV-RG1-02, G-M0-INTEGRITY, G-M0-FIDELITY, G-REG-05 and G-SP-07 rows;
- BD-062/078/103/155/165/196/215/233/251/267/300/347;
- BD-030's generic-stamp tests and §67.4's BET-MKT-02 row.

## Lead questions

1. **DC-SIS reading (spine §3, line 89).** The spine says "DC-SIS and DC-REG have no agent path at all". The parts now
   say:
   - DC-SIS has no agent verb in either universe; the gym simulates trips as scored environment outcomes.
   - DC-REG is gym setpoints only, with no real-lane path (§46.2).

   Confirm this reading, and amend the spine sentence to match it.
2. **Spine FE-09 (line 354).** It says "public promotion uses Tier-A rights only". The parts scope this to EIA-derived
   market factors and Contango/M1 acceptance (§49.3 rule 6), and publish other products under rule 5. Amend it to
   "public market promotion"?
3. **Spine FE-32 (line 464).** It says "γ = e^{−rΔt} or 1/(1+r)". Amend it to "(1 + r_eff)^(−Δt); 1/(1 + r) only for a
   one-year period" (a 6.8% error on monthly periods)?
4. **Spine ADR-028 (line 196).** It says the 24 quarters "cannot be met before M5". §70.14 and the part's ADR-028 now
   say they cannot exist within M0–M6 (12 by M6). Amend?
5. **`AxisStamp` in §57.4 (F1–F5).** Adopt the erased either-axis stamp as the single stored form for `Claim`,
   `FxRate` and `LogRecord`, rather than making those types generic?
6. **BET-MKT-02.** Is §67.4's DESIGN consequence (withhold the MX2 debottleneck valuation claim) the full consequence,
   or should the [U] on any further consequence be closed? Do you also want the §3 row that R5-B proposed? I declined
   it to keep §3 for BET-01..20.
7. **BET-01 case count.** Which tolerable and failing flip rates, and what power, size the frozen family? Until they
   are declared, the readout is `Untested`. This matches R5-B's lead question 1.

## Check outputs

`cd planning/plan_parts && python3 assemble.py --check-only` (check-only; never run without it):

```text
appendix I: moved (374 lines) before Appendix J
renames: Docket→Gazette on 0 lines (12 lines kept for review); RightsSet→RightsLabel ×0
sections found 72; missing []; duplicates []; out-of-order []
appendices ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L']; missing []
parts ['# PART 0', '# PART I', '# PART II', '# PART III', '# PART IV', '# PART V', '# PART VI', '# PART VII', '# PART VIII', '# PART IX', '# PART X', '# PART XI']
total lines 20982, bytes 2181257
```

Grep checks in 01–11:
- no `PropertyKey` remains except FS's own type at 11:65;
- no `OPEN-SP-5` remains;
- no `@{site}` remains;
- no bare `QuadTemporalStamp` struct field remains;
- no "R4 §" research citation remains;
- no "≥ 300" salt-count wording remains.

## Agreement

### Wholeheartedly agree

- R5-cod_1-01 through -12. Every number reproduces, and each fix is local.
- R5-agy_1-01, -03, -05, -06 and -07.
- R5-cc_J2-03, -04, -05, -08 (with ruling 20), -09, -10, -11, -12, -13 and -14.
- R5-cc_S2-02 (with ruling 17).
- Rulings 17–22.

### Somewhat agree

- **R5-agy_1-02.** The contract is right. I adapted the guard to read a card projection, so `forl-warrant` gains no
  `forl-gym-contract` edge.
- **R5-cc_J2-01.** The generic stamp is right, but incomplete: records that live on either axis need `AxisStamp`.
- **R5-cc_J2-02.** The contradiction is real. I resolved it toward §46.2: the gym simulates SIS dynamics, and no gym
  verb is granted.
- **R5-cc_S2-03, -04, -06 and -07.** The structure can be fixed now, but the deciding thresholds remain [U].
- **R5-cc_S2-09.** The producer binding is right; the home stays in §28.9.

### Disagree

- R5-B's follow-up that adds BET-MKT-02 as a §3 row. §3 is the meta/spine bet register (BET-01..20), and §67.4 says
  BET-MKT-02 "is defined in §28.9".

## Changed-line counts (diff against `.bak_pre_dref/<file>.pre_R5`)

| File | Lines removed | Lines added |
|---|---:|---:|
| 01_part0_partI.md | 12 | 20 |
| 02_partII.md | 30 | 42 |
| 03_partIII_a.md | 10 | 10 |
| 04_partIII_b.md | 9 | 23 |
| 05_partIII_c.md | 18 | 37 |
| 06_partIII_d.md | 4 | 7 |
| 07_partIV.md | 11 | 33 |
| 08_partV.md | 19 | 41 |
| 09_partVI.md | 22 | 33 |
| 10_partVII_appI.md | 39 | 80 |
| 11_partVIII.md | 2 | 4 |
| **Total** | **176** | **330** |
