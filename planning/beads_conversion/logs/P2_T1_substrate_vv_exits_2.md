# P2 polish log: T1_substrate_vv_exits_2

Round P2, slice T1_substrate_vv_exits_2. It has 40 refs:
- M0 runtime and quantities: WP-M0-01 beads and WP-M0-02;
- Crosscheck M0: WP-M0-08;
- Flange M0: WP-M0-10;
- Crosscheck M1: the WP-M1-13 epic, BD-206 and BD-207.

**Theme.** Keep the V&V machinery the same from M0 to M6. That covers:
- FE-41 `GateRunRef` and receipt predicates;
- producer ancestry;
- planted cases and honest controls;
- mutation adjudication;
- the RG tiers;
- `vv-mN` claim rows.

**How changes were made.** Every bead change used `br`:
- descriptions went in with `br update --if-unchanged <updated_at> --description-file planning/beads_conversion/desc_P2/<ref>.md`, and `--acceptance-criteria` was added when the checklist changed;
- edges went in with `br dep add`.

Every new description is in `planning/beads_conversion/desc_P2/`. After each change, `br show` was checked against that file and the acceptance field was checked against its section, and both matched. `br dep cycles --json` is empty.

## Structural changes (edges)

Each new edge is acyclic, and each was checked against `br` ancestry first.

| From | To | Reason |
|---|---|---|
| BD-086 (forl-vv-f8t8) | BD-032 (forl-registry-lrm) | §65.2 loads `forl-claims.json` "through forl-registry's byte-in/typed-out parser (FE-02)". forl-registry raises 902 `registry_load_rejected`. BD-086 named BD-032's parser but BD-032 was not an ancestor. |
| BD-088 (forl-claimslint-h6zb) | BD-093 (forl-oracreg-iy6d) | §65.4 lint 4 reads `oracles.toml` for unpromoted `[R]` oracles. BD-093 was not an ancestor. |
| BD-325.1 (forl-wp-m0-10-sl9.4) | BD-061 (forl-c0isa-eec1) | Producer ancestry (§72.2 rule 6) for G-VV-RG5-02:M0's C0 cross-ISA receipts. This edge also brings in BD-058 and BD-090. |
| BD-325.1 | BD-353 (forl-fxcorpus-0j39) | The FX-EDR-02, -17 and -20 planted cases come from BD-353, which was not an ancestor. |
| BD-325.2 (forl-wp-m0-10-sl9.5) | BD-317 (forl-pdm0-uwwd) | G-VV-RGR-06 reruns PD-08 and its honest twin, and BD-317 was not an ancestor. |
| BD-103 (forl-g-integ-0kwf) | BD-060 (forl-clock-7oz) | The holiday-shift arm names BD-060's calendars as a prerequisite, and BD-060 was not an ancestor (§72.2 rule 6). |

## Changed beads

| Ref | br id | Change summary | Class |
|---|---|---|---|
| BD-042 | forl-rt01-p24 | Added a BD-086 Inputs bullet, held in `br` only (lead request). INV-RT-03 `GateRunRef` now uses `arm: None`; check-caps and scoped-cpu are clause labels and the ISA goes in `configuration`. Records go to `gate_runs.toml`. Added an e2e L-GATE/L-PRED step. | substantive |
| BD-281 | forl-coresel-ybt | Added a BD-086 Inputs bullet, held in `br` only. `:direct:<isa>` and `:f-tool:<isa>` are now run labels: `arm: None`, the path in scope, the ISA in configuration, matching the plan's BD-043 wording. The acceptance criteria changed to match. The stale "until BD-086 exists" interim was replaced by an append to `gate_runs.toml`. Added an e2e L-PRED step and refreshed the verbatim quote. | substantive |
| BD-281.1 | forl-coresel-1-o7sh | The `gate` log now includes "verifier id and trust root" (§72.3). Stated that this bead writes no `GateRunRef`. | marginal |
| BD-294 | forl-storerec-83w | Added a BD-086 Inputs bullet, held in `br` only. G-STORE-01 runs use `arm: None`, with `<arm>:<isa>` as a label in configuration. The acceptance criteria now append to `gate_runs.toml`, with evidence still under `evidence/BD-294/`. Added an e2e L-GATE/L-PRED step. | substantive |
| BD-295 | forl-rtm0-zx4 | Added a BD-086 Inputs bullet. The BD-099 edge is marked held in `br` only (§72.1 order). Added BD-325.1–.3 to Outputs. Added an e2e step for the gate_runs append and the Pending/NotApplicable assertion. Refreshed the verbatim quote. | substantive |
| WP-M0-02 | forl-wp-m0-02-js9 | The qty-arm success criterion now covers the gate_runs append, the registered `:qty` arm and a missing ISA reading Pending (FE-41). Added an e2e step 6 that runs L-GATE/L-PRED. | marginal |
| BD-043 | forl-qty-tci | The stale "once BD-086 exists" became an append to `gate_runs.toml`, reached through BD-281. Added BD-086 under Inputs, via BD-281. Added BD-104 and the BD-123/133/139 children to Outputs. Added an e2e L-PRED step and refreshed the quote. Applied the T4_physics_1 request: the `UnitId` distinct-type note. | substantive |
| BD-044 | forl-vcf-dtu | Added BD-123.2 to Outputs. | marginal |
| BD-045 | forl-wire-fah | Added the split children, BD-058 and the indirect BD-086 DTO note to Outputs. Refreshed the quote (`JobBudgetDecl` text). | marginal |
| WP-M0-08 | forl-wp-m0-08-sk0 | Filled the §64.4 tier table (cadence, what failure blocks) and listed the §64.12 M0 subset. Arms are now defined as registered arms, not only `:M0`/`:M1`. Added INV-VV-06 902 and the Pending/NotApplicable rule, plus exact producer-ancestry wording, "never closed" and the meaning of `revision`. Added 715 OC and KILL-VV-FOOLED §67.3. Listed BD-086 deps and the BD-086 dependents held in `br` only, and the new P2 edges. | substantive |
| BD-061 | forl-c0isa-eec1 | Added BD-325.1 to Outputs. Stated that the `:C0` arm must be registered on G-SP-08's row and that the run goes to `gate_runs.toml`. | marginal |
| BD-086 | forl-vv-f8t8 | New edge to BD-032, with an Inputs bullet and a lead question about the write set. Other changes: <ul><li>Added INV-VV-06 902 and the Pending/NotApplicable rule.</li><li>Added "runs, not closes"; `revision` is FE-41's version; `configuration` carries ISA, path and worker.</li><li>gates.toml now covers every §70.17 index key (INV-RT-03, INT-AS-001, PD-nn:M0, GRD-PUB-*), with producer and permitted disposition.</li><li>Added the kind letter → `GateKind` map and the rule that arms must be registered (L-PRED).</li><li>`corpus_refs` fail closed.</li><li>Added the 715 sibling `study_parameter_undeclared` (forl-arena) and DTO guidance.</li><li>Listed all vv-mN beads.</li><li>Added the missing Outputs (BD-042, BD-281, BD-294, BD-295, held in `br` only; BD-102, BD-325.1–.3, later vv-mN).</li><li>Added 3 acceptance items, including the WK0 byte-identical import (G01-23), and 6 unit tests plus 2 e2e steps.</li><li>Replaced the stale "no code" OPEN with the 902 ruling.</li></ul> | structural |
| BD-087 | forl-live2-gn38 | Added the §67.3 cascade verbatim and which exits and vv-mN beads it binds. Added a liveness-pair registration seam for gates outside the WP (Guidance). Added tests `revoked_row_fails_every_citing_predicate` and `external_gate_pair_runs`. | substantive |
| BD-088 | forl-claimslint-h6zb | New edge to BD-093, with Inputs. Added INV-VV-06 Pending/NotApplicable → Ungated. Added a phase-registry section generator (Guidance; G05-Q5) parametrized by phase for BD-325, BD-326 and the vv-mN beads. Added BD-325.1–.3 to Outputs. Added 3 tests and an e2e step 6. | structural |
| BD-089 | forl-rg0-twde | The receipt carries `job_budget: JobBudgetDecl` (G02-44). Added BD-325.1–.3 to Outputs. | marginal |
| BD-091 | forl-intlint-h1hd | The stale note "plan does not name the digest algorithm" is marked superseded by G05-Q2. Added BD-325.1–.3 to Outputs. | marginal |
| BD-092 | forl-liclint-45jd | Added BD-325.1–.3 to Outputs. | marginal |
| BD-093 | forl-oracreg-iy6d | Added BD-088 (new edge), BD-300.1–.3 and BD-325.1–.3 to Outputs. Noted that `GateArmId` is §66.1's `ArmId`. | marginal |
| BD-293 | forl-numrec-y0gh | The stale default golden-set note is marked superseded by G05-Q7. | marginal |
| BD-296 | forl-rightsrec-yjzb | H1, the first acceptance item and the predicate quote now say (a)–(i) (post-P1 plan; G05-I1). The per-arm id guidance now requires gates.toml registration (L-PRED). Added BD-325.1–.3 to Outputs. Refreshed the quote. | substantive |
| BD-317 | forl-pdm0-uwwd | Added NotApplicable (the manifest excludes the K-factor slice, G05-Q8) versus Pending (the slice is listed but not or only partly installed), with a test. Added BD-325.2 (new edge) to Outputs. | substantive |
| BD-353 | forl-fxcorpus-0j39 | Added BD-325.1 (new edge) to Outputs. | marginal |
| WP-M0-10 | forl-wp-m0-10-sl9 | Title tag changed to "meta P-17; §41.8". Added notes: BD-295→BD-099 is held in `br` only; BD-325 deps include P1 BD-022/BD-037 and the P2 producer edges; the G05-Q5 registry file; BD-103→BD-060. Added INV-VV-06 Pending/NotApplicable and §67.3. e2e step 5 now runs per-code doc tests; step 6 now covers the gate_runs append, registry regeneration and L-GATE/L-PRED. | marginal |
| BD-099 | forl-fsimw-bqjt | Marked the BD-295 edge as held in `br` only (§72.1 order), with the bridge Pending/NotApplicable reading. Added BD-275.1–.4 to Outputs. Refreshed the quote. | marginal |
| BD-100 | forl-subpack-cmav | Added BD-248.1–.3 to Outputs. | marginal |
| BD-101 | forl-cli-x26s | Added BD-325.1–.3 to Outputs. | marginal |
| BD-101.1 | forl-wp-m0-10-sl9.1 | Added BD-084 (P1 G03-I21 edge) to Outputs. | marginal |
| BD-101.2 | forl-wp-m0-10-sl9.2 | The two stale "no code" notes are marked resolved by G05-Q4 (now in the §60.9 key table). | marginal |
| BD-101.3 | forl-wp-m0-10-sl9.3 | Applied the T7_surfaces_authority_2 request: added BD-223 to Outputs. | marginal |
| BD-102 | forl-teach-alyx | Title changed with `br update --title` and H1 changed to "Refusals that teach (meta P-17; §41.8)" (plan title). Refreshed the quote: one doc test per code with an installed raiser, keeping family grouping. Purpose, Scope, Design (a generated authoritative code list), AC items 1 and 4, liveness, tests (3 new), e2e, logging (`coverage.json`) and failure modes now work per code. The P-17 inconsistency is marked resolved (G05-I2). | substantive |
| BD-103 | forl-g-integ-0kwf | New edge to BD-060, with Inputs. Added BD-086 under Inputs, via BD-092 and BD-281. The Indeterminate rule is kept for a missing WPSR row. | structural |
| BD-325 | forl-vvm0-1cnf | The phase registry now lives only in the generated section of `forl-claims.json`; the withdrawn `phase_registry.toml` alternative is removed (binding G05-Q5). Other changes: <ul><li>The registry is a pure function of `gate_runs.toml`, and BD-104 re-derives it.</li><li>Exact §72.2 rule 6 ancestry wording, with integration-script Guidance.</li><li>Locks split into NotApplicable versus Pending.</li><li>Listed the children's P2 edges.</li><li>Added BD-326.1–.6 to Outputs.</li><li>Added 3 tests, including the wire-DTO round trip.</li><li>The stale "file not named" note is marked resolved.</li></ul> | substantive |
| BD-325.1 | forl-wp-m0-10-sl9.4 | New edges to BD-061 and BD-353. The Inputs "evidence read through upstream" line now names the real edges (G-NUM-01 is Observe only). Locked arms are split into NotApplicable and Pending, with an acceptance criteria change. Added 2 tests, one of them for producer ancestry, and an e2e L-GATE/L-PRED step. | structural |
| BD-325.2 | forl-wp-m0-10-sl9.5 | New edge to BD-317. Derived honest controls for RGR-06, RGR-07 and RGR-09, which the §64.5 rows do not name; they are marked Guidance and each has a test. The refusal log now includes 601 (both subcases) and 919. The stale close-reason "no code" note is marked resolved (G05-Q6). Added an e2e gate_runs/L-PRED step. | structural |
| BD-325.3 | forl-wp-m0-10-sl9.6 | Added the missing `refusal` log profile (602, 601). Added an e2e gate_runs/L-PRED step. | marginal |
| WP-M1-13 | forl-wp-m1-13-b5v | Filled the §64.4 tier table. Added INV-VV-06 Pending/NotApplicable and 902. Added the gate_runs and registered-arm rule and the G05-Q5 M1 registry section. Added KILL-VV-FOOLED at M1: the BD-207 route and §67.3, so no Green comes from a Revoked row at BD-326 or BD-213. | substantive |
| BD-206 | forl-rg2-aoh3 | Per-subcase guidance now uses the registered `:M1` arm with the subcase in scope; `:M1:<subcase>` would fail L-PRED. Added the Pending/NotApplicable reading, including a G05-Q8 note. Added BD-326.1–.6 to Outputs, 2 tests and an e2e gate_runs/L-PRED step. | substantive |
| BD-207 | forl-verify-8bvt | Refreshed the quote: "and the harmless edit passes", the G05-I5 erratum now in the plan. The plan inconsistency is marked resolved. Added test `false_acceptance_routes_kill_vv_fooled` (planted weakened verifier → BD-087 Fired and rows Revoked; honest → 607, NotFired). Applied the T7_surfaces_authority_2 request: added BD-286 to Outputs. | substantive |

## Beads left unchanged

- **BD-090 (forl-detcls-xlte).**
  - Inputs list BD-086 directly, and Outputs are complete against `br` dependents.
  - Its `gate` and `refusal` logging fields are complete.
  - The verbatim quote matches the plan.
  - It has no stale OPEN notes and no arm-id or `gate_runs` drift.
- **BD-098 (forl-mdbman-5grk).**
  - It is a manifest bead with no gate key of its own: G-SUB-PACK is BD-100's and G-M0-INTEGRITY is BD-103's.
  - Inputs and Outputs are complete, the 915/505/506 distinctions match FE-06, logging is complete and the quote matches.

## Requests

**Applied from `logs/P2_requests.md`.** Each row is marked `APPLIED T1_substrate_vv_exits_2`.
- lead, the BD-086 Inputs row: BD-042, BD-281, BD-294 and BD-295, plus the BD-295→BD-099 note. BD-043 reaches BD-086 through BD-281 and says so.
- lead, the verbatim-quote row: BD-043, BD-045, BD-099, BD-102, BD-207, BD-281, BD-295 and BD-296 were refreshed. All other refs already matched `plan_tool.py card`.
- T4_physics_1 → BD-043 (the `UnitId` distinct-type note).
- T7_surfaces_authority_2 → BD-101.3 (BD-223 output).
- T7_surfaces_authority_2 → BD-207 (BD-286 output).

**Appended for beads outside the slice.**
- Exits BD-104, BD-213, BD-242, BD-259, BD-268, BD-274 and BD-288, plus BD-235 when activated:
  - the §67.3 KILL-VV-FOOLED override;
  - INV-VV-06 Pending versus NotApplicable;
  - predicates over `gate_runs.toml`, never closed status.
- BD-104: re-derive the M0 registry section at the exit revision, and join `G-SUB-RESOLVE:qty`.
- BD-326:
  - delete the withdrawn `phase_registry.toml` alternative (binding G05-Q5);
  - add the gate_runs append and registered arms, lint 6, L-GATE/L-PRED, Pending/NotApplicable and §67.3.
- vv-mN beads BD-330, BD-333, BD-334, BD-336 and BD-337:
  - the generated registry section through BD-088's generator;
  - lint 6, gate_runs and L-GATE/L-PRED;
  - Pending/NotApplicable, ancestry, "closed is not a pass" and §67.3.
- BD-032: add BD-086 to Outputs (new edge).
- BD-060: add BD-103 to Outputs (new edge).

## Plan errors (quoted)

1. **BD-086 dependencies.** The §72.7 BD-086 row gives "BD-023, BD-031" as BD-086's dependencies. §65.2 says `forl-claims.json` is "loaded through forl-registry's byte-in/typed-out parser (FE-02)", and §60.9 names "forl-registry (relayed by the loader)" as the raiser of 902 `registry_load_rejected`. The plan row omits BD-032. It was added in `br` only.
2. **Honest controls for three gates.** §64.5 rows "G-VV-RGR-06 | M0 | INV-VV-01 liveness (§64.3) | a weakened gate that admits PD-08 flips its rows `Ungated` at M0; …", "G-VV-RGR-07 | … | PASS written before the pin is in the lock" and "G-VV-RGR-09 | … | `SRC:ASY-04` into a fitter; `xtask` over budget" each name only planted cases. INV-VV-01 (§64.3) requires "an honest control that passes" for every gate. BD-325.2 derives them and marks them Guidance.
3. **KILL-VV-FOOLED after M0.** §67.2 scopes KILL-VV-FOOLED to "M0 onward (all admitted gates and verifier bundles)", and §67.3 says it "overrides everything: no promotion, board or release proceeds on a revoked row". The §70.17 kill index lists only "KILL-VV-FOOLED | M0 | BD-087". No M1–M6 exit inventory records the decision.
4. **BD-103 and BD-060.** The §72.7 BD-103 row's dependencies (BD-074, BD-062, BD-098, BD-092, BD-281) omit BD-060, whose calendars G-M0-INTEGRITY's holiday-shift arm uses. That conflicts with §72.2 rule 6 ("each declared producer or named prerequisite [must] be an ancestor"). The edge was added in `br` only.

## Questions for the lead

1. **Write set for the registry schemas.** BD-086 writes the typed schemas for `gates.toml`, `gate_runs.toml` and the claim rows. §65.2 and §60.9 put the parser and the 902 raiser in forl-registry, but WP-M0-08's owner set is forl-vv and xtask (§71.2 rule 1). Should the schemas live in forl-registry, which needs a WP-M0-08 header amendment, or in forl-vv over BD-032's public bytes-in API? Until you rule, BD-086 says forl-vv over BD-032's API.
2. **Recording KILL-VV-FOOLED after M0.** Which exit records the KILL-VV-FOOLED decision after M0 (see plan error 3)? The P2 requests ask every exit to cite BD-087's current decision for its phase scope as a predicate term. Should §70.17 list KILL-VV-FOOLED at M1–M6 as well?
3. **Arms that are not registered.** Several stage-2 descriptions used ids that §70.17 and gates.toml do not register: `<arm>:<isa>`, `:direct:<isa>`, `:a`…`:i` and per-subcase arms. P2 normalized them to the registered arm (or `None`), with ISA, path and subcase in `configuration` or `scope`, and L-PRED rejects any other arm id (BD-086). If you would rather register per-ISA or per-clause sub-arms in gates.toml, BD-086's row set and the producer beads need a matching change.
4. **G-SP-08's `:C0` arm.** The §70.17 exit inventory names "the C0 arm of G-SP-08" (BD-061), but the gate-to-producer index has no G-SP-08 row at M0. BD-061 and BD-086 now say `:C0` must be registered on G-SP-08's row. Please confirm, or name the canonical key.
5. **WP-M0-08 producer index.** The M0 gate-to-producer index does not list BD-061, BD-089, BD-091, BD-092 or BD-093 as producers; BD-325 records their keys. Does the index intend that only BD-325 is the producer of the 21 Crosscheck keys? If so, the new BD-325.1 → BD-061 and BD-325.1 → BD-353 edges stand as producer-ancestry edges for its inputs.

## Checks

- `python3 planning/beads_conversion/check_br.py --ids <40 refs>`: errors 0. Descriptions checked 36, failing 0; the 4 epics are not description-checked. The new warnings are only "extra blocking edge" for the P2 edges.
- `br dep cycles --json`: `{"cycles":[],"count":0,...}`.
- Verbatim quotes: all 29 non-epic plan beads match `plan_tool.py card`.
- The §72.3 logging-profile field check (whitespace-normalized) passes for every slice bead after the BD-281.1 fix.
