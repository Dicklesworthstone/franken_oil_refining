# forl-archetype

FORL's refinery as a library (RC-57). Crude comes in; products, heat and power go out; every atom and every joule between them is counted. Until RC-57 it
stood in example programs, which no command and no other crate could call.

## What it holds

- `site`: the refinery in one hour. `site::run(&basis)` settles its usual hour. `site::usual_size` gives the plant as it is built, and `site::run_in` runs another
  hour of the same plant. `site::told` prints every quantity of every unit, for a refinery built for the hour that is asked. The modules below it are the parts of
  the plant, one file to each: both towers, the gas plant, the preheat train with the desalter in it, the naphtha's hydrotreater, its own fuel gas and steam, machines, pumps, cooling
  water, and the balance over its border.
- `site::desalter`: the water that washes the crude, what it does with the heat, and the salt on both sides (BD-112.1). The salt is the crude's own sodium. A crude whose
  sodium nobody measured has no numbers for it (`None`), and is washed all the same. The water that stays in the crude is the third feed of the tower. What the brine takes along has a line of
  its own at the border, `OwnGas::desalter`.
- `state::state(&hours)`: a day as the table that the 3D scene draws, format `forl.plant-state`, version 1.
- `year::table(cells)`: the usual hour in every hour of the weather of 2019.
- `air::up`: what an hour sends up each chimney, counted molecule by molecule by `forl-emissions`. There is no flare in it.
- `limits::nearest`: how near every unit came to what would stop it in an hour, the nearest first (BD-111). It keeps the plant's own limits apart from the ranges
  in which a model was set or tested.
- `worth`: what a barrel of Merey may cost beside one of Leona, from the products of two hours and forty years of real prices (RC-61). It foretells no price: that was tried and failed.
  `Settings` says which setting of the crude tower earns the most at the same prices (RC-66).
- `site::Hour::crude`: the crude of an hour over the usual one. The flows of both crude towers go with it and the reactors stand. `site::run_suited` sets the reformer's inlets again.
- `site::weeping`: the least crude that the crude tower can take before its trays weep, from a published law and a measured pressure drop (BD-111). It stands on the
  tower's node as a least feed, so an hour with less is refused (108).
- `sulfur_trip::trip`: one of the two sulfur trains stops, and the crude comes down until the other takes all hydrogen sulfide. It says what a flare burns until then.
- `flare::Release`: a gas in the flare with the least steam that its tip may get, held against 40 CFR 63.670, and the natural gas without which it would break that
  rule (BD-118.1). The tip is that of a flare in Detroit whose burning was measured.
- `trip::sheds`: the high steam main after the boilers lose their fire, and which users have to give up their steam, and how soon, so that the rest go on.
- `site::vectors`: units that FORL has no model of, each as the yields of a plant's own day (BD-119). So far a hydrocracker for gas oil, a
  deasphalter, the extraction of lubricating oil, a visbreaker (`site::vectors::visbreaker`) and an asphalt still (`site::vectors::blower`). The refinery has none of them, and no other module uses one.
- `site::alkylation`: an alkylation told by its reactions, one isobutane for each olefin (BD-119). The refinery has none either.
- `site::isomerization`: two reactors for pentane and hexane, told by lines over their outlet's temperature (BD-119). The refinery has none either.
- `site::polymerization`: the cracker's olefins joined in pairs, all of it unverified and without a lever (BD-119). The refinery has none either.
- `site::sulfur`: the plant that makes liquid sulfur of both acid gases (RC-60). `balanced` runs one with the caller's gases, beds and pressures, and finds the air.
  A bed that sulfur would wet and an acid gas without hydrogen sulfide are refused. `closed` runs it with the unit behind it.
- `site::tail_gas`: that unit (RC-68). It turns what the beds leave into hydrogen sulfide, washes it out with a small amine circuit and sends it back to the
  furnace. A tail gas with too little hydrogen, one that would wet the bed with sulfur, and one that is too dry for a quench are refused.
- `choice`: an hour as some fifty numbers, for Leona crude or a mixture with Merey. `Built::takes` sets the refinery for the mixture first.
- `planner`: the same refinery as its planner sees it (BD-119). `planner.tsv` holds two hours of it, and `plan` tells every stream of a crude between them by one vector a unit,
  without running a tower or a reactor. A lever is not in the table. A crude outside of it is refused (106).

## What it promises

- Every element of the whole site leaves to the last count, and the heat closes to the joule (`atoms_lost` and `heat_lost` are 0 in every hour that settles).
- The same call gives the same bytes on x86-64 and on aarch64.
- Every unit that is one of the plan's 25 kinds runs on a row of `registries/unit_cards.toml`, which says what its model rests on (BD-111), and a receipt
  names that row. `site::refinery::cards` loads the table.
- Beyond the range of a unit's law it refuses, with the code and the words of that unit.

## What it does not promise

- **The refinery is invented.** Most units were held against a printed plant, and `docs/twin.md` says how far each missed, and which are invented. The whole has met none, so take no
  number from here to a real plant.
- **It is not the archetype of the plan's section 51.** That one is compiled from public records for a refinery that exists, with a passport of what is not known.
  Nothing of it exists: no `CompiledArchetype`, no matched site, none of its gates, and no use of the lane `ArchetypeSimulated`. The refinery here runs in the
  lane `synthetic`.
- A setting is a factor on a flow. A caller has to keep `Hour::run` below the 35 runs of `site::run_dates`, or the call panics.

## Why other crates take its files by path

The tests of forl-flowsheet and forl-unitops use this refinery, and it depends on both. A dev-dependency back on it would close a circle (`dev_edge_cycle`).
So their tests and examples mount these files with `#[path]`, a module here names another one with `super`, never with `crate`, and the examples keep their names
and their output.

    cargo test --locked -p forl-flowsheet --test crude_refinery --test crude_state --test crude_choice -- --nocapture

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "site", paths = ["src/site/**/*.rs"], forbid_imports = ["state", "year", "choice"] },
  { name = "state", paths = ["src/state/**/*.rs"], forbid_imports = ["year", "choice"] },
  { name = "year", paths = ["src/year.rs"], forbid_imports = ["state", "choice"] },
  { name = "air", paths = ["src/air.rs"], forbid_imports = ["state", "year"] },
  { name = "choice", paths = ["src/choice.rs"], forbid_imports = ["state", "year", "air"] },
  { name = "flare", paths = ["src/flare.rs"], forbid_imports = ["state", "year", "air"] },
  { name = "limits", paths = ["src/limits.rs"], forbid_imports = ["state", "year", "air"] },
  { name = "planner", paths = ["src/planner.rs"], forbid_imports = ["state", "year", "air", "limits", "trip", "sulfur_trip"] },
  { name = "trip", paths = ["src/trip.rs"], forbid_imports = ["state", "year", "choice", "air"] },
  { name = "sulfur_trip", paths = ["src/sulfur_trip.rs"], forbid_imports = ["state", "year", "air"] },
  { name = "worth", paths = ["src/worth.rs"], forbid_imports = ["state", "year", "air"] },
]
```
