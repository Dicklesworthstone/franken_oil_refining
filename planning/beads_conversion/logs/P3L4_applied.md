# P3-L4 applied (lead decision: the `QuarantineCapture` grantee)

**Decision applied.** A `QuarantineCapture` grant's `grantee` is the quarantine store's rights-review principal, never
an analysis tenant (P3-L4; P3R R2-20; erratum L-E1 to §49.3 rule 2).
- Any other tenant's `Analyze` or `Fit` on such a row refuses 508 `use_grant_missing` (§49.3 rule 1, §49.8 (i)).
- The rights-review principal's own `Analyze` or `Fit` refuses 508 `use_action_not_granted`.
- The `use_decision` owner tests both cases with planted rows.

**Owner.** The owner is BD-035 (forl-src). `use_decision` is declared in forl-src (§49.3 code block "forl-src (S1)"),
the §60.3 forl-src row owns the rights derivation, and the §60.9 owner cell for `use_grant_missing` and
`use_action_not_granted` is "forl-src (`RightsOps`)". BD-062 (forl-ingest) is a caller only.

**Writes.** Every write was an optimistic `br update --if-unchanged <updated_at> --description-file
desc_P3L4/<ref>.md`, with `--acceptance-criteria` added where the checklist changed. There were no conflicts. Every
template heading and every existing requirement is kept. The edits are additive, apart from the three subcase
corrections marked "wrong subcase" below.

| Ref | br id | Result | Reason |
|---|---|---|---|
| BD-035 | forl-src-g8d | changed | It is the `use_decision` owner and lacked the two planted tests and the grantee. Added: the grantee in Background, Scope and a new Design bullet ("Quarantine grantee"); a new AC item; the unit tests `quarantine_other_tenant_grant_missing` (an analysis tenant's `Analyze` and a fit tenant's `Fit` → `use_grant_missing`) and `quarantine_rights_review_action_not_granted` (the principal's `Analyze` and `Fit` → `use_action_not_granted`; its `Fetch` and `Retain` permit), with planted wrong-grantee and single-key variants; e2e step 3 and 4 rows; refusal-log tenant and grant fields; an edge case; a ruling note; provenance. The "`tu` row admits only `Fetch`/`Retain`" case and AC are scoped to the principal. |
| BD-375 | forl-p0rights-qb2 | changed | It named the "quarantine grantee" but left it undefined, and its open question still made the subcase depend on who the grantee is. Changes: the grantee is defined in Background and in Design (`Undetermined`); the actor is named in the `undetermined_st25_*` tests; a `quarantine_grantee_fit_refuses_action_not_granted` test is added (the plan acceptance names "Analyze or Fit" for the grantee); e2e step 4 asserts both cases; the logging, failure-mode, open-question, AC and provenance text cites P3-L4. |
| BD-062 | forl-ingest-t1g | changed | Grantee undefined where it matters: `tu_row_quarantine_only` permitted Fetch/Retain and refused Analyze `use_grant_missing` with no actor named. The grantee is now defined in Background; a `tu` fetch runs under the principal's grant into quarantine (Scope); the test and AC name the actor for each case. It is not the `use_decision` owner. |
| BD-313 | forl-hcwinputs-6ks8 | changed | Grantee undefined where it matters: `st03_quarantine_only_until_grant` had `Fetch`/`Retain` succeed and the analysis read refuse `use_grant_missing` with no actor named. Now `Fetch`/`Retain` run as the rights-review principal and the assembler is an analysis tenant (use-level bullet, run-time-input bullet, test, failure modes). The subcase (`use_grant_missing`) is unchanged and matches the P2R lead decision. The AC is unchanged and consistent. |
| BD-071 | forl-census-0vj | changed | Grantee undefined where it matters: its table lists `QuarantineCapture` grants for ST-03, CA-46 and CA-21, and the census analysis refuses `use_grant_missing`. One clause now says the census build is an analysis tenant and the grantee is the rights-review principal. The subcase is unchanged. |
| BD-011 | forl-a-cec-xwb | changed | Grantee undefined where it matters: an unattributed "analysis or fit … `use_grant_missing`" on a `QuarantineCapture` row. The grantee is defined in Background. The failure mode now names the analysis or fit tenant (`use_grant_missing`) and the principal (`use_action_not_granted`). |
| BD-342 | forl-counselterms-9ri | changed | Grantee undefined where it matters: the background states the `QuarantineCapture` grant, and the failure mode gives one subcase for "a downstream consumer". The grantee is now defined in Background, and the consumer is named as an analysis or fit tenant. |
| BD-312.2 | forl-forecastfeeds-2-9xrz | changed | Grantee undefined where it matters: "has only the quarantine grant" next to "`use_decision(Analyze\|Fit)` … → `use_grant_missing`". The grant is now attributed to the principal, the feed's analysis tenant is named in Design and AC, and the principal's case is cited to BD-035. |
| BD-065.2 | forl-i-epa-2-9lie | changed | Grantee undefined where it matters: EIP FOIA RY2024 holds a `QuarantineCapture` grant, yet its AC says an analysis read refuses `use_grant_missing`. The grantee is now defined in Background, and the AC names an analysis tenant's read (the principal's own read refuses `use_action_not_granted`). |
| BD-070.1 | forl-wp-m0-05-hcz.2 | changed | Grantee undefined where it matters: FED-06's `QuarantineCapture` grant and an analysis read that refuses `use_grant_missing`. The grantee is now defined in Background, and the AC names an analysis tenant's read. |
| BD-296 | forl-rightsrec-yjzb | changed | Grantee undefined where it matters: the (i) arm's planted `Analyze` on a `tu` row expects `use_grant_missing`. The grantee is now defined in FE-37 Background, BD-035's paired planted rows are cited, and the planted `Analyze` is attributed to an analysis tenant. The (i) arm's planted-defect and honest-control set is unchanged (§49.8 (i)). |
| WP-M0-05 | forl-wp-m0-05-hcz | changed | Grantee undefined where it matters: the shared background gives a `QuarantineCapture` grant, then "an `Analyze` on a `tu` row refuses `use_grant_missing`". It now defines the grantee, names an analysis tenant, and adds the principal's `use_action_not_granted`. |
| BD-108 | forl-layera-46ql | changed | Wrong subcase: `asy12_waits_for_bd375` gave `use_action_not_granted` for the Layer-A fit of ASY-12, which holds only its `QuarantineCapture` grant. The fit tenant holds no grant, so the case is now `use_grant_missing`, and the principal's case is cited to BD-035. The FE-37 Background names the grantee. |
| BD-352 | forl-pubviews-m44 | changed | Wrong subcase: state and BC rows "have none" (quarantine-only), yet a public-view routing refused `use_action_not_granted`. It now refuses `use_grant_missing` (the view tenant holds no grant). The `use_action_not_granted` case is kept for a row that holds a grant lacking `RedistributeRaw`, such as a state row BD-375 determines for `Analyze` only. The Design, `state_rows_internal_per_row` and the e2e steps are updated. |
| BD-073.1 | forl-pubtab-1-frvg | changed | Wrong subcase (ambiguous): e2e step 1 gave "a Tier-C row routed to a public field" `use_action_not_granted`, but the bead's Tier-C tuples (CFA `CA-46`, NRCan `CA-21`) are quarantine-only until the owner's grant. Step 1 is now split: a quarantine-only tuple refuses `use_grant_missing`, and the same tuple under a fixture `Analyze` grant without `RedistributeDerived` refuses `use_action_not_granted`. |
| BD-008.1 | forl-a-hifld-1-heqf | unchanged | It states rule 2's `QuarantineCapture` grant but gives no 508 subcase for any Analyze or Fit, so the grantee does not decide a stated outcome. |
| BD-135 | forl-calmkt-2n70 | unchanged | Its `fit_requires_use_grant` fixtures are Tier-C inputs with no grant (`use_grant_missing`) or with a grant lacking `Fit` or the purpose (`use_action_not_granted`). They are not quarantine rows, and both subcases are right under rule 1. |
| BD-312 | forl-forecastfeeds-klb | unchanged | Only the generic refusal list names the 508 subcases (ST-25 analysis without a grant). No case is given a single wrong subcase, and the ST-25 specifics live in BD-312.2, which is changed. |
| BD-312.4 | forl-wp-m0-05-hcz.1 | unchanged | It says "None of the three rows carries `tu`, so no quarantine-only grant applies". Its `use_grant_missing` and `use_action_not_granted` cases are about non-quarantine grants and are correct. |
| BD-068 | forl-i-assay-iqi | unchanged | ASY-12 and ASY-09 quarantine is stated without a subcase (`asy12_quarantine_only`). The Tier-C fit-without-grant case cites both subcases, per rule 2, so no wrong subcase is given. |
| BD-067 | forl-i-ca-6je | unchanged | Its `use_action_not_granted` case is a captured-terms (`PublishedTerms`) grant lacking an action, which is correct. CA-46 and CA-21 are quarantine-only and out of scope (BD-071, changed). |
| BD-092 | forl-liclint-45jd | unchanged | It is a static CI lint. It lists both subcases generically for an undeclared grant, and its own finding is the xtask subcase `check_licence_taint`. No quarantine case is given. |
| WP-M0-03 | forl-wp-m0-03-p4p | unchanged | Its refusal roster lists 508 with both subcases, and no case is attributed. |

**Checks.**
- `check_br.py --ids` over all 23 refs: descriptions checked 21, failing 0.
- The first run reported one global G2 error, `BD-213 lost plan dep BD-163`. It is not on any ref here: BD-213 was being
  rewritten by another agent (updated 19:09:18Z, after these writes), and a re-read showed the edge present.
- Re-run of `check_br.py --ids` over the 15 changed refs: `"errors": 0`, blocking edges 2559, descriptions checked 14,
  failing 0. WP-M0-05 is an epic, so it has no description check.
- `br dep cycles --json` (run twice): `{"cycles":[],"count":0}`.

Totals: checked 23, changed 15, unchanged 8.
