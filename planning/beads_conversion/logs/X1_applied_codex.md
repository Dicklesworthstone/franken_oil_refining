# X1 applied: Codex cross-model findings (WK0–M1 critical chain)

Input: `logs/X1_codex.md` (35 findings). Rules: BRIEF_X1_APPLY and BRIEF_P1_RULINGS (principles 1–8; P3-L1..L5).
Every write went through `br update --if-unchanged` (descriptions in `desc_X1/<ref>.md`). Nothing was deleted;
fixes add, sharpen or relocate. Plan changes are listed in `logs/X1_errata_codex.md` (X1C-E1..E4).

| # | Ref | Verdict | What changed (or why not) | Beads touched |
|---|---|---|---|---|
| 1 | BD-029 | PARTLY | GradeToken::parse returns typed GradeTokenError (112) not RefusalPayload; BD-031 owns From<..> for RefusalPayload + test; payload ownership move rejected (P3R-R3 ruling 24) | BD-029, BD-031 |
| 2 | BD-039 | CONFIRMED | BD-039 produces forl-runtime stack_lock_preflight (principle 4 first producer), edge BD-039<-BD-033, both controls through it, CLI alternative replaced by CLI reuses fn; BD-099 step 2 calls it | BD-039, BD-099 (+edge BD-033->BD-039) |
| 3 | BD-281.1 | CONFIRMED | one parameterized runner with explicit ExpectedLockSet (candidate/committed modes), wrong-digest control in both, both receipts retained; echo in BD-281 rerun | BD-281.1, BD-281 |
| 4 | BD-043.1 | CONFIRMED | BlendRuleCardId opaque S0 id here; NonAdditive takes injected resolved pure evaluator (card id must match), lookup stays with forl-stream; honest + planted 113 cases; echo BD-043 | BD-043.1, BD-043 |
| 5 | BD-046 | CONFIRMED | pub(crate) replaced by: private-field ExactValue, sealed integer-only ExactInt constructor behind feature c0-exact, xtask lint deps rule limiting feature/constructor to the 3 C0 crates; allowed/disallowed fixture tests | BD-046 |
| 6 | BD-052 | CONFIRMED | composite digest = BLAKE3 over flat ordered primitive-map sequence; 3-map golden | BD-052 |
| 7 | BD-052 | CONFIRMED | RealizabilityOracle takes SubAccountBounds; loose/strict bounds pair test | BD-052 |
| 8 | BD-376 | CONFIRMED | refusal contract adds forl-basis (layout bind guard, M0) per §60.9 key row; AC and E2E step 5 assert raiser forl-basis | BD-376 |
| 9 | BD-376.3 | CONFIRMED | (y,z) certificate with bound multipliers; integral composition required; integrality witness (lattice/enumeration) for rational-only targets; controls H=30+bound, H=31; erratum X1C-E1 (§14.13) | BD-376.3 |
| 10 | BD-105 | CONFIRMED | edge BD-105<-BD-093 (M0->M1); ORC rows named as produced inputs; AC reads rows from registry | BD-105 (+edge) |
| 11 | BD-142 | CONFIRMED | public opaque TruthReadCap, feature trusted-reader + lint limited to forl-world/forl-observe, with_payload callbacks, 314 on wrong world/role; happy paths in BD-149.2 and BD-144 targets (P3-L2) | BD-142, BD-144, BD-149.2 |
| 12 | BD-142 | CONFIRMED | edge BD-142<-BD-141; generator imports admitted S0 WorldIndex + K StreamKey (existing gym-contract edge), no new crate edge | BD-142 (+edge) |
| 13 | BD-149.3 | CONFIRMED | distinct canonical domains for θ_nom/θ* commitments in BD-142; receipt binds delivered nominal provenance; equal-map honest + planted truth receipt tests | BD-142, BD-149.3 |
| 14 | BD-149.2 | CONFIRMED | builder takes opened-season handle; closed season refused 701 season_ended (exit 2, forl-arena) at evaluator; 919 only for missing budget; closed-season-valid-budget test | BD-149.2 |
| 15 | BD-151 | CONFIRMED | RPC ActorPort transport assigned to BD-183.1 (forl-arena has world+wire edges, §60.3); edges BD-151<-BD-183.1, BD-151<-BD-183.2 (acyclic, M1; principle 3 prefers edge over Pending); E2E steps 2,5 use them; gates need both arms | BD-151, BD-183.1, BD-183.2 (+2 edges) |
| 16 | BD-283 | CONFIRMED | pairing check: same draw source + identical innovation on matching logical keys; branch-only keys allowed on Life/Sample only, listed in receipt; earlier-repair honest control, perturbed shared-key defect kept | BD-283 |
| 17 | BD-324 | CONFIRMED | receipt records branch_p95 (formula) and batch_p95 (gate) separately; dev measurement path before first receipt (BD-283); 64-fork pass + 67 refusal test; echoes BD-283, BD-153 | BD-324, BD-283, BD-153 |
| 18 | BD-324 | CONFIRMED | exact bound 34560/73≈473.4247 (474 integral) + measured hourly latency receipt; 473 boundary case; erratum X1C-E2 (§66.4/§24.9); echoes BD-283, BD-153 | BD-324, BD-283, BD-153 |
| 19 | BD-302 | CONFIRMED | edge BD-302<-BD-206; test 1 reads BD-206 unitops-slice report (card digest + oracle scope); BD-300 supplemental | BD-302 (+edge) |
| 20 | BD-302 | CONFIRMED | test 5 re-runs BD-324 protocol on expressly unadmitted dev-only candidate pin (as BD-302.1); candidate receipt into test 5; wrong-pin 601 kept | BD-302 |
| 21 | BD-318 | CONFIRMED | precheck step 2 resolves unit, card digest, decision class and validity box against exact INT-SP record; 714 on mismatch; paired wrong/correct class controls | BD-318 |
| 22 | BD-193 | CONFIRMED | 506 at per-case boundary (U) and campaign continues; script-level 506 only for campaign-wide input; full-script cases 6+1 missing (Pass/NotFired), 2 misses+1 missing (Fail/Pending) | BD-193 |
| 23 | BD-326 | CONFIRMED | common revision kept; actual per-run configuration digest kept; per-lane expected-configuration manifest + coverage check; multi-config pass, transplant 601 test | BD-326 |
| 24 | BD-326.4 | CONFIRMED | binding reading: fake+omitted refused, harmless accepted (§63.5); BD-207 traces wired into bd_326_4 test; 607-only tamper kept; erratum X1C-E3 (§64.5 RG5-03 wording) | BD-326.4 |
| 25 | BD-326.4 | CONFIRMED | RGV-02 terms explicit; producer BD-193 (naive comparator, two-sided negatives incl. under-response, sealed withheld/prospective split record); missing term -> Pending, claim withheld; erratum X1C-E4 (prospective split meaning) | BD-326.4, BD-193 |
| 26 | BD-326.5 | PARTLY | real for G-SG-01..04: edges BD-326.5<-BD-202,BD-203,BD-204 + mirror-all test; rejected part: BD-205 is G-WAR-03 producer (G-SG-03 and -04 both BD-204) | BD-326.5 (+3 edges) |
| 27 | BD-326.6 | CONFIRMED | three-principal role split (producer, runner, auditor), outputs frozen by digest, auditor verifies+adjudicates; E2E steps rewritten; role-split admitted + self-generated 601 test | BD-326.6 |
| 28 | BD-211 | CONFIRMED | StudyDecl freezes per-family bound+rule+registry row digest; kill reads frozen values; live-row mismatch or foreign StudyDecl refuses 715 study_parameter_undeclared; post-run edit test | BD-211 |
| 29 | BD-213 | CONFIRMED | enforcement point = BD-302 G-SP-ADMIT harness (run-time input; reused by BD-302.1): new beyond-L1 admission held AvailableNotAdmitted(unit_breadth_frozen) while Fired and gates unmet; BD-318 then refuses 714; kill_sp_tract_fallback_acceptance receipt required; tests in BD-213 and BD-302 | BD-213, BD-302 |
| 30 | BD-280 | CONFIRMED | WK0 rendering produced by BD-001's renderer (BD-001 scope/AC), read and digest-checked in isolated WK0 build; BD-101.2 doctor --rulings parity from M0 | BD-280, BD-001, BD-101.2 |
| 31 | BD-104 | CONFIRMED | kill_m0_1_fallback_acceptance over publication scope (fixtures available, public claims Ungated, no public UI, planted promotion refused), receipt attached to decision; BD-213 verifies receipt digest | BD-104, BD-213 |
| 32 | BD-213 | CONFIRMED | §70.17 has 82 rows (80 blocking + 2 observed), bead had 81 (BD-163 missing); added BD-163 row, G-GYM-04:M1 index row, Inputs line, counts 80/2, missing-BD-163 test | BD-213 |
| 33 | BD-280 | CONFIRMED | BD-019 worded as required readout (class R) throughout; absent keeps WK0 open, adverse present closes; blocking edge kept | BD-280 |
| 34 | BD-056 | CONFIRMED | guard takes caller-owned ExpectedSchedule (or first_seq/last_seq) + end witness; truncated prefix fails, explicit short run passes; no schedule never Pass | BD-056 |
| 35 | BD-149.1 | CONFIRMED | pre-freeze build keyed by DesignId + seed-block handle yields truth commitment; BatteryId finalized after baselines (BD-183.1); replay build checks commitments, mismatch -> 709 at battery server; first-freeze/replay test | BD-149.1 |

Totals: findings=35, CONFIRMED=33, PARTLY=2, REJECTED=0, LEAD=0.

Edges added (all acyclic, none to a later phase; `br dep cycles --json` empty after each): BD-033→BD-039, BD-093→BD-105,
BD-141→BD-142, BD-183.1→BD-151, BD-183.2→BD-151, BD-206→BD-302, BD-202/BD-203/BD-204→BD-326.5 (written as
blocker→dependent).

Run-time inputs (no edge, because the edge would run backwards): #29 BD-302 reads BD-213's KILL-SP-TRACT decision record.

Partly or rejected parts:
- #1: rejected the move of `RefusalPayload` ownership. P3R-R3 ruling 24 keeps the payload types in BD-031. The typed
  error and the lossless conversion are applied.
- #26: rejected the BD-205 edge. BD-205 produces G-WAR-03, and G-SG-03 and G-SG-04 are both BD-204 (§70.17 rows).
  The BD-202, BD-203 and BD-204 edges are applied.

Post-check corrections in this pass:
- #31: the planted-promotion refusal cites §65.4 lint 5 (public citation of a non-`Green` row), not 601. Lint 4's
  601 is for `[R]` oracles.
- #34: G-SP-01 is cited from §27.11, not §13.10.
