# RC-33.6: tubes foul, a coke drum's wall heats, a catalyst ages

Measured on 2026-12-22 on native aarch64 macOS, on a clean clone of commit `ad10b4e`. On the same clone the whole workspace passed
(2,698 tests, 0 failed). The tests ran with `CARGO_PROFILE_DEV_OPT_LEVEL=1`, the script in the release profile. Nothing was run on
x86-64: every `rch` worker was full.

| Criterion | State | Where it is shown |
|---|---|---|
| Halving the time step changes each trajectory by less than a stated bound | Met | `e2e_rc_33_slow_state.txt`: ninety days in whole and in half steps. The bounds stand in `BOUNDS` of `scripts/e2e/rc_33_slow_state.sh`, the largest change of each state in the column `halved` |
| At least one trajectory is compared with a plant record | Met | Three are, in `test_slow_state.txt` (table below) |
| Mass and energy close at every step | Met | The example checks each step and stops at the first that fails: 259,927 balances in whole steps, 519,578 in half steps. The tests check the three states again by themselves |

`days.tsv` has one line for each day, unit and state: `day unit state value of`. The script also writes `log.jsonl`, which holds the same
numbers with the time of each line. It is not stored here (318,631 bytes, BLAKE3
`f96fe15775f6c19a222d7fd8be4e85774adc414fe4e94d6efae52c26ca852aff`).

## Against plants

| State | Record | Set on | Judged on | Typical miss | A plain copy of the first record |
|---|---|---|---|---|---|
| Deposit in two preheat exchangers | Diaz-Bejarano et al. 2017, charts of 1,120 days | One constant, on period E05-P1 | E05-P3 | 0.90 m² K/kW of up to 8 | 1.10 |
| | | | E02-P2 | 0.58 | 0.62 |
| Outer face of a coke drum | Orino and Bedoya 2016, a chart of six fills | Three constants, on one fill | The five others, for each fill in turn | 42 °F (12 to 106) | 50 (12 to 107) |
| Temperature of a diesel hydrotreater | Refinery Operations, 18 May 2011 | The ageing, on days 1 to 216 | The leg after that | ageing 1.0 °F a month, plant 5.6 | |
| | | | The way back to about 10 ppm | 10.6 °F, plant about 14 | |

- The crude's outlet was measured by a thermometer, the deposit worked out by the paper's authors. At the outlet the model misses by 3.1 and 1.1 K. The copy's
  deposit gives 1.8 and 1.2.
- The published fouling rate predicts no fouling at all at these two exchangers: it was measured in a laboratory. The constant set here is 13.5 times as large.
- None of the three beats a plain copy clearly, and the catalyst misses its record. So all three are at level 2 of `docs/twin.md`.

## Two referees

- `scripts/plant/slow_reference.py` solves the three with SciPy by other methods.
- `wall_referee/` solves the drum's wall with FrankenSim's own conduction chain (`fs-thermal`) at the pinned revision, on the same cells and steps. The two agree
  within 0.0000001 K. `wall_referee/build.sh` repeats it. It needs local clones of FrankenSim and asupersync, and it builds outside FORL, because
  `fs-exec` below `fs-thermal` looks for asupersync beside FrankenSim's folder.

## What went wrong on the way

- An early trial, with the crude's heat and conductivity typed from memory, gave 1.56 and 0.34 instead of 0.90 and 0.58. With the printed equations of 1929 the
  verdict of the first period turned round. That is why the notes call the model and the copy equal.
- The first bound for a drum fill on its own constants, 15 °F, came from readings every half hour. The test reads every two hours, where the worst fill misses by
  15.4 °F.
- The slide with the six fills contradicts itself: its heading and its legend name different inlets. A slide of another deck used here, on the same drum's
  plates, carries the word "confidential", although a trade site hands the deck out. Only the plate's thickness is taken from it.

## What this does not show

- Tanks. The bead's title names them, its scope does not, and nothing here changes a tank.
- A drum pair of a real plant. The steel, the coke's rest after about three and a half hours and the loss to the air come from the record; what touches the wall from the
  inside in the other phases is invented and says so in the example.
- Fouling inside the refinery of RC-33.12. It has no crude unit yet, so the two exchangers stand beside it.
- Anything about the life of a drum's wall. No stress is computed.

In the records, the build folder is written as `$CARGO_TARGET_DIR` and the output folder as `OUT`. Nothing else was changed.
