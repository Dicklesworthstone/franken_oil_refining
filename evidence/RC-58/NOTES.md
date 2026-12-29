# RC-58: `forl`, a command that can be installed

Recorded on commit `8e7f7a8e2ce8bf93d8a21133d1bf2a6083793684` on x86-64 Linux. The command came with the commit before, `c25a7026917d8d6b71a044c8a16be266b8d50ac5`.

| Criterion | Where it is shown |
|---|---|
| `cargo install` gives a program that answers every call it lists | `calls.txt` |
| A setting outside the plant's laws is refused with its registered code and exit code, as text and as JSON. Wrong words exit 2 | `calls.txt`, `test_forl.txt` |
| Program and library agree, and a build without the feature says how to get the other one | `test_forl.txt`, which holds both builds |
| The gate notices a planted fault behind the feature | `planted.txt`: faults 13 and 14, one for clippy and one for the tests |
| README shows the command | "Start here" |

- **What it is not.** No envelope, no registry of verbs, no store, no daemon. BD-101 stays open, and G-SG-01 is not touched.
- **The push gate had a blind spot.** It never compiled what stands behind a feature, so a fault there would have passed. It does now, for every feature that the milestones name for a later crate.
- **It still had it for these two commits.** The gate judges with the `xtask` of `main`, and there the change came only with this work. So the tests behind
  the feature did not run when `c25a7026917d8d6b71a044c8a16be266b8d50ac5` was judged, and one of them was red: `no_number_makes_it_panic` allowed the exit codes 0 and 3, and pure Merey is
  refused with 902, which rightly exits with 5. The run for this evidence found it. The test was wrong and the command was right. The next commit holds the
  mended test, which asks for the exit code of the refusal's own row, and all tests pass there.
- **And its first repair broke something else.** On `8e7f7a8e2ce8bf93d8a21133d1bf2a6083793684` the gate built the tests of `forl-cli` only with the feature. A test that exists only in the build
  without it seemed to have vanished, so the gate would have refused every commit that touches `forl-cli`. The planted faults alone could not show that: a gate that
  refuses everything refuses them too. It was seen when one fault was refused for two reasons. Commit `4981966d847d564ca4039275cbb17f31344ad620` builds both ways, and
  `planted.txt` also holds a harmless change, which passes.
