+++
schema = "forl.adr_draft.v1"
topic = "world_index"
title = "`WorldIndex` on `DesignId` (FE-05)"
status = "Draft"
number = "unassigned"
attribution = "lead_default"
wording = "lead (summarising §25.7; FE-05 accepted amendment)"
ratifier = { role = "lead", ruling_id = "FE-05" }
unblocks = ["BD-140", "BD-141"]
unblocks_other = []
waits_on = ["ADR-017"]
sources = ["§25.7", "FE-05", "R1 §3.3", "DR-I-K1"]
decision = "`WorldIndex { design: DesignId, axis: AxisId, key: AxisKey }` in `forl-types` (S0), with `AxisKey` `Calendar`, `Life` or `Sample`. `DesignId` is the hash of the pre-execution manifest without seed commitments; `BatteryId` = H(DesignId ‖ commitments). The scored unit is the season."
why = "Paired arms must see identical exogenous draws on every calendar axis, a new draw per equipment renewal and the same instrument error for the same sample index (§25.7); keeping seed commitments out of `DesignId` lets confirmation use fresh, disjoint blocks held on the server (FE-05)."
rejected = "R1 §4.10's wording that `DesignId` includes the seed-tree commitment (superseded by FE-05)."
+++

# DRAFT: `WorldIndex` on `DesignId` (FE-05)

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **lead** role, through `FE-05`.
- Unblocks: BD-140, BD-141.
- Waits on: ADR-017.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: lead (summarising §25.7; FE-05 accepted amendment).

## Decision

`WorldIndex { design: DesignId, axis: AxisId, key: AxisKey }` in `forl-types` (S0), with `AxisKey` `Calendar`, `Life` or `Sample`. `DesignId` is the hash of the pre-execution manifest without seed commitments; `BatteryId` = H(DesignId ‖ commitments). The scored unit is the season.

## Why

Paired arms must see identical exogenous draws on every calendar axis, a new draw per equipment renewal and the same instrument error for the same sample index (§25.7); keeping seed commitments out of `DesignId` lets confirmation use fresh, disjoint blocks held on the server (FE-05).

## Rejected alternative

R1 §4.10's wording that `DesignId` includes the seed-tree commitment (superseded by FE-05).

## Ratifier route and what it unblocks

FE-05 is an accepted amendment; the lead ratifies the schema draft.

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> ```rust
> // forl-types (S0). WorldIndex is the key schema; WorldDraw is one sample of it (R1 §3.3; DR-I-K1).
> pub struct WorldIndex { pub design: DesignId, pub axis: AxisId, pub key: AxisKey }
> pub enum AxisKey { Calendar { bucket: PeriodCode, item: Option<ItemId> },
>                    Life { equipment: EquipId, mode: ModeId, renewal: u32 }, Sample { tag: TagId, k: u64 } }
> ```
>
> - **DESIGN (FE-05).** `DesignId` is the hash of the pre-execution manifest without seed commitments, and
>   `BatteryId` = H(DesignId ‖ commitments). R1 §4.10's wording that `DesignId` includes the seed-tree commitment is
>   superseded. Confirmation uses fresh, disjoint blocks held on the server.

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
