+++
schema = "forl.adr_draft.v1"
topic = "time_triad"
title = "Time: `SimTimeNs`, `SimDurationNs`, `UtcInstant` and the §25.1 `TimeTriad`"
status = "Draft"
number = "unassigned"
attribution = "lead_default"
wording = "verbatim (§0.8 ADR-024, amending ADR-003)"
ratifier = { role = "lead", ruling_id = "ADR-024" }
unblocks = ["BD-030", "BD-060", "BD-291"]
unblocks_other = []
waits_on = ["OPEN-OWN-18", "ADR-017"]
sources = ["§0.8 ADR-003", "§0.8 ADR-024", "§9.1", "§25.1", "§57.4"]
decision = "the time type is `SimTimeNs(i64)`; `Tick` is a retired alias; \"step\" means one kernel advance. ADR-003: time is an `i64` count of nanoseconds since the world epoch (±292 years); every clock period is a whole number of nanoseconds; civil periods map to boundaries through `registries/calendars.toml`, never through floats."
why = "B1's `Tick` meant i64 seconds while ADR-003's meant nanoseconds (R1 §2), so the old name had two units in the sources; the spine records no further reason [U]. ADR-003: R1 records the provenance, not a reason: the resolution is cc2's and mining's (`now_ns`; INT-cc2-4; LC-3). *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* integer time makes every comparison and period sum exact and identical on every ISA, which C0/C1 replay and G-NUM-01 need; float seconds drift over a 6–10-year Reliability season. A 10-year season is 3.16 × 10¹⁷ ns, far inside i64's ±292 years, and nanoseconds equal mining's `now_ns`, so lifted code needs no conversion."
rejected = "`Tick`. ADR-003: B1's second-resolution `Tick` (the name survived until ADR-024), and B2's `RationalSecs` except where p/q × 10⁹ is an integer (DR-I-T1; DR-X3-11; refusal 109)."
+++

# DRAFT: Time: `SimTimeNs`, `SimDurationNs`, `UtcInstant` and the §25.1 `TimeTriad`

**Status: Draft. Number unassigned (the lead assigns ADR numbers; §0.3). This draft freezes nothing: no durable
schema freezes before ADR-017's conditions hold (§62.1).**

- Ratifier: the **lead** role, through `ADR-024`.
- Unblocks: BD-030, BD-060, BD-291.
- Waits on: OPEN-OWN-18, ADR-017.
- Attribution: `lead_default`. This is a lead draft, not an owner statement.
- Wording: verbatim (§0.8 ADR-024, amending ADR-003).

## Decision

the time type is `SimTimeNs(i64)`; `Tick` is a retired alias; "step" means one kernel advance. ADR-003: time is an `i64` count of nanoseconds since the world epoch (±292 years); every clock period is a whole number of nanoseconds; civil periods map to boundaries through `registries/calendars.toml`, never through floats.

## Why

B1's `Tick` meant i64 seconds while ADR-003's meant nanoseconds (R1 §2), so the old name had two units in the sources; the spine records no further reason [U]. ADR-003: R1 records the provenance, not a reason: the resolution is cc2's and mining's (`now_ns`; INT-cc2-4; LC-3). *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* integer time makes every comparison and period sum exact and identical on every ISA, which C0/C1 replay and G-NUM-01 need; float seconds drift over a 6–10-year Reliability season. A 10-year season is 3.16 × 10¹⁷ ns, far inside i64's ±292 years, and nanoseconds equal mining's `now_ns`, so lifted code needs no conversion.

## Rejected alternative

`Tick`. ADR-003: B1's second-resolution `Tick` (the name survived until ADR-024), and B2's `RationalSecs` except where p/q × 10⁹ is an integer (DR-I-T1; DR-X3-11; refusal 109).

## Ratifier route and what it unblocks

A lead ADR held by the registry lock with ADR-003 (the OPEN-OWN-18 set). The triad is §25.1's `TimeTriad { sim: SimTimeNs, civil: (CivilDate, PeriodCode), stamp: QuadTemporalStamp<SimTimeNs> }` (INT-cc2-4; world time only). Wall-clock UTC is the separate `UtcInstant`; stamps are generic over the instant type, so mixing the two axes fails to compile (P1 ruling S1 G01-14/Q10).

## Registry lock (ADR-017, §62.1 single home)

> No durable schema freezes before ADR-003, ADR-004, ADR-005, INT-cc2-1..6, OPEN-C0BASIS-01 (together OPEN-OWN-18) and OPEN-R1-04 (the refusal registry) are ruled. Single home; §69.4 cites it

## Source text (verbatim from the plan)

> - **ADR-024 · Clock type name.** *Decision:* the time type is `SimTimeNs(i64)`; `Tick` is a retired alias; "step"
>   means one kernel advance. *Why:* B1's `Tick` meant i64 seconds while ADR-003's meant nanoseconds (R1 §2), so the
>   old name had two units in the sources; the spine records no further reason [U]. *Rejected:* `Tick`. *Status:*
>   amends ADR-003's type name; `Tick` is a tombstone (§0.3). `SimTimeNs` is world time only: wall-clock UTC is the
>   separate `UtcInstant`, and stamps are generic over the instant type, so mixing the two axes fails to compile (§9.1,
>   §57.4; INV-RET-10, INV-TIME-04; R5-cc_J2-01). *Applies:* §9.1, §25, §57.
>
> - **ADR-003 · Time.** *Decision:* time is an `i64` count of nanoseconds since the world epoch (±292 years); every
>   clock period is a whole number of nanoseconds; civil periods map to boundaries through `registries/calendars.toml`,
>   never through floats. *Why:* R1 records the provenance, not a reason: the resolution is cc2's and mining's
>   (`now_ns`; INT-cc2-4; LC-3). *Why (DESIGN, lead rationale recorded in review round 4; R1 records none):* integer time makes every comparison and period sum exact and
>   identical on every ISA, which C0/C1 replay and G-NUM-01 need; float seconds drift over a 6–10-year Reliability
>   season. A 10-year season is 3.16 × 10¹⁷ ns, far inside i64's ±292 years, and nanoseconds equal mining's `now_ns`, so
>   lifted code needs no conversion. *Rejected:* B1's second-resolution `Tick` (the
>   name survived until ADR-024), and B2's `RationalSecs` except where p/q × 10⁹ is an integer (DR-I-T1; DR-X3-11;
>   refusal 109). *Status:* binding; ADR-024 renames the type. *Applies:* §9.1, §25.1, §57.
>
> ```rust
> // `SimTimeNs`, `SimDurationNs`, `ClockDecl` and `ClockPeriod` (`FixedNs(NonZeroI64) | Civil(CalendarRuleId)`) have
> // their single canonical home in `forl-types` (S0, §57.4; `Tick` is a retired alias, ADR-024; R3-agy_1-16);
> // `SimDurationNs` (alias `DurationNs`) is an axis-neutral span: only instants carry an axis (lead ruling at EDR close);
> // `forl-clock` (E, M0) binds each `ClockDecl` to its `ClockRole`.
> pub struct TimeTriad { pub sim: SimTimeNs, pub civil: (CivilDate, PeriodCode), pub stamp: QuadTemporalStamp<SimTimeNs> }
>                                              // INT-cc2-4; world time only (§9.1; R5-cc_J2-01)
> ```

## What this draft does not do

- It does not rule: the ruling is the ratifier's act, recorded as an ADR with a number the lead assigns.
- It does not freeze a schema: BD-282 freezes after OPEN-OWN-18; BD-031, BD-054 and the other unblocked beads
  start from it as a proposal.
- It emits no refusal. The refusals it anticipates are raised later by their owner crates.
