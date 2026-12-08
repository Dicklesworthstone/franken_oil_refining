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

    def test_regional_stocks_constrain_each_month_without_pooling_cohorts(self):
        wide = ["0", "10"]
        a1 = group(wide, wide)
        b1 = group(wide, wide)
        a1["domestic_receipts"], b1["domestic_receipts"] = ["0", "6"], "0"
        a2, b2 = group(wide, "0"), group(wide, "0")
        first, second = month("2024-01", 2, a1, b1), month("2024-02", 4, a2, b2)
        c = case(first, second)
        c["regional_stocks"] = {"opening": "0", "closings": ["4", "0"]}
        out = window.solve(c)
        self.assertEqual(out["status"], "Feasible")
        first_a, first_b = out["months"][0]["cohorts"]
        self.assertEqual(first_a["stock_flow_witness"]["domestic_receipts"], "6")
        for t, vol in enumerate(("2", "4")):
            left, right = out["months"][t]["cohorts"]
            self.assertEqual(left["feasible_charge"], {"min": vol, "max": vol})
            self.assertEqual(right["feasible_charge"], {"min": "0", "max": "0"})
        c["regional_stocks"]["closings"][0] = "5"
        self.assertEqual(window.solve(c)["status"], "Infeasible")

    def test_regional_stock_does_not_permit_transfer_between_cohorts(self):
        r = case(month("2024-03", "0", group("2", "0"), group("0", "2")))
        r["regional_stocks"] = {"opening": "2", "closings": ["2"]}
        self.assertEqual(window.solve(r)["status"], "Infeasible")
        r["months"][0]["cohorts"][0]["transfers_out"] = "2"
        r["months"][0]["cohorts"][1]["transfers_in"] = "2"
        self.assertEqual(window.solve(r)["status"], "Feasible")
        for bad in (None, {}, {"opening": "1", "closings": []}, {"opening": 0, "closings": ["2"]}):
            r["regional_stocks"] = bad
            with self.assertRaises(ff.Refused):
                window.solve(r)

    def test_fit_proxies_jointly_when_monthly_optima_exhaust_inventory(self):
        span = ["0", "10"]
        first = month("2024-01", 10, group("10", span), group("10", span))
        last = month("2024-02", 10, group(span, "0"), group(span, "0"))
        # With no receipts, A's charges are x and 10-x. The two proxies ask
        # for 8 in both months, and the February observation has weight 3.
        for m, slope, weight in ((first, "31", "1"), (last, "29", "3")):
            m["cohorts"][0]["proxies"] = [dict(slope=slope, intercept="0", observed="8", weight=weight)]
        example = case(first, last)
        example["regional_stocks"] = {"opening": "20", "closings": ["10", "0"]}
        r = window.solve(example)
        self.assertEqual(r["fit_basis"], "GlobalDeclaredAffineProxies")
        self.assertEqual(r["weighted_squared_error"], "27")
        self.assertEqual([[c["selected_charge"] for c in m["cohorts"]] for m in r["months"]],
                         [["7/2", "13/2"], ["13/2", "7/2"]])
        self.assertEqual(r["months"][0]["cohorts"][0]["feasible_charge"], {"min": "0", "max": "10"})
        self.assertEqual(r["months"][1]["cohorts"][0]["stock_flow_witness"]["opening_stock"], "13/2")
        first["cohorts"][0]["capacity_bbl_per_calendar_day"] = "2500/31"
        constrained = window.solve(example)
        self.assertEqual(constrained["months"][0]["cohorts"][0]["selected_charge"], "5/2")
        self.assertEqual(constrained["weighted_squared_error"], "31")

    def test_window_optimum_agrees_with_independent_single_month_estimator(self):
        rng = random.Random(762)
        for _ in range(24):
            groups = [group(["0", "5"], ["0", "9"], str(rng.randrange(5))) for _ in range(4)]
            for g in groups:
                if rng.randrange(3):
                    g["proxies"] = [dict(slope=str(rng.choice([-2, 20, 30])), observed=str(rng.randrange(8)),
                                         intercept="1/2", weight=str(rng.randint(1, 5)))]
            m = month("2024-03", rng.randrange(13), *groups)
            monthly = runs.solve(dict(schema=runs.SCHEMA, region="PADD 3", unit="thousand barrels", **m))
            joined = window.solve(case(m))
            self.assertEqual(joined["status"], monthly["status"])
            if joined["status"] == "Feasible":
                self.assertEqual(joined["weighted_squared_error"], monthly["weighted_squared_error"])
                for i in range(4):
                    self.assertEqual(joined["months"][0]["cohorts"][i]["feasible_charge"],
                                     monthly["cohorts"][i]["feasible_charge"])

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
