+++
schema = "forl.adr_draft.v1"
topic = "prefix"
title = "Prefix: crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`"
status = "Draft"
number = "unassigned"
attribution = "lead_default"
wording = "verbatim (§0.8 ADR-001)"
ratifier = { role = "owner", ruling_id = "OPEN-OWN-02" }
unblocks = ["BD-248", "BD-053"]
unblocks_other = ["crate and pack publication: lifts refusal 914 `pack_prefix_unratified` (exit 7)"]
waits_on = ["OPEN-OWN-02"]
sources = ["§0.8 ADR-001", "§0.3", "§54.1", "§60.9", "§69.2 OPEN-OWN-02"]
decision = "crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`, wire schemas `forl.<name>.vN`, receipts `forl.receipt.v1`."
why = "B3, ADJ_cc2, ADJ_cc3 and DR-I-N1 chose `forl-` (OPEN-R1-01), and a reserved prefix keeps FORL pack ids clear of FS's per-store `DuplicatePack` check whether or not FS adds namespaces (C007 PART; C020 VER)."
rejected = "B5's `frefine-`/`FREF-REF-`, kept as the checked alternate because a rename stays mechanical: the source digest excludes the prefix (§54.1) and §60.9 lists the `FREF-REF-nnn` aliases."
+++

# DRAFT: Prefix: crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **owner** role, through `OPEN-OWN-02`.
- Unblocks: BD-248, BD-053; also crate and pack publication: lifts refusal 914 `pack_prefix_unratified` (exit 7).
- Waits on: OPEN-OWN-02.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: verbatim (§0.8 ADR-001).

## Decision

crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`, wire schemas `forl.<name>.vN`, receipts `forl.receipt.v1`.

## Why

B3, ADJ_cc2, ADJ_cc3 and DR-I-N1 chose `forl-` (OPEN-R1-01), and a reserved prefix keeps FORL pack ids clear of FS's per-store `DuplicatePack` check whether or not FS adds namespaces (C007 PART; C020 VER).

## Rejected alternative

B5's `frefine-`/`FREF-REF-`, kept as the checked alternate because a rename stays mechanical: the source digest excludes the prefix (§54.1) and §60.9 lists the `FREF-REF-nnn` aliases.

## Ratifier route and what it unblocks

Default in force: `forl-` (OPEN-OWN-02, a durable-output blocker). If the owner rules `frefine-`, the rename stays mechanical: the source digest excludes the prefix (§54.1) and §60.9 lists the `FREF-REF-nnn` aliases. Refusal 914 still blocks publication until the ADR exists.

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> - **ADR-001 · Prefix.** *Decision:* crates `forl-*`, refusals `FORL-REF-nnn`, packs `forl-refining-v1-*`, wire
>   schemas `forl.<name>.vN`, receipts `forl.receipt.v1`. *Why:* B3, ADJ_cc2, ADJ_cc3 and DR-I-N1 chose `forl-`
>   (OPEN-R1-01), and a reserved prefix keeps FORL pack ids clear of FS's per-store `DuplicatePack` check whether or
>   not FS adds namespaces (C007 PART; C020 VER). *Rejected:* B5's `frefine-`/`FREF-REF-`, kept as the checked
>   alternate because a rename stays mechanical: the source digest excludes the prefix (§54.1) and §60.9 lists the
>   `FREF-REF-nnn` aliases. *Status:* binding in plans and internal crates; nothing is published and no pack leaves
>   scratch until OPEN-OWN-02 (refusal 914); FE-12 restates availability as 13 exact crates.io checks per prefix,
>   historical. *Applies:* §0.3, §54.1, §60.9, §69.2.

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
