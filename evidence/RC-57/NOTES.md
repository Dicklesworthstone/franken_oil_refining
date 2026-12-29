# RC-57: the refinery from crude is a library

Recorded on commit `c25a7026917d8d6b71a044c8a16be266b8d50ac5` on x86-64 Linux, and as aarch64 machine code under emulation where a file says so. `lane=synthetic gate_eligible=false`: the refinery is invented.

| Criterion | Where it is shown |
|---|---|
| Day and year are the same bytes as before the move, from the old examples and from the library, on both processors | `bytes.txt`, `aarch64_bytes.txt` |
| Every test that took the refinery in by path runs under its old name | The push gate ran the tests of every crate on this commit; `test_crude_state.txt` and `test_weather_year.txt` are two of them |
| The chimneys carry every atom of every flue gas, and one without a chimney fails | `test_air.txt` |
| The contract says what the crate holds and what it is not | `crates/forl-archetype/CONTRACT.md` |

- **What the move nearly lost.** `example_math` forbids mathematics whose last digit differs between Linux and macOS. It read the crude's figures only because an example took them in by path. In the library nobody would have looked at them: `xtask check-libm` reads kernels, and this crate is none. The test failed for that reason and now reads the library's files.
- **The aarch64 run is an emulated one.** The build host with a real aarch64 processor had no room on its drive, so both the old examples and the command were built for aarch64 and run under `qemu-aarch64` on x86-64. The digests from before the move come from a real one (`evidence/RC-33.90/aarch64_day_and_year.txt`).
- The library adds no physics. No level in `docs/twin.md` moved with it.
