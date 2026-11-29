# P2 polish log · T4_physics_1

Theme: physics consistency from M0 to M6 across the material layer (forl-basis, forl-stream, forl-balance, the FE-35
kernel), assays and contaminants (forl-assay, the matdb `assay` feature), the thermo bridge, unit operations
(forl-unitops cards), the flowsheet and emissions, and the gate beads that test them. The work was checked against the
M4 integrity consumer (BD-260) and the M6 DAE lane (BD-277).

Reviewed 48 beads (WP-M0-04, WP-M1-01 and WP-M1-02 with every child) and changed 32: 2 structural, 17 substantive and
13 marginal. The new description texts are in `planning/beads_conversion/desc_P2/<ref>.md`. Every write used
`--if-unchanged` against the `updated_at` read at the start, and none conflicted. Two blocking edges were added, and
`br dep cycles --json` is empty afterwards. `check_br.py --ids <48 refs>` reports 0 errors, with 45 descriptions
checked and 0 failing. A re-check shows that every plan bead in the slice now quotes its current §72.7 acceptance.

## Requests file

- **Lead row on BD-086 and the `br`-only edges.** Applied and marked `APPLIED T4_physics_1`. BD-058, BD-290 and BD-291
  now list BD-086 (`registries/gates.toml`, `registries/gate_runs.toml` and the `VvClaimRow` schema) and say that the
  edge is held in `br` only, quoting §72.2 "Bead-level edges held in `br` only". BD-059 says the same of BD-083.
- **Generic row on stale acceptance quotes.** Applied and marked. BD-055, BD-057, BD-107 and BD-109 had stale quotes.
  Each quote and its matching acceptance item were refreshed, and every P1 addition was kept. The other 44 quotes in
  the slice already matched.
- **Rows appended for outside beads.**
  - BD-029: the S0 home for `UnitId`, `UnitCardId` and `Rung`.
  - BD-043: keep `Quantity`'s measurement-unit `UnitId` distinct from the process-unit `UnitId`.
- No other slice filed a request against this slice.

## Structural changes

- `br dep add forl-assay-xayk forl-stoich-wz9`: BD-105 now depends on BD-376.
- `br dep add forl-thermo-3sd3 forl-stoich-wz9`: BD-109 now depends on BD-376.

**Why the edges were needed.** No M1 bead had the FE-35 kernel as an ancestor. Assay cutting, the thermo bridge, every
unit card and the flowsheet all consume it, and seven descriptions already claimed "transitively BD-376": BD-111,
BD-113, BD-114, BD-115, BD-116, BD-117.1 and BD-119. Those claims were false. M1 beads could become ready before the
kernel closed, because no edge forces M0 exit first.

**What each bead consumes.**

| Bead | Consumed from BD-376 |
|---|---|
| BD-105 | The injected apportioner and `ApportionmentReceipt` for exact per-element cutting closure; the layout and the `ComponentIx` tie order |
| BD-109 | The layout digest for the 917 guard; the injected apportioner for flash projections; Nξ for the ER (e) offsets |

**Effect on the graph.** Both edges point to an earlier work package and invert nothing. They are not in the §72.7
cells, so they are held in `br` only. With them, every transitive BD-376 claim in WP-M1-02 is true; this was
verified on a fresh graph dump.

## Changed beads

| Ref | br id | Change | Class |
|---|---|---|---|
| WP-M0-04 | forl-wp-m0-04-x9h | τ wording changed to share ≥ τ_ret. Refusal list completed: 105 `extent_drives_species_negative`, 109 key and subcases, 916, 917 `isomer_class_kind_mismatch`, 304 `freeze_without_ruling` and `key_class_not_durable`, and the forl-basis raise sites. Injected-interface split stated. Success Criteria and acceptance changed to §66.3's INV-SP-01/03/05/13. Outside consumers now include BD-105 and BD-109. | substantive |
| BD-052 | forl-basis-4om | Superseded `exact_split` Guidance withdrawn (the differential test is kept). Guidance trait signature with caller-ordered `u32` tie ordinals, so the trait is declared before `ComponentIx` exists. The 102 subcase is now produced by the injected impl and returned unchanged. Layering and claim-edge questions resolved. | substantive |
| BD-053 | forl-isomer-c3z | Header, design and failure modes changed to the post-erratum §60.9 911–914 owner cell and fix strings. The tests assert §60.9's strings. Refusal-owner question resolved. | substantive |
| BD-054 | forl-stream-6tr | Durability names BD-059's 304 `freeze_without_ruling`. Layering and order questions resolved (G03-Q5/I8/I11). `StepReceipt` home question added (§60.3 versus §16.2). | marginal |
| BD-055 | forl-origin-1sx | Title changed to the plan's "spill at or above τ_ret". Acceptance item and quote refreshed to the post-P1 text. Wording question resolved. The spine FE-01 residue is noted. | marginal |
| BD-056 | forl-balance-1fy | Exit-code question resolved (errata S2 21 and S3 E6 applied). New question for the lead, with Guidance, on the M0 home of `UnitId`, `UnitCardId` and `Rung`, which `ClosureReceipt` needs; also notes the `UnitId` name clash with §57.4. | substantive |
| BD-057 | forl-rxn-01b | Quote and acceptance changed to "every reaction card present at the M0 close (and from M1 every `unit_cards.toml` row)". New acceptance item from the plan: the F-TOOL certificate and FORL's recomputation must agree. Guidance on `CardClosureCert` content. e2e steps 6–7 added (`unit_cards.toml` re-run; F-TOOL disagreement). Three stale questions resolved. | substantive |
| BD-058 | forl-c0prop-9pn | Predicate quote, acceptance and §13.10 line changed to INV-SP-01/03/05/13 (S3 E33 applied). The I16 note now records that the erratum is applied. BD-086 marked as held in `br` only, with what is consumed. Input line changed to "spill at or above τ_ret". Guidance for a `gate` line per arm. Stale inconsistency note resolved. | substantive |
| BD-059 | forl-ssfreeze-o4q | BD-083 edge marked as held in `br` only (§72.2), with the `KeyClass` it consumes. | marginal |
| BD-060 | forl-clock-7oz | 109 now uses its §60.9 row key `clock_finer_than_physics`, with its fix. Subcases `non_integral_period` and `sim_time_overflow` are raised by forl-types, with their fixes, in design, acceptance, tests, e2e and failure modes. A new e2e assertion covers `clock_finer_than_physics`. Stale "trigger not named" Guidance replaced. The 944 share with flowsheet and the M6 BD-277.2 seam are noted. | substantive |
| BD-290 | forl-qtyrec-vd1 | BD-086 marked as held in `br` only, with what is consumed (registries and `VvClaimRow`). | marginal |
| BD-291 | forl-timerec-0oq | BD-086 marked as held in `br` only. The 109 subcase keys and fixes are in design, acceptance, tests, e2e and failure modes, and the row key is scoped to BD-060's test. | substantive |
| BD-376 | forl-stoich-wz9 | Refusal contract now has owners, raise sites and fixes, plus 105 `extent_drives_species_negative` and 917 `isomer_class_kind_mismatch`. The BD-052 input now says "injected". New consumers BD-105 and BD-109, and through them BD-111 and the unit cards. Layering, graph and 917-owner questions resolved. | substantive |
| BD-376.1 | forl-stoich-1-b05t | forl-basis added to the 917 owners. Stale "no code" failure mode and questions resolved. Consumers BD-054, BD-105, BD-109, BD-098 and BD-106 added. | marginal |
| BD-376.2 | forl-stoich-2-g3g1 | Superseded Guidance labelled as such. Guidance on how the impl wraps `apportion` (tie ordinals; receipt kept in forl-balance). Injected M1 callers named. Layering question resolved. | marginal |
| BD-376.3 | forl-stoich-3-zmq0 | Design used to say "no dedicated code"; it now names 105 `extent_drives_species_negative`, matching the failure modes. Guidance on `ConservationProof` content. Note on `UnitCardId` at M0. Two stale questions resolved. | substantive |
| WP-M1-01 | forl-wp-m1-01-8cm | Order of work and critical path include BD-376 (P2 edges). The one-implementation injection rule is stated for forl-assay and thermo-bridge. | substantive |
| BD-105 | forl-assay-xayk | New BD-376 dependency, with what is consumed. Cutting takes the injected apportioner. New 102 `apportionment_domain_exceeded` failure mode. New tests `cut_uses_injected_apportioner` and `cut_domain_refuses_102`, and e2e step 5. CONTRACT refusal list and refusal log extended. | structural |
| BD-106 | forl-mdbassay-piel | forl-matdb's M1 raise sites for 917 `lump_bound_as_molecule` and `isomer_class_kind_mismatch` were unclaimed by any bead. They are now in failure modes, with test `matdb_917_subcases_m1`, and the input traces the BD-376.1 layout. | substantive |
| BD-107 | forl-contam-wl18 | Acceptance item and quote refreshed with the TOY §15.6 clause. Stale plan-gap question resolved. Raise sites and fix added for the 102 subcase. Input notes the injected apportioner. | substantive |
| BD-109 | forl-thermo-3sd3 | New BD-376 dependency, with what is consumed. BD-054 input corrected (the layout is BD-376.1). Injection of the apportioner stated, and `exact_projection` gains a differential run. 917 raise site noted. Quote changed to "(meta P-15; §14.11, §55)". Stale P-15 question resolved. | structural |
| BD-327 | forl-packm1-atll | Stale PK-9 "plan inconsistency" note resolved: §54.8 now reads "per promoted family (fixtures; §66.2)". | marginal |
| WP-M1-02 | forl-wp-m1-02-0yy | "IntegrityFault … exits 8" corrected to 101–103, exit 3 (§60.9). Order of work notes the FE-35 kernel arriving through BD-105 and BD-109. | substantive |
| BD-111 | forl-unitops-2e00 | Transitive M0 inputs are now real graph ancestors. M6 BD-277 seam added. Stale exit-8 question resolved. New questions for the lead on the `StepReceipt` home and on the M0 identifier types, with Guidance. | substantive |
| BD-113 | forl-u-fcc-jr5z | False "transitively BD-112" claim corrected: VGO fixtures are data, not an edge. | marginal |
| BD-115 | forl-u-ref-vj0q | Three stale "plan inconsistency" items replaced by the applied G06-I11, I12 and I13 resolutions (§14.12, §64.7). | marginal |
| BD-116 | forl-u-cok-me05 | 109 changed to its row key and subcases, with fixes, in background, test and failure modes. The stale open question that told implementers not to add the edge now cites the S3 ruling (the BD-060 edge exists). | substantive |
| BD-121 | forl-emis-3b0i | False transitive claim (BD-113, BD-117, BD-118 are not ancestors) replaced by the real L0 path, with the L1 cards marked as entering through BD-302. Risk line aligned with the S3 ruling (`RuleEditionId` is a forl-claim id kind). | substantive |
| BD-300 | forl-cardoracles-xtj6 | Two stale open questions resolved: the §64.7 bucket (E8 applied) and the edges to BD-118 and BD-120 (they exist). | marginal |
| BD-300.1 | forl-cardoracles-1-0s84 | Stale §64.7 bucket statement changed to the applied text. | marginal |
| BD-300.2 | forl-cardoracles-2-b5zd | Inputs list BD-118, the blocking edge the S3 ruling added. | marginal |
| BD-300.3 | forl-cardoracles-3-qwtn | Inputs list BD-120 (S3 ruling edge). Stale "no edge" risk line corrected. | marginal |

## Reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-108 | forl-layera-46ql | Inputs and outputs, rights gates (509, 508, 914) and tests match the plan card; no stale rulings. |
| BD-110 | forl-g-thermo-rv2g | The predicate (T-1..T-11 phasing, ORC-18 `SourceVerified` at M1), KILL-FLG-02 and the scoped verdict match §66.2, §67.2 and §70.17. |
| BD-140 | forl-gymc-j7ly | Gym contract; it consumes no physics; outputs match the WP fan-out; no stale items. |
| BD-112 | forl-u-cdu-d65r | Integration over the children is consistent; its BD-107 and BD-111 inputs are right; its scope note matches §16.2.8. |
| BD-112.1 | forl-u-cdu-1-vg41 | Desalter salt split and organic Cl agree with BD-107 and §14.8; refusals are complete. |
| BD-112.2 | forl-u-cdu-2-laiu | FI kernels with exact endpoints; TAN by cut from BD-107; no stale items. |
| BD-112.3 | forl-u-cdu-3-d801 | Gas plants; inputs and outputs are consistent. |
| BD-114 | forl-u-ht-ytbg | Its "transitively BD-376" claim is now true; `SRefractory` and the conservative maps come from BD-052. |
| BD-117 | forl-u-h2s-3miy | Integration over its children; the TGTU tear is deferred to BD-120 as Guidance. |
| BD-117.1 | forl-u-h2s-1-mbs5 | FX-EDR-20 SMR arm; its transitive BD-376 and BD-109 claims are now true. |
| BD-117.2 | forl-u-h2s-2-ail4 | Sulfur chain; OPEN-PS-06 default kept. |
| BD-118 | forl-u-util-381l | Integration over its children; the H₂ header is assigned to BD-117.1 and consistent with it. |
| BD-118.1 | forl-u-util-1-jvy1 | Fuel gas and flare; HHV/LHV are [U] until §55.3 pins them, consistent with BD-109. |
| BD-118.2 | forl-u-util-2-lbwx | Steam, power, cooling water and wastewater; 103, 110 and 605 refusals consistent. |
| BD-119 | forl-u-l0-k5tg | Its transitive BD-054, BD-056 and BD-376 claims are now true; disclosed-L0 labelling matches §16.2.8. |
| BD-120 | forl-flow-3p9q | Deps BD-119 and BD-056 are right; it lists the M6 DAE lane (BD-277, 941–944) and §19.11. |

## Plan errors found (reported; the plan is not edited)

1. **`StepReceipt` home.** §60.3's forl-stream row reads "`StreamState`, `OriginVec`, n-ary merge and split,
   `StepReceipt`". §16.2 defines `pub struct StepReceipt` in the unit contract, returned by `UnitKernel::step` and
   carrying `rung`, `mv_clipped` and `envelope_breaches: Vec<PassportId>`. BD-111 builds it.
2. **`UnitId` names two types.** §57.4 has "pub struct Quantity<D: Dim, B: BasisTag> { value: f64, unit: UnitId, … }",
   a unit of measure. §16.2 has "A unit instance is `UnitId` = `<site_uid>/<KIND>-<n>`", which §13.3 and §7.2 also use.
3. **M0 ids with no M0 home.** §13.3 `ClosureReceipt` is "forl-balance (K, M0)" and has
   "pub unit: UnitId, … pub rung: Rung, pub card: UnitCardId". §14.13 `StoichMatrix` has "pub card: UnitCardId". The
   only stated grammar for these ids is in §16.2's M1 unit contract (forl-unitops, K3), and §60.2 forbids K2 → K3.
4. **Raise sites for the apportionment subcase.**
   - §14.13 says: "K0 and K1 callers (forl-basis, forl-stream) receive them by injection and raise the §60.9
     subcases".
   - §60.9's `apportionment_domain_exceeded` row names "forl-stream, forl-balance" and leaves out forl-basis.
   - §14.13 also leaves out forl-assay (K1, cutting) and forl-thermo-bridge (deps `stream, basis`). Both need the same
     injected apportioner.
5. **Missing §72.7 dependencies.** The §72.7 "Depends on" cells for BD-105 ("BD-052, BD-046") and BD-109 ("BD-054,
   BD-052, BD-281") omit BD-376, the FE-35 kernel. Both beads consume it, so P2 holds those edges in `br`.
6. **FE-01 wording.** Spine FE-01 still reads "every origin above τ is retained", while §72.7 BD-055 now reads "every
   origin with share ≥ τ_ret is retained … (an origin at exactly τ_ret is retained)" (G03-I14).
7. **Reformer L2 projection.** §13.4's reformer row still reads "Smith 4-reaction on P/N/A projected from `mths-n-v1`
   (ORC-23)" with no phase qualifier. §14.12 now says the M1 L2 Smith card is "never MTHS-projected".

## Questions for the lead

1. **`StepReceipt` home.** Which is right: a §60.3 erratum moving `StepReceipt` to the forl-unitops row, or a reduced
   forl-stream receipt that forl-unitops wraps? BD-111 builds it in forl-unitops for now, and BD-054 does not define
   it.
2. **Identifier types at M0.** May `UnitId`, `UnitCardId` and `Rung` be S0 id types in forl-types (BD-029), so
   forl-balance (K2, M0) and forl-claim (K0) can name them? BD-111 would keep their grammar, registry rows and tests.
   The measurement-unit `UnitId` of §57.4 should be renamed or module-qualified. BD-056 and BD-111 carry this as
   Guidance, and requests were filed for BD-029 and BD-043.
3. **Injected callers and raise sites.** Should §14.13's sentence name forl-assay and forl-thermo-bridge as injected
   callers too? Should §60.9's `apportionment_domain_exceeded` owner cell add forl-basis, or should §14.13 say that K0
   returns the refusal unchanged? The beads currently say forl-basis returns the implementation's refusal unchanged.
4. **INV-SP-13 in G-SP-01:M0 (confirm).** Ruling G03-I16 recorded INV-SP-13 as its own arm because §66.3 then omitted
   it, and it proposed the erratum that S3 E33 has now applied. BD-058 now treats INV-SP-13 as a §66.3 predicate term
   and still reports each invariant on its own line. Please confirm that this reading is right.
5. **Edges to BD-376.** Should the two new edges (BD-105 → BD-376, BD-109 → BD-376) go into the §72.7 cells, which
   would invert nothing, or into §72.2's "held in `br` only" paragraph?
