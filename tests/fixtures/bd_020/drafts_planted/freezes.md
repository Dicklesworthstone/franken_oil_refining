+++
schema = "forl.adr_draft.v1"
topic = "foil_ids"
title = "Foil ids (ADR-025)"
status = "Draft"
freeze = true
number = "unassigned"
attribution = "lead_default"
wording = "verbatim (§0.8 ADR-025)"
ratifier = { role = "lead", ruling_id = "ADR-025" }
unblocks = ["BD-167"]
unblocks_other = []
waits_on = ["ADR-017"]
sources = ["§0.8 ADR-025", "§0.3", "§37.8", "§64.9", "FE-16", "FE-34"]
decision = "FOIL-1..4 are the active core (INT-cc3-20); FOIL-5 (degenerate-dual arbitrageur) and FOIL-6 (phantom-enthalpy pumper) run in a separate defective-world lane; FOIL-7 is the IW-06 speculation foil; no other numbering. FE-34 redefines what FOIL-7 tests: it is the information-free speculator, which must earn zero expected incremental `OwnerValue` against the matched uninformed benchmark and is refused on any mandate breach; it no longer tests that exposure P&L is subtracted from the score (§37.8)."
why = "FOIL-5 and FOIL-6 exploit numerical corruption rather than a lever (§64.9), and by_cc had called the speculation foil \"FOIL-5\" (App. D), so one numbering removes the collision."
rejected = "R1 §3.1's FOIL-1..6."
+++

# DRAFT: Foil ids (ADR-025)

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **lead** role, through `ADR-025`.
- Unblocks: BD-167.
- Waits on: ADR-017.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: verbatim (§0.8 ADR-025).

## Decision

FOIL-1..4 are the active core (INT-cc3-20); FOIL-5 (degenerate-dual arbitrageur) and FOIL-6 (phantom-enthalpy pumper) run in a separate defective-world lane; FOIL-7 is the IW-06 speculation foil; no other numbering. FE-34 redefines what FOIL-7 tests: it is the information-free speculator, which must earn zero expected incremental `OwnerValue` against the matched uninformed benchmark and is refused on any mandate breach; it no longer tests that exposure P&L is subtracted from the score (§37.8).

## Why

FOIL-5 and FOIL-6 exploit numerical corruption rather than a lever (§64.9), and by_cc had called the speculation foil "FOIL-5" (App. D), so one numbering removes the collision.

## Rejected alternative

R1 §3.1's FOIL-1..6.

## Ratifier route and what it unblocks

FOIL-8+ is minted only from a reproduced G-VV-RGX-02 finding (§64.9).

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> - **ADR-025 · Foil ids.** *Decision:* FOIL-1..4 are the active core (INT-cc3-20); FOIL-5 (degenerate-dual arbitrageur)
>   and FOIL-6 (phantom-enthalpy pumper) run in a separate defective-world lane; FOIL-7 is the IW-06 speculation foil;
>   no other numbering. FE-34 redefines what FOIL-7 tests: it is the information-free speculator, which must earn zero
>   expected incremental `OwnerValue` against the matched uninformed benchmark and is refused on any mandate breach; it
>   no longer tests that exposure P&L is subtracted from the score (§37.8). *Why:* FOIL-5 and FOIL-6 exploit numerical corruption rather than a lever (§64.9), and by_cc
>   had called the speculation foil "FOIL-5" (App. D), so one numbering removes the collision. *Rejected:* R1 §3.1's
>   FOIL-1..6. *Status:* binding; FE-16 scopes foils to active levers; FOIL-8+ is minted only from a reproduced
>   G-VV-RGX-02 finding (§64.9). *Applies:* §0.3, §37.8, §64.9.

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
