+++
schema = "forl.adr_draft.v1"
topic = "refusal_registry"
title = "One refusal registry: `registries/refusals.toml`"
status = "Draft"
number = "unassigned"
attribution = "lead_default"
wording = "verbatim (§0.8 ADR-005, amended by FE-06)"
ratifier = { role = "lead", ruling_id = "OPEN-R1-04" }
unblocks = ["BD-031", "BD-059"]
unblocks_other = []
waits_on = ["OPEN-R1-04", "ADR-017"]
sources = ["§0.8 ADR-005", "§0.8 ADR-017", "§11", "§60.9", "§62.1"]
decision = "every refusal is a row of `registries/refusals.toml`; the family digit gives the kind (mining's, extended with 6xx–9xx); every row carries an exit code, the family default or a listed exception."
why = "mining's refusal codes disagreed across files (§0.7), and a code defined anywhere else, or a free-text refusal, fails lint (INV-OWN-07)."
rejected = "pass-local code sets (`REF-GYM-*`, `FREF-REF-*`, B3 string codes), kept as exact aliases (§60.9)."
+++

# DRAFT: One refusal registry: `registries/refusals.toml`

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **lead** role, through `OPEN-R1-04`.
- Unblocks: BD-031, BD-059.
- Waits on: OPEN-R1-04, ADR-017.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: verbatim (§0.8 ADR-005, amended by FE-06).

## Decision

every refusal is a row of `registries/refusals.toml`; the family digit gives the kind (mining's, extended with 6xx–9xx); every row carries an exit code, the family default or a listed exception.

## Why

mining's refusal codes disagreed across files (§0.7), and a code defined anywhere else, or a free-text refusal, fails lint (INV-OWN-07).

## Rejected alternative

pass-local code sets (`REF-GYM-*`, `FREF-REF-*`, B3 string codes), kept as exact aliases (§60.9).

## Ratifier route and what it unblocks

Ratified by the lead role (P1 ruling S1 G01-Q9). BD-059's freeze guard reads OPEN-R1-04's status from `registries/owner_rulings.toml` (§62.1). Rows carry code, key, class, exit, owner, typed `fix` and status; retired and alias codes are never reissued. Numbering waits for OPEN-R1-04 under ADR-017.

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> - **ADR-005 · One refusal registry.** *Decision:* every refusal is a row of `registries/refusals.toml`; the family
>   digit gives the kind (mining's, extended with 6xx–9xx); every row carries an exit code, the family default or a
>   listed exception. *Why:* mining's refusal codes disagreed across files (§0.7), and a code defined anywhere else, or
>   a free-text refusal, fails lint (INV-OWN-07). *Rejected:* pass-local code sets (`REF-GYM-*`, `FREF-REF-*`, B3
>   string codes), kept as exact aliases (§60.9). *Status:* amended by FE-06 (distinct codes for missing input, wrong
>   digest and wrong catalogue; owner, typed `fix`, class and exit per row; mining's exits where mining defines them);
>   numbering waits for OPEN-R1-04 under ADR-017. *Applies:* §11, §60.9.
>
> ```rust
> pub struct RefusalRow {                      // registries/refusals.toml → generated catalogue (mining BD-328 pattern)
>     code: RefusalCode,                       // "FORL-REF-nnn"
>     key: SnakeKey, family: Family,           // 1xx … 9xx
>     class: RefusalClass,                     // Law | Evidence | Authority | Safety | Integrity | Inputs | Rights
>                                              //  | Verification | StudyLaw | Commercial | Substrate
>     exit: ExitCode,                          // family default unless listed as an exception
>     owner: CrateName,                        // the registry owner: the first crate in the Owner cell
>     raised_by: OwnerSet,                     // the Owner cell: non-empty, ordered, owner first; every crate that
>                                              //   constructs the code (a registered raise site), with its first phase
>     status: RowStatus,                       // Active | Proposed | Alias { of: RefusalCode } | Reserved | Retired
>     fix: FixKind,                            // typed remedy; never Clamp
>     subcases: Vec<Subcase>,                  // typed detail, e.g. lookahead source; Subcase { key: SubcaseKey,
>                                              //   raised_by: Option<OwnerSet>, exit: Option<ExitCode>,
>                                              //   fix: Option<FixKind> } overrides the row
>     plan_text: String, what: String,
> }
> pub enum FixKind { OpenReconCase, FixBasisMap, NarrowDomain, RaiseWorkBudget, SupplyInput { field: FieldPath },
>     Reanchor, RerunOnAdmittedCatalogue, UseAdmittedPin, ObtainGrant, HumanAct(HumanActId), NarrowClaim(ClaimClass),
>     AddMeasurement, DeclareIntegralPeriod, DeclarePrecedence, ResolveEffectFirst, RegisterStudy, ObtainRights,
>     ReplanAfter { winner: MoveId, at: SimTimeNs }, // re-read state after the winning move
>     AttachAdmissibleClaimOrRemoveDecisiveness,
>     ResolveOrAcknowledgeGap, RunSimulation, SourceBinaryInteraction { pair: SpeciesPair }, UseAttestedOsEntropy,
>     None { why: String } }   // written `Fix::None { why }`; only where INV-SG-7 finds no installed surface for the remedy
> ```

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
