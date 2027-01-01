# A small plan with the sections that `xtask beads import` reads

The headings, the paragraphs and the tables have the form of the plan's Part XI. The beads are made up.

## 72. The first beads

### 72.2 Bead rules

6. **Conditional beads** declare a trigger.

| Bead | Trigger | Trigger producer | Decided by | Until decided |
|---|---|---|---|---|
| BD-004 | `leaf-failed` | BD-003 | the BD-003 receipt: Fail triggers, Pass resolves NotTriggered | held; not offered |
| BD-006 | `pilot-signed` | BD-002, BD-003 | the sponsor's decision | held; not offered |

### 72.6 Day-one ready set

| Bead | P | Title | WP |
|---|---|---|---|
| BD-001 | 0 | Owner packet *(exempt: outreach)* | WP-WK0-01 |
| BD-002 | 1 | Pilot packet *(exempt: outreach)* | WP-WK0-01 |

### 72.7 Bead tables by work package

#### WP-WK0-01 · Owner packet (and pilot) (WK0; Fenceline, Retain)

Owner crates: xtask (archive runbook), docs/owner. Gates: G-DATA-SNAP-00; registered arms in §70.17.
Prerequisite WPs: none. Plan sections: §49.7, §69.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-001 | 0 | Owner packet *(exempt: outreach)* | — | The packet is delivered; `a \| b` stays one cell. | human |
| BD-002 | 1 | Pilot packet *(exempt: outreach)* | — | The packet is sent. | human |

#### WP-WK0-02 · Workspace skeleton (WK0; Piperack, Crosscheck)

Owner crates: forl-types, forl-registry, xtask. Gates: G-WS-01, FS leaf-closure receipt (BD-003). Prerequisite WPs: WP-WK0-01. Plan sections: §59.2–§59.3, §60.5.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-003 | 0 | Workspace skeleton | BD-001 | It builds on both hosts. Produces G-WS-01 (§66.2 predicate), G-DATA-SNAP-00:00a (§66.3 predicate). | gate e2e |
| BD-004 | 1 | Remote leaf *(conditional: leaf-failed)* | BD-003 | The slice runs remotely. Decides KILL-FLG-01 (§67.2 trigger). Decides KILL-VV-COST (§67.2 trigger). | e2e refusal |

#### WP-M0-01 · Store and pilot (M0; Flange)

Owner crates: forl-store `fsqlite`; forl-vv/vv-m0. Gates: M0 exit record. Prerequisite WPs: WP-WK0-01, WP-WK0-02. Plan sections: §58.

| Bead | P | Title | Depends on | Acceptance (test) | Log |
|---|---|---|---|---|---|
| BD-005 | 0 | EPIC: the store | BD-003 | It keeps what it was given. | e2e |
| BD-006 | 2 | Pilot reads *(exempt: outreach; conditional: pilot-signed)* | BD-005 | The pilot reads its own rows. | e2e |
| BD-007 | 0 | M0 exit | BD-005, BD-003 | Records the verdict of every gate above. | gate human |

## 73. What comes after
