# forl-cli

The `forl` command (RC-58), a first slice of the plan's section 41.6. The whole command is BD-101.

    cargo install --locked --path crates/forl-cli --features refinery,month
    forl
    forl refinery hour --diesel 920
    forl refinery air
    forl refinery limits
    forl refinery crude --from 2012 --to 2021
    forl refinery best --merey 200
    forl refinery trip --after 20
    forl refinery sulfur --merey 200
    forl refusal 903
    forl month play

`forl_cli::answer(&words)` gives what goes to standard output and standard error, and the exit code. It reads no file and no clock.
`forl_cli::run(&words)` also plays `forl month` (RC-64), which hears and tells its player over standard input and output while it runs.

## What it promises

- `forl` alone lists every call. A wrong word exits 2 and names a call that works.
- A refusal of the plant goes to standard error with its registered code, what helps, and the unit's own words. Standard output stays empty. With `--json` the
  refusal is the answer on standard output. The exit code is the one of the code's row in `registries/refusals.toml`, or 3 where a refusal has none.
- `forl refinery best` ranks the settings that the plant's laws allow, and names each of the others with its code (RC-66). It ends with a refusal only if the crude
  itself or the usual setting is refused.
- `forl refinery limits` tells how near the units of that hour came to what would stop them, the nearest first, and keeps the plant's own limits apart from the
  ranges in which a model was set or tested (BD-111). The page shows what has less than half of its room left, and `--json` shows all.
- Exit codes are those of section 60.9. 1 is never used.
- `forl refusals` and `forl refusal CODE` read the catalogue that is generated from the registry, so no second list can go stale.

## What it does not do yet

- No envelope `forl.envelope.v1`, no authority flags, no `robot-docs`, no `verbs.toml`, no store and no daemon: BD-101 and BD-196. The JSON of this slice is not a
  frozen format.
- It runs only the invented refinery of `forl-archetype`. No number of it belongs to a real plant.

## The features `refinery` and `month`

This crate begins with milestone M0 and the refinery's with M1, so the edge stands behind a feature (section 60.4). A build without it answers `forl refinery` with
exit 4 and the command that builds the other one. The push gate's clippy reads the crate both ways.

`month` is the same for `forl-arena`: ships, tanks, prices and FORL's own managers around that refinery. What it promises stands in that crate's contract.

At a terminal `forl month play` writes tables (RC-65), and into a pipe or a file it writes the lines of JSON that a program reads. `--table` or `--json` before
`play` picks one. The tables are made from those lines and from the usual prices, which the rules name too, so a person sees no more than a program.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs", "src/main.rs"] },
  { name = "month", paths = ["src/month.rs"], forbid_imports = ["refinery", "refusals"] },
  { name = "refinery", paths = ["src/refinery.rs", "src/refinery/**/*.rs"] },
  { name = "refusals", paths = ["src/refusals.rs"], forbid_imports = ["refinery"] },
]
```
