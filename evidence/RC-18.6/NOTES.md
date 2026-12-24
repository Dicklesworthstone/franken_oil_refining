# RC-18.6: one digest for the receipts of a split

Commit `353bcf3439da28dc299f4fd6dca2a53845126cb8`. Before means `dc70492f34a70ac0f967e51ed4db5ba5471ba51a`, the commit of RC-12.2's runs in
`evidence/RC-12.2/run-1` to `run-3`. The commits between them add a crude tower and a law for naphthas, which the generated plants do not use.

| Criterion | Where it is shown |
|---|---|
| The cost of an hour before and after, three runs each, with 14 and 31 units at L0 and the causes | `before-after.md`, from `run-1` to `run-3` |
| Each new record written a second time in a test; a change of any field of any receipt gives another digest | `forl-balance/rc_18_receipts` for the list of receipts; `forl-world/tests/records/mod.rs` and `scheduled_linefill` for the other four |
| Nothing but digests changes | README's outputs, below; the pinned digests of forl-balance and forl-tankage are untouched and pass |
| Every planted fault noticed, or its miss reported | `faults.txt`: 37 of 37, below |

## What an hour costs

Refinery-years per core-hour on the same Apple M4, with no other build or test, over three runs each:

| Plant with 180 components, 6 units at L1 and 60 tanks | Before | After |
|---|---|---|
| 14 units at L0 | 58.4 to 58.5 | 102.7 to 104.2 |
| 31 units at L0, as in the composed hour of section 13.9 of the plan | 35.2 to 35.3 | 63.1 to 63.9 |
| 14 units at L0, and every unit sees every cut | 25.7 to 25.8 | 50.9 |

The gate asks for 300. What these plants lack, and that they are no bound for a real one, stands in `evidence/RC-12.2/NOTES.md`. BD-094 takes
the reading that counts for BET-02, not this one. x86-64 was not timed.

With 14 units at L0 the rate is the mean of 240 hours of 4.0 ms. In the 24 hours that are taken apart by cause, the receipts of the units' splits
fell from 2.43 to 0.51 ms, the audits of the units from 0.55 to 0.20 ms, the
records of the hour from 0.32 to 0.08 ms and the receipts into tanks from 0.92 to 0.73 ms. The largest costs are now the receipts into tanks (19%),
the drums (17%), the splitters (14%) and the receipts of the units' splits (13%).

## Digests

- New tags: the list of receipts (`forl.balance.exact-card-apportionments.provisional.v1`), the step, the settled hour, both kinds of boundary
  settlement and the linefill arrival (`v2`).
- Seven more tags of the fixed runs of `rc_12_scaling` hold one of these. Their digests changed and their tags did not: the kernel transition, the
  sequence interval, the boundary operation, the modeled quality release, the operating transition, the operational checkpoint and the tank
  availability. 59 tags have the same digests as before, among them those of stream inventories, tanks, farms and unit steps.
- README's 117 commands: 79 digests in 57 commands changed, and 125 did not. No other character differs. Native x86-64 Linux and native aarch64 macOS
  print the same.
- `scripts/e2e/rc_18_digest_cost.py` compares the older commits of RC-18.1 to RC-18.4 by their tags. Given this commit as the later one, its last
  step stops and names the digests that moved.

## Left out, and not covered

- **A shorter record for stream inventories**, which this bead first asked for. It took the hour from 3.99 to 3.67 ms with 14 units at L0 and from 6.52
  to 5.91 ms with 31, over six rounds in turn on the M4. It would have changed the ids by which rundowns and lots are sorted, and so possibly amounts
  of 1 fg and the class that a refusal names. The bead was amended on 2026-12-24.
- **Two parts of a step's record** are not written a second time in a test: the number of steps back and the gross utilities. This change does not
  touch them. `forl-flowsheet/bd_120_graph` shows that gross utilities move the digest; no test shows it for steps back.
- **Values that a record takes from the receipt itself**, such as the graph's digest or the enthalpy model: the second writing takes them from the same
  place, so it would not see a wrong one.
- **A linefill draw** still gives each of its receipts a digest of its own in forl-tankage, besides the new one for the list.

## Checks

- The whole suite on native aarch64 macOS at the commit above: 2,717 tests of the crates and 387 of xtask passed, none
  failed and none were ignored. The seven lints exit 0.
- An independent reader, an AI session started for this, went over two drafts. The first time it found that the shorter inventory record could move
  amounts, that its stated reason was wrong, and that three records had no second writing in a test. The second time it found that the step's
  second writing met no recycle, no heating rate and no empty screen, and five sentences of the commit message that said too much. All of that was
  changed before the commit. It has not read this file.
- 37 faults were planted one at a time in the digests, the mix, the audit and the four records. In the last draft two went unnoticed, because the
  recycle in the test began at its own solution. A test with another start was added, and at the commit above all 37 are noticed.

## Files

- `run-1` to `run-3`: every plant timed (`grid.jsonl`) and the script's report (`model.md`), as in RC-12.2. No run is left out.
- `before-after.md`: these runs beside RC-12.2's.
- `faults.txt`, `test_rc_18_receipts.txt`.
