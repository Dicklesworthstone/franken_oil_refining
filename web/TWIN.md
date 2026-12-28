# The 3D plant on the website: what it computes, from what, and how far it can be trusted

This is the only description of the 3D scenes on franken-refining.com. It covers the sulfur complex, the machines in it, the
air, light and weather round it, and the crude tower, the exchanger that clogs, the gas plant, the four reforming reactors and
the steam turbine beside those machines (section 5). The models of the refinery's other process units are described in [`docs/twin.md`](../docs/twin.md), and nothing about them is repeated here.

The page draws a sample plant, not any company's. Its size is that of the median US refinery that recovers sulfur, its feeds
are those a working plant published, and it stands under the recorded weather of one airport for one year. The physics is a
Rust crate, `web/motion`, built on FrankenSim. It is compiled to WebAssembly and runs in the visitor's browser.

`bun run twin` writes the results in sections 1 and 2 and the inputs in section 8 from that same module. A test fails if one
of them is out of date.

## 1. Held up against the real thing

The models run at the conditions that each source describes.

<!-- table:checks -->

| Quantity | Computed | Measured or published | Unit | Apart | Whose number it is |
| --- | ---: | ---: | --- | ---: | --- |
| Sulfur in the published feeds, at the plant's own recovery | 12436 | 12430 | kg/h | +0.05% | Reported by the running plant. [Ibrahim, Ashour, Gadalla and Abdelhaleem, Performance assessment and process optimization of a sulfur recovery unit: a real starting up plant, Environmental Monitoring and Assessment 195:358 (2023), CC BY 4.0](https://doi.org/10.1007/s10661-023-10955-x) |
| Sulfur that forms in the flame itself | 0.693 | 0.691 | of the feed | +0.3% | Simulated by the paper's authors. [Ibrahim, Ashour, Gadalla and Abdelhaleem, Performance assessment and process optimization of a sulfur recovery unit: a real starting up plant, Environmental Monitoring and Assessment 195:358 (2023), CC BY 4.0](https://doi.org/10.1007/s10661-023-10955-x) |
| Gas leaving the furnace | 1293 | 1353 | °C | −60 °C | Reported by the running plant. [Ibrahim, Ashour, Gadalla and Abdelhaleem, Performance assessment and process optimization of a sulfur recovery unit: a real starting up plant, Environmental Monitoring and Assessment 195:358 (2023), CC BY 4.0](https://doi.org/10.1007/s10661-023-10955-x) |
| Size of a tower that cools water from 100 to 85 °F | 1.241 | 1.235 | transfer units | +0.5% | Worked example in the handbook. [ASHRAE Handbook, HVAC Systems and Equipment (2016), Chapter 40, Cooling Towers](https://handbook.ashrae.org/Handbooks/S16/IP/S16_Ch40/s16_ch40_ip.aspx) |
| Daylight with the sun 10° up | 13272 | 11080 | lux | +19.8% | Computed by the Observatory from measurements. [Janiczek and DeYoung, Computer Programs for Sun and Moon Illuminance, US Naval Observatory Circular 171 (1987)](https://archive.org/details/DTIC_ADA182110) |
| Daylight with the sun 40° up | 71383 | 70947 | lux | +0.6% | Computed by the Observatory from measurements. [Janiczek and DeYoung, Computer Programs for Sun and Moon Illuminance, US Naval Observatory Circular 171 (1987)](https://archive.org/details/DTIC_ADA182110) |
| Daylight with the sun 80° up | 115100 | 120973 | lux | −4.9% | Computed by the Observatory from measurements. [Janiczek and DeYoung, Computer Programs for Sun and Moon Illuminance, US Naval Observatory Circular 171 (1987)](https://archive.org/details/DTIC_ADA182110) |

<!-- end:checks -->

How to read it:

- **Sulfur.** The furnace model keeps every atom of the published feeds. The share recovered, 0.999, is the plant's own
  report. So this row shows that the feeds, the recovery and the product agree, and it isn't a prediction of recovery.
- **Furnace outlet.** This is a prediction. No constant was adjusted to reach it, and it comes out 60 °C too cold. The model
  lets the gas reach full equilibrium and loses no heat through the wall. A loss would make it colder still, so the gap has
  another cause. Chemistry that stops short of equilibrium, the plant's thermometer and the feeds as printed are all
  possible, and we don't know which it is.
- **Daylight.** With the sun well up, the sky is within 5% of the Naval Observatory's. It is about a fifth too bright with
  the sun 5 to 10 degrees up, and twice as bright in twilight. The Observatory averaged real dusks, with cloud and dust
  beyond the horizon. This sky has none there.

The tests in `motion/src` hold the models to more than the page shows:

| What | Against | Result |
|---|---|---|
| Lattice collision, eight cells at a time | FrankenSim's own `fs-lbm` | The same to single precision |
| Flow between two walls | Poiseuille's exact solution | Passes |
| The sun's height and bearing | The Astronomical Almanac | Within 0.01 degrees |
| Haze over the plant | NASA's sun photometer in Liberty, Texas | Within 0.002 of its January depth |
| Air through a cooler bay in three dimensions | What blade-element theory gives for the same blades | Within a quarter |
| Gear teeth, all the way round | Their own outlines | They touch and never overlap |
| Hydrogen for the yard's two reactors | What the compressor can deliver | They need about 70% of it |
| Rain in the hourly record | The airport's own 24-hour totals | 957 of 999 mm over 361 days |
| All of the physics, in WebKit, Firefox and Chromium | Itself | The same to the last bit (`bun run same`) |

On the five levels of `docs/twin.md`, the furnace's chemistry and the cooling tower stand at level 2: each returns its
source's own result. The furnace temperature is a prediction, but at one operating point only. The machines obey published
laws, but their dimensions were chosen for this plant, so their duties are at level 0.

## 2. The plant at full size in six real hours

One balance feeds every machine. The furnace burns the acid gas of the hour, the blower draws in the air that it needs, the
boiler and the cooling tower take the heat away, and each works in the air that the station reported.

<!-- table:hours -->

| Hour | Local time | Weather | Furnace, °C | Air drawn in, m³/h | Boiler, MW | Cold water, °C | Evaporated, t/h |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| New Year's dawn | Jan 1, 2026, 6:53 am | 37 °F (3 °C), calm, clear, mist | 1,293 | 14,654 | 10.5 | 23.8 | 17.1 |
| Sunrise | Jan 1, 2026, 7:53 am | 40 °F (4 °C), calm, clear | 1,293 | 14,750 | 10.5 | 24.4 | 17.4 |
| Hottest hour | Jul 22, 2026, 3:53 pm | 102 °F (39 °C), 19 mph north wind, clear | 1,279 | 17,261 | 10.5 | 35.4 | 24.3 |
| Hardest rain | Sep 5, 2026, 2:53 pm | 78 °F (26 °C), 6 mph west wind, heavy rain | 1,280 | 16,385 | 10.5 | 33.2 | 21.1 |
| Strongest wind | Feb 14, 2026, 8:53 pm | 66 °F (19 °C), 45 mph west wind, overcast, mist | 1,286 | 15,891 | 10.5 | 29.8 | 20.2 |
| Coldest hour | Jan 27, 2026, 6:53 am | 21 °F (−6 °C), calm, clear | 1,295 | 13,904 | 10.5 | 20.8 | 15.2 |

<!-- end:hours -->

The page opens at a smaller load. Its three levers set hydrogen, steam and air as shares of full supply. FORL's own engine
works out where the sulfur goes, and the machines follow.

## 3. What does the computing

| Part of the scene | Model | FrankenSim crates | File in `motion/src` |
|---|---|---|---|
| Furnace chemistry | Least Gibbs energy over 25 gases, with NASA's thermodynamic tables. Air is whatever leaves two parts of hydrogen sulfide to one of sulfur dioxide | `fs-thermochem` | `claus.rs` |
| Flame in F-201 | Lattice Boltzmann flow in three dimensions, swirl from the vanes, mixing carried by the flow, temperature from the chemistry at each mixture | `fs-lbm` | `gas.rs`, `flame.rs` |
| Air blower K-201 | Involute gears with their mesh stiffness, two shafts, a centrifugal impeller, vanes moved by a ring and links | `fs-machine`, `fs-ga` | `blower.rs` |
| Hydrogen compressor K-101 | Multibody crank train, four gas ends under the first law, sprung plate valves | `fs-mbd` | `compressor.rs` |
| Air cooler E-101 | Blade-element momentum theory for the blades as drawn, then lattice Boltzmann flow through the bay | `fs-airscrew`, `fs-lbm` | `cooler.rs`, `draught.rs` |
| Cooling tower CT-401 | Merkel's method, moist air | `fs-thermochem` | `tower.rs` |
| Cloud over the tower | Buoyant puffs that draw in air. What shows is the water that such a mixture can't hold as vapor | `fs-thermochem`, `fs-atmo` | `wind.rs` |
| Wind, trees and windsock | Log-law wind with turbulence, trees that sway at measured frequencies, a chain of five cones | `fs-atmo`, `fs-mbd` | `wind.rs` |
| Sulfur heap and belt | Thousands of rigid spheres with contact, friction and rolling resistance | `fs-rand`, `fs-math` | `sulfur.rs` |
| Sky and daylight | Sunlight followed through a round atmosphere at eight wavelengths, scattered again and again | `fs-render`, `fs-material` | `sky.rs` |
| Wet concrete | Penman's equation as the FAO writes it, over two days of rain and sun | `fs-thermochem` | `weather.rs` |
| Falling rain | Marshall and Palmer's drop sizes, and the fall speeds of Atlas, Srivastava and Sekhon | none | `src/client/rain.ts` |
| Lamplight | Every lamp of the yard, traced ahead of time with 40 rays from each vertex | none | `src/plant3d/bake.ts` |

`motion/pins.sh` names the commit of FrankenSim, and of each library under it, that the crate is built from.

Two facts about the layout matter when you compare it with a real site:

- K-101 serves only the hydrotreater that stands in the yard, 20,000 barrels a day. That unit makes a small part of the acid
  gas. The rest comes by pipe from units that the page doesn't draw.
- The stack never carries a white cloud. Its gas leaves at 652 °C, and in none of the 8,525 hours with a full report could it
  condense before the air had diluted it. The cloud in the picture is the cooling tower's.

## 4. The weather

`data/weather.json` holds 8,760 hours from Lake Charles Regional Airport, Louisiana, from December 1, 2025 (UTC). It comes from
NOAA's Global Historical Climatology Network, hourly. `data/weather.py` rebuilds it from the published files and records their
SHA-256.

- **Only the airport's own hourly report counts.** NOAA fills some fields from other reports of the same hour. Those had put a
  wind of 37 m/s and 323 mm of rain into the year that the airport never reported. They are left out. Where only the rain came
  from such a report, it is read from the remarks of the airport's own.
- **Missing hours keep the last value.** The temperature is missing in 234 hours of the 8,760 and the wind speed in 276. Rain
  that wasn't reported counts as none.
- **The strongest wind is real.** On February 14, 2026, a squall line brought 20 m/s, gusts of 32 and a visibility of a
  mile, in the airport's own report.
- **The page opens at 6:53 am on January 1, 2026**, twenty minutes before sunrise: calm, 2.8 °C, 100% humidity, clear above
  the mist. A hot plume shows best in such air, and the sky is bright enough to see the plant by.

Haze is NASA's, month by month, in `data/haze.txt`. The gas tables are in `data/gases.txt`, and the refinery capacities behind the
plant's size are in `data/refineries.json`. The script beside each file says where it came from.

## 5. The crude tower, the exchanger, the cracker, the gas plant, the four reforming reactors, the steam reformer, the steam turbine and the whole refinery

The last seven tabs of the machines section don't belong to the sulfur plant, and the page doesn't solve them. They show
results of FORL's own process models. Those of the crude tower, the reactors and the steam reformer stand at level 3 in
[`docs/twin.md`](../docs/twin.md): each was held against a unit that ran. The cracker's riser and the exchanger stand at
level 2, and the gas plant and the steam turbine at level 1.

### The crude tower

It is the "Crude column" of `docs/twin.md`, solved for a refinery's tower of 15,300 tonnes a day. [Radu, Bumbac and Lavric, UPB
Scientific Bulletin, Series B, 84(1), 45 (2022)](https://scientificbulletin.upb.ro/static/pdfs/rezbf7_471927.pdf) describe
it. `bun run state FILE` cuts `data/crude.json` from the state file that the example `crude_tower_state` of `forl-unitops`
writes. The crude tower inside FORL's network of units is another model, which no plant has checked. Only the sheet at the end of
this section shows what goes through it.

<!-- table:crude -->

| Tray, from the top | FORL, °C | Refinery, °C | Vapor up, t/h | Oil down, t/h | Vapor, m/s | Froth, cm | Froth in the downcomer, cm |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 134 | 130 | 331 | 676 | 0.69 | 12 | 35 |
| 2 | 145 | 140 | 495 | 726 | 0.95 | 17 | 43 |
| 4 | 156 | 155 | 569 | 764 | 1.04 | 19 | 44 |
| 12 | 194 | 199 | 671 | 783 | 1.11 | 21 | 44 |
| 14 | 215 | 225 | 665 | 481 | 1.07 | 16 | 33 |
| 20 | 247 | 249 | 677 | 479 | 1.04 | 16 | 32 |
| 25 | 279 | 280 | 692 | 653 | 1.02 | 15 | 31 |
| 42 | 349 | 329 | 15 | 326 | 0.05 | 8 | 34 |

<!-- end:crude -->

<!-- table:products -->

| Product as it leaves | FORL, °C | Refinery, °C | t/h |
| --- | ---: | ---: | ---: |
| kerosene | 158 | 170 | 64 |
| light diesel | 247 | 232 | 31 |
| diesel | 269 | 260 | 73 |
| gas oil | 313 | 307 | 21 |

<!-- end:products -->

- **Nothing was fitted to this tower.** Over these twelve temperatures the root of the mean square is 9 °C. The worst is the
  lowest tray, 20 °C too hot. The authors print the trays' temperatures in a chart, from which they were read.
- **Given to the model:** the crude's boiling curve, its flow and heat, the trays that the streams leave and enter, the flow of
  each side product, the pressure at both ends, the condenser's temperature and the steam at the foot. The refinery didn't
  measure the heat that the three rounds of oil take out, nor the strippers' steam. Both come from the authors' simulation.
- **How much vapor and oil pass a tray was never measured.** FORL has 24 to 28% more vapor between the trays than the authors'
  simulation, and froth, downcomers and speeds follow from FORL's.
- **Chosen here,** because the paper doesn't print them: 7 m of diameter, 61 cm from tray to tray, 5 cm weirs and slots, the
  width of the downcomers, the valves and how densely they stand, the strippers' height and width, and the speed in each pipe,
  from which its bore follows.
- **Froth** is as deep as the correlation of [Bennett, Agrawal and Cook (1983)](https://doi.org/10.1002/aic.690290313) makes
  it for each tray's flows, densities and weir. In a downcomer the oil stands high enough to press against the tray's pressure
  drop, the oil on the next deck and the squeeze through the slot, and half of what stands there is counted as gas. The
  pressure drop itself is a straight line between the refinery's two pressures (level 0).
- **The valves** are up where the vapor pushes harder than they weigh, and down elsewhere. They are down on the feed's tray and
  the three under it, because the crude's own vapor joins above them. In the model the feed's tray sends that vapor up itself,
  and the page's figure for that tray counts it.
- **Speeds are real:** vapor between the trays, oil over a deck and down a downcomer, and the curve in which oil falls from a
  weir. The number of wisps goes with the vapor's volume. The size of the bubbles and the shape of each wisp are drawn.
- **Left out:** the refinery has a fourth stripper, for the light diesel. The paper's flowsheet shows no steam in it, so
  neither the model nor the drawing has it, and that oil goes straight to its pump.
- **Drawn as such towers are built, and not solved:** shell, wool, beams, the horn that the crude comes in through, pumps,
  coolers, condensers, the drum, ladders and platforms.

### The exchanger that clogs

It is the "Preheat fouling" of `docs/twin.md`, at level 2: the exchanger E05 of a refinery that [Diaz-Bejarano, Coletti and
Macchietto described in 2017](https://bura.brunel.ac.uk/bitstream/2438/29839/1/FullText.pdf)
([doi:10.1002/aic.15457](https://doi.org/10.1002/aic.15457)). Residue in the shell warms crude in the tubes. The program
`exchanger_state` of `engine/` asks `forl-unitops` for each day, and `bun run state FILE` cuts `data/exchanger.json` from what
it writes. The page computes no heat and no crust.

<!-- table:crust -->

| Days since the cleaning | Crust, mm | It resists, FORL, m² K/kW | Refinery, m² K/kW | Heat passed on, MW | Without the crust, MW | Crude leaves, FORL, °C | Refinery, °C |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0.3 | 1.2 | 1.2 | 10.3 | 11.9 | 247 | 243 |
| 50 | 0.7 | 3.3 | 3.3 | 8.8 | 12.9 | 240 | 238 |
| 100 | 1.0 | 4.6 | 4.7 | 7.8 | 12.8 | 226 | 228 |
| 150 | 1.3 | 6.0 | 5.4 | 6.1 | 10.8 | 232 | 236 |
| 200 | 1.6 | 7.3 | 6.8 | 6.1 | 12.5 | 227 | 229 |
| 250 | 1.8 | 8.3 | 7.6 | 5.9 | 13.4 | 231 | 234 |
| 300 | 2.1 | 9.9 | 7.9 | 4.7 | 12.7 | 240 | 245 |

<!-- end:crust -->

- **What was set, and on what:** two numbers, how fast crust grows and how much surface the tubes have. Both were set on the
  exchanger's first period. The page shows the third, which came after a full cleaning and to which nothing was set. It begins
  with the crust that the plant had on its first day.
- **FORL is given each day's flows and the temperatures at which both oils arrive.** They are the plant's means over 25 days.
  What it works out is the crust and how warm the oils leave. The crude leaves 2.7 °C from the plant's reading on average, and
  6.7 °C at worst.
- **The law of growth adds little here.** "The crust grows as it did the first time" does nearly as well: it misses the
  plant's crust by 1.10 m² K/kW where the law misses it by 0.90, and by 0.62 against 0.58 on the exchanger beside it. After
  day 100 FORL's crust is the thicker one, by a quarter at the end.
- **"Refinery" for the crust** is what the paper's authors worked out from the thermometers. Nobody opened the exchanger to
  measure it.
- **How thick the crust is, nobody measured either.** Its thickness follows from its resistance if one knows what it conducts.
  The authors found 0.2 to 0.4 W/(m K) believable, by the pressure that the exchanger lost, and the page takes 0.3. With 0.2
  the crust at the end would be 1.4 mm thick, with 0.4 it would be 2.7 mm.
- **It is drawn equally thick everywhere.** FORL solves one crust for the whole exchanger. The paper puts it into the tubes
  only.
- **The paper calls the arrangement "parallel flow",** and FORL solves it as counterflow.
- **From the paper:** two shells of 1397 mm with 880 tubes in each, four passes, tubes of 19.86 and 25.4 mm. The tubes' length
  of 4.34 m follows from the surface that FORL set.
- **Chosen here, because the paper doesn't print it:** how the tubes stand (a square pitch of 34 mm), eight baffles in each
  shell, the heads, nozzles, flanges and supports, and which way the oils go round. That is how exchangers are built whose
  bundle can be drawn out for cleaning.
- **The streaks** go as fast as the oils do, slowed 10 times. The crude's speed in the tubes is FORL's and rises as they
  narrow. In the heads it is estimated from the room there. The residue's is its flow over the gaps between the tubes, at a
  density of 780 kg/m³, which is our estimate.

### When to wash it

The exhibit "When to clean" runs `crates/forl-world/examples/wash_day.rs` in the browser, on the same paper's readings for three
runs that began with a clean exchanger. It uses no law of how crust grows.

- **What is measured:** the temperatures at which both oils arrive and leave and their flows, each a mean over 25 days. A
  reading counts until the next one, and the last one for 25 days.
- **What FORL works out:** the heat that the clean exchanger would pass at each day's flows and inlets, from the first reading
  after the wash. What is missing is burned in a furnace that turns 85% of its gas into heat.
- **The rule:** wash on the first day whose crust costs more than the run has cost a day so far. That cost holds the wash, the
  heat of the days without the exchanger and the crust. It is right if crust only gets worse and the runs are alike.
- **"Best day, known afterwards"** has seen all the readings. "The readings end" is the last day of the paper's record, and
  nobody says that the exchanger was washed on it.
- **The prices:** a wash at $55,300 is the mean of 17 washes for 0.94 million dollars in
  [Coletti, Lozano, Diaz-Bejarano and Macchietto, 2018](https://bura.brunel.ac.uk/bitstream/2438/29840/1/FullText.pdf), table 1.
  The price of gas and the five days out are chosen here.
- **Left out:** hands and cranes, a stop of the unit, other exchangers that take over part of the lost heat, and danger.

### The catalytic cracker

It is the riser of the "Catalytic cracker" of `docs/twin.md`, solved for four runs that Ali and Rohani measured on a working plant.
The program `riser_state` of `engine/` asks `forl-unitops` for the oil at 67 heights, half a meter apart, and `bun run state FILE`
cuts `data/riser.json` from what it writes. The page shows run 2, which took the most oil, and computes no chemistry. The cracker in the
sheet at the end of this section is another one, in Burgas.

<!-- table:riser -->

| Run | Oil, kg/s | Catalyst to oil | Catalyst in, °C | Gasoline, FORL | Gasoline, plant | Coke, FORL | Coke, plant | Top, FORL, °C | Top, plant, °C |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 25.7 | 6.3 | 760 | 46.0% | 46.9% | 5.3% | 5.3% | 567 | 535 |
| 2 | 26.9 | 5.4 | 731 | 39.4% | 42.8% | 5.2% | 5.4% | 530 | 532 |
| 3 | 23.6 | 6.1 | 733 | 44.1% | 41.8% | 5.6% | 5.7% | 543 | 533 |
| 4 | 19.9 | 7.2 | 687 | 46.4% | 43.9% | 6.3% | 5.8% | 530 | 522 |

<!-- end:riser -->

- **It stands at level 2.** The rates come from published papers, and SciPy finds the same at the top. But two constants, how active
  the catalyst is and how readily it cokes, belong to each plant. They are set to these four runs, 0.130 and 2.17. So the table shows
  how well one pair fits all four, and that is no forecast. Set on one run and asked for the other three, the model misses gasoline
  by 3.0 to 4.3 in 100 parts of oil on average, and repeating the known run misses by 2.7. `docs/twin.md` tells that in full.
- **The heat at the top** is within 11 °C of the plant's in runs 2, 3 and 4. In run 1 it is 32 °C too high.
- **What the riser's color says:** how much of the oil is gasoline by now, from amber at none to green at the top. The grains, the
  stripper and the two vessels show how hot the catalyst is. Vapor and catalyst climb at FORL's own speeds. The catalyst is about
  half as fast, by a published law for how far it lags behind.
- **From the paper:** the riser's width of 0.8 m and its height of 33 m, the flows, the temperatures and the pressure.
- **Chosen here, because the paper prints nothing else:** every other size. Each follows from its flow at a usual speed:
  - The stripper passes 50 kg of catalyst a second through each square meter and gets 2.5 kg of steam for each tonne. [A guide to
    strippers](https://www.digitalrefining.com/article/1003216/fcc-unit-stripper-design-and-troubleshooting) says 49 to 73, and 2 to 3.
  - The pipes between the vessels pass 1,000. [The Oil & Gas Journal](https://www.ogj.com/home/article/17235123/worldwide-catalyst-report-three-step-procedure-optimizes-fcc-slide-valve-differential-pressure)
    calls 980 to 1,220 typical.
  - The bed gets 0.8 m/s of smoke. [Kim, Namkung and Kim](https://www.jstage.jst.go.jp/article/jcej/33/1/33_1_78/_article/-char/en)
    gave their model of a regenerator 0.56 to 1.15.
  - Gas enters the cyclones, which have Stairmand's proportions, at 19 m/s, and runs through the large pipes at 32.
- **The bed that burns the coke** has the temperature that the plant measured in the catalyst from it. The air is what the riser's coke
  needs, with 7% hydrogen in it, and 2% more. FORL's own regenerator isn't part of this picture.
- **The pockets of gas in the bed** rise by the textbook rule: 0.711 times the root of their width times gravity, and as much again as
  the gas that the bed can't hold. That they grow, speed up and get fewer on the way, and keep to the middle, is what
  [Kim and Kim](https://www.mdpi.com/2227-9717/6/7/80) measured in such a model. How wide they are, 14 to 50 cm, is our choice.
- **Each grain drawn** in the riser and the cyclones stands for 100 g of catalyst. A phone draws fewer, and so does the page from afar.
- **Drawn as such plants are built, and not solved:** the spray of cold oil at the foot, which FORL takes to mix at once, the whirl
  in the cyclones, the steam's bubbles in the stripper, its shelves, the valves, the smoke line, the stack, the bins, the frame and
  the walkways.

### The gas plant

It is the "Gas plant" of `docs/twin.md` as it stands in FORL's refinery behind the cracker and the coker: a drum and four towers.
`bun run state FILE` cuts `data/gas.json` from the state file that the example `crude_state` of `forl-flowsheet` writes, the same
file that the sheet at the end of this section comes from. The page computes no chemistry.

<!-- table:gas -->

| Tower | Stages | Pressure, bar | Top, °C | Foot, °C | Reboiler, MW | Condenser, MW | Drawn width, m | Fullest tray, of flooding |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| reabsorber | 7 | 11.3 | 53 | 55 | none | none | 1.24 | 81% |
| absorber | 20 | 12.4 | 45 | 48 | none | none | 2.60 | 76% |
| desorber | 20 | 15.0 | 51 | 111 | 13.4 | none | 3.20 | 78% |
| stabilizer | 20 | 12.0 | 43 | 176 | 24.8 | 15.9 | 4.40 | 82% |

<!-- end:gas -->

<!-- table:split -->

| Molecule in the gas | Comes in, kmol/h | To fuel | To LPG | To gasoline |
| --- | ---: | ---: | ---: | ---: |
| H2 | 386 | 100.0% | 0.0% | 0.0% |
| CH4 | 488 | 100.0% | 0.0% | 0.0% |
| C2H6 | 188 | 88.1% | 11.9% | 0.0% |
| C3H8 | 158 | 0.8% | 99.2% | 0.0% |
| C4H10 | 89 | 1.0% | 95.6% | 3.4% |
| C5H12 | 15 | 6.1% | 1.4% | 92.5% |
| C6H14 | 18 | 0.2% | 0.0% | 99.8% |
| H2S | 97 | 46.5% | 53.5% | 0.0% |
| propylene | 419 | 4.8% | 95.2% | 0.0% |
| ethylene | 134 | 99.9% | 0.1% | 0.0% |
| isobutane | 212 | 0.2% | 99.3% | 0.5% |
| isobutene | 148 | 0.3% | 98.7% | 1.0% |
| cis-2-butene | 47 | 1.4% | 92.7% | 5.9% |
| trans-2-butene | 66 | 0.9% | 95.9% | 3.2% |
| 1-pentene | 3 | 7.7% | 4.9% | 87.4% |

<!-- end:split -->

- **It stands at level 1.** Every stage is balanced in mass and heat with FrankenSim's equation of state and published constants, and
  nothing is fitted. But against the plant in China whose towers these are, a forecast missed eight temperatures by 24 °C (root of
  the mean square). Most of that is the foot of the desorber, for which the paper prints two figures 64 °C apart, and without it the
  miss is 9.4 °C. `docs/twin.md` tells that in full, and how a second plant, in Chile, came out. So the page shows no thermometer
  beside this plant.
- **Its towers are a Chinese plant's, and its oils boil like an American cracker's.** Stages, pressures, side coolers and limits come
  from the first. The gas and the gasoline come from FORL's own cracker and coker.
- **FORL calculates stages in equilibrium, and no trays.** One tray is drawn for each stage. A real tower has more of them, because
  no tray reaches equilibrium.
- **Three stages have no tray.** Each kettle is one, because the vapor leaves the oil that it boils from, and so are the condensers with
  their drum. The slider goes there too.
- **Chosen here, because no source gives them:** every size. A tower is so wide that the vapor over its fullest tray has about 80% of
  the speed at which it would carry the oil up with it, by Fair's chart in the form that Lygeros and Magoulas gave it (Hydrocarbon
  Processing 65, 1986, 43), with about 0.1 m/s in the downcomers. The same rule would make the crude tower 7.3 m wide, and 7 are
  drawn there. Trays are 61 cm apart, and further where oil is drawn off or fed. Each kettle has as many 25.4 mm tubes as pass 40 kW
  through every square meter. A pipe's bore follows from its flow, at 1.2 to 1.6 m/s for oil and 9 to 16 for gas.
- **Froth, downcomers, valves and speeds** follow from the flows as in the crude tower. FORL gives each tower one pressure, so what
  the vapor loses in a tray is taken from its valves and the oil on the deck. The vapor is dense at these pressures and takes little
  room, so a cubic meter of it gets five times the wisps of one in the crude tower.
- **Left out:** the cracker's main fractionator, which FORL doesn't calculate. Two oils go to it and come from it at the left end of
  the pipe rack. The compressor, water, and what heats the kettles aren't in the model either.
- **Drawn as such plants are built, and not solved:** shells, wool, beams, the pans that the side coolers draw from, coolers,
  condensers, pumps, the rack, ladders and platforms.

### The four reforming reactors

They are those of the catalytic reformer in `crates/forl-flowsheet/examples/published_refinery.rs`. `bun run state FILE` cuts
`data/reformer.json` from the state file that the example `plant_state` writes, and the page computes no chemistry.

The unit is a continuous reformer in the Asia Pacific, described in [Pashikanti's thesis, Virginia Tech
2011](https://hdl.handle.net/10919/77181).

<!-- table:reformer -->

| Bed | Catalyst, t | Thickness, m | Height, m | Gas in, °C | Cooled by, computed | Cooled by, measured | Gas takes, s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 12.75 | 0.540 | 8.2 | 516.0 | 110.9 °C | 110.4 °C | 1.2 |
| 2 | 19.13 | 0.691 | 8.8 | 513.6 | 76.3 °C | 64.2 °C | 1.4 |
| 3 | 31.88 | 0.956 | 9.2 | 513.1 | 42.0 °C | 36.4 °C | 2.0 |
| 4 | 63.75 | 1.407 | 10.3 | 515.0 | 17.6 °C | 23.1 °C | 3.6 |

<!-- end:reformer -->

- **Three factors of the rate law were set on this same unit**, so the computed column shows how well the model fits this plant
  and is no prediction. `docs/twin.md` says how it does on a plant that it wasn't set on.
- **From the thesis:** the catalyst in each bed, the gas's temperature on the way in and how far it cooled. The thickness, the
  pressures, the density of the catalyst and the room between its grains were entered in the authors' simulator, or are its
  defaults.
- **Derived:** the height of each ring, from its catalyst, its thickness and the pipe in its middle. No source prints that
  pipe's radius, and 0.55 m is our choice. The thesis doesn't say whether its density is that of the bed or of the pellets. If
  it is the pellets', the beds are 2.5 times as high.
- **The color** at a place is the temperature that the model gives the gas once it has passed that share of the ring's catalyst.
  The file has six places in each bed, with straight lines between them.
- **“Aromatics in it”** counts molecules, and most of the gas is hydrogen. That is why the figure stays near 10%.
- **The gas moves at its own speed.** In a bed the speed follows from the file's flow, temperature and pressure and the room
  between the grains, for an ideal gas. In the channels and in the pipe it follows from continuity: every meter of height takes
  or gives the same share of the flow. The channels' width is our choice. The time in the furnace's coils isn't shown.
- **Drawn as such reactors are built, and not solved:** shells, wool, channels along the wall, the screened pipe, hoppers, and
  the pipes that carry the catalyst from one reactor to the next. Patents describe these parts:
  [channels](https://patents.google.com/patent/US5209908), [screened pipe](https://patents.google.com/patent/US7951341), and
  [catalyst that comes in at the top and leaves at the foot](https://patents.google.com/patent/US4478793). In the thesis the
  catalyst circulates too. Here it stands still.

### The steam reformer

It is the "Steam reformer, tubes" of `docs/twin.md`: the furnace of Petrokemija's ammonia plant at Kutina in Croatia, which
[Zečević and Bolf described in 2020](https://doi.org/10.3390/pr8040408) (CC BY 4.0). The program `tubes_state` of `engine/`
asks `forl-unitops` for the gas at 101 depths, and `bun run state FILE` cuts `data/tubes.json` from what it writes. The page
computes no chemistry. The hydrogen plant on the sheet below has the same tubes with the same rings, a tenth as many.

<!-- table:tubes -->

| Tube walls, °C | Gas leaves, FORL, °C | Gas leaves, plant, °C | Apart, °C |
| ---: | ---: | ---: | ---: |
| 850 | 833.9 | 811.6 | 22.3 |
| 840 | 824.0 | 800.0 | 24.0 |
| 830 | 814.3 | 792.1 | 22.2 |

<!-- end:tubes -->

- **It stands at level 3, and nothing in it is fitted.** Reaction rates, the heat's way through wall and gas, the gas's way
  into the rings and the loss of pressure all come from published work. SciPy finds the same gas at the foot.
- **FORL's gas is 22 to 24 °C too hot,** and its tubes take up 94 MW where the plant's own analyses give 82. The paper prints
  one wall temperature for the whole tube, and FORL uses it all the way down. In a furnace it changes with depth.
- **The fall of 19.6 °C where the plant measured 19.5** is a weak test. A model that only said "the gas falls as much as the
  wall" would give 20.
- **From the paper:** 520 tubes of 85 and 110 mm, 10 m of them in the fire, the rings, the fuel, the feed and the walls.
- **The rings were poured, not placed.** `rings_poured` lets 8,659 rings go one after the other over an empty tube and follows
  each as a rigid body with a hole, with friction, until it lies still. A ring that sleeps doesn't feel what lands on it
  later, so at the end all wake at once and carry each other. The bed's top came down by 4 to 5 cm, was filled up again, and
  lay still: in a quarter of a second half of the rings moved less than a thousandth of a millimeter, and 99 of 100 less than
  a hundredth. No two overlap by more than 0.29 mm.
  - The paper prints a ring's width and height but no hole. It prints 0.001948 cm as the ring's characteristic length. Read in
    meters, that is the volume over the surface of a ring with a hole of 7.46 mm.
  - The poured bed leaves 56.1% of the tube to the gas. The paper prints one porosity, 52%, and doesn't say of what. FORL's
    model takes it for the bed and for the rings' own pores.
  - Stiffness, damping and friction (0.45) are our choice. A real tube is shaken as it is filled, and this one isn't.
- **What glows:** a ring has the color of a black body at the temperature of the gas around it, by FrankenSim's spectrum. A
  wall gives eleven thousand times the light of the coldest ring, which no screen can show. So the picture shows the square
  root of it.
- **The gas between the rings** is slowed 10 times. The wisps show how fast it goes, not the way it finds.
- **Chosen here, because the paper doesn't print it:** how the furnace is laid out. Ten rows of 52 tubes stand 1.90 m apart,
  with a row of 13 burners on either side of each and 11 brick tunnels under them. That is how such furnaces are built: [a
  patent has 8 rows of 50](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12259132) with 9 rows of burners,
  and [a furnace that UCLA modeled](https://doi.org/10.1016/j.ces.2017.06.001) has 336 tubes, 96 burners and 8 tunnels.
- **The flames** are 2.4 m long. That follows from the fuel of one burner, if it leaves through eight tips at 100 m/s, by
  Delichatsios' rule for jets. The tips and their speed are our choice, and so are the 10% of air beyond what the fuel needs.
- **Smoke isn't drawn,** because in such a furnace nobody sees it. Its ways out are sized for what this fuel and air give: at
  1300 K it would sink past the tubes at 1 m/s and leave through the tunnels at 18, and at 450 K it would rise in the stack at
  16.
- **Drawn as such furnaces are built, and not solved:** burners, ducts, lining, tunnels, headers, pigtails, spring hangers,
  the coils behind, the boiler, the stack, the frame and the walkways.

### The steam turbine

It is the "Steam turbine" of `docs/twin.md`, at level 1: a published law for its power ([Sun and Smith
2014](https://www.aidic.it/cet/14/39/234.pdf)), FrankenSim's steam tables, and nothing fitted. FORL foretold the power of
machines that run elsewhere: two of four real machines within 1% and 8%, and two about twice as strong as they are. So the
steam and the power in the scene are a calculation, and no plant has confirmed them.

FORL solves the turbine for every hour of the refinery's day. The slider goes through those 24 hours. The turbine gives
between 15.5 and 28.7 MW, 25.5 MW on average. What moves it is how much steam the boilers raise and how much the heaters take
at the two taps.

FORL knows three parts: from the high main to the middle one, on to the low one, on to the condenser. What stands inside, no
source of FORL's prints. The program `turbine_state` of `engine/` splits each part into stages with FrankenSim's steam tables,
and `bun run state FILE` cuts `data/turbine.json` from what it writes. All wheels of a part together give exactly what FORL
says that the part gives.

<!-- table:blades -->

| Wheel | Behind it, bar | Behind it, °C | Still vapor | Gives, kJ/kg | Across, m | Blades, mm | Blades | Nozzles | Steam leaves the nozzles at | Blades begin at, foot to tip | Blades end at, foot to tip |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 (part 1) | 34.1 | 353 | 100% | 30.1 | 0.90 | 26 | 145 | 89 | 75° | 55° to 47° | −68° to −69° |
| 2 (part 1) | 29.3 | 336 | 100% | 30.1 | 0.90 | 29 | 140 | 87 | 75° | 56° to 47° | −68° to −69° |
| 3 (part 1) | 25.0 | 318 | 100% | 30.7 | 0.91 | 33 | 137 | 85 | 75° | 56° to 46° | −67° to −69° |
| 4 (part 1) | 21.2 | 300 | 100% | 31.4 | 0.92 | 37 | 134 | 84 | 75° | 57° to 45° | −67° to −69° |
| 5 (part 1) | 17.8 | 282 | 100% | 32.1 | 0.93 | 42 | 130 | 82 | 75° | 57° to 45° | −67° to −69° |
| 6 (part 1) | 14.8 | 264 | 100% | 32.8 | 0.94 | 48 | 125 | 79 | 75° | 58° to 44° | −67° to −69° |
| 7 (part 2) | 12.4 | 246 | 100% | 31.9 | 0.95 | 40 | 134 | 85 | 74° | 52° to 38° | −66° to −68° |
| 8 (part 2) | 10.4 | 228 | 100% | 31.9 | 0.95 | 45 | 129 | 81 | 73° | 52° to 37° | −66° to −68° |
| 9 (part 2) | 8.6 | 210 | 100% | 32.6 | 0.96 | 51 | 124 | 79 | 73° | 52° to 35° | −65° to −67° |
| 10 (part 2) | 7.0 | 192 | 100% | 33.3 | 0.97 | 56 | 121 | 77 | 72° | 52° to 33° | −64° to −66° |
| 11 (part 2) | 5.7 | 173 | 100% | 34.0 | 0.98 | 63 | 116 | 75 | 72° | 51° to 31° | −63° to −66° |
| 12 (part 2) | 4.5 | 154 | 100% | 34.7 | 0.99 | 71 | 111 | 72 | 71° | 51° to 28° | −62° to −65° |
| 13 (part 3) | 3.0 | 134 | 99.0% | 53.9 | 1.06 | 48 | 141 | 89 | 76° | 65° to 57° | −67° to −68° |
| 14 (part 3) | 1.9 | 119 | 97.2% | 60.2 | 1.12 | 59 | 136 | 88 | 75° | 63° to 54° | −65° to −67° |
| 15 (part 3) | 1.1 | 103 | 95.4% | 66.2 | 1.19 | 78 | 127 | 83 | 74° | 61° to 48° | −63° to −65° |
| 16 (part 3) | 0.61 | 86 | 93.5% | 73.3 | 1.27 | 112 | 111 | 75 | 72° | 59° to 40° | −61° to −64° |
| 17 (part 3) | 0.30 | 69 | 91.4% | 81.1 | 1.37 | 169 | 92 | 64 | 69° | 56° to 26° | −58° to −63° |
| 18 (part 3) | 0.13 | 51 | 89.3% | 85.7 | 1.50 | 266 | 72 | 51 | 64° | 51° to 2° | −54° to −61° |
| 19 (part 3) | 0.05 | 33 | 87.1% | 90.3 | 1.68 | 443 | 53 | 39 | 56° | 46° to −23° | −48° to −59° |

<!-- end:blades -->

- **How long the blades are follows from the steam:** what flows through a part when it is full, at the volume that it has behind
  the wheel, needs that much room.
- **How they are bent follows from it too.** The work of a stage fixes how much of its whirl the steam has to leave with the
  blades. From that come the angles in the table, at the foot, in the middle and at the tip. The last blades are twisted, since
  their tips run 1.7 times as fast as their feet. At 50 turns a second the tips of the last blades run at 334 m/s.
- **Chosen here:** 19 stages, 50 turns a second, how wide each wheel is, and how fast the steam goes along the shaft next to the
  blades' speed (0.40 to 0.82 of it). In a part each stage works in proportion to the square of its blades' speed, and the
  wheels before the condenser do up to 1.5 times as much for their speed as the last one.
- **Drawn as such machines are built, and not solved:** rotor, blade sections, bands and wire, the rings that hold the nozzles,
  seals, casing, bearings, valves, pipes, and the cone toward the condenser. The generator and the condenser are left out, and
  the shaft is sawn off where the generator's begins.
- **At part load nothing changes inside.** Fewer streaks run through the same stages, at the speeds of a full machine. In a real
  one the pressures between the stages would shift.
- **The three valves** open one after the other, as far as the hour's share of the full flow asks for. How far apart they
  begin is chosen.
- **The streaks and the rotor** are slowed 500 times, both alike. Between the blades the streaks go as fast as the steam that
  the blades are bent for. In the valves, in the ring before the first nozzles, in the taps and behind the last wheel their speed
  is chosen: 40 to 60 m/s in the pipes, and slowing down in the cone.
- **What a part can't swallow** passes it through the valve beside it and does no work, as in FORL. The scene draws those pipes
  and valves behind the machine, but no streaks in them.

### The whole refinery on one sheet

The sheet in the page's chapter on the plant is a drawing and no scene. It shows the first hour of the day that the example
`crude_state` of `forl-flowsheet` writes: 49 units in one network, drawn as eleven plants, with a ribbon for every stream between
them. `bun run state FILE` cuts `data/whole.json` from that file, and `src/whole.test.ts` adds up every plant, in all and by element.

- **It stands at level 1** in `docs/twin.md`. Each unit keeps the level of its own model, but no plant was found that prints a
  crude's analysis together with what every unit made of it. So the page says that these streams are worked out and not measured.
- **The crude** is Leona from Venezuela, as the Oil & Gas Journal printed it on 9 June 1997, at the 15,300 tonnes a day of the tower
  above.
- **The cracker's hour** is a run of the cracker in Burgas, that of 11 April 2022, with Leona's oil in place of its own.
- **The gas plant** (RC-33.68) is a drum and four towers behind the cracker and the coker, at level 1. Its stages, pressures and limits are those of
  a plant in China, and its oils boil like those of an American cracker. The cracker's main fractionator isn't calculated.
- **Its own gas** (RC-33.70) is washed with an amine and burned, at level 1: no refinery was found that prints its gas, its fires and
  its steam together. Eleven heaters come first. What is left raises steam under boilers, more than FORL's refinery has a use for.
  The corner of the sheet says what each fire gives. Nearly a fifth of what the gas holds goes up the chimneys and through the walls.
  Held against a refinery in Detroit, the crude heaters burn nearly twice as much for a barrel. The figures of a design house, which
  are no measurement, lie above both, so for crude it is Detroit that stands apart. The reformer's fires give too little by every
  figure that was found (RC-33.71).
- **The naphtha's treater** (RC-33.72) stands before a real reformer and takes the sulfur out. FORL runs it on a copy of the
  naphtha, at level 1, and the reformer still gets the untreated stream. So the copy isn't on the sheet. What the treater takes
  from the refinery is: the hydrogen that dissolves in the naphtha, and the gas that its two heaters burn. The heat of both was
  foretold. For a design in Kaduna the charge heater came within 1 in 100, and the stripper's heater 28 too low. Against four
  tests of chimneys in Detroit the miss is 117 in 100, where 25 were allowed: the charge heater was 8 and 19 too low, and the
  stripper's heater two and three times too high.
- **Left out of the drawing:** streams that stay inside one of the eleven plants, such as the hydrogen that goes around in the
  reformer and in the hydrotreater, and streams with nothing in them. Steam that comes out again as water is written under its
  plant. Twelve streams of air into twelve fires are drawn as one, and so is their flue gas, which ends beside its plant. The boilers'
  steam isn't drawn, because FORL counts it and pipes none of it. No ribbon is thinner than 1.4 pixels, so that a trace can still
  be seen.

### How the crude warms up

The chart below the sheet follows the crude of the same hour from 30 °C to the 359 °C at which it enters its tower: its
temperature against the heat that it has taken up, and above it each hot oil that gave some. It is a drawing and no scene.
`bun run state FILE` cuts `data/warm.json` from the same file as the sheet, and `src/warm.test.ts` holds the two against each
other.

- **It is the "Preheat train" of `docs/twin.md`, at level 1.** In each of eleven exchangers one hot oil and the crude flow
  against each other. All eleven have the same number of transfer units, 1.274, set on the temperature that the crude reaches
  in a refinery at Suez. For a design in South Africa the same number foretold 243 °C where its table prints 224, and 15 °C
  were allowed. So the 240 °C ahead of the heater may be off by that much or more.
- **FORL's own** is the order in which the crude meets the oils, the coldest first. No plant with this order was found.
- **Computed** are the oils, their flows and their temperatures, by FORL's models of the crude tower and of the vacuum tower.
- **"The heater alone"** is a sum and no second run of the refinery: the heat of the eleven exchangers and that of the heater.
- **Straight lines** join the temperatures ahead of each exchanger and behind it. In the heater the crude begins to boil, so
  its real way there is no straight line.

### What the refinery's steam moves

The chart after it goes through a day: what the steam turbine gives in each of 24 hours, and in layers under it what eight machines
take to move the refinery's gas, what its pumps take to lift the liquids, and what the cooling tower's fans and the refrigeration take. `bun run state FILE` cuts `data/power.json` from the same file as the sheet, and
`src/power.test.ts` holds it to the turbine in 3D, hour for hour.

- **It is "Machines that move gas" of `docs/twin.md`, at level 1.** The least work comes from FrankenSim's data of the real gas.
  Machines with pistons need it over 0.88, as the US Department of Energy
  [prints](https://www.energy.gov/sites/prod/files/2015/08/f25/fcto_myrdd_delivery.pdf), and machines with wheels lose about a
  quarter of the work in every small step of the pressure, which a
  [patent](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10724793) calls widely available. Nothing is fitted.
- **Its test failed.** For two hydrogen compressors in the American Midwest FORL asks for 16 in 100 more power than their maker
  calculated, and 10 were allowed. The page says so under "How it's worked out".
- **The pumps are "Pumps and their motors" of `docs/twin.md`, at level 1.** They and their motors are as good as two laws of the European
  Union ask of new ones, for [pumps](https://faolex.fao.org/docs/pdf/eur113548.pdf) and for
  [motors](https://www.legislation.gov.uk/eur/2019/1781/annex/I/adopted). Nothing is fitted.
- **Their tests failed too.** For 17 pumps of waterworks in Zambia FORL misses the best efficiency by 6.6 points, and 5 were allowed. Where
  meters showed what pumps draw, it asks for 38 in 100 too little, and 15 were allowed. For 15 pumps of a crude and vacuum unit that
  SnamProgetti designed for Taranto it misses each power by 31 in 100 and their sum by 17, and 15 and 10 were allowed. The page says the last.
- **By how much eight of them raise the pressure is copied** from that design: the pumps for the reflux and for what is pumped around in both
  towers, for the naphtha from the crude tower's head and for the kerosene.
- **The turbine** has its own part above, with the four real machines that its law was held against.
- **The hours follow each other by FORL's choice.** In each one the cracker runs another dated run of a working plant. The runs with
  little gas stand in the evening, and with less gas the boilers raise less steam: the six hours with the least gas to burn are
  the six with the least power.
- **The fans and the refrigeration** are "Fans of cooling tower and air cooler" and "Refrigeration of the refinery" of `docs/twin.md`, both at level 1. The air is
  that of Detroit's airport on 4 February 2019. In summer both take more.
- **Power is bought** in the hours in which all of these take more than the turbine gives. Lights and the generator's losses are not taken off,
  and neither the power that is left over nor the power that is bought has a price here.
- **The two hydrotreaters' hydrogen** comes to its machines with 28 bar, which FORL assumes.

### Forty years of prices

The exhibit "Forty years of prices" runs `refinery_month history` in the browser. The refinery is FORL's. The prices are those that
American refiners paid and got, from January 1983 to March 2022.

- **Where the prices come from:** the monthly surveys of the US Energy Information Administration, which are in the public domain:
  what imported crude of 20.1 to 25.0 degrees API cost on landing, and what refiners got for each fuel. The surveys of the fuels
  ended in March 2022. `tests/fixtures/eia_refiner_prices` has them, copied twice and compared.
- **What is reckoned:** what a settled hour's fuels bring, less what its crude costs, for a barrel of crude in the dollars of the
  day. A ton becomes barrels by table MM-1 of the
  [rule for greenhouse gas reports](https://www.law.cornell.edu/cfr/text/40/appendix-Table_MM-1_to_subpart_MM_of_part_98).
- **What each stock is sold as:** LPG as propane, kerosene as jet fuel, diesel as No. 2 fuel oil, heavy oil as residual fuel oil
  above 1% sulfur, coker naphtha at gasoline's price a barrel. The surveys know no coke, so coke brings nothing.
- **Which settings:** the eight that the month's managers choose from. One of them, 1200/950/1000, is the best in 465 of the 466
  months that have every price. It earns 0.24 dollars a barrel more than the usual one.
- **Left out:** wages, freight, the gas and power that are bought, and credits for renewable fuel.
- **Held against real companies, and lost.** Before the answer was opened, a rule was stamped: does this margin move from year to
  year like the one that the companies of the Financial Reporting System had from 1983 to 2009? It follows them more closely than
  the 3-2-1 crack spread does (a miss of 2.26 dollars a barrel against 3.53), but their margin strays only 1.73 dollars from its
  mean, so a constant would have been closer. The crack spread also named the direction of the yearly change right more often, in 24
  of 26 years against 19. The exhibit is a look at real prices through one refinery, and no history of what refiners earned.

## 6. What is simplified

Know these before you use a number.

**Machines**

- The machines' dimensions, motor curves, valve areas and the blower's head curve are this plant's own design. The laws they obey
  are published, but no maker's data confirms these machines.
- The page slows fast machines down and says by how much.
- The furnace opens from a saved state that the same solver reached. So does the sulfur heap.
- The gas in the flame has constant density, with lift added for its heat. Soot follows from mixture and temperature, not from
  soot chemistry.
- The brick glows at the temperature where it gives back the heat it receives, as if the furnace were whole. The
  conductivities of the lining are our choice.
- Lumps of sulfur touch as spheres, whatever shape is drawn.
- The cooling tower's fan doesn't turn in the scene. Its cooling water serves one heat load, not separate users.

**Sky and weather**

- One layer of cloud is drawn, at the cover and height that the airport reported. The shapes of the clouds are made up. The
  airport's instrument sees no cloud above 12,000 feet.
- There is no moon, no stars, no lightning, no frost and no dew.
- A new hour starts without the steam of the last one, and its own has then blown for up to 36 seconds. The page works through
  those seconds in steps of a tenth of a second. A test holds the cloud to within 12% of one that is followed frame by frame.
- Only the largest raindrops near the camera are drawn. The rest are in the haze, whose depth the airport measured. No drop
  splashes.
- The pressure used is the one reduced to sea level. The airport stands a few metres above it.

**Picture**

- The camera's exposure, its white balance, and the 450 lux at which the lamps go out are our choice.
- Trees beyond the fence are pictures of the same models, and grass is painted cards.

## 7. When something changes

| Change | Run |
|---|---|
| A model or an input in `motion/src` | `bun run motion`, `bash motion/build.sh test`, `bun run twin` |
| `flame.rs` | `bun motion/warm.ts furnace`, then `bun run motion` again |
| `sulfur.rs` | `bun motion/warm.ts pile`, then `bun run motion` again |
| The yard's geometry | `bun run light` |
| The reformer in `crates/forl-flowsheet` | Run its example `plant_state` on a worker, then `bun run state FILE` and `bun run twin` |
| The law of preheat fouling in `crates/forl-unitops` | Run the program `exchanger_state` of `engine/` on a worker, then `bun run state FILE` and `bun run twin` |
| The cracker's riser in `crates/forl-unitops` | Run the program `riser_state` of `engine/` on a worker, then `bun run state FILE` and `bun run twin` |
| The steam reformer's tubes in `crates/forl-unitops` | Run the program `tubes_state` of `engine/` on a worker, then `bun run state FILE` and `bun run twin` |
| The size of its rings or of its tubes | Run `rings_poured` of `engine/` on a worker, and put what it writes into `data/rings.bin` |
| The steam turbine in `crates/forl-flowsheet` | Run the example `crude_state` on a worker, give its file to the program `turbine_state` of `engine/`, then `bun run state FILE` and `bun run twin` |
| The refinery from crude in `crates/forl-flowsheet` | Run its example `crude_state` on a worker, then `bun run state FILE` |
| The weather | `python3 -I data/weather.py <folder>`, `bun run motion`, `bun run twin` |

After a change to the physics, `bun run same` checks that every browser still computes the same. Then run `bun run test` and
`bun run build`.

Decisions, the options that were turned down and the reasons are kept with the `ee` tool in the store `web/.ee`. Give it the
absolute path of `web`: `ee decide list --workspace <path>` lists them, and `ee pack "<question>" --workspace <path>` finds the
ones that bear on a question. The store stays on the machine it was made on, because git ignores it.

## 8. Every input

These set the plant's flows, its weather and its light. The physics reads the same entries, in `motion/src/given.rs`.

<!-- table:inputs -->

76 inputs, 64 of them from 17 published sources.

### [Ibrahim, Ashour, Gadalla and Abdelhaleem, Performance assessment and process optimization of a sulfur recovery unit: a real starting up plant, Environmental Monitoring and Assessment 195:358 (2023), CC BY 4.0](https://doi.org/10.1007/s10661-023-10955-x)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Amine acid gas to the furnace | 11975 | kg/h | Table 1 |
| Amine acid gas, temperature | 55 | °C | Table 1 |
| Amine acid gas, pressure | 0.75 | kg/cm² gauge | Table 1 |
| Amine acid gas, hydrogen sulfide | 0.912 | mole fraction | Table 1 |
| Amine acid gas, water | 0.083 | mole fraction | Table 1 |
| Amine acid gas, hydrogen | 0.003 | mole fraction | Table 1 |
| Amine acid gas, methane | 0.001 | mole fraction | Table 1 |
| Sour water stripper gas to the furnace | 3674 | kg/h | Table 1 |
| Sour water stripper gas, temperature | 92 | °C | Table 1 |
| Sour water stripper gas, hydrogen sulfide | 0.334 | mole fraction | Table 1 |
| Sour water stripper gas, ammonia | 0.327 | mole fraction | Table 1 |
| Sour water stripper gas, water | 0.339 | mole fraction | Table 1 |
| Combustion air at the burner, temperature | 227 | °C | Table 4, plant conditions |
| Stack gas, temperature | 652 | °C | Table 2, industrial |
| Stack gas, water | 0.116 | mole fraction | Table 2, industrial |
| Stack gas at the published plant's rate | 41283 | kg/h | Table 2, industrial |
| Furnace outlet, as the plant reports it | 1353 | °C | Table 3, industrial |
| Sulfur made, as the plant reports it | 12430 | kg/h | Table 2, industrial |
| Sulfur recovered, as the plant reports it | 0.999 | fraction | Results |
| Furnace sulfur conversion, simulated by the authors | 0.6907 | fraction | Table 5 |

### [NOAA NCEI, Global Historical Climatology Network hourly, Lake Charles Regional Airport (USW00003937)](https://www.ncei.noaa.gov/products/global-historical-climatology-network-hourly)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Latitude of the station | 30.1253 | ° north | web/data/weather.json, station |
| Longitude of the station | -93.2158 | ° east | web/data/weather.json, station |
| 6:53 am on January 1, 2026, in Louisiana | 1767271980 | s since 1970, UTC | web/data/weather.json, opening |
| Air at 6:53 am on January 1, 2026 | 2.8 | °C | web/data/weather.json, opening |
| Dew point at the same time | 2.8 | °C | web/data/weather.json, opening |
| Sea level pressure at the same time | 1021.7 | hPa | web/data/weather.json, opening |
| Relative humidity at the same time | 1 | fraction | web/data/weather.json, opening |
| Wind ten metres up at the same time | 0 | m/s | web/data/weather.json, opening |
| Where that wind comes from, had there been any | 0 | ° from north | web/data/weather.json, opening |
| Air that one hour in a hundred is hotter than | 35 | °C | web/data/weather.json, year, 99th percentile |

### [US Energy Information Administration, The Transition to Ultra-Low-Sulfur Diesel Fuel: Effects on Prices and Supply (2001), Appendix D](https://webarchive.library.unt.edu/eot2008/20090119204323mp_/http:/www.eia.doe.gov/oiaf/servicerpt/ulsd/pdf/appendix_d.pdf)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Share of it that is cracked stock | 0.333 | fraction | Survey by API and NPRA: about one-third of the total |
| Hydrogen for straight-run diesel, for each percent of sulfur | 120 | ft³/barrel | Hydrogen consumption, straight-run highway required |
| Hydrogen for straight-run diesel besides that | 140 | ft³/barrel | The same line: 40 + 50 + 50 |
| Hydrogen for cracked stock, for each percent of sulfur | 150 | ft³/barrel | Hydrogen consumption, LCO and coker distillate highway required |
| Hydrogen for cracked stock besides that | 840 | ft³/barrel | The same line: 40 + 150 + 650 |

### [Bruneton, Precomputed Atmospheric Scattering: a New Implementation (2017), with the ozone spectra of the University of Bremen](https://ebruneton.github.io/precomputed_atmospheric_scattering/atmosphere/demo/demo.cc.html)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Ozone over the plant | 300 | Dobson units | kMaxOzoneNumberDensity, in its layer from 10 to 40 km |
| Height in which haze thins out by a factor of e | 1200 | m | kMieScaleHeight |
| How far haze throws light forward | 0.8 | mean cosine | kMiePhaseFunctionG |
| Light that haze scatters and does not absorb | 0.9 | fraction | kMieSingleScatteringAlbedo |
| Light that the country round the plant gives back | 0.1 | fraction | kGroundAlbedo |

### [ASHRAE Handbook, HVAC Systems and Equipment (2016), Chapter 40, Cooling Towers](https://handbook.ashrae.org/Handbooks/S16/IP/S16_Ch40/s16_ch40_ip.aspx)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Cooling tower's nominal rating, water in | 95 | °F | Section 2, Design Conditions |
| Cooling tower's nominal rating, water out | 85 | °F | Section 2, Design Conditions |
| Cooling tower's nominal rating, wet bulb | 78 | °F | Section 2, Design Conditions |
| Power of water to air in the tower's characteristic | -0.6 | none | Section 10, Available Coefficients |

### [Kasten and Czeplak, Solar and terrestrial radiation dependent on the amount and type of cloud, Solar Energy 24, 177-189 (1980)](https://doi.org/10.1016/0038-092X(80)90391-6)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Light that a full cover of cloud takes | 0.75 | fraction | G(N)/G(0) = 1 - 0.75 (N/8)^3.4 |
| How that grows with the share of the sky covered | 3.4 | power | G(N)/G(0) = 1 - 0.75 (N/8)^3.4 |
| Sun and clear sky on level ground, for each unit of the sine of the sun's height | 910 | W/m² | G(0) = 910 sin h - 30 |

### [NIST Special Publication 811, Guide for the Use of the International System of Units](https://www.nist.gov/pml/special-publication-811)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Short ton | 907.18474 | kg | Appendix B.8 |
| Kilogram-force per square centimetre | 98066.5 | Pa | Appendix B.8 |
| Standard atmosphere | 101325 | Pa | Appendix B.8 |

### [Haldor Topsoe, Method for production of sulfur and sulfuric acid, US patent 11,691,877 B2 (2023)](https://patents.google.com/patent/US11691877B2/en)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Shortest time that gas should spend in the furnace | 1 | s | Description: 1-2 seconds |
| Furnace temperature that destroys ammonia in that time | 1250 | °C | Description: 1,200-1,250 °C |

### [Prsa and others, Nominal values for selected solar and planetary quantities: IAU 2015 Resolution B3, The Astronomical Journal 152:41 (2016)](https://doi.org/10.3847/0004-6256/152/2/41)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Sun's surface | 5772 | K | Table 1, nominal effective temperature |
| Sunlight above the air | 1361 | W/m² | Table 1, nominal total solar irradiance |

### [Bodhaine, Wood, Dutton and Slusser, On Rayleigh optical depth calculations, Journal of Atmospheric and Oceanic Technology 16, 1854-1861 (1999)](https://doi.org/10.1175/1520-0426(1999)016%3C1854:ORODC%3E2.0.CO;2)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Refractivity of dry air at 550 nm, 15 °C and one atmosphere | 0.00027782 | n - 1 | Equation 4, after Peck and Reeder |
| Depolarization of light that dry air scatters, at 550 nm | 0.0283 | ratio | Equations 5, 6 and 23: a King factor of 1.0488 |

### [NASA AERONET, UH Liberty sun photometer (James Flynn, University of Houston), version 3 level 2.0, 2021 to 2026](https://aeronet.gsfc.nasa.gov/)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Haze over the plant in January, optical depth at 500 nm | 0.052 | none | web/data/haze.txt, which holds every month |
| How much more of the blue it takes, in January | 1.28 | Ångström exponent | web/data/haze.txt, which holds every month |

### [US Energy Information Administration, Refinery Capacity Report, January 1, 2026](https://www.eia.gov/petroleum/refinerycapacity/)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Sulfur recovery capacity of the median US refinery that has any | 224 | short tons a day | web/data/refineries.json |

### [Andoglu Coskun and others, Using Reduced Kinetic Model for the Multi-Objective Optimization of Thermal Section of the Claus Process, Processes 12, 197 (2024), CC BY 4.0](https://doi.org/10.3390/pr12010197)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Gas behind the waste-heat boiler | 300 | °C | Waste heat boiler model: "to the range of 250-300 °C" |

### [Midwest Research Institute for the Cooling Tower Institute, Drift Test Report (1987), reference 17 of EPA AP-42, section 13.4](https://gaftp.epa.gov/ap42/ch13/s03/s04/reference/bref17_c13s04_ch4.pdf)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Water to air in a tower's cell, measured | 1.23 | kg/kg | Appendix B: 7,386 gal/min of water, 666,444 dry standard ft3/min of air |

### [L. E. Otts, Water Requirements of the Petroleum Refining Industry, Geological Survey Water-Supply Paper 1330-G (1963)](https://pubs.usgs.gov/wsp/1330g/report.pdf)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Warming of a refinery's cooling water | 30 | °F | How water is used, page 290, from R. N. Simonsen (1952) |

### [Allen, Pereira, Raes and Smith, Crop evapotranspiration, FAO Irrigation and Drainage Paper 56 (1998)](https://www.fao.org/4/x0490e/x0490e00.htm)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Resistance of the air over wet ground, times the wind two metres up | 208 | none | Chapter 2, aerodynamic resistance |

### [NOAA, NASA and US Air Force, U.S. Standard Atmosphere, 1976](https://ntrs.nasa.gov/citations/19770009539)

| Input | Value | Unit | Where it stands |
| --- | ---: | --- | --- |
| Oxygen in dry air | 0.209476 | mole fraction | Table 3 |

### Chosen for this sample plant

| Input | Value | Unit | Why |
| --- | ---: | --- | --- |
| Diesel that the yard's two reactors clean | 20000 | barrels a day | The two hold about 100 cubic metres of catalyst as drawn, so each cubic metre cleans 1.3 an hour |
| Sulfur in that diesel | 1 | % by weight | A round figure. Half a percent more would take an eighth more hydrogen |
| Furnace, inside its brick | 2.2 | m | Holds the gas for the time that destroys ammonia, at the length that the yard has room for |
| Pressure lost in the air heater, duct and burner at full load | 9000 | Pa | What is left for them under the blower's curve on the hottest day |
| Overhead vapor in the air cooler | 60 | °C | Warm enough that the hottest hour in a hundred still leaves 25 °C to cool with |
| Cooling tower's fan, diameter | 5.5 | m | One cell, a little smaller than the measured one, whose fan is 7.08 m across |
| Air in the fan's mouth at full speed | 8 | m/s | Gives 2.3 m/s through a fill 9 m square, inside ASHRAE's 300 to 700 ft/min for counterflow |
| Cold water below which the fan slows down | 20 | °C | Colder water would do no more for the coolers and costs power |
| Droplets in the cloud over the cooling tower, radius | 8 | µm | Of the size that droplets in fog have. A smaller one would make the same water look whiter |
| Compass bearing that the page looks along | 111 | ° from north | The plan of the yard is ours to turn: this way the sunrise and the steam that the wind carries are both in the picture |
| Rain that the slab holds before it runs off | 1 | mm | What stays in the pores and the shallow hollows of broom-finished concrete that drains |
| One unit of the traced lamplight | 45 | lux | A lamp pole 9.5 m high then gives about 50 lux at its foot, as area lights of its size do |

<!-- end:inputs -->
