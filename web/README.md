# franken-refining.com

One long page, built by Bun and served by a Cloudflare Worker. Its figures run FORL's own crates, compiled to
WebAssembly, in the visitor's browser. Each chapter also has an address of its own (`/plant/`, `/decide/` and so on),
which opens the same page there and carries that chapter's share card.

[`TWIN.md`](TWIN.md) describes the 3D sulfur plant: its physics, its real weather, every input with its source, how it
compares with a working plant, and what is simplified.

```bash
bun install
bun run wasm     # compile the engine on an rch worker, into engine/dist/ (ignored by git)
bun run motion   # compile the 3D scenes' physics on an rch worker, into motion/dist/ (ignored by git); `bash motion/build.sh test` tests it
bun run light    # retrace the plant's lamps after its geometry changes, into media/plant-light.gz (RAYS=10 for a quick draft)
bun run twin     # refill the tables of TWIN.md from the scenes' physics
bun run state FILE  # cut data/reformer.json, data/crude.json, data/riser.json, data/tubes.json, data/exchanger.json, data/turbine.json, or data/whole.json, data/gas.json, data/warm.json and data/power.json together, from a state that FORL wrote; on an rch worker, `cargo run --release -p forl-flowsheet --example plant_state` writes the first one's FILE, `-p forl-unitops --example crude_tower_state` the second one's, `--manifest-path web/engine/Cargo.toml --bin riser_state` the third one's, `--bin tubes_state` the fourth one's, `--bin exchanger_state` the fifth one's, `-p forl-flowsheet --example crude_state` the last one's, and `--bin turbine_state -- DAY` turns that last one into the sixth one's
bun src/game.ts FOLDER  # put the months that the page offers into data/month.json, data/hours.tsv and data/proof.jsonl, from what refinery_month printed on a build host
bun run same     # run that physics in WebKit, Firefox and Chromium, and compare the results bit by bit (about a minute)
bun run build    # write out/, then check links, ids and text
bun run serve    # http://localhost:8788
bun run test     # type-check, hold the engine to the repository README's published answers, and the scenes to their physics
bun run share    # re-photograph the 3D scenes, the 16 share cards and the touch icon (needs Chrome and ImageMagick), then build again; `bun run share stills` takes only the scenes
bun run deploy   # build and publish
```

| Path | What it is |
|---|---|
| `engine/` | A separate Cargo workspace. `forl-web` answers JSON requests by calling the crates and the repository's examples; ten other programs are those examples, unchanged. `riser_state`, `tubes_state`, `exchanger_state` and `turbine_state` run on a worker only and write what `data/riser.json`, `data/tubes.json`, `data/exchanger.json` and `data/turbine.json` are cut from. `rings_poured` pours the catalyst of one reformer tube ring by ring into `data/rings.bin`, also on a worker. |
| `motion/` | A separate Cargo workspace on FrankenSim's crates: the furnace's chemistry and flame, the compressor, the geared blower, the fans, the cooling tower and its cloud, the wind, the sky and the falling sulfur. `given.rs` holds the inputs with their sources, `checks.rs` the comparisons with real plants, and `pins.sh` the commit of each sibling repository that it is built from. |
| `src/plant3d/` | The models, as code. `kit.ts` makes shapes, `parts.ts` the fittings, `yard.ts` the plant, `tower.ts` the cooling tower, `trees.ts` the pines and oaks, `field.ts` where the grass and the woods beyond the fence stand, `machines.ts` the five cutaways of this plant, `trayed.ts` what every tower with trays is made of, `column.ts` the crude tower, `bundle.ts` the exchanger that clogs, `cracker.ts` the catalytic cracker, `gasplant.ts` the gas plant's four towers, drum and kettles, `reactor.ts` the reformer's four reactors, `fired.ts` the furnace that makes hydrogen, `blading.ts` and `turbine.ts` the steam turbine's blades and the machine round them, and `moving.ts` what turns. `bake.ts` traces the lamps. The yard uses the cutaways' own compressor, blower and furnace, with their covers on. |
| `src/exhibits.ts`, `src/bench.ts` | The words and the markup of the machines section. |
| `data/` | The real inputs: `assays.json`, eight crude assays from the US Strategic Petroleum Reserve; `prices.tsv`, seven monthly price surveys of the EIA from 1994 to 2022, all in the public domain, and `prices.json`, the 334 months that have every price; `weather.json`, a year of hourly weather at Lake Charles, Louisiana, from NOAA; `haze.txt`, NASA's haze by month; `gases.txt`, NASA's thermodynamic tables; and `refineries.json`, the sulfur capacity of US refineries from EIA. The script beside each one rebuilds it from the published files and says where they are. `reformer.json`, `crude.json`, `riser.json`, `tubes.json`, `exchanger.json`, `turbine.json`, `whole.json` and `gas.json` are results of FORL's own models instead: `src/state.ts`, `src/crude.ts`, `src/riser.ts`, `src/tubes.ts`, `src/exchanger.ts`, `src/turbine.ts`, `src/whole.ts` and `src/gas.ts` cut them from the files that these write: the examples `plant_state` of `forl-flowsheet` and `crude_tower_state` of `forl-unitops`, the programs `riser_state`, `tubes_state`, `exchanger_state` and `turbine_state` of `engine/` and, for the last two, the example `crude_state` of `forl-flowsheet`. |
| `src/twin.ts`, `src/hours.ts` | What the build asks the scenes' physics for, and how an hour of the weather is read. `proof.ts` writes the page's section on checks and inputs, `hourbar.ts` the row that picks an hour, `readings.ts` the plant's numbers in that hour, and `manual.ts` the tables of `TWIN.md`. |
| `src/home.ts` | The page's words. Numbers quoted in the prose are read from the engine at build time. |
| `src/data.ts` | Everything the page reads: engine replies, the registries, and the forecasts in `../forecasts/wk0/registrations/`. |
| `src/repo.ts` | Reads the repository as last pushed to `origin/main`, through git, so work that is unfinished or still being tested never reaches the page. |
| `src/domains.ts` | The capability map: which crates, unit models and test files belong to each subject. The counts come from the source at build time. |
| `src/figures/` | One module per figure. The build draws each from a real engine reply, and the browser redraws it with the same function. `whole.ts`, the sheet of the refinery from crude, draws `data/whole.json`. |
| `src/client/` | The page runtime, the WASI shim and its worker, and the two 3D scenes: `plant.ts` behind the headline and `bench.ts` for the machines. `daylight.ts` lights the first one with the sky of an hour, `rain.ts` lets its rain fall, and `year.ts` runs the map of the year. `shop.ts` runs in two workers: one steps the scenes' physics, the other draws up their shapes. `fade.ts` dissolves one picture into the next, and spreads long work over frames so that nothing stands still. |
| `src/second.ts` | Checks a month of the planner, move by move, and proves its ceiling again, without any of FORL's code. `scripts/verify/check_month.py` is the same check in Python. |
| `src/stills.ts` | The photographs that stand in for the scenes until those are ready, one for each common shape of window. |
| `src/cards.ts`, `src/cards.css` | The share cards, drawn from the same data. `share.ts` photographs them, and the build says when a photograph is out of date. |
| `src/build.ts`, `src/check.ts` | Bundles, hashes and writes everything, then checks it. |

When a scene's physics changes, run `motion`, then `twin` and `same`. Two scenes start from a saved state, so a change to
`flame.rs` also needs `bun motion/warm.ts furnace`, which lights the furnace again, and a change to `sulfur.rs` needs
`bun motion/warm.ts pile`, which pours the heap again. Run `motion` once more after either. When the yard's geometry changes, run
`light`: a test fails until the traced light belongs to the plant as drawn. When a scene looks different at its start, or
its camera moves, run `share stills`: the scene fades in over its photograph, and the two have to show the same view. For a
minute or two after `deploy`, Cloudflare serves the old and the new version side by side, so wait before checking the live
site.

When the model changes, run `wasm`, `test` and `build`. A test fails if the copy's claims stop being true. After a
change to `data/prices.tsv`, run `data/prices.py` on it, then `wasm`, because the engine carries the prices and the assays inside it.
If no rch worker is free, a dsr host may compile either workspace, and `bash engine/build.sh pack <directory>` or
`bash motion/build.sh pack <module.wasm>` collects the result.
