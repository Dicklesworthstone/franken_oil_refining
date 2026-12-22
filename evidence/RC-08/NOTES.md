# RC-08: the owner's rulings of 2026-12-22, applied

| File | What it holds |
|---|---|
| `rulings.jsonl` | One row per ruling: question, options, choice, date and the ADR's digest |
| `wk0_rulings_check.txt` | The rulings packet consistency check with its self-test (five planted changes, each found) |
| `test_bd_031.txt`, `test_bd_031_routes.txt` | The two tests that hold rulings B, C and D |
| `check_br.json` | The task graph after the edits: 0 errors |

The tests ran on the dsr build host, native aarch64 macOS, at commit `b48162e`. x86-64 was not run. The packet check
was run again on the same day, after the gap rule was applied. The task graph check ran just before; no task has changed since.

- **A:** the criterion "Each entrant remedy resolves to the installed verb for its phase." is on BD-196.3 word for word, and
  `br dep cycles` finds none.
- **B:** ten of the 15 verb remedies are M1 and nine acts are registered. Five remedies stay open; marking them M1 would be
  false, because M0 code can raise them.
- **C and D:** `xtask lint refusals` has no open site, down from 11.

The packet is `docs/owner/wk0_rulings.md`, and the rulings with their limits are ADR-030.
