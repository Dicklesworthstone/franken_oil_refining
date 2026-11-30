# Pilot outreach packet (BD-016)

Phase WK0. For a candidate refinery site. Roles only: no names, e-mails or staff identities appear here or in the
outreach log. FrankenOilRefining (FORL) is a refinery-simulation and agent-scoring project. It is not a planning,
scheduling or simulation product and does not compete with one (NONGOAL-02; OPEN-OWN-07 default: coexist and
parity-test).

```toml
[packet]
bead = "BD-016"
roles = ["delivery lead", "site sponsor", "data steward", "OT/cyber reviewer"]
exports_wanted = ["planning-model case", "historian extract", "LIMS extract", "reconciliation pack"]
posture = ["air-gapped", "no-egress", "on-prem binary", "read-only exports"]
gate_headings = ["G-DATA-01", "G-DATA-02", "G-DATA-03"]
write_lane = "BET-14b write lane: not offered before M5"
positioning = "coexist and parity-test (OPEN-OWN-07 default)"
default_in_force = "OPEN-OWN-03 p_pilot = 0; M2-PUBLIC carries M2 if no agreement"
offered_write_classes = []
egress_paths = []
autonomy_milestone_offered = false
```

## 1. What FORL asks for: read-only exports

All four are read-only exports that the site chooses to hand over. FORL never connects to a live system.

1. **Planning-model case**: the site's own planning-model case (the LP or equivalent case file and its run results), so the
   site sees its case reproduced inside FORL.
2. **Historian extract**: a 6 to 12 month read-only historian snapshot of the tags the site agrees to share.
3. **LIMS extract**: the matching read-only laboratory extract (assays and product quality).
4. **Reconciliation pack**: the site's material-balance and reconciliation pack for the same period.

Before any finding is claimed, the site sees its own planning-model case and reconciliation pack reproduced, with every
delta explained (refiner grounding).

## 2. Posture: air-gapped, no-egress, on-prem

- FORL runs as an air-gapped, on-prem binary on the site's side of the boundary, on read-only exports.
- No-egress: no raw or derived data leaves the site. Pilot data are private-no-egress (tenant taint; no raw or derived
  redistribution). Joining pilot data with public data keeps the pilot's taint.
- No OT write path: FORL never writes to ISA-L0 to L2 or to a safety instrumented system, and offers no autonomy
  milestone for plant operations (NONGOAL-01, NONGOAL-03).
- An independent penetration test of the deployment precedes any production site data (G-SEC-02).

## 3. The gate headings a pilot passes through

Each is a heading of what the site and FORL must show; the gates are decided later by other beads, never here.

### G-DATA-01: signed agreement and named roles

A signed NDA, a named site sponsor and a named data steward (recorded by role in FORL's records). The agreement states
whether it permits a blind salted shadow copy for G-M2P-FINDING; that answer is not yet known [U]. Verified by BD-228.

### G-DATA-02: no-egress cyber review

A no-egress cyber review of the air-gapped on-prem binary is passed by the site's OT/cyber reviewer. Admission and the
no-egress test are BD-229's. Opening the review is recorded here as opened, never as passed.

### G-DATA-03: a read-only snapshot

A 6 to 12 month read-only snapshot is imported, and every rejection is explained. Accepted by BD-230.

## 4. The write lane

**BET-14b write lane: not offered before M5.** External-write classes (laboratory results through the LIMS conduit, the
schedule of record, work orders and data-quality requests through a maintenance-system conduit) are tested only on a
later pilot write lane, at or before M5, conditional on an owner ruling (OPEN-OWN-01) and an OT/cyber review of that lane,
which starts at M3 and is sized at 6 to 18 months. A request for write access or real-time control is answered with this
sentence. Cloud egress is refused by posture.

## 5. Defaults in force

FORL offers write access to the schedule of record from the first month.

OPEN-OWN-03 (pilot target and sponsor) keeps its default: `p_pilot = 0`. If no agreement is signed, the public branch
(M2-PUBLIC) carries M2 and nothing is lost. FORL does not state `p_pilot` as a probability and makes no promise about a
pilot. Outreach starts in week 0 (ruling P1 S1 G01-12).

## 6. OT/cyber review request (G-DATA-02 review)

Scope: the read-only, air-gapped, on-prem deployment described above, with the artefacts to be reviewed: the binary, its
network posture (none), its input interfaces (read-only file import) and its logging. The request is addressed to the
OT/cyber reviewer role.

**Status: request prepared; opening it is pending: needs the owner (the delivery lead, with the site's OT/cyber reviewer
role), not done.** No reviewer has been contacted and no review exists, opened or passed.

## 7. How contacts are logged

`docs/delivery/pilot_outreach_log.jsonl` has one line per contact with exactly four keys: `role` (one of the roles in the
block above), `act`, `utc` (UTC) and `artefact_digest` (BLAKE3 of the artefact). No names, e-mails or companies' staff
identities. Delivery of this packet to a candidate site is a human act of the delivery lead and is pending: needs the
owner, not done.
