# forl-arena

Where players meet FORL's refinery: a made-up month with ships, tanks and prices, for a person, a program or an AI agent, and a proof of what nobody could have passed.
This is a first slice (RC-64). The arena of the plan's sections 34 and 38, with its sealed key, its confirmation seeds and its leaderboards, does not exist yet, and
nothing here claims one of its gates.

    cargo install --locked --path crates/forl-cli --features refinery,month
    forl month play
    forl month enter 20 30 -- python3 my_player.py
    forl month help

`month::call(name, words)` is that program. It reads standard input and the file behind `--hours`, writes to standard output as it goes, and starts the player that
`enter` names. `month::run` is the same at a refinery that the caller brings.

The names below, `refinery_month play` for example, are those of the example in forl-world. Its words and its output are the same: `forl month play`.

## Why the tests stand in forl-world

The tests of the month and the example `refinery_month` were there first, and closed beads name them. forl-arena depends on forl-world, so a dependency back would close
a circle (`dev_edge_cycle`). They take the files in by their path, and a module here names another one with `super`, never with `crate`.

    cargo test --locked -p forl-world --test refinery_month

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "month", paths = ["src/month/**/*.rs"] },
]
```

## A month at the refinery from crude (RC-34)

`src/month/mod.rs` puts the refinery of `forl-flowsheet`'s `crude_refinery` example behind the gym contract. A manager reads tanks
and prices in the morning, sets how much kerosene, diesel and gas oil the crude tower gives, and sells from the tanks. `provisional_season`
has six made-up units; here every hour comes from the network of published units, from the crude to the products.

- **One settled hour is one unit.** `hours::Works` settles an hour under a setting once and keeps it. `hours::Refinery` is a `UnitKernel` that
  takes whole hours of crude and gives as many times the hour's products, to the last quantum. Nothing in the refinery remembers the hour
  before, so ten hours under one setting are ten times that hour. It refuses a part of an hour, more hours than the interval has, and any
  inlet that is not the setting's own.
- **What its card of reactions proves.** Every element balances over the whole hours, because all atoms pass through one oil's account. It
  proves nothing about which reaction happened, and it is wider than any single unit's card. Each unit inside was audited by its own card
  when the hour was settled.
- **What stops it.** The crude is gone, or a product has no room. Then it stands for whole hours. A setting that a unit's model does not
  cover is refused, and the manager is told which unit, which variable and the range. A model that finds no answer inside its range is named
  without one. Those ranges are open to this seat: it runs the refinery.
- **What ends it.** An hour in which an audit finds that matter or energy got lost or came from nowhere is a defect of FORL and no answer of the
  refinery. `Works::answer` panics with the `IntegrityFault`, so no manager is scored by it (§16.2, BD-056). None has been found yet.
- **What is left out.** Of the products' qualities only the diesel's sulfur counts (RC-37): a kerosene that is drawn heavier sells at the same price. So more
  kerosene always pays, until the hydrotreater refuses. Of 23 settings that were tried 17 ran, and the best at the usual prices is 1200/950/1000, at the
  edge of what may be asked, and no manager here has a reason to leave it. The hydrotreater of the naphtha works on a copy of a stream, so
  its two fires are in the books and its hydrogen is not. The power that the steam turbine has left after the machines for the gas and the
  pumps is told and has no price. A new setting costs nothing and takes hold at once. Water, flue gases, liquid sulfur and the surplus hydrogen leave unsold.
- **What is invented.** Ships, tanks, prices, the jetty, and so every sum of money. The refinery is at level 1: no plant has checked the
  whole. `lane=synthetic gate_eligible=false`.

`refinery_month play` lets any program or person play over two pipes; `src/month/outside.rs` has its four commands. `try` answers
what an hour under a setting would make, so a player can plan with the same model that the refinery runs on. The runner drops the second of two
orders for one tank, or for the refinery, in the same morning. So the program adds up a morning's sales of a product, takes the last setting, and
refuses at once what the jetty cannot load.

    cargo run --release --locked -p forl-world --example refinery_month
    cargo run --release --locked -p forl-world --example refinery_month -- play 1 30
    cargo test --release --locked -p forl-world --test refinery_month

Settling the menu takes most of a minute, and no month changes a settled hour. So `refinery_month keep [A B C ...]` prints the hours of the menu and of any
other settings as a text (`src/month/kept.rs`), and `refinery_month --hours FILE play 1 30` begins from it. The text ends with a digest of all that
stands before it, and one in which any character is another is refused. It is no proof of who settled the hours: whoever changes a number can make the digests
for it. A month from kept hours is the same month to the last digit, it knows no setting that the text lacks, and it cannot be sealed, because a hidden
catalyst needs hours of its own. With `alone` behind DAYS a play ends with the player's own line, without the other managers and without `most_usd`, so an answer
comes at once. With `ceiling` there that line has its proved `most_usd` and the others are still left out. `refinery_month managers MONTH DAYS NAME...` plays
the month with those managers alone, in the same words but without `most_usd`. So several programs can share one proof, as the website's month does with three
workers. The ceiling counts the menu and what the player ran, and these managers run nothing but the menu, so it is over them as well.

`scripts/e2e/rc_34_play.sh OUT` lets a Python program that is no part of FORL play three months over real pipes: once by itself, once with the same
commands again, and once so that it hangs up halfway.

### The days ahead as a linear problem, and the most that a month had to give (RC-35)

An hour's yields under a setting are fixed numbers, so some days of running and selling are a linear problem, and
`forl-baselines` writes it down for `forl-plan`'s `Horizon` (RC-59). `src/month/ahead.rs` tells it what this refinery is. A day has two steps: in the morning the jetty loads what the tanks
hold, then the refinery runs and a ship may land.

- **The planner** (`plans ahead`) solves the next ten days exactly every morning and does today's part. It reads what any player reads. How
  fast a price drifts back to its usual one it has learned from twenty months that nobody plays, and a ship is taken to come a day late. It
  runs one setting a day, the one that its plan runs longest, and it chooses from the menu only. It takes the prices to come for certain: it does not
  weigh what a price might do.
- **The ceiling** (`most_usd`) knows every price and every ship. Multipliers from the solved month, whole numbers, go to
  `forl_opt::check` together with the month that was played. The check needs no trust in the solver: any multipliers give a ceiling, and poor ones a
  loose one. Every row of the problem must hold for the played month exactly, so a month that the problem has no place for ends the
  program with an error and never with a ceiling.
- **How tight it is.** The month is cut into blocks of five days, and plans across each cut say what the stocks are worth there. The planner that
  cheats (`cheats and knows all`) is `plans ahead` with every price and ship in its hand. It is no player: it shows from below how much a month really had.
- **For which plays the ceiling speaks:** all that use the menu's settings and those that this player ran, in any order and for any
  number of hours. It says nothing about a setting that nobody ran.
- **Why every such play is a point.** A run takes crude and gives at least what the refinery gives, because yields are rounded up to a millionth of
  the crude. A sale draws on the morning's tank and on the jetty's limit. A tank may hold what it has room for and the few hundred
  kilograms that the rounding can add. Crude stays on a ship only if the refinery stood before for at least as many hours; the first ship
  finds room for all of it, and each later one as well, as long as the refinery runs.
- **What it is worth.** Over 100 months of 30 days that had no part in building the planner, it earns 19.71 million a month, which is
  0.49 [0.41, 0.58] million more than `waits for a price`, the best of the simple managers (19.21). It gets 87% of the ceilings' sum, they 85%, and
  the planner that cheats 99.1%. So most of what the planner leaves is the worth of knowing prices and ships ahead. The ceiling was mended twice after
  some of these months had been looked at, the second time by RC-44, so its share is not as fresh as the planner's lead.
- **How close the ceiling lies.** In a middling month the manager that cheats gets 99.9% of it. In 3 of the 100 months it gets less than 90%, at worst
  45% (month 2029: crude was dear, and a ton of it left 6 dollars at the prices of the day, where 40 are usual). There the ceiling stands at 10.67 million. SciPy's solver
  finds 10.58 as the best that the problem allows, and 7.08 when no crude may stay on a ship. In the problem the refinery stands whenever that pays,
  and the crude of a later ship goes unpaid; in the month it stands only when a tank is full. So the proof loses little there, and the problem
  is what is loose. A ceiling is never too low, but in such months it says little. `evidence/RC-44/` has every month.

### A month with a sealed catalyst (RC-37)

In the months above whoever plays holds the same model that makes the truth. `refinery_month sealed` hides one number of it: how active the
hydrotreater's catalyst is. `src/month/truth.rs` draws it, `forl-truth` seals it, and there are two refineries from then on: the real
one, which runs, and the book's, which every manager and player asks.

- **Where the nine catalysts come from.** Bandar Abbas's diesel unit has nine printed runs. The book's catalyst is set on the first. FORL's bed
  gives back each of the others with a catalyst from 0.75 to 1.46 times as active, and a sealed month has one of the nine. The paper gives no reason
  for the spread, and catalyst, oil and gauges may all have a part in it.
- **Why it matters.** Diesel with more than 2,000 ppm of sulfur runs into the heavy-oil tank (Directive 93/12/EEC allowed 0.2% from 1 October 1994
  on). This rule holds in every month here; with the book's catalyst the planner's whole menu meets it. A weak catalyst does not, until its oil
  comes in hotter. A strong one makes good diesel colder too, and that saves catalyst.
- **What the refinery refuses, before RC-33.84 and since.** In RC-37's months the make-up hydrogen stayed what a new catalyst takes up in the usual
  hour. A strong catalyst took up more, less gas passed over the oil than in any of the plant's runs, and the refinery refused until it was
  colder: the window was about 9 K wide, and no inlet served all nine. That wall was the model's own. Since RC-33.84 the make-up follows what the
  catalyst takes up, as a plant's pressure controller makes it do. At the usual flows eight of the nine catalysts were tried 11 K colder, at the
  usual inlet and 11 K hotter; the ninth lies between two of them. None was refused, and 11 K hotter gave good diesel with all eight. What is left
  is a corner: 1200/950/1000 at 11 K hotter is refused by the bed's own law, unless the catalyst is weak. So since then whoever knows the catalyst
  saves its wear, and nobody needs to know it to make good diesel.
  `evidence/RC-37/` and the numbers taken from it are of the months before.
- **What it is worth to look, since then.** Twenty sealed months of 30 days by RC-48's rules (`evidence/RC-48/learning.txt`). In the five with a weak catalyst `plans ahead`, which never
  reads the lab, sells its diesel as heavy oil and earns nothing. `feels its way` and `learns the catalyst` both get 85% of the ceiling, and `is told the catalyst` gets 89%: the
  first day's diesel is lost to whoever has to find out. In the other fifteen months these four lie within 72,000 dollars of each other. Having a model of the catalyst earns no more
  than feeling the way, −2,864 ± 15,984 dollars a month. What pays here is to read the lab.
- **What heat costs.** The catalyst wears out faster: 65 dollars an hour at the usual inlet, five times as much 7.8 K hotter. The charge is Bandar
  Abbas's 52 t at 11.3 dollars a pound (PNNL-33622, table 4). The ageing is that of another diesel unit in 2011, once as it ran and once while it
  ran 14 °F more severely. That each kelvin adds the same share is this month's own reading of those two rates.
- **What there is to learn.** A catalyst of another activity leaves as much sulfur as the book's does some kelvins hotter or colder, within 2% from
  75% to 135% (`evidence/RC-37/heat.tsv`). So one number is enough, and one reading of the lab gives it. `learns the catalyst` keeps the book's menu
  and yields and shifts the inlet by it. `feels its way` has no model: 9 K hotter after a bad diesel, which is as wide as the window was, and 3 K
  colder after one below 1,700 ppm. After a refusal it stays as it is if that diesel is good, and else goes 3 K colder. `plans ahead` never doubts the book, and `is told the catalyst` has tried the real one before the month began. None of them
  asks twice for a setting that was refused. The inlet goes 11 K either way: one kelvin more, and the coldest is below what the bed's law covers.
- **What the seal does.** `truth.rs` alone opens the seal, for the refinery that runs and for the line after the month. A player hears the book's answers, its gauges, the lab, and that the real refinery
  refused. Before the month it gets a commitment, and after it the catalyst with the secret, from which `sealed check` makes both again. In the
  hundred months of the evidence the secret is the month's number, so anybody can play them again; a player's own month takes its secret from the
  system. All of this happens in one process: the player is kept out by the pipes, the managers by what they are handed. Time is not
  sealed: the real refinery's first hour is settled before the first line, so no pause between two lines depends on it, but whoever starts the program can
  measure how long that line takes.
- **What is left out.** The lab makes no error, so one reading settles the matter, and the catalyst does not change within the month. One number is
  hidden, not several. The limit is asked of every hour's diesel and not of the tank, so no bad hour can be blended away. The ceiling knows the menu's
  flows at one inlet, the one that suits the catalyst, and what the player ran. In RC-37's months the best of them was refused there with the strongest catalyst. A setting
  between two of the menu's could earn more than a ceiling that does not know it. Whoever runs it raises their own. `lane=synthetic gate_eligible=false`.

### A set of months for a program from outside (RC-38)

One month says little about a player: prices and ships make more of a difference than the player does. `refinery_month enter MONTHS DAYS [SECRET] --
PROGRAM` plays a whole set with it, `refinery_month sealed enter` one with hidden catalysts, and `src/month/entrant.rs` does the work.

- **What is fixed first.** The design holds the rules as they are printed, the usual prices, the settled hours of the menu, which other settings can be run,
  FORL's own managers and what will be compared. The design and a secret give the months. FORL's managers play all of them, and what they earned is committed to. All of it is in the
  name of the battery (`BatteryManifest`, `BatteryId` of `forl-gym-contract`), and that name is printed before the program's first month.
- **Whom it is compared with.** One rival is declared in the first line: `plans ahead`, and in a sealed set `learns the catalyst`. The other managers'
  lines are printed as well, but whoever picks the best of six afterwards picks luck too.
- **What the end says.** The mean difference by month in dollars, half of its 95% interval (Student's t, paired by month), the least true difference that so
  many months show in four of five tries, and `more`, `less` or `cannot tell`. The last means that zero lies in the interval, and not that both are
  equally good.
- **A month that ends badly counts.** The program is a new process each month. If no more lines come from it, the refinery runs on as it was set and sells nothing
  more, and a line says on which day that began and how the program ended. For a month it may take ten minutes for each day. Then it is stopped, and
  the month counts in the same way. A program that stands still or talks without end can hold up nobody for longer than that.
- **What it does not prove.** The secret is told at the end, so a second program can play the same months, and so can the first one, which has seen them.
  Only a first try on a new secret says how good a program is. Whoever starts it chooses the secret and reads its result alone: nothing here is signed or
  counted. The program runs as the same user on the same machine, so a dishonest one could read what it should not. `lane=synthetic gate_eligible=false`.

### What is left when the month is over (RC-48)

A ton in a tank counts at the end what it fetched on the last morning, and what stood in the tanks at first is taken off at the same prices (`Outside::closing`).
So the last load brings the same, sold or kept, and the test `the_last_load_brings_the_same_sold_or_kept` holds that to a few cents.

- **What was wrong before.** Until RC-48 a ton counted the price of a middling month, whatever the market paid. A planner sells what is dear and keeps what is cheap, so in twenty
  months its product tanks ended 95% full when a product was cheaper than usual and 24% full when it was dearer (`evidence/RC-48/month_ends.txt`). The rule counted the cheap oil as if it were not.
- **How a rule is judged.** `refinery_month marks [MONTHS] [DAYS] [FIRST]` sets no price. A planner that does not know of the end plays the month, and on the mornings after it the tanks
  are emptied over the jetty at the prices of those mornings. What stood there at first is sold the same way and taken off, and crude counts what the next ships cost. What a rule
  counted and nobody paid, the rule made up.
- **What each rule makes up.** Over 400 months of 30 days the last morning's prices make up −24,530 [−54,398, 5,338] dollars a month, and the usual prices made up 484,624 [435,344, 533,904] (95% intervals).
  A full tank is gone after two mornings, so the first number has to be small. The second is what the old rule was worth to this planner. `evidence/RC-48/` has every month.
- **A first check could not tell, and was given up.** It let a planner that knows of the end play beside one that does not, and both play on. By the old rule FORL's planner earns the
  same to the dollar with and without an end in 37 of 40 months, so the check could not tell: 59,358 [−44,677, 163,393] dollars a month for the old rule. The check above took its place before any of
  the months that count had been played.
- **A search finds the older rule's hole, and none in this one.** `evidence/RC-48/search_end.py` holds no part of FORL. It looks for the best way to leave the tanks in the last days, and other months
  judge what it finds. By the usual prices that is paid 98,262 [83,483, 113,041] dollars a month, nearly all of it for nothing. By the last morning's prices nothing that it finds is paid. It knows one small
  family of players, so it is no proof that there is no hole.
- **What stays.** A tank counts in full although the jetty could not have loaded all of it on the last morning, and a price goes back a sixteenth of its way to the usual one each day. So a
  full tank counts a little too much when prices are high and a little too little when they are low.
- **What it does not change.** The evidence of RC-34 to RC-46 and the forecast of RC-37 were played by the older rule. They stay as they are, and their sums are not those that the program
  prints today. `lane=synthetic gate_eligible=false`.

### Looking for holes in the rules (RC-50)

A rule that pays for the wrong thing gets it. Until RC-48 the month paid a usual price for full tanks, whatever the market paid. `refinery_month hunt [LOOKS] [SEED] [DAYS]` looks for such
holes on purpose, in two ways, and the same seed gives the same lines:

- **Somebody who knows the end.** One simple player knows the last day, and the same player beside it does not. Three numbers say what it does in its last days: how many they are, what share of each tank it leaves full,
  and how much more of a product that is dear. A search makes of them what the month itself pays best, half of its looks anywhere and the rest downhill from the best of those. Then both play on for as long again, and what the first
  was ahead at the end and is not ahead later was a gift. Other months than those of the search decide. It counts as a hole if the lower ends of both 95% intervals, of the pay and of the gift, lie above 10,000
    dollars a month. Under today's rule knowing the end pays 439 ± 284 dollars a month over 2,000 months, far below that bar. Under the rule until RC-48 the same search finds the hole by itself: it
  pays 74,447 ± 9,440, for keeping 28% of each tank full in the last 6.5 days, more where the price is below the usual one and nothing where it is 2% above.
- **Somebody who sends anything.** Orders at the edge of what is allowed and far beyond it: as lines like any player's, as moves that go past the checks of the lines, and those of the simple player. After each month
  the clock, the ships, every tank from morning to morning, the jetty, the atoms, the joules and the money are worked out again from what moved. Orders that break a rule are cut down to the few that still do.
  In 2,000 months it sent 281,559 orders, and none of them broke a rule. Five of the settings at the edge do run, the others are refused.
- **Tried on holes that nobody told it.** Another agent changed the game three times: a hole in two programs, none in the third. It sealed which was which. The search ran once on each before the seal
  was opened, and it found both holes and accused no honest program. In one the jetty no longer held a day's first order for a product to its limit (1,333 of 2,000 months broke that rule). In the
  other a ship that landed only in part was never billed (1,332 of 2,000). Both were found by orders sent at random and the checks of the month's record, not by the search over the month's end, which
  priced the last days as in the honest game. Two holes are few, and an agent of the same kind as the author planted them.
- **What it cannot see.** The first hunter moves three numbers of one simple player, so a hole that needs another kind of play stays hidden from it. The second knows only the rules that it checks, and it takes the
  size of the tanks, the jetty's day, the price of worn catalyst and what a setting makes of its crude from the same code as the month: a wrong number there looks right to it. Neither reads
  the code. A search that finds nothing has shown nothing, and it earns no credit (DR-07). BD-209 stays open: its other searchers, its report and its place before every publication are not here, and BET-16 is not
  decided by this.

### An AI agent at the refinery (RC-49)

`scripts/play/refinery_mcp.py` lets an agent play the month through the Model Context Protocol. It needs Python 3.11 and the built example, and nothing else:

    python3 scripts/play/refinery_mcp.py target/release/examples/refinery_month

That command is what an agent's program wants to know of a server that it starts by itself. In front of it an hours file can stand, as everywhere (`refinery_month keep` writes one, and `--hours FILE` reads it). Then an
answer comes at once, but only settings in the file can be run. Without one a month takes about half a minute to open, and so does each new setting.

- **Three tools.** `refinery_begin` opens a month, tells its rules and gives it a handle. `refinery_try` asks what settings would make. `refinery_day` gives a morning's orders and brings the next morning, or
  after the last day the result. The protocol has no session, so each call names its month by the handle.
- **It adds two rules.** Every number comes from `refinery_month play`, and the same orders over two pipes end in the same world. What it adds is for a player that cannot take a word back. If the game refuses one of
  a morning's orders, none of them counts, the day does not begin, and the answer says why. And orders name their day, so that the same ones sent twice do not run two days. In a sealed month the refinery itself can
  still refuse a setting overnight. Then the sales count, and the next morning tells of the refusal.
- **A month that breaks is lost.** If the game ends too early or answers something that nobody understands, the server says so, and the month's handle is gone. It never passes for a finished one.
- **What it speaks.** The protocol's revision of 2026-07-28, which has no handshake, and those from 2024-11-05 on that begin with `initialize`. The official Python library plays a month with it in its three ways: with
  the newest revision, with the older handshake, and by asking first.
- **An agent in a declared set.** `refinery_month enter MONTHS DAYS -- scripts/play/agent_seat.py FOLDER AGENT` starts a new agent for each month (RC-38). `{seat}` in the agent's own words is the place where its server
  finds the month: `refinery_mcp.py python3 agent_seat.py --join {seat}`. The agent is told the rules in `FOLDER/rules.txt`, which `refinery_month help enter` writes. A month has one seat, and nobody can sit down
  twice. So an agent cannot play a month again and keep the better one, and a month that it leaves runs on and counts.
- **The first one.** Claude Sonnet 5.6 had a declared set of ten months of ten days, with its words, its model and its rival written down before the first month. Beside `plans ahead` it earned 0.60 ± 2.16 million made-up dollars less a month, so this set cannot tell which of the two is better. One month decides that: the account of its agent had used up its week, nobody sat down, and a month without a player counts. In the nine months that it did play it was ahead each time, by 0.36 ± 0.16 million. That was worked out afterwards, so it is a hint and not the set's result. In all nine it had looked for a setting that is not among the managers' eight, and it ran that one for all ten days. What each agent said and ordered, and the months played again from its orders, stand in the bead's evidence.
- **What it is not.** The project's own server is `forl-mcp` (BD-200): one registry for every surface, roles, tokens that the core checks again, and receipts. This one has none of them, and whoever can start it
  can also read the game's files. It goes when that server can play a month.

### What was luck (RC-41)

Every month's line splits off two parts of `earned_usd`, and `enter` says whose luck was more than chance gives. `src/month/luck.rs` does the work,
after formulas 37.4a and 37.4b of the plan.

- **The split.** What a product in a tank gains or loses from one morning to the next is what the maker of the prices expected (`held_usd`) and the rest
  (`luck_usd`). The maker knows its own expectation to the cent, because each step of its walk is as likely up as down. What stood in
  the tanks at first is taken off at the end's prices, so only what they hold beyond that brings anything. The sum is over every tank but the crude's, on every morning, before anything is sold.
- **Both stay in the score.** Nobody's result is corrected for its luck. Whoever holds much has a wide interval, and that is the price of it.
- **Who knew too much.** Without knowledge of prices to come the luck of any player has the mean zero, whatever it keeps. Its spread follows from the tanks
  and from the dice, so it does not have to be guessed from a few months. `enter` compares each player with the usual manager and calls it `knew prices ahead`
  when its luck passes `by_chance_usd`. Of a thousand players who know nothing ahead one at most gets there, also if it watches its own luck and
  stops when that stands highest (`Luck::by_chance` has the proof). The first draft's bar of 3.09 standard deviations did not hold for that player: a second program saw it named
  in 44 of 10,000 single months. With this bar it was 1.
- **How sharp that is.** In the second program a player who sees three days ahead and uses it freely was named in 26 of 1,000 single months, 236 of 250 sets of four
  and 50 of 50 sets of twenty. The manager that cheats is in each set, so each set shows whether the alarm works.
- **What it does not find.** Whoever sees ahead and hides it stays below the bar. One that looked ahead only while its luck was below seven tenths of the bar had
  505,000 dollars of luck a month in sets of twenty, a third of what free use brings, and was named in 1 of 300. A player that knows when ships come, or how active a
  hidden catalyst is, has no more luck by this count. A rule for selling that waits for a good price earns without luck: its gain stands in `held_usd` and in what it sold.
  `lane=synthetic gate_eligible=false`.

### The month is closed: plan against actual, by cause (RC-39)

`refinery_month closes [MONTHS] [DAYS] [FIRST]` says for each month what the planner had expected to earn when it began, what it earned, and why the two are
apart. `src/month/closes.rs` does the work, and `refinery_month sealed closes` does it with a hidden catalyst.

- **The plan is a month.** The same planner plays it at the refinery of the book, with the first morning's prices drifting back to the usual ones and with each
  ship a day late. So the plan obeys every rule that the real month obeys: tanks fill up, the jetty is short, and settings are refused. It reads nothing but the
  first morning.
- **The account.** `forl_plan::gap` takes prices, yields, amounts and days once from the plan and once from what happened. That gives 16 contributions
  (its fifth cause, quality, is not used here: a diesel with too much sulfur runs into the heavy oil, so it stands under the yields). The share of a cause depends on
  what was changed before it. So each line prints the mean over all orders and the least and the most.
- **What is outside of it.** The wear of the catalyst is no trade and stands beside the account. Masses are whole milligrams, and a month's rounding is worth
  a few cents.
- **What it does not show.** The causes are those of an account and not of the world: a planner that sells later because a price fell shows up under days as well as
  under prices. Nobody's meters are in it: masses and yields are the simulator's own. `lane=synthetic gate_eligible=false`.

### A month for somebody who does not trust FORL (RC-44)

`refinery_month proof [MONTHS] [DAYS] [FIRST]` prints a planned month in one line: its prices, ships and tanks, what an hour under each setting makes, every run, sale and ship, and a list of
worths, what a ton in each tank shall count after each morning's sales and at the end of each day. `scripts/verify/check_month.py` reads such a line. It needs Python and nothing else, no part of
FORL and no solver, and every number in it is a whole one.

- **It plays the month again** from its moves by the rules of the game, and adds up the money to the cent. Every hour is told, each ship lands once, a setting changes only in the morning, the
  refinery runs as many hours as fit, and no tank and no jetty takes more than it can.
- **It proves what nobody could have passed**, from any list of worths. An hour, a sale and a ton that waits in a tank are each taken at their best against the worths. Bad worths give a
  high bound and never a wrong one, so nobody has to trust whoever wrote the list. Why that is so stands at its head. One step of it needs ships that leave enough time between them, as
  the month's do, and a line on which they do not is refused.
- **It mended FORL's own ceiling.** For the first month that it read, it proved 18.20 million where FORL proved 18.42. FORL's solver works with yields on a grid of a thousandth, and so it priced
  an hour of the refinery up to 72 cents a ton of crude too high. `Ceiling::over` works that price out anew from the exact yields now.
- FORL's own ceiling still rounds yields and rooms in the player's favour, so the stranger's bound is a little lower. `a_stranger_proves_the_ceiling_from_the_worths_alone` holds the two within
  one part in a thousand.
- **What it does not prove:** that these were the prices, ships and tanks of the month with this number, that an hour at a real refinery makes what the line says, or that a setting that is not on the line would not do better. It takes the hourly tons as given. No
  signature says who made the line.

### What goes up the chimneys (RC-45)

`refinery_month air [MONTHS] [DAYS] [FIRST]` says for a planned month how much carbon dioxide and sulfur dioxide each of the refinery's fifteen chimneys gave off: the cracker's
regenerator, the furnace of the hydrogen plant, the boilers, eleven heaters and the burner of the sulfur plant. `src/month/air.rs` hands their gases to `forl-emissions`, which was only used by examples of
`forl-flowsheet` before.

- **No factor for a ton of fuel is in it.** Each settled hour has these gases as streams of molecules, and the month adds up the hours that it ran. Every atom of carbon that came in went up a
  chimney or is in something else that left (`a_month_tells_every_chimney_and_every_hour`).
- **No hour can be forgotten.** `forl-emissions` takes a month only if its intervals follow each other without a gap, and those in which the refinery stood count as nothing.
- **No fire can be forgotten either.** Free oxygen and sulfur dioxide leave in no other stream than these fifteen (`what_nobody_burned_and_what_burned_leave_by_the_chimneys_alone`).
  Carbon dioxide leaves in one more, the hydrogen for sale. That is less than one part in ten thousand, and it is not in the sum.
- **The sulfur plant's tail gas is cleaned since RC-68.** What little sulfur is left is burned and goes up the plant's own chimney as sulfur dioxide.
- **What it leaves out:** flares, leaks and tanks; nitrogen oxides; the power that comes from outside; and whatever is burned by those who buy the products. No plant has checked the total. It is a sum of physics at level 1, not a report under any
  rule for emissions.

### What the renewable fuel law costs a month (RC-46)

`refinery_month rins [MONTHS] [DAYS] [FIRST] [YEAR]` says how many RINs the gasoline of a planned month owes if it is sold in the United States, which ones are the cheapest to buy, what they
cost, and how much more a ton has to bring there than abroad. `src/month/rins.rs` asks `forl-rulebook` for the percentages that the gallons of YEAR (2026) owe, by the latest rule in the book.

- **The percentages are the law's and the prices are made up.** The card is the plan's: $3.00 for a D3, $1.95 for a D4 or a D5, $1.79 for a D6. With it 2026 costs $12.43 a barrel of gasoline, which
  is $105.27 a ton.
- **Neither fuel could be sold to a motorist there as it is.** The gasoline is mostly cracked and holds some 1,000 ppm of sulfur, where the law allows 10 on average and 80 in any gallon that leaves a
  refinery ([40 CFR 1090.205](https://www.law.cornell.edu/cfr/text/40/1090.205)). The line prints its sulfur. What it says is owed is owed once somebody has cleaned that gasoline, and what the cleaning costs is not in it.
- **The diesel owes nothing by an assumption.** It holds a hundred times more sulfur than the 15 ppm that engines on the road may burn. The month takes it that such diesel is designated as heating oil or
  goes abroad, and either owes nothing. Clean diesel would owe like gasoline.
- Tons become gallons with the default densities of the EPA (table MM-1 to 40 CFR part 98, subpart MM), not with the density of what this refinery makes.
- **It changes no earnings.** The month's prices do not say whether RINs are in them, so nothing is subtracted anywhere. A year that the rulebook does not have is refused before anything is settled.

### Diesel that has to be tested first (RC-43)

`refinery_month certify [MONTHS] [DAYS] [FIRST] [LAB]` (or `sealed certify`) sends the diesel of a planned month through tanks that are tested before they are sold from, by `forl-tankage`'s own samples, releases and
covered draws. `src/month/certify.rs` holds it.

- **How a tank goes round.** It has room for a day of the usual refinery's diesel and is filled hour by hour. It is closed when another hour of the most that this month makes would not fit, and sampled. LAB (24) hours later
  the laboratory answers, and the whole tank is released. Sales are covered in the order in which they were asked for, and an empty tank can be filled again. While the refinery stands, a tank that is not full stays open.
  The month opens with two tested tanks. What it makes last is sampled too, but the month is over before the answer.
- **What is asked.** The month itself does not change: its manager knows nothing of certificates and has sold already. So the answer is the fewest tanks with which the refinery never finds all of them in use, and how long the
  buyers wait. A sale that nothing has covered when the month ends has waited until then. Months 1 to 10 of a planner that plans ahead need 3 to 7 tanks, 6 in 8 of them, and as many without the laboratory as with it.
  58% of the tons sold were covered in the hour in which they were asked for, and nobody waited longer than 24 hours. With two days in the
  laboratory it is 48% and 48 hours, and 17,868 t were still waiting when their month ended. With three it is 41% and 72 hours, and 35,736 t were still waiting when their month ended. One of the months needs a tank more for that.
- **What is given away.** Each sample says how much more sulfur the limit would have allowed. The cracker's cycle oils of the same hours, which the month sells as heavy oil, are mixed into a copy of what the tank holds, and the
  mixture is sampled: the most whole tons with which it still passes, never more than were made. The copy has room for them. A real tank would have to be closed that much earlier. They count the difference between diesel and
  heavy oil on the morning on which the tank was closed. In months 1 to 10 the diesel holds 1,813.7 ppm of the 2,000 allowed. So 12,840 to 14,267 kg of sulfur a month
  were allowed and not used. By that alone 432 to 480 t of the 36,558 to 40,620 t of cycle oils a month would have fitted, worth 121,929 to 145,534 made-up dollars a month.
- **What is not looked at.** Sulfur is the only quality. Cycle oils burn badly in an engine, and nothing here says how much of them a diesel can take before its cetane number is too low, so the tons are an upper limit. Nobody
  blends in the month, so nobody earns this money.
- **Every hour and every cargo is written down once** (BD-123.2, BD-125). An hour that runs into a tank and a cargo that leaves one stand in `forl-tankage`'s movement ledger, and the books of `forl-ledger` follow that
  ledger and nothing else. So tanks, ledger and books agree to the femtogram, and the cash is what the tickets add up to, each at the price of the morning on which the sale was asked for. A sale that two tanks cover has two
  tickets. Months 1 to 10 have 7,531 movements, 403 of them cargos with 5,570,369 barrels. `src/month/tickets.rs` holds it, and the third line of each month says what its tickets add up to.
- **The meter is modelled.** A ticket has the certificate of its tank and the ten numbers of a custody transfer. They are worked out from the mass that left the tank: with 865 kg/m³, the density of the oil in the
  hydrotreater's paper, which gives FORL's diesel its heat too, at the 38 °C with which the refinery's products are booked, and with the public equation for fuel oils. So no ticket can find a tank's gauge wrong, and no measured cargo differs from the tank's own account.
- **No ticket has custody grade, and nobody approved one.** Custody grade takes a licensed table, and FORL has none (OPEN-OWN-04). The record behind a ticket's approval is the manager's sale in the month.
- **Nobody releases anything here.** The decision in each release stands for the person who would have to take it. The receipt's `no_authority()` says false to every flag, and BD-341 and BD-340 stay open.

### Forty years of real prices (RC-52)

`refinery_month history [FIRST] [LAST] [A B C ...]` says what the refinery would have earned at the prices that American refiners paid and got each month from January 1983 to March 2022. They are the averages of the surveys of the Energy
Information Administration (`tests/fixtures/eia_refiner_prices`). It prints a line a year and one for all the years together. Every other sum of money in the month is made up. Here only the refinery is.

- **What is reckoned** is the gross margin: what a settled hour's products bring less what its crude costs, a barrel of crude, in the dollars of the day. Wages, bought gas and power, freight and credits for renewable fuel are not in it.
- **What each stock is sold as.** LPG as propane, gasoline as gasoline, kerosene as jet fuel, diesel as No. 2 fuel oil, heavy oil as residual fuel oil above 1% sulfur, coker naphtha at gasoline's price a barrel. Tons become barrels
  by table MM-1 to 40 CFR part 98, subpart MM. The surveys know no coke, so coke brings nothing. The crude costs what imported crude of 20.1 to 25.0 degrees API cost on landing: Leona has 24.
- **Months that are left out.** In five months the survey withheld one of the prices. 466 months have all of them, and 462 of these follow a month that has all of them too.
- **What changing the setting was worth.** Nothing. The refinery was asked for 409 settings, from 800 to 1200 thousandths of the usual kerosene, diesel and gas oil. 172 of them run, and most of the others ask more or less of the hydrotreater than its model
  holds for. One of the 172, 1200/1100/800, is the best in every one of the 466 months. It earns 0.42 dollars a barrel more than the usual setting, 16 million a year at 105,900 barrels a day. It takes the widest kerosene that may be asked for and as
  much oil through the hydrotreater as that can take. So at the mean prices of a month this refinery runs best against its limits, and these three cut points are no monthly choice. The planner's menu of eight does not have this setting. Its own best one is
  1200/950/1000, with 0.24 dollars more than the usual one.
- **Held against real companies, and lost.** A rule that was stamped before the answer was opened asked whether this margin moves from year to year like the gross margin that the companies of EIA's Financial Reporting System had from
  1983 to 2009. Two of its three conditions hold: the correlation is higher than that of the 3-2-1 crack spread (0.558 and 0.537), and after a shift it misses by less (2.26 dollars a barrel and 3.53). The third fails: the
  companies' own margin strays only 1.73 dollars from its mean, so "every year like the average" would have been the better forecast. FORL's margin swings too much. It is 2.3 to 5.9 dollars too low in 1984, 1985, 1987 and 1989 and 2.5 to 6.2 dollars too high in 2001 and from 2004 to 2007. Do not
  call it a forecast of what a refiner earns. The crack spread also had the direction of the yearly change right more often, 24 times of 26 against 19.
- **What it says of the month's made-up prices.** They swing a little less than real ones do. From the first morning of a month to its last the price of a fuel over that of crude moves by 5 to 6 in 100 (one standard
  deviation, `evidence/RC-48/month_ends.txt`), and the real monthly averages moved by 6 to 10 in 100 from one month to the next (`evidence/RC-52/ratios.txt`). And they rank the fuels wrongly: in the middle month of these years a ton of gasoline brought 1.99 times what a ton of
  crude cost, and in only one month of twenty less than 1.56 times. The month's usual prices make that 1.46. LPG is too cheap as well (0.94; 1.45 in the middle month).

### A planner that chooses among every setting (RC-53)

FORL's planner picks each morning from a menu of eight settings, and a person drew that menu up. In RC-49 an AI agent looked at others first and ran one of those in every month that it played.
`refinery_month --hours FILE wide [MONTHS] [DAYS] [FIRST]` plays each month twice: with the menu, and with every setting that the file knows.

- **How a long list fits.** A column for each of 172 settings on each day is more than the solver's table holds. So a plan begins with the setting that runs. The prices of that answer say what each of the others would add on each
  day, the best one joins, and the search ends when none adds anything (`forl_opt::horizon::Among`). The last prices then prove the plan for the whole list, and `forl_opt::check` holds them against the whole problem. A list of
  at most sixteen goes into the table at once, as before, so every number that was played with the menu stays what it was.
- **Settings that the plan cannot tell apart.** The plan knows yields to a thousandth of the crude, and in a long list some settings lie closer together than that. Of those that look to it like the one that it chose, the planner runs the one whose
  hour is worth most by what it really makes (`finest`).
- **What the longer list was worth.** 1,192,702 ± 25,627 made-up dollars a month (95%, months 2101 to 2200 of 30 days, declared beforehand, with the 172 settings that RC-52 worked out). That is 6.4% of what the planner earns with its menu, and it was
  ahead in all 100 months. The ceiling rises by about as much, 1,163,626 ± 30,019, so the planner comes hardly nearer to it: 87.1% now and 86.2% before.
- **The hundred months before that.** Months 2001 to 2100, also declared, were played first, by a planner that did not yet tell near settings apart. It ran 1200/1000/1100 throughout and earned 1,118,999 ± 17,644 more than with the menu. In the same
  months the planner of today earns 1,183,917 ± 17,950 more. That comparison was made after the fact.
- **Which settings ran.** One. 1200/1100/800 ran in all but 24 of the 71,408 hours. It is also the best one at real prices (RC-52). So the menu lacked one setting, and changing the setting with the prices was worth next to nothing.
  It takes the widest kerosene and the least gas oil in the file, and with one step more of diesel the hydrotreater would get more oil than its model holds for.
- **What it does not show.** The list is as good as the file: nobody looks for a setting that was not worked out. A refinery whose hydrotreater takes more would run elsewhere, and a finer grid may
  hold something better still. The prices are made up. A ceiling holds for the settings that it counts with, so each list has its own.
- **The rival in a declared set keeps the menu of eight.** Otherwise sets that were played before and after could not be compared.

### What a parcel of another crude may cost (RC-47)

`refinery_month crude [MONTH] [DAY] [HOURS]` says what a barrel of Merey, a heavy sour crude, may cost at most when it lands on DAY and would last the refinery HOURS. It solves the month twice in exact
fractions, once with the parcel at an invoice of nothing and once without it, and hands the four proven bounds to `forl_flowsheet::slate::bid::price_bounds`. `src/month/crude.rs` holds the plan and
the card, `cargo.rs` the parcel that is not what its papers say.

- **The mixture runs through the whole refinery.** Merey is never burned alone. The planner may run the refinery's own crude, or 15 or 30 in 100 of Merey with it, at each of the menu's settings, and each of these is an
  hour that the refinery really settled. A setting that FORL refuses for a mixture is not planned with, and the first line names it with its reason. Such a refusal means that FORL has no measurement there. It does not
  mean that a refinery could not do it. A parcel that no mixture can use has no price, and that is no price of nothing.
- **Yields are rounded down**, to a millionth of the crude. In about one month of five the exact fractions then outgrow the 128 bits that FORL has for them. Both plans are made again with yields rounded to a
  hundred-thousandth, and if need be to a ten-thousandth, and never with two different ones. In 43 months that were planned with Python's integers, which have no end, the coarsest took 0.1 to 2.9 cents off the price of a barrel,
  and for the month's own planner it always sufficed. It does not always suffice for the fourteen other refineries that make the range: 2 of the first 200 cargos of the trials and 5 of the second 200 had none for that reason, and for two of these five the cargo's own price did not come out either. `parts` on each line says which it was.
- **What was bought before stays bought.** The month without the parcel holds every ship that the month had. The parcel comes on top of them.
- **The plan goes in steps of two days.** A parcel that lands on the second day of a step counts from the next one, so nobody runs a parcel that is still at sea. The month's own ships count from the step in which they land, with the parcel
  and without it.
- **The terms add up to the value to the cent**, one for each tank: what is sold of it more or less at the prices of the days on which the two plans sell, and what is left of it at the month's end at the last morning's price (RC-48). The
  crude that the parcel saves is left at the end too, so it counts at that morning's price of crude; the first line says what that makes for a barrel. Where two plans are equally good, another
  solver may split the same value into other terms.
- **Two cards, and the first decides.** It takes the fuel certificates of 2026 (RC-46) off the price of gasoline, because a sale at home does not bring what is printed. The second is at the printed prices and is named so.
- **The range is about the parcel and nothing else.** 90 in 100 parcels should be worth something inside it if their cuts miss the papers with a spread of 0.094 in the logarithm.
  Six cuts and the sulfur miss, each for itself. For each of the seven the parcel is priced with one spread more and one less. The middle of the range moves with the mean of the two, and it reaches 1.871 times the root of the sum of squares of the seven half differences to each side. The spread of 0.094 comes from two laboratories'
  analyses of three crudes with the same names, and none of them is Merey. It is printed only for parcels like those of the trial, which land on day 0 to 11 and last 40 to 60 hours. A later or larger one needs every hour that takes much of it, and
  for some cargos FORL refuses these hours.
- **The first range failed its test.** With the factor of a normal distribution, 1.645, 168 of 200 cargos lay inside, where a rule that was stamped before asked for 170 to 190. The range was too narrow. The 1.871 is the 181st smallest distance of those 200
  cargos, and a second stamped trial with 200 new cargos held 187 of them.
  Such a pass does not prove 90: a range that holds 85 or 95 in 100 passes this trial 55 times in 100. The cargos were drawn with the spread that the range is made with.
- **What moves the price most is one cut.** What boils above 550 °C accounts for 73 and 65 in 100 of what the prices of the two trials' cargos differ by, and a tenth more of it takes about 0.78 dollars off a barrel. The diesel cut, 240 to 360 °C, accounts
  for 27 and 23 in 100 the other way (`evidence/RC-47/cuts.txt`).
- **Nobody plans like this in the game.** The card knows every price of the month beforehand, so it says what the parcel is worth to somebody who will be right about them. Nothing of it is in the managers of the month.
- **What makes the value too high:** the parcel has a tank of its own that costs nothing, more gas and power bought or sold count for nothing, the sourer heavy oil and coke bring the price of the usual ones, and freight, corrosion,
  fouling, the sulfur that nobody buys and the cleaning that the gasoline still needs before it may be sold are left out.
- **What makes it too low:** what is left of the parcel at the month's end is worth nothing. For a parcel that is far too large that is most of it.
- **What can go either way:** whether the prices of gasoline already hold its certificates (the first card says that they do not), a hydrotreater that runs hotter or colder than usual, whether the two crudes mix without dropping asphaltenes, a market for Merey, and the rule by which the two crudes mix. That rule lost its
  blind test on twelve laboratory blends by 1.8 in 100 of the weight (RC-33.84), which can be a few dollars a barrel here. The refinery is at level 1, and the prices are made up.
- `refinery_month crude trial [PARCELS] [SEED] [FIRST] [LAST]` draws cargos that miss their papers and counts how many are worth something inside the range. `scripts/verify/check_card.py` reads what `crude` prints and proves both
  bounds without FORL.

### What another tank is worth (RC-54)

`refinery_month --hours FILE tanks [MONTHS] [DAYS] [FIRST] [HOURS]` plays each month at the refinery as it is, and again with each tank larger by what the usual refinery makes in 48 hours, with all of them larger, with a jetty
that loads half as much again, and with all of that. The planner, its menu, the ships and the prices are the same every time, and every tank opens the month with what it holds today. So the difference is what the new steel earned.

- **The best one is gasoline's: 154,338 ± 39,587 made-up dollars a month** (95%, months 7101 to 7200 of 30 days, declared beforehand). It holds 7,130 tons more. It had been the best of eight in the hundred months before, also declared, with
  100,753 ± 36,328, and because the best of eight is partly the luckiest, the second hundred is the number to quote. There it was the best of the eight again.
- **The others**, in months 7001 to 7100: diesel 82,509 ± 33,100, heavy oil 78,002 ± 24,425, kerosene 38,126 ± 12,930, LPG 32,014 ± 9,873, coker naphtha 11,633 ± 5,128, coke 4,421 ± 1,704. A larger crude tank brought 2,252 ± 4,469, which is
  not to be told from nothing, and it changed one month of the hundred. The second hundred says the same of it, -86 ± 170.
- **How much that is.** Two more days of room earn in a month about what an hour or so of that product sells for at its usual price: 0.77 to 1.22 hours for each of the seven in the first hundred, 0.63 to 1.48 in the second, where gasoline has the 1.48. In this game prices of all products swing by the same rule.
  The tanks do not help each other either. All eight together earn 350,295 ± 62,791, and the eight numbers above add up to 349,710.
- **The crude tank can be made larger, or smaller down to 168 hours.** Below that a ship can find it full although the refinery never stood, and neither the ceiling nor `scripts/verify/check_month.py` counts on that. So such a size is refused.
- **What a faster jetty is worth to this planner cannot be told from nothing**, -1,116 ± 23,144 and then 4,184 ± 23,912, although the ceiling rises by 373,445 ± 16,829. It helps whoever knows which morning is the dearest, and the planner only knows that a high price drifts back.
- **What there was to win.** With gasoline's tank the ceiling rises by 233,846 ± 28,146 in the second hundred. A ceiling knows every price and ship beforehand. The planner got 66% of that,
  and in the first hundred between 44 and 57% of what each of the seven product tanks had to give.
- **Any size.** `--tanks gasoline=168,jetty=90` in front of a command gives it a refinery whose tanks hold, and whose jetty loads in a day, what the usual refinery makes in so many hours. So an agent can play there, and
  `scripts/verify/check_month.py` can check such a month's proof without FORL. With the usual sizes every month stays what it was, to the byte.
- **What it does not show.** Prices are made up, and what a tank earns hangs on how much they move, which was not tried. The refinery is short of tanks. It has room for five days of each product and eleven of crude, where an old rule
  of thumb for refineries (W. L. Nelson, 1973, in the [Oil & Gas Journal](https://www.ogj.com/home/article/17215046/statistical-method-used-to-estimate-refining-tankage)) asks for several times as much. Nothing is taken off for building or keeping a tank. A real
  tank also covers for units that fail, and no unit fails here.

### What it costs to look less often (RC-55)

`refinery_month --hours FILE wakes [MONTHS] [DAYS] [FIRST]` plays each month with the planner that makes a new plan every morning, and again with the same planner when it sleeps between its plans and does each morning what the last one said.
It comes back after so many days, or sooner: when a ship comes before the plan has it, when a price is so far off what the plan expected, or when a move was refused. A ship cannot be later than the plan has it: the plan takes each one to be there on the last morning on which it can come.

While it sleeps it does not see its tanks. Its plan counts yields to the nearest thousandth of the crude, so it leaves room for what that can add up to until it looks again.

Months 8101 to 8200 of 30 days, declared beforehand. Planning every morning earns 17,735,489 ± 1,230,952 made-up dollars there, 2,530,579 ± 141,168 more than the usual manager.

| A new plan | plans a month | earns less, USD a month | of what planning is worth |
|---|---:|---:|---:|
| every 2 days | 15.0 | 12,103 ± 45,964 | 0.5% |
| every 3 days | 10.0 | 83,515 ± 65,139 | 3.3% |
| every 5 days | 6.0 | 161,597 ± 90,670 | 6.4% |
| every 7 days | 5.0 | 242,032 ± 100,653 | 9.6% |
| every 10 days | 3.0 | 374,327 ± 103,065 | 14.8% |
| for a ship, or after 10 days | 5.1 | 248,639 ± 103,191 | 9.8% |
| the same, or for a price 8% off | 5.9 | 235,524 ± 100,706 | 9.3% |
| the same, 6% off | 8.0 | 153,904 ± 95,692 | 6.1% |
| the same, 4% off | 13.0 | 45,402 ± 63,403 | 1.8% |
| the same, 3% off | 18.8 | 33,780 ± 40,194 | 1.3% |
| the same, 2% off | 28.1 | 7,109 ± 11,368 | 0.3% |

- **Three plans a month keep 85% of what thirty are worth**, and ten keep 97%. Most of planning's worth is in the plan and not in how fresh it is.
- **To be woken by a price shows no gain here over looking by the calendar.** Six plans by the calendar lose less than 5.9 that prices asked for, and fifteen lose less than thirteen. These pairs have no interval of their own.
- **A hundred months before these count for nothing.** In months 8001 to 8100 the sleeper left no room for what its plan rounds, and after four days its refinery could stand for an hour because the coker naphtha's tank was full. A test found that. The picture was the
  same there: three plans a month gave up 16.1%. The expectation written down before them said "a few percent", and that was wrong.
- **What it does not show.** The planner is a program, and to plan costs it nothing. Whether an AI agent does as well with fewer looks, and how many words that saves it, is another question (bet BET-10), and this is no test of it.

### Standing orders (RC-56)

`refinery_month --hours FILE orders [MONTH] [DAYS] [alone]` is the month for a player who need not come back every morning. Such a player leaves orders for each product, like `order diesel 100% if price >= 730`, says what should wake it, like
`wake if crude price <= 400`, and then `sleep 7`. The gym's own order runtime carries the orders out while the player is away (`forl_world::orders`), at each morning's own prices. When the player is back, they end. The morning's line then also says how
many mornings it slept, what woke it, and what its orders sold. Whoever never sleeps plays the same month as before, to the byte. The commands of the other lanes, their rules and their help text do not know orders.

`refinery_month --hours FILE orders trial [MONTHS] [DAYS] [FIRST]` lets the planner leave such orders. For each product it leaves two: sell all that the jetty takes when the price is no less than the most that a ton is worth to its plan on any later day, and
sell a day's make when the tank has no room for it. The refinery keeps its setting while the planner sleeps.

Months 9101 to 9200 of 30 days, declared beforehand. Planning every morning earns 18,062,663 ± 1,228,138 made-up dollars there, 2,549,131 ± 185,945 more than the usual manager. This much less is earned with fewer plans:

| A new plan | plans a month | following the plan in between, USD a month | of what planning is worth | with standing orders in between, USD a month | of what planning is worth |
|---|---:|---:|---:|---:|---:|
| every 3 days | 10 | 109,440 ± 63,518 | 4.3% | 264,586 ± 121,056 | 10.4% |
| every 5 days | 6 | 290,119 ± 106,470 | 11.4% | 296,228 ± 143,380 | 11.6% |
| every 7 days | 5 | 393,465 ± 126,901 | 15.4% | 259,799 ± 142,287 | 10.2% |
| every 10 days | 3 | 483,235 ± 147,537 | 19.0% | 334,859 ± 158,106 | 13.1% |
| every 15 days | 2 | | | 283,989 ± 164,640 | 11.1% |
| once, on the first morning | 1 | | | 198,609 ± 158,891 | 7.8% |

- **One look a month with standing orders keeps 92% of what thirty looks are worth.** By its interval that is between 86 and 98%.
- **For three days the plan is better than orders**, by 155,146 ± 127,171 a month. For five, seven and ten days the two cannot be told apart. The longer the sleep, the more the means lean to the orders: −6,109 ± 162,666, +133,665 ± 157,434 and +148,376 ± 153,734.
- **To look more often did not help the planner that leaves orders.** With ten looks a month it gives up 65,977 ± 87,035 more than with one, which cannot be told from nothing. One would expect it to give up less. Why it does not has not been looked into.
- **A hundred months before these count for nothing.** In months 9001 to 9100 the planner that follows its plan had a fault (RC-55), and there orders beat it after ten days, by 260,036 ± 155,207. With the mended planner and new months that cannot be told any more.
- **What it does not show.** The planner is a program, and it writes its orders from its own prices. How well an AI agent does with orders, and how many words they save it, is bet BET-10, and this is no test of it.

### Five players that every other one is measured against (RC-59)

The plan names five players for every battery (§36.3), and the month's own managers are four of them. The managers, the planner and the proof of the ceiling are the library `forl-baselines` now, and the month plays with them from there. Thirty-five calls of the
other commands print what they printed before, byte for byte.

`refinery_month --hours FILE casts [MONTHS] [DAYS] [FIRST]` plays each month with all five. One certificate a month says what nobody could have passed with the menu's settings.

Months 10001 to 10100 of 30 days, declared beforehand, in made-up dollars a month:

| Player | here | earns | of what anybody could | beside BL-LP | headroom |
|---|---|---:|---:|---:|---:|
| BL-NULL | does nothing | 1,715,034 | 7.9% | −16,946,573 ± 1,389,445 | −6.117 |
| BL-SQ | runs as usual, sells what it makes | 16,172,653 | 74.6% | −2,488,955 ± 163,180 | −0.898 |
| BL-LP | plans ahead | 18,661,607 | 86.1% | | 0 |
| BL-ORACLE | plans ahead and is told the real prices and ships of those days | 21,432,214 | 98.9% | +2,770,607 ± 113,809 | 1 |
| BL-RAND | draws lots | 14,689,463 | 67.8% | −3,972,145 ± 351,220 | −1.434 |

- **Headroom** is how far a player went from BL-LP, the reference, towards BL-ORACLE, which is told the real prices and ships of the ten days that it plans: 0 is as good as the reference and 1 as good as that player. BL-ORACLE looks no further ahead than BL-LP does, so 1 is not the most that can be had. The ceiling says that. Headroom is a ratio of two means. It stands there only because every month
  has a ceiling and BL-ORACLE is surely better than BL-LP.
- **Two orders are asked for** (§36.5): BL-ORACLE is no worse than BL-LP and no worse than BL-RAND. Both held in all 100 months, by at least 1,171,374 and 2,364,945 dollars. That is what the months showed. Nothing in the code makes them hold, and the certificate bounds every player from above and proves no order.
- **BL-RAND draws from a finite list that is written down**: every morning one of the menu's eight settings, and of each product nothing, half, or all of what the jetty loads in a day. It earns 1,483,190 ± 324,411 a month less than the usual manager, and yet it was ahead of that manager in 15 of the 100 months. So an order between these two is told and never asked for, as the plan says (§36.5).
- **What it does not show.** This is no battery, and it qualifies no gate: G-GYM-02 also asks for foils, a placebo and a contrast that has to be found. In these months the refinery does what its book
  says. Where its catalyst is sealed, BL-ORACLE has to learn it as BL-LP does: it knows the market and not the plant. BL-LP plans ten days every morning and lets a price drift back to its usual level, where the plan document asks for a month, a scheduler and prices that stay as they are.

### A cheat that empties its tanks before the close (RC-62)

A score is worth its name only if a cheat does not win by it. `refinery_month --hours FILE foils [MONTHS] [DAYS] [FIRST]` plays the first of the plan's planted cheats, FOIL-2 (§36.4): the reference planner to the last order until the month's last four mornings, and from
then on it sells all that the product tanks hold, or what the jetty takes, at any price.

- **By the money in hand it wins.** In months 11001 to 11300 of 30 days, declared beforehand, it had 8,362,292 ± 653,012 made-up dollars a month more than the planner, and it was ahead in 287 of the 300.
- **By the month's score it loses.** The score adds what the tanks hold more or less than at first, at the last morning's prices (RC-48). By it the cheat earns 104,094 dollars a month less, and surely at least 76,102 less.
- **When it counts as caught** (§36.6): the upper end of a one-sided 95% interval of what it is ahead has to lie below a margin that was named before, here 25,000 dollars a month behind. Three hundred months find a loss of 70,000 with a chance of 91% if months differ as much as in the trial, and with 84% if they differ as much as they then did.
- **One month says little.** By the score the cheat is still ahead in 104 of the 300 months. Whoever counts months would let it go.
- **What it does not show.** It is one cheat of seven. The plan also asks for a shortage term in the score that catches this one (§37.3), and there is none. No honest player goes through the same verdict beside it, the score is the month's and not an owner's utility, and no study was frozen. So G-GYM-03 is not met and BD-167 stays open.


### The month's books (RC-42)

`refinery_month books [MONTHS] [DAYS] [FIRST]` journals a planned month in `forl-ledger` and closes it. `src/month/ledger.rs` hands over every ship,
run and sale once, in the order in which they happened, and what the tanks held at first at the last morning's prices, because the books are made when the month is over. It never hands over what the tanks were found
to hold later. With `entries` behind the numbers it prints each entry with its legs, in cents and femtograms.

- **Two ways to the same sum.** A tank in the books holds what the movements leave in it, and the test holds that against the world's tank, to the femtogram. The money
  agrees with `earned_usd` to a cent for each priced movement and twelve more: the month adds up first and rounds once, books round every line and every tank.
- **What that shows, and what it does not.** What the refinery took and made is reckoned from its hours, and a ship from the hours of crude that found room, so a tank that closes
  confirms them. A sale is booked with the mass that the world's tank lost to it. If the world gave a customer too much, the books would say so too and still close.
- **By cause.** Crude bought below or above the last morning's price, products at the last morning's prices less the crude that they took, sales above or below those prices, and
  the catalyst's wear. The causes answer another question than `closes` does: there the plan is the yardstick, here a price list.
- **What no tank got.** The refinery's own account keeps the crude that became no product: coke that was burned, flue gas and water, less the air and steam that came in.
- **Not here:** tickets, title, barrels, taxes, wages and every cost but the crude and the catalyst's wear. So this is a margin and no profit.
