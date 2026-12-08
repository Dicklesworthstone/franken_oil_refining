"""Compare sharp multi-month allocations with independent enumeration of small integral cases."""
import contextlib
import io
import json
from itertools import product
from pathlib import Path
import random
import tempfile
import unittest

import forl_forecast as ff
import regional_runs as runs
import regional_run_window as window
from test_regional_runs import cohort


def group(opening, closing, received="0", transfers_out="0", capacity="1000"):
    result = cohort(capacity, received)
    result.update(opening_stock=opening, closing_stock=closing, transfers_out=transfers_out)
    return result


def month(period, control, *groups):
    return dict(period=period, regional_charge=str(control), cohorts=list(groups))


def case(*months):
    return dict(schema=window.SCHEMA, unit="thousand barrels", region="PADD 3", months=list(months))


class CoupledRuns(unittest.TestCase):
    def test_future_stock_controls_earlier_regional_allocation(self):
        b = ["0", "6"]
        first = month("2024-02", 3, group("6", b), group("6", b))
        last = month("2024-03", 3, group(b, "6"), group(b, "0"))
        solution = window.solve(case(first, last))
        for r in solution["months"]:
            a, b = r["cohorts"]
            self.assertEqual(a["feasible_charge"], {"min": "0", "max": "0"})
            self.assertEqual(b["feasible_charge"], {"min": "3", "max": "3"})
        for i in (0, 1):
            a, b = [m["cohorts"][i]["stock_flow_witness"] for m in solution["months"]]
            self.assertEqual(a["closing_stock"], b["opening_stock"])

    def test_months_individually_possible_but_insufficient_carry(self):
        wide = ["0", "10"]
        first = month("2026-01", 8, group("5", wide), group("5", wide))
        last = month("2026-02", 8, group(wide, wide), group(wide, wide))
        for m in (first, last):
            self.assertEqual(runs.solve(dict(schema=runs.SCHEMA, region="PADD 3", unit="thousand barrels", **m))["status"],
                             "Feasible")
        r = window.solve(case(first, last))
        self.assertEqual((r["status"], r["reason"]), ("Infeasible", "RegionalControlsAndInventoriesConflict"))
        self.assertGreater(int(r["unmet_circulation_demand"]), 0)

    def test_stored_receipts_then_restart_with_fractional_stock(self):
        a, b = ["0", "9/2"], ["0", "5"]
        first = month("2026-01", 0, group("0", a, "9/2", capacity="0"), group("0", b, "5"))
        last = month("2026-02", "15/2", group(a, "0", transfers_out="2"), group(b, "0"))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "two.json"
            path.write_text(json.dumps(case(first, last)))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertEqual(runs.main(["--case", str(path), "--cores", "1", "--mem-gb", "1", "--wall-min", "1"]), 0)
            report = json.loads(out.getvalue())
        self.assertEqual([r["selected_charge"] for r in report["months"][1]["cohorts"]], ["5/2", "5"])
        first_witness = report["months"][0]["cohorts"][0]["stock_flow_witness"]
        self.assertEqual((first_witness["delivered_imports"], first_witness["charge"]), ("9/2", "0"))

    def test_disjoint_shared_stocks_and_input_order(self):
        a = month("2026-01", 0, group("1", "1"))
        b = month("2026-02", 0, group("2", "2"))
        self.assertEqual(window.solve(case(a, b))["reason"], "InconsistentBoundaryStock")
        with self.assertRaises(ff.Refused):
            window.solve(case(b, a))
        b["cohorts"].append(group("0", "0"))
        with self.assertRaises(ff.Refused):
            window.solve(case(a, b))

    def test_exact_bounds_against_full_enumeration(self):
        rng = random.Random(517)
        periods = ["2024-01", "2024-02", "2024-03"]
        feasible_count = impossible_count = 0
        for _ in range(28):
            starting = tuple(rng.randrange(4) for _ in range(2))
            supplies = [[rng.randrange(3) for _ in range(2)] for _ in periods]
            controls = [rng.randrange(4) for _ in periods]
            limits = [[rng.randint(2, 6) for _ in range(2)] for _ in periods]
            paths = [(starting, [])]
            months = []
            for t, period in enumerate(periods):
                nxt = []
                for previous, history in paths:
                    for split in range(controls[t] + 1):
                        takes = (split, controls[t] - split)
                        after = tuple(previous[i] + supplies[t][i] - takes[i] for i in (0, 1))
                        if all(0 <= after[i] <= limits[t][i] for i in (0, 1)):
                            nxt.append((after, history + [takes]))
                paths = nxt
                months.append(month(period, controls[t], *[
                    group(str(starting[i]) if not t else ["0", "8"], ["0", str(limits[t][i])], str(supplies[t][i]))
                    for i in (0, 1)]))
            solution = window.solve(case(*months))
            if not paths:
                impossible_count += 1
                self.assertEqual(solution["status"], "Infeasible")
                continue
            feasible_count += 1
            self.assertEqual(solution["status"], "Feasible")
            for t, i in product(range(3), range(2)):
                values = [history[t][i] for _, history in paths]
                self.assertEqual(solution["months"][t]["cohorts"][i]["feasible_charge"],
                                 {"min": str(min(values)), "max": str(max(values))})
        self.assertGreater(min(feasible_count, impossible_count), 0)


if __name__ == "__main__":
    unittest.main()
