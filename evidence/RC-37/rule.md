# Is a hidden catalyst worth building? Rule written before the numbers (26 December 2026, 00:21 EST)

**Idea.** Diesel leaves the jetty only with at most 2,000 ppm of sulfur, the limit that Directive 93/12/EEC set for gas oils from 1 October 1994. The month
hides how active the hydrotreater's catalyst is. The manager reads the diesel tank's sulfur and can run the hydrotreater's inlet colder or hotter.

**Where the range comes from.** Bandar Abbas's own runs, each worked out with FORL's law (`bandar.py`): 0.75 to 1.46 of the activity that FORL uses.
Where the catalyst is known, nothing here is new. That one plant's runs differ so much is the reason to hide it.

**What is measured.** `active`: the 8 settings of the menu under 8 activities. `heat`: 3 settings, 3 activities and 8 inlet temperatures from 10 K colder to
12 K hotter. Sulfur of the diesel, its tons, or a refusal.

**It is built only if all three hold.**

1. **The limit bites.** At the usual setting and temperature some activity between 0.75 and 1.46 breaks 2,000 ppm, and some keeps it.
2. **There is a way out.** At activity 0.75 some temperature or setting that FORL's model covers keeps the limit. If none does, the range of what is hidden
   starts at the least activity with a way out, and it must still reach at least 0.15 below the usual activity.
3. **Knowing pays.** A manager that believes in the usual activity and picks the setting and temperature that are best for it loses at least 280 USD an
   hour against one that knows, on average over the activities 0.75, 1.00 and 1.35. Diesel above the limit counts at the price of heavy oil (430 USD a ton
   instead of 710). An hour that is hotter than needed costs what rule 4 finds.

**4. What stops everybody from always running as hot as possible.** FORL has two real numbers: a diesel unit aged by 1.1 °F a month, and by 5.6 °F a month
after it began to make much cleaner diesel. If no cost of heat can be taken from a source, running hot is free, the best play is always the hottest
inlet, and knowing the catalyst is worth nothing. Then the idea is dropped, and the limit alone may still be worth adding to the month.

**What it would not say.** The limit is real, the price of diesel that breaks it is invented, and so is every sum of money.
