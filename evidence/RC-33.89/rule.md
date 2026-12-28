# RC-33.89 · Nothing for free: the refinery's heat closed from the crude to the cooling tower, with the boilers' own water in the circle
> Phase M1 · Reality check 2026-12-22 · Owner crate forl-flowsheet · Priority P1

## Purpose and value
A refinery cannot warm anything for nothing. FORL's still does, in six places and with 16.7 MW in the usual hour, 14.1 to 20.8 over the day. This bead finds the source of every kilowatt or takes the kilowatt away, and then a test demands that the whole site closes, from the crude and the gas at one border to products, chimneys, walls, cooling tower and wires at the other.

## Background and governing rules
- The network's books close already, unit by unit and to the joule. They say how much heat a unit takes up. They do not ask who gives it.
- docs/twin.md says since RC-33.79 that the feeds of two columns "are warmed by nobody, 5.8 MW", and that both reformates leave the refinery hot. `own_gas.rs` says that the heat won back from condensate is not in there.
- RC-33.83 found that a drum's book counts heat and work together, so that its loop of propane probably needs a little more cold.

## What is known already
Counted from the day 6109d543 (commit bd4d0cca) before this rule was written, for its first hour where nothing else is said:
- **Feed water.** The boilers take water at 125 °C. 57.495 kg/s of steam are made. 10.056 of them go into the process, 28.156 come back from the reboilers and 19.284 from the turbine, at 32 °C. The boilers let out another 0.277 kg/s boiling, against salt (RC-33.70), so 10.332 have to be made up. The reboilers' condensate comes back 15 K above its reboiler, as RC-33.73 has it. With make-up at 15 °C the water lacks 7.281 MW, 4.6 to 12.0 over the day. The deaerator needs 2.774 kg/s of steam from the low main, and the turbine gives 1.453 MW less.
- **All of it together**, counted with the mains and the turbine of RC-33.73 in Python: with the superheat's fuel taken from the boilers and the furnace's steam lowered, the turbine gives 2.52 MW less in the usual hour, 0.04 less in the hour with the most steam (its last part is full there and a valve takes the rest) and 2.13 less in the day's last hour. The day file leaves 7.445, 8.055 and -2.526 MW in those hours. What the tower's fans and pump take more is not in these numbers.
- **Two feeds and a gas.** The dehexanizer's feed is warmed from 311 to 358 K with 1.821 MW, the reformate stabilizer's from the cold drum to 405 K with 4.005 MW, and the gas before the pressure-swing unit from 283 to 311 K with 0.177 MW. Nobody gives any of it. Together that is 6.0 MW and not the 5.8 of docs/twin.md.
- **What comes over the border hot.** Steam for the crude tower, the vacuum tower, the cracker and the hydrogen furnace is taken hotter than its main: 0.727, 0.276, 0.490 and 0.806 MW, 2.299 together. The state file prints them and says "No fire gives it". The natural gas for the hydrogen furnace is fed at 773 K, 0.971 MW above its pipe. The cracker's air is 2.84 K hotter than its blower gives it, 0.144 MW.
- **Work.** Pumps put 2.016 MW into oils and amine and 2.770 MW into the cooling water, and no book ends with it. The machines' coolers take 0.495 MW more than the machines' work. Together the tower gets 1.15 to 1.21 in 100 too little in each of the 24 hours.
- **Two records of steam.** The network knows steam as an ideal gas, the mains know it by IF97. For the steam into both towers, the cracker and the hydrogen furnace they lie 0.239 MW apart, 0.05 to 0.09 in 100 of the fires' heat over the day.
- The twelve fires close already, up to the warmth of their own fuel, 0.357 MW, which they do not count.
- **The balance at the border, as design point 7 has it, was worked out over all 24 hours of that day.** More leaves than comes in, by 12.0, 15.5 and 10.1 MW in hours 0, 11 and 23. The gaps above, each worked out alone, add up to that in every hour within 7 W. So no gap is left without a name.
- **One more was found by FORL's own balance, after its first day:** the hydrogen furnace's air comes 7.85 K warmer than the air of the twelve fires, 0.060 MW. My count above took that air's temperature for the one outside, so it is not in the 16.7 MW.

## Seen before this rule was stamped
The code of points 1 to 8 stands as a draft, and it was run before the stamp. So judgments 1 to 3 are no longer blind. They are repeated on the commit, and only judgments 4 and 5 are open.
- **Its day** (sha256 `f1780db7`, 24 hours) is open at the border by 10.9 to 13.7 W, at most 3.2e-8 of what burns. That is the heat of the sulfur dioxide in the smoke, which the law of the fires counts as carbon dioxide's.
- **The second calculation** agrees with every line within 1e-9 of what burns, and with the four exchangers within 1e-8.
- **Of 303,672 numbers of the old day none is missing.** 284,064 may not move freely, 1,597 of them moved by a hair, by at most 31 micromoles and 13 J, and the others kept every digit. 93 objects are new. The lists and limits of judgment 3 were written after this was seen; draft 13 allowed two micromoles and would have failed by its own words.
- **The three kinds of named lines** reach 0.086, 0.059 and 0.093 in 100 of what burns, seen before their limit was written.
- **In hours 0, 11 and 23** the crude's heater burns 1.80, 1.04 and 1.93 MW more and the boilers as much less. The turbine leaves 5.13, 8.41 and -4.56 MW where it left 7.45, 8.06 and -2.53. Over the day it leaves 5.60 MW in the mean where it left 6.40, and power is short in five hours where it was in two. The tower takes 359.6, 392.9 and 342.4 MW where it took 367.0, 406.6 and 348.0.
- **forl-flowsheet's tests, and the month's in forl-world, pass on the draft.** The hundred months were not run.

## Scope
In: the water of the steam's circuit (condensate, make-up, deaerator), the source of heat for the two feeds and the gas, the superheat of steam that goes into units, the warming of the natural gas, the water that the boilers let out, the coolers of both reformates, the work of pumps and machines in the heat that the tower takes, the propane loop's share of it, the balance of the whole site, the month's power that hangs on it, documents.
Out: vented steam, cold that the gas behind the second recontactor could give back, tracing of pipes and tanks, leaks, a new heat exchanger network, exchanger sizes. The documents say so by name.

## Design and contracts
1. **The way of the water.** Reboilers' condensate leaves boiling 15 K above its reboiler and goes to the deaerator as it is, where the hotter part flashes. All of it comes back. The turbine's condensate comes from its condenser, by the one law of water that the condenser itself uses, and its pump stands before the deaerator. Make-up is what the process uses up, at 288.15 K (chosen). It also replaces what the boilers let out, which leaves boiling and gives nothing back. A deaerator mixes the three with steam from the low main to boiling water. The feed-water pump stands behind it, carries also what the boilers let out, and warms the water by about 1.2 K. The water still comes to the boilers at 398.45 K, so the deaerator boils that much colder. Its steam follows from the first law alone and passes the turbine's last part.
2. **Told beside, not judged:** make-up at 278 and 298 K; four fifths of the condensate coming back; make-up warmed by hot products up to 20 K below the deaerator, as three Italian refineries do in their own way.
3. **The two feeds and the gas.** Four exchangers stand there, the same four in every hour: heavy reformate and then diesel warm the stabilizer's feed, what diesel has left warms the dehexanizer's feed, and kerosene the gas before the pressure-swing unit. Diesel and kerosene come from the crude tower behind the crude's preheat. All three go to a cooler that takes them down to 311 K anyway, and a stream gives only what its own cooler would take. The vacuum tower's gas oils and residue go hot into the next heater, so they give nothing: their heat would have to be burnt again. Hot and cold stay 15 K apart at both ends and at nineteen places between them (15 K as at the other exchangers, invented), because a feed that begins to boil takes most of its heat at the hot end. What these four cannot give, steam from the lowest main that is hot enough gives. I chose the four after a look at the temperatures of the usual hour. Draft 12 let the coolest stream that can go first in every hour. A plant does not pipe itself anew each hour, and the heat that the tower no longer has to take is the same. The cold of that gas is lost: against the feed of the second recontactor, which comes at 311 K, it could be warmed to 296 K only.
4. **Superheat.** The steam for both towers and the cracker is superheated in the crude heater, and the heater burns more for it with the same chimney. Gela does so in both crude heaters. Trecate's coil lies before the last finned tubes that warm crude, and so does this one: the gas behind all of the crude's tubes would be colder than the steam has to become. In every hour the gas must be 15 K hotter than the steam at both ends of the coil, and 15 K hotter than the crude at both ends of the tubes behind it, or the hour is refused. The hydrogen furnace warms its own steam and natural gas with its flue gas first, under the same condition, and raises steam with what is left. The cracker's air keeps the 2.84 K, because its temperature belongs to another plant's print, and the furnace's air the 301 K that every gas into that furnace has in FORL (invented); the balance names both as given by nobody.
5. **Both reformates** get a cooler each behind the splitter, `LIGHTCOOLER` and `HEAVYCOOLER`, two new units of the network that end at 311 K. Most liquid products leave at that temperature; three leave a little warmer, at 313, 316 and 329 K. The splitter's own streams stay as they are, and the products `light reformate` and `heavy reformate` are now the coolers' outlets. So nobody who reads the streams can count their heat twice, and the month's tank gets them cold.
6. **Work.** A pump's shaft power ends as heat in its liquid and with it in the tower. Two pumps push the boilers' own water, 0.290 MW: that water keeps their work, as point 1 has it. Behind a machine the tower takes what the unit's own book and the machine's work leave, and not the interstage coolers once more. The loop of propane takes the drum's heat with the work of the machine and the pump that feed it.
7. **The balance stands at the border of the site.** All enthalpies count from the elements, as in the network's ledger, so what burns inside needs no line of its own.
   - In: crude at 303 K; natural gas at its pipe's 301 K; air for the fires, the furnace, the cracker's regenerator; make-up water at 288 K; power bought.
   - Out: every product as it leaves; the smoke of each chimney at its temperature, the cracker's behind its boiler; acid gases; water that condensed in a unit; what the boilers let out; heat into the tower; walls; what the motors lose; the fans' work, which leaves with the tower's air; power sold.
   - Three kinds of named lines beside them: the distance between the two records of steam, for each of the four streams that go from a main into a unit, from the stream's temperature and its main's pressure alone; the warmer air, 2.84 K for the cracker and 7.85 K for the hydrogen furnace; and the warmth of the fuel, which the law of the fires leaves out, from the mixed gas's own state alone. The first two are heat from nowhere, 0.239 and 0.203 MW, the third is 0.357 MW thrown away. Their sum is almost nothing and would hide them, so they are printed one by one and never only together, and each kind has a limit. To count the fuel's warmth would change every fire by 0.1 in 100, and this bead leaves ten of the twelve alone.
   - Each line comes from its own streams or its own law, and none from what the other lines leave over. The tower's line is the exception to look at: it adds up what each unit's own book leaves over, its fire's duty with it. So a heater whose duty is too large by a megawatt burns more, the tower takes that megawatt, the boilers raise less steam, and no gap opens. Point 9 says who holds the duties. The tower's heat is what `cooling` hands to the tower, the power is what machines, pumps, fans and turbine say. Steam, condensate and the deaerator stand inside the border and have no line. A mistake there shows as a gap.
   - `crude_state` prints every line for every hour.
8. No number of a unit that stands in the network moves. What moves is the crude heater's and the boilers' fuel, steam, turbine, condenser, tower, fans, cooling water, propane and power. All of the refinery's own gas is burnt before and after, so what the crude heater burns more the boilers burn less, and the fuel, the CO2 and the SO2 of all chimneys together stay the same. The turbine's parts, its condenser, the tower and the propane loop's machine keep their sizes, so the turbine runs at part load in the usual hour. New sizes would hide a part of what the heat costs.
9. **Who holds the duties**, because the balance cannot. A heater, a reboiler or an exchanger that passes a megawatt too much opens no gap: fire or main gives it, and the tower takes it.

   | Duty | Held against | By | Found on the day |
   |---|---|---|---|
   | crude heater, vacuum heater | what all trays and coolers of their columns say | `check_state.py`, "heats" | 0.138 and 0.095 in 100 of heater and spared heat, the same in every hour: 0.21 and 0.10 MW |
   | the reformer's four | the reformer's own book, with its exchanger | `tests/heaters_per_barrel.rs` | 1e-9 |
   | coker, cracker, gas oil hydrotreater | the streams before and behind them | `own_gas_reference.py --day` | within 1e-4, as it allows |
   | the naphtha treater's two | its reactor and its column | `naphtha_treater_reference.py --day` | 3e-6, 1e-4 allowed |
   | steam's reboilers of dehexanizer, stabilizer and splitter, with the condensers over them | each column calculated anew from the streams before it, with another equation of state's program | `site_balance_reference.py --day` | at most 8e-9, 1e-6 allowed |
   | steam's reboilers of the gas plant's desorber and stabilizer, with the condenser | the four towers calculated anew from the raw gas and both oils | the same | in the row above |
   | steam's reboiler of the regenerator behind the hydrotreater | the test's steam for a gallon, times the solvent of the day | the same | in the row above |
   | steam's reboiler of the own gas circuit's regenerator | absorber and regenerator calculated anew | `own_gas_reference.py --day` | within 1e-4, as it allows |
   | the exchangers: diesel, kerosene and heavy reformate that warm three streams | both sides: the feeds flashed from the streams before the columns, the givers' own cooling | `site_balance_reference.py --day` | 3e-9, 1e-6 allowed |

   There are twelve fires, and the table names eleven. The twelfth is the boilers'. Steam and turbine are worked out from its duty, so a wrong one opens a gap in judgment 1.

   The first row is the weak one. Column and network take light molecules from different records, and the cooling tower takes the difference. `check_state.py` allows 1 in 100, which would be 1.5 MW. The new end-to-end script allows 0.2 in 100. That limit was set after 0.138 and 0.095 had been seen, so it guards against a later change and judges nothing today. The reboilers' rows were added after the day too, when the website session's review had found that nobody held them.

## How it will be judged
1. **The site closes.** In each of the 24 hours what comes in less what leaves, with the named lines, is at most 1e-7 of the gross heat of all fuel, which is about 40 W. Each kind of named line is at most 0.1 in 100 of that heat in every hour: the two records of steam, the warmer air, and the warmth of the fuel.
2. **A second calculation** in Python, from the day file alone and with IF97 written anew, finds the deaerator's steam, the heat into the tower and each line of the balance within 1e-6 of the fuel's heat, and the 15 K in both coils and in every exchanger of point 3. Boiling water follows IAPWS SR1-86 there and steam IF97, as in FORL's boilers, both typed anew. The exchangers' feeds are flashed by its own equation of state from the streams before the columns, and no number of FORL's columns goes in. The duties of point 9 are held as its table says, the first row within 0.2 in 100.
3. **Only what may move moves.** `compare_runs.py --shared --complete` lays the day beside the one before this bead. No row of the old day may be missing.
   - These may move freely: `BOILERS*`, `BURNERS.0`, `BURNERS.9`, `COLD*`, `COOLING*`, `PUMPS*`, `STEAM*`, `TURBINE*`, `TOWER/heater`, `TOWERFIRE`, `TOWERFIRE.0`, and the air of the crude heater and the boilers.
   - The burners share out one gas by whole micromoles, so what another fire gets may move by a hair, and one micromole of oil becomes dozens of smoke. The rows of the other ten fires, their gas and their smoke may move by 50 micromoles, 50 J, 1e-7 kg and 1e-9 kg/s in an hour, and any other number of theirs by 1e-12 of itself.
   - Everything else keeps every digit. For the network's own rows that is a regression check and can hardly fail, because all that this bead changes there stands behind the two new coolers.
   - The gross heat of all fires together stays the same within 1e-9.
4. **Day and year have the same bytes on x86-64 and aarch64.**
5. **The month keeps its money and its choices.** RC-48's own hundred months of 30 days are run again, on the commit and on its parent, on one host. For six managers every field of money is the same to the dollar, which is how the months print it. The hundred proofs are the same in every field, in cents and femtograms. Only power, heat and digests move. Nobody in the month buys the power that is left, so the money can only move if tons do. **What can fail is a refusal**, by the 15 K at a coil or by the deaerator: none of the 172 settings of kerosene, diesel and gas oil that run today is refused, and over the month's 8 settings, its 9 catalysts and 3 temperatures of the hydrotreater's oil (7 K colder than usual, as a sealed month opens, the usual one, and 11 K hotter, the most that the month allows) none that was not refused before. forl-world's month tests pass, and the bound on the loop's electricity still holds for all eight settings.

**What judgment 1 proves and what it doesn't.** It fails when a heat has a giver and no taker, or the other way round. It cannot fail when both ends are wrong by the same amount, for example when a pump works 0.2 MW too much and the turbine sells that much less. The amounts hang on judgment 2. The documents say so.

**Shown before this rule was written, so no judgment:** the same balance over the day as it was before this bead misses by the sum of the known gaps, each worked out alone, within 7 W. With a superheat printed 0.15 MW too small it misses by 0.15 MW. The program and its output go into the evidence and not into the repository, because no commit after this one makes such a day.

**Told beside, not judged.**
- INL's report on reactors beside a refinery (OSTI 2480855) draws a refinery's steam system on PDF page 34. Its numbers are calculated. After the stamp I give its states to FORL's deaerator and tell how far the steam lies from the printed one. That checks the wiring and no refinery. FORL's own deaerator takes 4.8 in 100 of its feed water as steam in the usual hour, counted before this rule; their share is told beside it, with what differs in condensate and make-up.
- The thesis on Preemraff Lysekil prints one efficiency for its three boilers, on the lower heating value. FORL's give 90.05 in 100 by about the same definition, counted before this rule. A plain guess of 90 would do as well. Its table on the temperature of the feed water compares two runs of its model. FORL's boilers would need about 0.16 in 100 less fuel for each kelvin.

This bead raises no level in docs/twin.md: no measurement of a plant judges it.

## Inputs and dependencies
RC-33.83 to RC-33.86 and RC-48 (closed before this one). It lands after RC-48 and never while RC-47's 200 cargos or the batteries of RC-49 and RC-38 run. The two reports named above and the permit files of Trecate, Taranto, Gela and a fourth Italian refinery, for how their feed water is warmed and their steam superheated. Numbers of the judges stay covered until this rule and the forecast are stamped.

## Outputs and downstream consumers
The day and the year file (steam, turbine, tower, propane, the site's balance), the month's power, the website's hours, `docs/twin.md`.

## Acceptance Criteria
- [ ] Judgments 1 to 5 are carried out as written, and a failure is reported as a failure.
- [ ] A test plants a kilowatt in each group of the balance, and the balance misses by a kilowatt. The second calculation does the same in the rows of the day and names the hour. One pair cannot show: the fans' work comes from the wires and leaves with the air, so both of its ends move together.
- [ ] A test takes one end of each transfer away in turn, the taker's where the giver stays and the giver's where the taker stays, and the balance fails each time by that amount. So no line is a remainder.
- [ ] The documents no longer say that anything is warmed by nobody, or name what still is.
- [ ] What the refinery's power was before and is now stands in the documents, with the cause of each part of the difference.

## Gates, statistics and kill criteria
None. This bead holds no §66 gate key and decides no kill. It never asserts a current qualification.

## Test plan
### Unit and property tests
- `cargo test --locked -p forl-flowsheet --test site_balance`: the balance of the usual hour, the planted kilowatts, the deaerator against its own first law over random waters, a feed that boils half way, and steam where no stream is hot enough.
- `cargo test --locked -p forl-world --test refinery_month`: the month.
### End-to-end scripts
- `scripts/e2e/rc_33_site_balance.sh OUT [DAY]`: the test, the second calculation of a table and of a day, planted faults in both, the numbers told beside. The year's deaerator and tower are in `rc_33_cold.sh`.
### Logging and evidence
- `log.jsonl` with `ts`, `step`, `check`, `ok` and `seconds`; one line for each hour with every named part in MW, the named lines each for itself.

## Failure modes, refusals and edge cases
- Both ends of a heat wrong by the same amount: the balance stays closed. Points 7 and 9 say where that can happen and what holds the amounts.
- Gas in the crude heater that is not 15 K hotter than the steam at both ends of its coil: the hour is refused by name.
- So much hot condensate that no steam is needed: the steam would be negative. Then the hour is refused by name instead of cooling the water for nothing.
- An hour in which the low main has less steam than the deaerator asks for: refused as RC-33.73 refuses it for a reboiler.

## Open questions, owner rulings and risks
- `crates/forl-flowsheet/src` has almost no room left in its signed size budget. The new code stands beside the refinery in `examples/`, which the budget does not count.
- Rights: the thesis's record names no licence, so only single numbers with their source enter the repository.

## Definition of done
All criteria met on one commit, evidence recorded on it, the bead closed by the close procedure, README's status block made again.

## Provenance
My own counts of 27 December 2026 over the day of RC-33.85. Gela (ministry document 258507) and Trecate (58677) say in words where they superheat steam. INL's report [OSTI 2480855](https://www.osti.gov/servlets/purl/2480855); the thesis of Kobjaroenkun and Gunnarsson, Chalmers 2018 ([record](https://hdl.handle.net/20.500.12380/255924)); both read with every digit covered. The website session attacked draft 11 on 27 December 2026 with programs of its own; five points and the shape of the judgments changed by it.
