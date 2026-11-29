# Stage 2 log · G03

Group G03: WP-M0-03 (Retain M0: claims and M0-FORECAST), WP-M0-04 (Cutpoint and Tieout core), WP-M0-07 (Warrant M0:
invariants and key custody), WP-M0-11 (M0 exit). 26 plan beads and 4 WP epics elaborated in plan order; BD-376 split
into 3 children. Final check: `check_br.py --ids <26 BD ids + BD-376.1..3>` → errors 0, descriptions checked 29,
failing 0; `br dep cycles` count 0; `br lint` clean on the 4 WP epics.

## Per bead

Format: BD id · br id · non-empty lines · children · structural changes.

### WP-M0-03 (forl-wp-m0-03-p4p) · epic 111 lines
- BD-046 · forl-claim-gg2 · 267 · none · none
- BD-047 · forl-nl-g1j · 211 · none · none
- BD-048 · forl-rights-seh · 191 · none · none
- BD-049 · forl-freg-5ou · 206 · none · none
- BD-050 · forl-g-fcst-uja · 209 · none · none (gate bead, G-M0-FORECAST)
- BD-051 · forl-imported-v80 · 214 · none · none

### WP-M0-04 (forl-wp-m0-04-x9h) · epic 122 lines
- BD-052 · forl-basis-4om · 218 · none · none
- BD-053 · forl-isomer-c3z · 159 · none · none
- BD-054 · forl-stream-6tr · 192 · none · none
- BD-055 · forl-origin-1sx · 163 · none · none
- BD-056 · forl-balance-1fy · 174 · none · none
- BD-376 · forl-stoich-wz9 · 185 · 3 children · split (non-epic convention: BD-376 stays a task and is the
  integration step with the plan acceptance; it blocks on all three children)
  - BD-376.1 · forl-stoich-1-b05t · 118 · `ComponentKind` and the canonical `ComponentLayout` in forl-basis, with the
    lump-binding guard (FE-35; EDR PH-02)
  - BD-376.2 · forl-stoich-2-g3g1 · 130 · exact integer apportioner and `ApportionmentReceipt` in forl-balance
    (FE-35; EDR PH-01, C08; FX-EDR-02); blocks on .1
  - BD-376.3 · forl-stoich-3-zmq0 · 131 · `StoichMatrix` with exact A·N = 0 at card load, `ReactionExtent`
    Δn = Nξ and `RealizabilityCheck` in forl-balance (FE-35; EDR PH-03; FX-EDR-20); blocks on .2
  - Each child: parent-child → forl-wp-m0-04-x9h; blocks → BD-052, BD-054, BD-056 (the parent's plan deps); labels
    copied from the parent. Reason for the split: two crates (forl-basis K0, forl-balance K2) and three separable
    deliverables.
- BD-057 · forl-rxn-01b · 149 · none · none
- BD-058 · forl-c0prop-9pn · 271 · none · added blocks BD-058 → BD-376 and BD-058 → BD-045 (reasons below)
- BD-290 · forl-qtyrec-vd1 · 198 · none · none (gate bead, G-QTY-01)
- BD-059 · forl-ssfreeze-o4q · 185 · none · added blocks BD-059 → BD-034 and label `crate:forl-store`
- BD-060 · forl-clock-7oz · 215 · none · added blocks BD-060 → BD-032 and label `crate:forl-registry`
- BD-291 · forl-timerec-0oq · 149 · none · none (gate bead, G-TIME-01)

### WP-M0-07 (forl-wp-m0-07-0ct) · epic 106 lines
- BD-079 · forl-dcreg-j6e · 325 · none · none. It covers all 27 class rows of §44.6, the 27 act rows of §44.7 and the
  controls of §44.8. Not split: one crate plus two data files is one focused session.
- BD-080 · forl-war-si3 · 233 · none · added blocks BD-080 → BD-025
- BD-081 · forl-a2tok-e1j · 180 · none · none
- BD-082 · forl-otb-27b · 139 · none · none
- BD-083 · forl-signer-i9a · 161 · none · none
- BD-084 · forl-g-war01-luq · 172 · none · added blocks BD-084 → BD-083 (gate bead, G-WAR-01 / `G-WAR-01:M0`)
- BD-085 · forl-g-war02-bfz · 141 · none · none (gate bead, G-WAR-02; exit verdict rule `scoped`)

### WP-M0-11 (forl-wp-m0-11-c6e) · epic 82 lines
- BD-104 · forl-m0exit-rgx8 · 385 · none · none. It reproduces verbatim the §70.4 table (Ships, Exit gates,
  Kills → fallbacks, Crates and features, Seats and classes, Refiner grounding), the spike paragraph and the full
  §70.17 M0 exit inventory (31 producers plus observed BD-077). It decides KILL-M0-1 with the registered disjunction.

## Extra blocking edges added (no plan edge removed or redirected)

1. BD-058 → BD-376 (forl-stoich-wz9). BD-058's acceptance says "Liveness is defined in §14.5". §14.5 requires that "a
   planted f64-quota apportioner (FX-EDR-02) and a card with A·N ≠ 0 (FX-EDR-20)" fail and that A·N = 0 and
   `RealizabilityCheck` hold at each step. All of these come from BD-376's kernel, which is not a plan ancestor of
   BD-058. Note for the lead: this edge brings the FE-35 kernel forward into G-SP-01's M0 arm. The plan already puts
   the kernel at M0 (§14.12, §14.13).
2. BD-058 → BD-045 (forl-wire-fah). BD-058 carries the `receipt` profile, a `forl.receipt.v1` record that BD-045
   defines and that is not a plan ancestor.
3. BD-059 → BD-034 (forl-store-tpn). BD-059's guards refuse "a schema freeze, a production conserved-column table
   and an admitted receipt carrying a C0 ledger", and all three live in forl-store.
4. BD-060 → BD-032 (forl-registry-lrm). BD-032 names "BD-060 (calendars and priority)" as an initial schema owner
   under its bytes-in contract (§60.7 registries `calendars (BD-060)`, `priority (BD-060)`).
5. BD-080 → BD-025 (forl-deny-fdz). The plan tests INV-WAR-5 with the `check-deps` ban list that BD-025 provides.
6. BD-084 → BD-083 (forl-signer-i9a). INV-WAR-7's test is "signer unreachable from agent binaries", and under
   INV-VV-06 no gate may precede the slice it tests.
7. BD-376 → BD-376.1, BD-376.2, BD-376.3: split edges (integration step blocks on its children).

## Plan inconsistencies found (reported, not fixed)

### Retain (WP-M0-03)
- BD-051 acceptance: "Imported values enter as `Reported` with source". The plan has no `Reported` evidence class:
  §7.4, §8.1 and §12 make every import enter as `Assertion`. The wording is kept verbatim and implemented as
  `Assertion{origin}`.
- BD-047 acceptance: "`ArchetypeSimulated` value relabelled `Observed`". FE-23 has no bare `Observed` lane. It is
  read as a relabel to a `PublicObserved` `Observation`.
- §47.2: `derive` "refuses 509 … by a share-alike conflict (§49.3 rule 3)". §7.6, §49.3 rule 3 and BD-048's
  acceptance give 508 on publish or pack. 508 is followed.
- BD-014 acceptance: "Each registration carries an RFC 3161 token and a public commit hash". That is the
  `SingleTsaPlusGit` shape, which §52.4 and OPEN-DEL-01 say never counts, while BD-015 requires two receipts. BD-049
  migrates whatever WK0 holds and labels each record's `timestamp_policy`.
- Refusal owners vs where codes are raised. §60.9 gives 301–313 to warrant and warrantd, yet the Retain guards
  GRD-RET-WALL and GRD-RET-IMPORT raise 301 and 313. Code 202 is owned by forl-public but raised by GRD-RET-LANE. The
  213 subcases are "raised by forl-calib" (M1), and the 510 `registration` subcase belongs to forl-observe (M1), yet
  both are needed at M0. In each case the bead emits the registry row and does not redefine it.
- §52.4 declares `ForecastQuestion` under "forl-public (registration, M0)", while §10.2, §66.3 and the WP header put
  registrations in claim + store.
- No refusal code is named for an empty `LaneSet` (§7.5) or for an announcement-lifecycle violation (§12.5).

### Cutpoint and Tieout (WP-M0-04)
- Apportioner layering. §60.3 and §14.13 put the apportioner and `RealizabilityCheck` in forl-balance (K2). §14.11
  requires prolongation in forl-basis (K0) to use "§14.13's exact rule", and §60.9 lists `apportionment_domain_exceeded`
  and `molecular_realizability_failed` as raised by forl-stream (K1), which cannot import K2. The bead proposes one
  pure routine callable from the lower layers, with a differential test in BD-376.2, under Guidance.
- §16.2's StepReceipt: "else IntegrityFault → exit 8". §60.9 and §13.11 give 101–103 exit 3. §60.9 is followed.
- BD-057 ("An unbalanced reaction card refuses at load") and BD-376 ("A·N = 0 is checked exactly at card load")
  overlap, with no edge between them. BD-057 is scoped to the check over all participants of a card, and the
  species-matrix computation is shared.
- `StreamState` (BD-054) holds columns typed by `ComponentLayout`, which BD-376 delivers later in the graph. Default:
  lay StreamState out on BD-052's census and re-key it on the layout digest when BD-376 lands. The schema is not yet
  durable.
- §60.3 gives forl-basis the deps "types, qty", but BD-052 depends on BD-046 (forl-claim).
- §60.9 rows 911 and 914 name forl-matdb as owner, but BD-053 sits in forl-basis. Row 917 names forl-matdb and
  thermo-bridge, but the M0 guard sits in the layout.
- BD-055 acceptance says "every origin above τ"; INV-SP-14 and §14.7 say share ≥ τ_ret. ≥ is used.
- App. F.1 says "defined-species set S (about 26)" and lists Cl among the whole-stream traces. §14.3 gives 23 defined
  species and 6 lumps, and §14.8 puts organic Cl on each pseudo-component. §14.3 and §14.8 are used.
- §13.10 says "INV-SP-01/03/05/13 green" while §66.3 says "INV-SP-01/03/05". BD-058 checks all four.
- §57.9's G-TIME-01 arms list only "Refusal tests for a non-integral `ClockDecl`", while §66.9 and BD-291's
  acceptance add "`SimTimeNs` overflow refused (109)". BD-291 tests both.
- §57.4: "`EventKey` … // total order (§57.6)", but the order is defined in §25.4. BD-060 cites §25.4.
- Not an error: FE-31 gives "~7.24 years" and W-QTY-4 "≈ 7.19 years". App. F.2 explains the difference by the inputs
  used, and both are stated with their inputs.

### Warrant (WP-M0-07)
- §60.9 lists the Authority codes only as "301–313 | info_wall … unadjudicated_imported_text (R1 order)". The keys
  of 302, 305–310, 312 and 406 are never spelled out, and 308 has no stated meaning. Each code is described by its
  `check()` meaning from §44.3.
- §44.10 has INV-WAR-1's lint flag literals "outside `forl-surface`", but forl-surface first ships at M1. At M0 the
  forl-warrant renderer is the single emitter.
- §23.10 puts "`ReviewCapacity` and refusal 311 in Warrant" at M0; §44.10 puts INV-WAR-9 (311 at enqueue) at M1. The
  row and the type are registered at M0, and enforcement is left to BD-309.
- §44.7 uses a "[S]" marker ("API RP 755 limits [S]", "NI 52-109 [S]", "third-party verification [S]") that §0.1
  does not define. It is kept verbatim.
- §44.7's act jurisdictions (`all`, `US`, `US-CA`, `CA`, `CA-federal`, `per carrier`) differ from the class
  jurisdiction set (US-federal, US-CA, CA-federal, provinces). Both are kept verbatim and not mapped onto each other.
- §44.7's "Classes" column uses selectors ("promotions", "every E-lane class", "every P-lane class", "every A2
  class", "all"). They are handled as typed selectors, so the unknown-class load check does not misfire.
- These act rows have no explicit delegation value: HA-GHGRP-CERT, HA-RFS-COMPLIANCE ("designee [U]"),
  HA-LCFS-CFR-REPORT, HA-GRANT-SIGN, HA-RATIFY and HA-STOP-WORK. Under Guidance they encode the most restrictive
  value and keep the [U].
- The §66.3 G-WAR-01 predicate has no A2-token term, but BD-084 depends on BD-081. The token evidence is recorded as
  a diagnostic arm, not a predicate term.
- No FORL-REF code is given for a registry-load failure, a failed signer presence step or a refused production-key
  request. They stay typed errors (Guidance).

### M0 exit (WP-M0-11)
- §72.3's `wip` profile lists "closes, ahead closes, exempt closes, share". §70.2 rule 2 and FE-41 (EDR C13) compute
  the share on active allocation and make close counts a diagnostic column only. BD-104 logs every profile field and
  computes the share as §70.2 rule 2 says.
- §67.1 requires a statistical kill to declare its operating characteristic, but KILL-M0-1's §67.2 row declares
  none. BD-104 treats the fidelity arm as a threshold on G-M0-FIDELITY's recorded measurement and raises the question.

## Open questions for the lead

1. Should BD-050, BD-084 and BD-085 depend on BD-086? Each writes a `GateRunRef` row into
   `registries/gate_runs.toml`, which BD-086 creates, but none has BD-086 as an ancestor. No edge was added; the
   records go to `evidence/<bead>/` until the registry exists.
2. Should BD-048 and BD-051 depend on BD-080 for the 301 and 313 Authority rows they test? No edge was added.
3. Can the 213 and 510 subcases (FE-36 `scoring_contract_missing` etc.; `registration`) ship at M0 even though their
   registry owners (forl-calib, forl-observe) first appear at M1?
4. Which crate may decode store bytes into `ForecastRegistration`? forl-store's deps exclude claim, and K0 forl-claim
   cannot depend on the store. The guidance puts the round trip in `forl-vv` `vv-m0`. Which crate owns the RFC 3161
   token verifier, and with which signature dependency?
5. Rule the layering of the apportioner and `RealizabilityCheck` (forl-balance K2 vs callers in forl-basis K0 and
   forl-stream K1), and decide which crate raises 911, 914 and 917 at M0 (INV-OWN-07).
6. BD-059's guard says the three operations "are each refused" before the OPEN-OWN-18 ruling, but no code or key is
   given. A registered code or subcase is needed before BD-059 can close. Also, the 109 subcase
   `clock_finer_than_physics` has no defined trigger.
7. No codes are given for an IsomerClass/ComponentKind mismatch at bind, a ξ that would drive a species amount
   negative, the fix kinds of 911/914, an empty `LaneSet`, or an announcement-lifecycle violation.
8. Confirm the four WP-M0-04 extra edges, especially BD-058 → BD-376, which puts the FE-35 kernel inside G-SP-01's M0
   arm.
9. No bead owns INV-WAR-16's M0 CLI-path arm, or the M0 `reservation_conflict` and `epoch_stale` subcases of FE-39,
   by name. As written, BD-081 carries the pure forl-warrant contract and the FX-EDR-08 known answers, and BD-101
   the store transaction. Please confirm.
10. The §63.9 check that a dev key never reaches a durable record ("key-class tag check at append") needs a
    forl-store hook that no M0 bead names; BD-083 only provides the tag. G-WAR-02's fallback ("signer offline-only,
    A2 only") does not list the claims it withholds; who names them?
11. Does KILL-M0-1 need an operating characteristic under §67.1 (see above)?
12. Name the F-TOOL replacement for fs-qty `verify_conservation`. Confirm that "every shipped card" at M0 means the
    fixture cards BD-058 drives (`unit_cards.toml` is BD-111's, at M1). Pin the IUPAC atomic-weight edition
    (OPEN-SP-11; only W_S and W_H are pinned).
