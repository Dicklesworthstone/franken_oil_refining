# The standing rounds: one a week, and one a month

Every Wednesday the U.S. Energy Information Administration publishes last week's refinery runs and stocks. FORL answers
eleven of those numbers two weeks ahead, has two independent authorities stamp each answer before the week begins, and
scores it when EIA has spoken. `scripts/forecast/standing_round.py` does it (RC-07). Once a month it also asks how many renewable
fuel credits (RINs) EPA will count: see [below](#the-monthly-round).

## One round

A round needs an interpreter with `xlrd` (EIA's history is an old Excel workbook) and the OpenSSL build that the ledger
pins. `uv` brings the first without installing anything; `FORL_OPENSSL` names the second when another one is on the path.

```sh
export FORL_FORECAST_INPUTS=...                     # the operator's archive, outside git
export FORL_OPENSSL=...                             # only if `openssl version` is not the pinned one
RUN="uv run --no-project --with xlrd python"
WHERE="--ledger forecasts/wk0 --store $FORL_FORECAST_INPUTS --cores 1 --mem-gb 1 --wall-min 60"

$RUN scripts/forecast/wpsr_release_host.py fetch $WHERE          # Wednesday after 10:30 a.m. Eastern
$RUN scripts/forecast/wk0_registrations.py terms $WHERE          # the source's terms, before every round
$RUN scripts/forecast/standing_round.py open $WHERE              # before Friday, 11 p.m. Eastern
# commit forecasts/wk0, ask the push gate, push
$RUN scripts/forecast/standing_round.py admit --commit SHA $WHERE
$RUN scripts/forecast/standing_round.py status $WHERE
```

| Command | What it does | When it refuses |
|---|---|---|
| `rule --first-week FRIDAY` | writes the rule below into `standing/rule.json` and has both authorities stamp it. Once, before the first round that counts | 902 if a rule is stamped already, 510 if a weekly round exists |
| `open` | takes the newest edition in the archive, asks for the week two weeks later, computes the answers and registers each with both stamps: one of FORL's and two of the baselines for every question | 510 in the last hour before the week begins and after it, 506 if the terms were not read in the last seven days, 902 if the edition is older than the first round needs, 213 without a stamped rule, 505 if the ledger holds a file that is not in its chain, or a round or a schedule for this week that `open` did not make |
| `open-month` | registers the monthly round | 510 in the last hour of the month before, or if no edition is recorded; 506 if EPA's terms were not read in the last seven days or never classified, or if the newest edition recorded is not the one of two months before |
| `admit --commit SHA` | ties the registrations of all rounds to the public commit that holds them | 506 while a round still lacks answers or stamps and can be finished; what `forl_forecast.py admit` refuses |
| `status` | every week since the first: resolved, pending or missed, the wealth of each account, and whether a claim stands. With `--replay`, and always before a claim, it first computes every forecast and baseline that counts again from the archive | 213 without a stamped rule; 505 if a round is older than the rule, or a number is not what the archive gives |

A round that comes too late is not registered afterwards. It stays on the list as missed. A run that stops half way goes on
where it stopped when `open` is called again, also if an authority gave no answer. Admission seals each registration with the
stamps that it has, so `admit` waits until the round is whole or its week has begun, and an admitted one takes no more stamps.

`forecasts/wk0/standing/` holds EIA's release calendar as it was archived, the template of the eleven questions, the power
table, and from the first round on the rule with its stamps and one schedule a week.

## The forecast

`scripts/forecast/weekly_change.py` fits a line on the last ten years: the change over two weeks from the usual change of the
season, from the distance to the season's and to the last half year's level, and from the last two weekly changes. Its errors
of those ten years are the distribution, those of the same season counted three times. All of it is exact arithmetic, so the
archive gives the same digits on every machine.

Round 1 used another model, the last value plus last year's change. In the round itself it lost to persistence on nine of eleven
questions. On EIA's history since 2020 it is worse than persistence on ten of the eleven, and would have earned no claim
against it. The form of the new one was chosen on target weeks up to 2019 and then judged once on those from January 2020 to 18 December 2026:

| Loss (CRPS) relative to persistence, mean of the eleven questions | 2020 to 2026 |
|---|---:|
| the new model | 0.912 |
| persistence: next week is like this one | 1.000 |
| round 1's model | 1.319 |
| seasonal naive: like the same week last year | 2.673 |

It is below 1 on each of the eleven, from 0.729 (Midwest gasoline) to 0.990 (Gulf Coast distillate). Its range from 5% to
95% held 84% to 91% of the outcomes, so it is a little too sure of itself. EIA's history holds revised numbers, not first
releases, and the real rounds are scored on first releases.

```sh
uv run --no-project --with xlrd python scripts/forecast/weekly_change.py backtest WPSR_LEGACY.zip \
  --week 2026-12-18 --first 2020-01-01 --until 2026-12-31
```

## When FORL may say that it is better

Looking every week and stopping at a lucky moment proves nothing. The rule is therefore fixed and stamped before the first
round that counts, and holds however often anyone looks. `scripts/forecast/standing_claim.py` states and computes it:

- A question scores the baseline's loss minus the forecast's, divided by the most that the forecast could have lost to it.
- A round is the mean over all eleven. A question that was not registered, or whose outcome was not recorded within 21 days after
  the end of its week, counts −1, the worst there is.
- A round is what `open` makes for that week from the stamped questions, with an input that ends two weeks earlier. Whatever else is
  registered under the week's name is none.
- A week without a round counts −1 as well, from its first hour on. Whoever could leave out a round for nothing would leave out the bad ones: a round
  looks two weeks ahead, and the first of them is published before its own numbers are.
- The ledger's first rule is its only one. Whoever could stamp a new one after losing would start again at 1.
- Two rounds are always open at once, so two accounts take turns. Each starts at 1 and bets on every round of its own.
- FORL claims only when an account reaches 40. If it is never expected to beat the baseline, that happens to either of the two
  with a probability of at most 5%.

One thing the rule cannot see: whether somebody keeps a second ledger in private and publishes the better one. Against that speak
only the public commits, made before the numbers are out.

A claim would say that FORL was expected to beat the baseline in at least one round. It says neither by how much nor that it
does so on average. There is one for persistence and one for the seasonal naive.

How long it takes is a matter of luck and skill. In 10,000 simulated runs each (`standing/power.json`), half of them had their
claim after 168 weeks if the loss was 5% lower than the baseline's, after 117 weeks at 10% and after 83 weeks at 20%. Without
any skill 1.05% claimed within 104 weeks. No simulated week was missed. On EIA's history, with a round every week since January 2020, the rule would have
spoken after 35 weeks against the seasonal naive and after 230 against persistence.

## The monthly round

EPA counts the credits of each month by class. It publishes the first count in the month after and names no
dates. The round asks for the first count of the next month that has not begun, for biomass-based diesel (D4), advanced (D5)
and conventional (D6) credits.

```sh
$RUN scripts/forecast/epa_rins.py fetch $WHERE                   # EPA's newest edition; no key needed
$RUN scripts/forecast/wk0_registrations.py terms $WHERE
$RUN scripts/forecast/standing_round.py open-month $WHERE        # an hour before the month begins, UTC, at the latest
```

`terms` reads every source's page. One that refuses is named and keeps the others from nothing. A check compares the page with the
snapshot from the day when somebody read and classified it. `terms --classify --source SRC:EPA-23` records that snapshot for one
source; `never_classified` in the answer names the sources without one.

EIA's site answered this program with 403 on 22 and 28 December 2026. A person can open
<https://www.eia.gov/about/copyrights_reuse.php>, save the page as HTML only (in Safari: Page Source) and hand it in:

```sh
$RUN scripts/forecast/wk0_registrations.py terms --source SRC:EIA-03 --page FILE $WHERE
```

The page counts from the time of the file, and the ledger says that a person's browser read it.

The model is `scripts/forecast/monthly_change.py`: the weekly one's idea with two years of season and ten years of months. The
ledger's first monthly model lost 30% more than the seasonal naive on target months up to 2021. The new one was chosen on those
months, frozen, and then judged on the 59 months from January 2022 to November 2026, two months ahead. Each forecast saw only the
edition of its time and was scored on EPA's first count (the edition that is named after the month; a later one, fetched first, does not count):

| Loss (CRPS) relative to the seasonal naive | D3 | D4 | D5 | D6 | mean |
|---|---:|---:|---:|---:|---:|
| the new model | 0.634 | 0.582 | 0.746 | 0.843 | 0.701 |
| the first model | 0.288 | 0.646 | 1.276 | 1.232 | 0.860 |
| outcomes between the new model's 5% and 95% | 39% | 66% | 100% | 97% | |

```sh
python3 scripts/forecast/monthly_change.py backtest FOLDER --first 2022-01 --until 2026-11   # EPA's editions as YYYY-MM.csv
```

- **Cellulosic credits (D3) are not asked.** Of the last twelve first counts up to October 2026 the median was 9% of the count one month
  later. The model takes the newest count for a whole month, so its answer would mean nothing. The rule for this was written before
  the judgment: a class is asked only if the median of its last twelve first counts is at least 90% of the second.
- **The ranges are too narrow for D4 and too wide for D5.** They stay as they are, since a second choice on the same months would
  prove nothing.

No claim rule covers this round: at one round a month it would take many years to speak. Each question is scored by itself with
`wk0_registrations.py score-observed`.

## Checks

```sh
bash scripts/e2e/rc_07_standing_round.sh --verify-only
```

It verifies the ledger from its bytes, the rule and its stamps, computes every registered forecast again from the archive, and
runs the suites. It asks nobody anything.
