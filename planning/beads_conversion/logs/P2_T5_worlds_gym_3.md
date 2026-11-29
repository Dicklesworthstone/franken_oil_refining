# P2 polish log · slice T5_worlds_gym_3 (WP-M3-03 part 2; WP-M5-01)

Round P2. Theme: keep the gym consistent at scale from M3 to M5. That covers W2 and W3 multi-seat play, the W2
site-count refusal 902, KILL-GYM-SEAT, KILL-GYM-W3 and KILL-MKT-03, G-M5-W2 and G-M5-MARKET, the INV-CON-03 refusals
821/704, and G-MKT-05:M5. Each was checked against the M1 gym contracts from the T5_worlds_gym_1 and T5_worlds_gym_2
beads:
- `SeatSpec`, `SeatId`, `Occupant` and `AccessClass` (else 703), with class-9 order and 702;
- the §37.9 `ScoreRow` with `PairedValue` and admission order 716 → 718 → 712 → 802;
- `GateRunRef`, BD-186's `KillDecision` with `verdict` and `fallback_acceptance`, BD-184's `StudyDecl`/`SigmaReceipt`,
  and the M1 `RefusalPayload`;
- BD-201's G-SG-05:M1 harness.

New descriptions are in `desc_P2/<ref>.md`. Every write used `br update --if-unchanged <updated_at>` and was checked
against the file afterwards. The helpers are `t5g3_*.py`, private to this slice and kept in the session scratchpad.
`br dep cycles --json` reports 0 cycles. `check_br.py --ids <30 refs>` reports 0 errors and 0 failing descriptions,
with no warning that names a slice bead.

## Requests applied (logs/P2_requests.md)
- T5_worlds_gym_1 → BD-269.2 (G-SP-05 principal-twin re-run before `HA-CAPEX-APPROVE` and `HA-BOARD-RESOLUTION`
  act). Added to Design, Inputs, acceptance, unit test `principal_activation_requires_g_sp05`, e2e step 4a and the
  `gate` log, with a note in epic BD-269. BD-151 is already upstream through BD-346, so no edge was needed. Marked
  APPLIED.
- T1_substrate_vv_exits_2 → BD-333 and BD-336 (V&V items 1–6):
  1. phase registry as the generated `forl-claims.json` section (P1 G05-Q5);
  2. §65.4 lint 6;
  3. registered arms, with L-GATE and L-PRED in the e2e;
  4. INV-VV-06 Pending versus NotApplicable;
  5. producer ancestry and FE-41;
  6. §67.3 no Green from Revoked.
  Added to Design, unit tests, e2e and failure modes, keeping every planted and honest case. Marked APPLIED (these two
  refs only).
- T7_surfaces_authority_1 → BD-253, applied in BD-253.2, which runs the arm:
  - the TUI exit drift and `fix` drift are planted literally, one fixture each;
  - the refusal diff keys on (code, subcase) over BD-201's subcase fixtures;
  - the fixed-length 301 `diagnostic_visibility_denied` twin-world check runs on the TUI;
  - `forl-tui` must be in the `xtask check-deps` agent-facing list scanned for `forl-signer` (§63.3, INV-SEC-01);
  - the honest control is kept.
  BD-253 has a summary. Edge BD-253.2 → BD-085 added. Marked APPLIED.
- lead, the general quote-refresh row. All 30 beads were compared with `plan_tool.py card`. Refreshed: BD-269,
  BD-269.5, BD-270, BD-270.5, BD-335 and BD-336. BD-257's title now follows erratum S5 14. The 15 M3 quotes were
  already current. Non-last M5 children carry no quote by design (rule 7: the last child holds it). Marked APPLIED.
- Request filed for a bead outside the slice: BD-247 (T6_market_plan_commercial_2). Its KILL-GYM-SEAT bullet still
  quotes the pre-erratum §33.3 phrase "equal B2-relative value". A BD-274 title request was dropped because the live
  title already reads "M5 exit review recording the KILL-M5-SCALE decision (decided by BD-335)".

## Last children of the split epics
- **BD-269.5** holds BD-269's verbatim acceptance, G-M5-W2, the BET-20 readout and the KILL-GYM-SEAT decision. The
  decision is a BD-186 `KillDecision` with `fallback_acceptance`. Pending exits 9, matching BD-274.
- **BD-270.5** holds BD-270's verbatim acceptance, G-M5-MARKET (citing BD-336's canonical G-MKT-05:M5 and G-MKT-07
  records per G14-I4, with battery-version digests and no edge BD-270.5 → BD-336), and the KILL-GYM-W3 and KILL-MKT-03
  decisions. When KILL-GYM-W3 fires, capital uses MX2 (§28.9, G14-I1).
- BD-253.2, BD-254.2, BD-255.2 and BD-258.2 hold their M3 epics' acceptance, which is unchanged.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-253 | forl-tui-lypb | BD-201 M1 contract detail; G-SG-05:M3 predicate after erratum S5 12 (planted and honest set); scope extended from BD-201's; M1/M2 regression; child test targets; e2e and refusal logs; 303/304/901/902/904/919/601; TUI-arm summary (T7 request) | substantive |
| BD-253.1 | forl-tui-1-vwr3 | Renders every M1 `RefusalPayload` field (acceptance and test); canonical dump bytes with the registry digest; what each dependency supplies; four new unit tests; e2e exit codes; refusal log; 919; an admin verb in the TUI fails generation | substantive |
| BD-253.2 | forl-tui-2-bq5s | Edges → BD-226, BD-339, BD-085. Full `RefusalPayload` and envelope diff; M3 verb set including what-if; `GateRunRef` scope; M1/M2 regression fixtures; 901/902/904 handshake; 303/304; 919/601; T7 request (TUI exit and `fix` drifts as two fixtures, (code, subcase) suite, TUI 301 twin-world check, signer scan); two acceptance items; tests, e2e and logs | structural |
| BD-254 | forl-search-w9f9 | Who raises 313 (§60.9 301–313 row: core-side, never the island); wire contract 901/902/904/905; client crate (Guidance); child edges noted; per-child test targets with the 313 case on the core-side target; refusal and receipt logs; the open question now says the erratum is applied | substantive |
| BD-254.1 | forl-search-1-emqh | Handshake codes 902 (5), 901 (8), 904 (6), and crash or truncated frame `Indeterminate` 905 (9) in Design, acceptance and failure modes; client in `forl-surface` (Guidance); six refusal tests; e2e and refusal logs; 919 | substantive |
| BD-254.2 | forl-search-2-ifo8 | Edges → BD-051, BD-196. 313 raised by forl-claim GRD-RET-IMPORT and `forl-warrant` `check()`; 208 for an unreviewed `Assertion`; "corpus search not installed" until BD-254 closes (G12-I4); core-side target `cargo test -p forl-surface --test bd_254_2_guard`; acceptance item; logs | structural |
| BD-255 | forl-gymn-au8l | KILL-GYM-RLREF phase per the §40.7 row (decider BD-241; annex M3+); confirmation `CriticOnly` refusal named 703 (Guidance), replacing the vague lane-refusal Guidance; wire codes; M1 `ActorPort`/`SeatSpec`/`ScoreRow` continuity; tests; refusal and authority logs | substantive |
| BD-255.1 | forl-gymn-1-d4no | Environment = one M1 `SeatSpec` (verbs, obs under `AccessClass`, class-9 order); wire handshake codes; upstream list; handshake and INV-MKT-02 tests; refusal and receipt logs; 919 | substantive |
| BD-255.2 | forl-gymn-2-5bzf | 703 for a confirmation-lane `CriticOnly` request (Guidance); what each dependency supplies (BD-241 `KillDecision`, BD-183 lanes); tests (discovery granted, only NotFired clears `no_gym_claim`, missing record Pending); e2e and refusal logs; 919 | substantive |
| BD-256 | forl-bet17-5kzp | Chance baseline and n fail-closed (715 `study_parameter_undeclared`; new acceptance item); Binomial OC recomputed from the declared n (n = 100 gives 0.9832, 0.5398, 0.0271); late `StudyDecl` refuses 510 `registration` (Guidance); BD-184 `StudyDecl` continuity; planted and honest tests; e2e, refusal and `bet17` logs | substantive |
| BD-257 | forl-war06-l3hx | Title "BD-257 · G-WAR-06 replay carry-over (BET-WAR-03)" (erratum S5 14, G12-I15); a real-grant claim citing the fixture-scoped record refuses 601 `gate_run_scope_mismatch`; Outputs title; tests (601, 206 attempt budget, BET id lint, 919); e2e, refusal and study logs | substantive |
| BD-258 | forl-hefa-juzn | §60.9 102 `reaction_matrix_not_conserving` text, 917 `lump_bound_as_molecule` and 502 `schema_change_without_migration` in Design; child edges noted; refusal tests; refusal and closure logs; failure modes | substantive |
| BD-258.1 | forl-hefa-1-at2b | Edge → BD-376. `StoichMatrix` A·N = 0 (102), 917 for the C8-aromatics lump, 106; what each dependency supplies; tests (non-conserving matrix, recovery fraction, coke as holdup); refusal and closure logs | structural |
| BD-258.2 | forl-hefa-2-oeyv | Edges → BD-376, BD-282. FAME and RD lump slots; sub-card A·N = 0 (102); 917; the `bio_c` schema version needs a migration record (502); tests; refusal and closure logs | structural |
| BD-333 | forl-m3records-0qqx | G-VV-RGX-05 predicate refreshed to the post-G12-I11 row (`material_rank_flip_threshold`, 715, or 510 `registration` if late, 714); BD-252 manifest digest check; V&V items 1–6 (T1 request); tests, e2e steps, logs and failure modes | substantive |
| WP-M5-01 | forl-wp-m5-01-3eo | Gates wording per erratum S5 32; M1 contracts; M5 refusals (902/506/821/704/601/715); fail-closed statistics; G14-I4 record split; exit convention; WP e2e additions | substantive |
| BD-269 | forl-w2-kiu9 | M1 contracts; two-sided sizing; 902/506 (new acceptance item); fail-closed 715/705; planted and honest list; logs; failure modes; trailing quote clause; BD-269.2's G-SP-05 re-run noted; wording | substantive |
| BD-269.1 | forl-w2-1-28hi | 902 `w2_site_count_out_of_range` and 506 `company_policies.<slot>` replace "[U] code"; M1 `SeatSpec` mapping; `ScoreRow` utility; 0-site and 6-site tests; 702/703/919; logs; BD-346 bullet wording | substantive |
| BD-269.2 | forl-w2-2-4t9b | M1 `ScoreRow` continuity and admission order; market rung with `Imp1Witness` (801) and KILL-MKT-03 → MX2; G-SP-05 principal re-run (T5_worlds_gym_1 request); tests; e2e; logs | substantive |
| BD-269.3 | forl-w2-3-m6ly | Two-sided z-sum 3.8574; fail-closed 715 subcases; BD-184 `StudyDecl`/`SigmaReceipt` continuity; tests and e2e | substantive |
| BD-269.4 | forl-w2-4-7zc9 | §33.3 "BL-LP-relative" (S5 33, G14-I5); M1 contracts; equivalence band [U], undeclared → 715; precondition refusal 715 (Guidance); `swap.jsonl` paths; tests, e2e and logs | substantive |
| BD-269.5 | forl-w2-5-upm6 | Two-sided sizing and §38.9 OC; continuity of M1 `ScoreRow`, `SeatSpec`, `Occupant` and `KillDecision`; decision record and Pass rule; 715 subcases and 705 `studydecl_not_frozen`; Pending exits 9; what each dependency supplies; refusal tests; numbered e2e; logs; quote refresh | substantive |
| BD-270 | forl-mx3l-izmd | §28.9 after erratum S5 29 (MX2 on KILL-GYM-W3, G14-I1); INV-CON-03 821/704; G14-I4; M1 contracts; fail-closed τ statistics; planted list; test targets; logs; quote refresh; label `crate:forl-contract` | substantive |
| BD-270.1 | forl-mx3l-1-u2pc | 301 `competing_tenant_shared_digest` (first producer BD-331, conditional); M1 contracts; inputs; tests, e2e and logs | substantive |
| BD-270.2 | forl-mx3l-2-5389 | INV-CON-03 owned by forl-contract and called from the forl-world composer (§60.3: forl-market has no contract dependency); two-stage `precheck_tags`/`check_position` → `CheckedTradingEffect`; test targets in three crates; 821/704 surface parity; stale `HA-ATS-OPERATOR` → 304 (Guidance); label `crate:forl-contract` | substantive |
| BD-270.3 | forl-mx3l-3-z1eb | Conduct parameters fail-closed (715); battery-version digests in scope; `ScoreRow` conduct column; tests, e2e and logs | substantive |
| BD-270.4 | forl-mx3l-4-avkj | Undeclared criteria → 715; BD-284 M2 continuity (planted drift; tolerance and budget frozen); battery-version digests; tests, e2e and logs | substantive |
| BD-270.5 | forl-mx3l-5-l42i | §28.9 after erratum; M1 contracts; τ declarations fail-closed (OC, tie rule, top-set size and candidate count [U] → 715; kill Pending); `KillDecision` records with `fallback_acceptance`; G14-I4 cross-check (601 on a gap); tests and e2e; stale question resolved; quote refresh | substantive |
| BD-335 | forl-adopt5-09pz | §33.3 after erratum S5 30 (KILL-M5-SCALE unit, G14-I2); `KillDecision` field `state` → `verdict` to match BD-186; e2e, refusal and decision logs; unit question resolved; quote refresh | substantive |
| BD-336 | forl-m5records-iva3 | G14-I4 canonical-records design; BD-284 continuity; battery versions read at run time; 715 subcase; logs; quote refresh; V&V items 1–6 (T1 request) | substantive |

Edges added (all from slice beads to outside beads; `br dep cycles` 0 after each):
- forl-tui-2-bq5s → forl-mcpfull-yb6t (BD-226), forl-seatverbs-8sa0 (BD-339), forl-g-war02-bfz (BD-085)
- forl-search-2-ifo8 → forl-imported-v80 (BD-051), forl-surface-l91t (BD-196)
- forl-hefa-1-at2b → forl-stoich-wz9 (BD-376)
- forl-hefa-2-oeyv → forl-stoich-wz9 (BD-376), forl-c0freeze-w46w (BD-282)

## Reviewed and unchanged
None. All 30 slice beads changed.

## Plan errors quoted
No new plan errors. The P1 errata this slice relies on were already in the plan: S5 4, 12, 14, 29, 30, 31, 32 and 33.
One stale text is in a bead, not the plan. BD-247 still quotes the pre-erratum §33.3 wording "equal B2-relative
value"; a request row is filed above.

## Questions for the lead
1. **BD-269.4 precondition key.** A swap whose two reference casts are not shown equal in BL-LP-relative value within
   the declared band refuses 715 `study_parameter_undeclared` (Guidance). Confirm, or name a dedicated subcase.
2. **BD-270.2 stale authority row.** A stale `HA-ATS-OPERATOR` row or DC-PRA bar refuses 304 (Guidance). Confirm the
   key.
3. **Edges held only in br.** Eight edges are listed above: BD-253.2 → BD-226/BD-339/BD-085, BD-254.2 → BD-051/BD-196,
   BD-258.1 → BD-376 and BD-258.2 → BD-376/BD-282. Should the §72 "Bead-level edges held in br only" list name them?
4. **BD-254 core-side 313 test.** The 313/208 guard test target is `cargo test -p forl-surface --test bd_254_2_guard`
   (Guidance, because §60.9 says forl-claim and `forl-warrant` raise 313). Confirm the crate, or move it to
   forl-claim.
5. **`CriticOnly` on confirmation (BD-255, BD-255.2).** §40.7 says "never available in confirmation" but names no code.
   703 `read_outside_access_class` is used as Guidance. Confirm, or name the binding refusal.
6. **Late `StudyDecl` keys.** BD-269.5 uses 705 `studydecl_not_frozen` for `confirm_commit` against an unfrozen
   `StudyDecl` (§60.9 row). BD-256 uses 510 `registration` for a dev-lane probe `StudyDecl` sealed after responses
   (Guidance, following G12-I11 and G14-I6). Confirm the split.
7. **G-SP-05 activation edges (T5_worlds_gym_1 question 2).** For BD-269.2, BD-151 is already upstream through BD-346,
   so no edge was added. The run-time fail-closed check is in the bead either way.
