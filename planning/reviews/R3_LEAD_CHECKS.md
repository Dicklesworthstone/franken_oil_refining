# Round 3: lead's mechanical checks (input for the Parts IX–XI integrator)

## Tools

- `planning/plan_parts/check_beads.py` now parses `M2-PILOT` and `M2-PUBLIC` work-package headers. Before this fix,
  beads under WP-M2-03 and WP-M2-04 inherited the phase of the previous WP. Counts now match the generator: M2 22,
  M2-PILOT 9, M2-PUBLIC 8.
- `planning/plan_parts/check_gates.py` was extended after R3-agy_1-08 found blind spots. It now covers:
  - all phases from WK0 to M6;
  - the §64 gauntlet arms (`G-VV-RGn-NN`);
  - the lane phases "Pilot", "Public" and "both";
  - ranges (`G-WF-02..03`);
  - suffixed ids (`G-SP-03a`).

  It adds four checks:
  - no id may be both an alias and a canonical gate;
  - no index id may be a ghost;
  - every `gate=` key must appear in the index;
  - rows with no phase raise a warning.

  Both scripts are read-only, and both must exit 0 at the end of round 3.

## Current findings (to fix in 13_partX.md, gen_partXI and 14_partXI.md)

```text
register gates 214 {WK0 2, M0 48, M1 105, M2 11, M2-PILOT 9, M2-PUBLIC 7, M3 8, M4 14, M5 6, M6 4}; aliases 31;
index ids 209; beads 338; gate= keys 268
missing_producer 0
late_or_absent_producer 2  G-EMS-03(M2) produced only by BD-332 in M2-PUBLIC; GRD-CONDUCT-01(M2) produced by BD-331 in M2-PILOT
alias_and_canonical 8      G-GYM-06, G-INTEG-04, G-M1-GYM-POWER, G-M1-ORACLES, G-PS-06, G-SP-02, G-SR-TWIN, G-WAR-07
ghost_index_ids 0
gate_key_not_in_index 0
warning_unphased_rows 1    G-DISC (§66.9, phase cell "§7.4"; cited-only, exempt by R2 ruling; give it an explicit phase or "cited-only")
```

Lead rulings:

1. **G-EMS-03.** Under FE-04, M2-PUBLIC observes M2 and never blocks it. A gate registered at M2 therefore cannot
   be produced only in the M2-PUBLIC lane. Do one of the following:
   - give it an M2 producer, if it is an M2 exit item; or
   - re-register it as M2-PUBLIC, if it is a lane claim.

   Choose whichever the §66 predicate supports, and state the choice. This overlaps R3-agy_1-06.
2. **GRD-CONDUCT-01.** It guards a pilot grant (tenant conduct at issuance), so register its phase as M2-PILOT. Its
   kind stays I (R1 ruling).
3. **The eight double-listed ids.** For each one, keep a single status.
   - If the canonical row carries a predicate of its own, delete the §66.7 alias row.
   - If it is really an arm of another gate, turn the canonical row into a `*Pointer to G-X*` row.

   G-WAR-07 follows R3-agy_1-08: it is a named arm registered in §66.9 and listed in §70.17 on BD-336.
4. **G-DISC.** Give it an explicit phase cell, or the literal `cited-only`, so the warning goes away.
