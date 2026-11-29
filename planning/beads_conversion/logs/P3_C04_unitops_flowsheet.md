# P3 · C04_unitops_flowsheet (forl-unitops, forl-flowsheet, forl-balance)

Slice: the 46 refs in `slices_p3.json` → `C04_unitops_flowsheet`, plus one new child (BD-117.3).

The new descriptions are in `planning/beads_conversion/desc_P3/<ref>.md`. Every write used `br update --if-unchanged`.
`check_br.py --ids <slice refs>,BD-117.3` reports 0 errors, and `br dep cycles --json` is empty.

Private helpers (scratchpad, named `c04_`): `c04_dump.py`, `c04_grep.py`, `c04_apply.py`, `c04_edits_a.py`,
`c04_edits_b.py`, `c04_edits_c.py`.

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-111 | forl-unitops-2e00 | Added the canonical **material contract**: one owner per check, with refusals relayed unchanged. A·N and `ConservationProof` come from BD-376.3 through BD-057's `check_reaction_card` and are recomputed by forl-verify. The apportioner is forl-basis's `ExactApportioner`, implemented by BD-376.2. Realizability goes through forl-stream with BD-376.3's `RealizabilityCheck`. Raise-site table: 102/105 subcases, 917 `lump_bound_as_molecule` and `isomer_class_kind_mismatch`, 911/914 from BD-053/BD-098. Added the declared K3→K2 `unitops → balance` edge (the §60.3 omission) to Background, Design, lint-deps acceptance and e2e step 1. Added the **blocking edge BD-111 → BD-057** (P1 G03-I10). BD-053/BD-098 are a run-time input: the 911/914 relay test stays Pending. New tests: `material_contract_single_owner`, `material_refusals_relayed`, `isomer_id_refusals_relayed`. Extended the refusal log owner field and the failure modes. Purpose now states that BD-111 fills forl-stream's `StepReceipt` (P2R R2-13). Added a lead question. | structural |
| BD-117.2 | forl-u-h2s-2-ail4 | **Split.** Narrowed to amine and SWS, with a new title. Added a design section for the amine coupled solve and SWS kernels (previously only in Background), a material-contract bullet, a relay test, an e2e script with numbered steps and exits, and refusal logging as Guidance. The SRU, TGTU and incinerator content moved verbatim to BD-117.3 and is listed in Open questions, so nothing was dropped. | structural |
| BD-117.3 | forl-wp-m1-02-0yy.1 | **New child** (task, P0, phase M1, the labels of its siblings, parent-child to WP-M1-02). It blocks on BD-117.2, BD-117.1 and BD-111, and BD-117 blocks on it. It holds SRU (Claus clamp, recovery rule), TGTU (hydrogenation, MDEA absorption via BD-117.2, recycle port to BD-120), incinerator SO₂ = residual S, the TOY, passports, A·N for the Claus row, the material contract, tests, e2e `scripts/e2e/bd_117_3_sru_tgtu.sh` and logging. | structural |
| BD-117 | forl-u-h2s-3miy | Three children instead of two: Purpose, Scope, children list, Inputs, AC "All three children", DoD. Added a design bullet checking the `ConservationProof` of every reacting card in the chain. | structural |
| WP-M1-02 | forl-wp-m1-02-0yy | Child list now includes BD-117.3 (11 + 1). BD-111 now fills forl-stream's `StepReceipt` (BD-054; P2R R2-13) and carries the material contract and the declared K3→K2 edge. The step contract cites BD-054. | structural |
| BD-112.1 | forl-u-cdu-1-vg41 | **Fouling law matched to the corrected §16.4** (P3 lead request). The base form has no Pr. Panchal 1999 is Re^{−0.66}·Pr^{−0.33} at T_film. Polley 2002 is Re^{−0.8}·Pr^{−0.33} at T_w, with γ·Re^{0.8} removal. `FoulingForm` exponents are in the card digest, and a card without one is refused 902. The §16.4 [U] note is quoted, and the β = −0.8 wording for Panchal 1999 is superseded. Rewrote the test `fouling_form_declared`, adding known answers per form and a planted superseded β. Added an AC item, e2e steps (902, 1999-form known answer), preheat log fields and refusal logging (Guidance), and a 902 failure mode. Material contract for the desalter trace rows. The input cites the `StepReceipt` home. | substantive |
| BD-309 | forl-integwf1-zq0p | Fouling card options corrected to §16.4 (the same law as BD-112.1). The ORC-38 threshold subcase now balances each form's own terms. New test `fouling_form_read_from_card`: 902 before any subcase, and a planted β = −0.8 fails the root subcase. Added the 902 failure mode, 902 in the refusal log list, and an AC item. | substantive |
| BD-112 | forl-u-cdu-d65r | Material contract (composed fixture checks the children's proofs; planted ν change → 102); AC; relayed failure modes | substantive |
| BD-112.2 | forl-u-cdu-2-laiu | Material contract for a non-reacting card (draws through the exact apportioner; planted zero-weight draw → 102 `apportionment_domain_exceeded`); AC; failure modes | substantive |
| BD-112.3 | forl-u-cdu-3-d801 | Material contract for a non-reacting card (gas-plant splits; planted unrealizable C5+ write → 105 from forl-stream; zero-weight split → 102); AC; failure modes | substantive |
| BD-113 | forl-u-fcc-jr5z | Material contract (FCC rows, coke lump; planted regenerator row → 102; coke as molecule → 917); AC; failure modes; input cites the forl-stream `StepReceipt` | substantive |
| BD-114 | forl-u-ht-ytbg | Material contract (HDS/HDN rows; planted H₂S₂ → 102; extent over H₂ → 105 `extent_drives_species_negative`) | substantive |
| BD-115 | forl-u-ref-vj0q | Material contract (planted MCH → toluene with 2 H₂ → 102; C8-aromatics lump → 917) | substantive |
| BD-116 | forl-u-cok-me05 | **Priority P1 → P0.** It directly blocks the P0 beads BD-300, BD-300.1–.3 and BD-302, and its sibling cards BD-112–BD-119 are P0. Added the material contract (dropped coke S → 102; coke as molecule → 917). | substantive |
| BD-117.1 | forl-u-h2s-1-mbs5 | Material contract (SMR and WGS rows; planted CH₄ + H₂O → CO + 2 H₂ → 102; PSA zero-weight split → 102). Sibling text now names three children, and BD-117.3 consumes the H₂ header. Input cites the forl-stream `StepReceipt`. | substantive |
| BD-118 | forl-u-util-381l | Material contract (composed utility fixture checks the combustion proofs) | substantive |
| BD-118.1 | forl-u-util-1-jvy1 | Material contract (combustion rows; FX-EDR-20 closes; planted CH₄ + 2 O₂ → CO₂ + H₂O → 102) | substantive |
| BD-118.2 | forl-u-util-2-lbwx | Material contract for non-reacting headers (planted negative weight → 102) | substantive |
| BD-119 | forl-u-l0-k5tg | Outputs now include BD-300.1–.3 (O-10/O-12, closing species, HCU heat vs H₂, FCC fallback rung) and BD-302.1 (P2R R2-28), which block on BD-119 in br. Material contract for L0 closing species. | substantive |
| BD-120 | forl-flow-3p9q | Outputs now include BD-300 and BD-300.3 (P1 S3: the plant-wide arm of G-PS-04 and the §19.11 checker) and the children BD-188.1–.3, BD-258.1–.2 and BD-277.1–.3, which block on BD-120 directly. Material contract for mixers and splitters, with a relay test and AC. | substantive |
| BD-258 | forl-hefa-juzn | Material contract (integration fixture checks the children's proofs) | substantive |
| BD-258.1 | forl-hefa-1-at2b | Material contract: `ConservationProof` from BD-057/BD-376.3; a tampered digest is detected | substantive |
| BD-258.2 | forl-hefa-2-oeyv | Same as BD-258.1 for the HEFA rows | substantive |
| BD-374 | forl-speccards-d3x5 | Material contract (hydrodewax, hydrofinish and asphalt-blowing rows; planted O drop → 102; extraction zero-weight split → 102) | substantive |
| BD-275.2 | forl-l3-2-btms | Material contract for non-reacting L2/L3 separation rungs | substantive |
| BD-275.3 | forl-l3-3-llam | Material contract: each L2/L3 reactor rung has its own `ConservationProof` | substantive |
| BD-277 | forl-dae-d470 | **Layering fix.** The DAE lane (K) never imports `forl-clock` (E). It returns `EventKey`s (S0, BD-030) to the E-layer driver that owns BD-060's `EventQueue`; 944 is raised on that push. Tests use `forl-clock` as a test-only dev-dependency, the pattern of P1 G06-I15. | substantive |
| BD-277.1 | forl-dae-1-dp2u | `SimTimeNs` comes from forl-types (BD-030), not forl-clock. Same layering bullet as BD-277. Input list split into BD-030 and BD-060. | substantive |
| BD-277.2 | forl-dae-2-h7f4 | Same layering bullet; switches are pushed by the E-layer driver | substantive |
| BD-277.3 | forl-dae-3-g51k | Same layering bullet; the 944 test plays the driver | substantive |
| BD-290 | forl-qtyrec-vd1 | `UnitId` → `MeasureUnitId` in the capacity single-encoding case (Design, AC, test). §57.9 reads "across `CapacityBasis`, `MeasureUnitId` and `DatedCapacityTuple`", and P2R R2-15 reserves `UnitId` for the process unit. | substantive |
| BD-056 | forl-balance-1fy | Layering line: the FORL deps are "stream, claim, basis" (§60.3 row), not "stream, claim" | marginal |
| BD-057 | forl-rxn-01b | Outputs list BD-111 directly: the new blocking edge, the loader calling `check_reaction_card`, and the proof digest stored in the registry row | marginal |

Counts: changed 33 (32 slice beads plus new BD-117.3): structural 5, substantive 26, marginal 2.

## Beads reviewed and left unchanged

| Ref | Reason |
|---|---|
| BD-058 | G-SP-01:M0 arm consistent with the FE-35 owners: planted 102/917/105 cases, INV-SP-01/03/05/13 per P1 S3 E33, both ISAs, `GateRunRef` |
| BD-300 | The five §66.9 predicates are quoted verbatim; KILL-PS-FCC-HB states the trigger and its fallback; the P1 S3 edges to BD-118 and BD-120 are present |
| BD-300.1 | G-CRUDE-01 and G-PS-06:M1 known answers match §66.9 and the BD-300 integration |
| BD-300.2 | G-PS-01/02 fixtures (FX-EDR-20, FX-EDR-02, Kremser 0.833333, FUG) are exact; planted and honest cases complete |
| BD-300.3 | G-PS-04 and the kill measurement per archetype are consistent with BD-120's §19.11 checker |
| BD-328 | The oracle-only test feature, its binomial OC (0.0419/0.818) and the Untested states match §66.4 and §60.3 |
| BD-275 | Epic structure and per-child targets are consistent; L3 goes through the V-island worker only |
| BD-275.1 | The worker binding belongs to forl-fsim-worker (V); the fail-closed RECONV is intact |
| BD-275.4 | Per-unit `RungAdmission` matches P2R R2-25 (902 for a unit outside §16.2.8) |
| BD-276 | G-M6-CALDOWN and KILL-M6-L3 match P2R R2-26/27 |
| BD-276.1 | DOE and offline targets are consistent; no material path |
| BD-276.2 | Fitted cards keep structural element closure; the new `UnitCardId` semver is re-registered through the card load, and so the BD-111 contract |
| BD-276.3 | Decision-oriented acceptance is consistent |
| BD-276.4 | Pending → exit 9 and the script asserts it (P2R R2-27) |

## Granularity

- **Split:** BD-117.2 had four kernels: the amine coupled solve, the SWS, the SRU converter train and the TGTU with its
  incinerator. That is more than about three deliverables, so BD-117.2 became BD-117.2 (amine, SWS) plus BD-117.3 (SRU,
  TGTU, incinerator).
- **Considered and kept whole:**
  - BD-118.2: four header kernels, each a balance with no solve.
  - BD-120: one graph solver crate, whose tears, closure and offsites share one receipt.
  - BD-116: one unit, with long text but one kernel.

## Priorities (`bv --robot-priority`, scoped by label)

- BD-116 was raised from P1 to P0 (reason above).
- bv's other suggestions were generic decreases, not phase-aware. They were not applied: BD-111 and the M1 cards are
  on the M1 critical path, and the M6 beads are P4 by phase.

## Requests applied

- The lead (P2R errata) fouling row was applied to BD-112.1 and BD-309. It is marked APPLIED for those two refs.
  BD-260.2 and BD-334.1 are outside C04 and left to their slice.

## Requests appended (`logs/P3_requests.md`)

- BD-207 (forl-verify-8bvt): add the recomputation of each reacting unit card's `ConservationProof` from the card bytes
  in `unit_cards.toml` (INV-SP-16), with a planted tampered digest. BD-207 never mentions reaction cards or A·N.

## Plan errors found (reported, not fixed)

1. **§60.3 forl-unitops deps omit balance.** The row reads "| forl-unitops | K | Pipestill | `UnitKernel`; 25
   `UnitKind`s … | stream, thermo-bridge, assay, claim, gym-contract |". Yet §16.2.6 puts `stoich:
   Option<StoichMatrix>` on `UnitCard`, and the forl-balance row of §60.3 owns "reaction atom closure; `StoichMatrix`,
   `ReactionExtent`, `RealizabilityCheck`, exact apportionment". A K3→K2 edge `unitops → balance` should be declared,
   as forl-plan's "**tankage** (K3→K2 …)" is.
2. **§60.3 / §60.9 versus the DAE lane.** §60.9 makes "flowsheet, forl-clock" the owners of 941–944, and the forl-clock
   row is layer E, so a K-crate lane cannot call `EventQueue::push`. The plan does not say that the E-layer driver
   performs the push. The beads now state it.
3. **§57.9 versus a bead's naming.** This is not a plan error: §57.9 already reads `MeasureUnitId`. BD-290 was stale
   and is now fixed.

## Questions for the lead

1. Rule on the declared `unitops → balance` (K3→K2) edge in `registries/crates.toml` and the §60.3 erratum. BD-111
   carries the edge and states a Guidance fallback: card bytes only, with forl-flowsheet running the check.
2. Confirm the Polley 2002 deposition exponents. The P3 request row says Re^{−0.8}·Pr^{−0.33}, as RR6 prints them.
   The §16.4 [U] note says the review gives Re^{−0.66} and T_film for Polley. BD-112.1 and BD-309 quote both, and each
   card fixes its exponents from its paper.
3. BD-053 (911/914 guard) is P2 at M0, while the unit cards that relay its refusals are P0 at M1. Should BD-053 rise to
   P0 or P1 so that BD-111's `isomer_id_refusals_relayed` stops being Pending before M1 exit?
