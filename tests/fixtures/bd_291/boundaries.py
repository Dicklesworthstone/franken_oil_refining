"""boundaries.py OUT: where the civil periods of M0 begin and end, worked out without FORL (BD-291).

The days come from Python's `datetime` and the instants of summer time from the system's tz database, so an error that FORL's calendars make both on the way
there and on the way back shows here. Writes OUT/expected.txt, which stands beside this file, and OUT/CALENDAR.txt, the whole table of each calendar, whose
BLAKE3 (`b3sum`) goes into expected.txt. An instant is in nanoseconds since the world's epoch."""
import datetime as dt
import pathlib
import subprocess
import sys
import zoneinfo

UTC = dt.timezone.utc
EPOCH = dt.datetime(2027, 1, 1, 6, tzinfo=UTC)
SPAN = (1877, 2177)
# Every calendar of M0: its offset from UTC in hours, the whole year round, and its divisions.
CALENDARS = {"utc": (0, ["M", "Q"]), "site-local:refinery-month": (-6, ["M", "Q"]), "rfs": (-6, ["RFS-CY"])}
# The periods that expected.txt spells out: both ends of the span, the epoch's own, and the Februaries of leap years and of centuries.
SHOWN = {"M:1877-01", "M:1900-02", "M:1999-12", "M:2000-02", "M:2026-12", "M:2027-01", "M:2027-03", "M:2027-11", "M:2028-02", "M:2100-02", "M:2176-12",
         "Q:1877Q1", "Q:2026Q4", "Q:2027Q1", "Q:2028Q1", "Q:2176Q4", "RFS-CY:1877", "RFS-CY:2027", "RFS-CY:2028", "RFS-CY:2100", "RFS-CY:2176"}


def since_epoch(moment):
    gap = moment - EPOCH
    return (gap.days * 86_400 + gap.seconds) * 1_000_000_000


def periods(rule):
    """The name of each period in the span, its first day, and the first day after it."""
    for year in range(*SPAN):
        if rule == "M":
            for month in range(1, 13):
                yield f"M:{year}-{month:02}", dt.date(year, month, 1), dt.date(year + month // 12, month % 12 + 1, 1)
        elif rule == "Q":
            for quarter in range(4):
                yield f"Q:{year}Q{quarter + 1}", dt.date(year, 3 * quarter + 1, 1), dt.date(year + quarter // 3, (3 * quarter + 3) % 12 + 1, 1)
        else:
            yield f"{rule}:{year}", dt.date(year, 1, 1), dt.date(year + 1, 1, 1)


def midnight(day, hours):
    return since_epoch(dt.datetime(day.year, day.month, day.day, tzinfo=dt.timezone(dt.timedelta(hours=hours))))


def seasons():
    """Both instants of each summer time, and what the clock on the wall shows a second before and at each, in seconds of its day."""
    zone = zoneinfo.ZoneInfo("America/Chicago")
    for year in range(2027, 2037):
        hours = [dt.datetime(year, 1, 1, tzinfo=UTC) + dt.timedelta(hours=n) for n in range(365 * 24)]
        offsets = [moment.astimezone(zone).utcoffset() for moment in hours]
        begin, end = (hours[n] for n in range(1, len(hours)) if offsets[n] != offsets[n - 1])
        wall = [moment.astimezone(zone) for moment in (begin - dt.timedelta(seconds=1), begin, end - dt.timedelta(seconds=1), end)]
        yield year, since_epoch(begin), since_epoch(end), [w.hour * 3600 + w.minute * 60 + w.second for w in wall]


out = pathlib.Path(sys.argv[1])
said = ["# Made by boundaries.py, which asks nothing of FORL. Nanoseconds since 2027-01-01T06:00:00Z.",
        "# table CALENDAR PERIODS BLAKE3; period CALENDAR NAME START END; season YEAR BEGIN END, and the wall's seconds just before and at each."]
for calendar, (hours, rules) in CALENDARS.items():
    rows = [(name, midnight(first, hours), midnight(after, hours)) for rule in rules for name, first, after in periods(rule)]
    table = out / f"{calendar.replace(':', '-')}.txt"
    table.write_text("".join(f"{name} {start} {end}\n" for name, start, end in rows), encoding="utf-8")
    digest = subprocess.run(["b3sum", "--no-names", str(table)], capture_output=True, text=True, check=True).stdout.strip()
    said.append(f"table {calendar} {len(rows)} {digest}")
    said += [f"period {calendar} {name} {start} {end}" for name, start, end in rows if name in SHOWN]
said += [f"season {year} {begin} {end} {' '.join(map(str, wall))}" for year, begin, end, wall in seasons()]
(out / "expected.txt").write_text("\n".join(said) + "\n", encoding="utf-8")
