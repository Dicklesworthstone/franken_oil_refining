# RC-33.32: the hydrogen plant of the published refinery gets its shift, its furnace and its stack

The hydrogen plant is whole now. Its gas passes three shift beds and a purifier of its own, and the off-gas burns under the tubes with the purge gas of the hydrotreater's loop and natural gas. The stack of that furnace misses the 54 numbers of 18 stack tests in Detroit by 9.50% (root mean square), where the rule allows 10%. NETL's stack for the same hydrogen misses them by 19.91%. The margin is thin, and the flow alone is missed by 12.1%. All answers were known beforehand, so this is a check and no forecast.

Tested on 2026-12-23 on x86-64 Linux, on a clean clone of commit `57824de8f89e520115cd2b42b6d37ef618c1129f`. The whole workspace passed on the same commit (2,872 tests, 0 failed). It was not run on aarch64.

| Criterion | State | Where it is shown |
|---|---|---|
| The shift converts within 2 points of NETL's 97.2% from NETL's own gas, and a second calculation agrees | Met: 98.47%, 1.3 points above | `test_hydrogen_plant.txt`, `e2e_rc_33_hydrogen_plant.txt` |
| The network's stack is held against the 54 numbers of Detroit beside NETL's scaled stack, misses first, and the level follows only from the rule | Met: 9.50% against 19.91%. The level of the stack was 3 and stays 3 | The same two files, and the section "The hydrogen plant behind the tubes" in `docs/twin.md` |
| Atoms close exactly, heat closes for the whole site, and both refusals of the furnace have a test | Met: 362.50 t/h in and out, 0 J of heat left over | `test_published_units.txt`, `e2e_rc_33_published_refinery.txt`, `test_hydrogen_plant.txt` |
| The state file carries shift, furnace and stack, its checker passes, no existing row changed its name or unit, and only the mixer's rows are gone | Met | `test_plant_state.txt`, `e2e_rc_33_state.txt`, `changed_rows.tsv` |
| `docs/twin.md` lists every number of the network that changed, and `joints` holds no invented recovery or absent shift | Met | The table "What changed in the rest of the network" |

`check_figures.txt` holds the check of every printed figure against its paper.

## Changed against the first plan

The bead was rewritten openly at 17:26 UTC, before the network was calculated. The first plan had overlooked that one purifier served both reformers. Now each reformer has its own. Both recover 89%, the value that IEAGHG prints, where 87% had been assumed.

## Numbers

| Miss over 18 tests, % | The refinery's furnace | NETL's stack for the same hydrogen |
|---|---|---|
| Dry flue gas | 12.1 | 27.3 |
| Water | 10.9 | 15.2 |
| Carbon dioxide | 2.4 | 14.6 |
| All 54 | 9.50 | 19.91 |

`changed_rows.tsv` lists the 222 rows in the first hour of the state file that have another value now, before and after. 39 rows of the mixer that fell away are gone, and 391 are new. No row that stayed changed its name, unit, level or source. `refinery.jsonl` is the report of the whole site.

The ninety-day run gives the same as before: the hydrotreater ends 1.8 K hotter, and no row moves by more than 0.0001 °C.

## Found on the way

- **A refusal with a code that this crate may not raise.** The furnace first refused with 902. The workspace's own lint found it. A bad setting is 110 now and a missing gas 106.
- **Three values of the state file claimed a printed source that does not print them**: the inlet temperatures of the second and third shift bed, and the pressure in the stack. They are marked as invented now.
- **One micromole of hydrogen sulfide can stay unburned.** Two of them burn together, and the balance counts whole micromoles.

## What this does not show

- **The purge gas in the fire.** With it the refinery's own stack differs from Detroit's numbers by 24.9%. It is another fuel, and no plant here tests it.
- **Why the flow is 12% too low.** The tubes get their gas at 500 °C and NETL's at 370 to 399 °C. In the chain of RC-33.31 that number alone lowers the flow by 6.7 of the 7.2% that lie between the chain and the network. The reports from Detroit do not print it.
- **The heat that goes into steam and walls.** It is what the tubes and the flue gas leave over. Nothing measured stands against it.
- **Two of the three inlet temperatures of the shift.** NETL prints only the first.
