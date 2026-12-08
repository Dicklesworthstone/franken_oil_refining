"""Feasible regional crude-run paths with inventory carry between consecutive months.

The regional_runs.py --case CLI accepts schema forl.regional-run-window.v1,
region, unit and months. Each month supplies period, regional_charge and the
same ordered model cohorts as a one-month case. Opening and closing stock
bounds constrain the same inventory at each shared boundary. All sharp ranges
are marginal projections; the separate stock_flow_witness values together
form one simultaneous path. Optional regional_stocks supplies one exact
opening volume and a closing volume per month. These controls constrain the sum
of cohort inventories without allowing exchange of inventory between cohorts.
Declared proxies minimize total weighted squared error across the entire window.
"""
from collections import deque
from fractions import Fraction

import crude_stock_flow as stock
import eia_vintages as eia
import forl_forecast as ff
import regional_runs as runs

SCHEMA = "forl.regional-run-window.v1"
EXTERNAL = ("boundary",)
ZERO = Fraction(0)


class Circulation:
    """A bounded flow network. Arc pairs share consecutive indices."""
    def __init__(self):
        self.adj = {}
        self.ends = []
        self.capacity = []
        self.lower = []
        self.balance = {}

    def add(self, source, target, low, high):
        i = len(self.ends)
        self.adj.setdefault(source, []).append(i)
        self.adj.setdefault(target, []).append(i + 1)
        self.ends.extend((target, source))
        self.capacity.extend((high - low, ZERO))
        self.lower.append(low)
        self.balance[source] = self.balance.get(source, ZERO) - low
        self.balance[target] = self.balance.get(target, ZERO) + low
        return i

    def send(self, caps, source, target, limit, exclude=None):
        moved = ZERO
        while moved < limit:
            incoming = {source: None}
            queue = deque([source])
            while queue and target not in incoming:
                for arc in self.adj[queue.popleft()]:
                    node = self.ends[arc]
                    if arc // 2 == exclude or not caps[arc] or node in incoming:
                        continue
                    incoming[node] = arc
                    queue.append(node)
                    if node == target:
                        break
            if target not in incoming:
                break
            route, node = [], target
            while node != source:
                arc = incoming[node]
                route.append(arc)
                node = self.ends[arc ^ 1]
            amount = min(limit - moved, *(caps[arc] for arc in route))
            for arc in route:
                caps[arc] -= amount
                caps[arc ^ 1] += amount
            moved += amount
        return moved

    def settle(self):
        # At the lower bounds a positive balance must be sent to a deficit
        # node. Removing the two temporary terminals then leaves conservation
        # at every original node, including the external boundary.
        start, end = ("surplus",), ("deficit",)
        original = len(self.ends)
        required = ZERO
        for node, value in list(self.balance.items()):
            if value > 0:
                self.add(start, node, ZERO, value)
                required += value
            elif value < 0:
                self.add(node, end, ZERO, -value)
        caps = self.capacity.copy()
        gap = required - self.send(caps, start, end, required)
        caps[original:] = [ZERO] * (len(caps) - original)
        return caps, gap

    def value(self, caps, arc):
        return self.lower[arc // 2] + caps[arc ^ 1]

    def project(self, caps, arc):
        # Raising one edge requires a compensating path back, excluding the
        # edge itself in both directions. The converse gives the lower endpoint.
        source, target = self.ends[arc ^ 1], self.ends[arc]
        value = self.value(caps, arc)
        cut = self.send(caps.copy(), source, target, caps[arc ^ 1], exclude=arc // 2)
        add = self.send(caps.copy(), target, source, caps[arc], exclude=arc // 2)
        return stock.Bounds(value - cut, value + add)


def cells(case):
    if not isinstance(case, dict) or set(case) - {"regional_stocks"} != {"schema", "region", "unit", "months"} or case["schema"] != SCHEMA:
        eia.unsupported("expected a regional-run-window.v1 case with region, unit and months")
    months = case["months"]
    if (not isinstance(case["region"], str) or case["region"] not in stock.REGIONS or case["unit"] != stock.UNIT
            or not isinstance(months, list) or not months):
        eia.unsupported("a regional run window requires months in thousand barrels for a US or PADD region")
    result, prior, count = [], None, None
    for row in months:
        if not isinstance(row, dict) or set(row) != {"period", "regional_charge", "cohorts"}:
            eia.unsupported("each window month requires period, regional_charge and model cohorts")
        period = row["period"]
        n = stock.month_number(period)
        if prior is not None and n != prior + 1:
            eia.unsupported("regional run months must be consecutive and ordered")
        prior = n
        cohort_rows = row["cohorts"]
        if not isinstance(cohort_rows, list) or not cohort_rows or (count is not None and len(cohort_rows) != count):
            eia.unsupported("each consecutive month must contain the same ordered model cohorts")
        count = len(cohort_rows)
        details = []
        days = runs.period_days(period)
        for r in cohort_rows:
            details.append(runs.cohort_input(r, period, days, case["region"]))
        result.append((period, days, stock.exact(row["regional_charge"]), details))
    return result


def solve(case):
    months = cells(case)
    report = {"schema": "forl.regional-run-path.v1", "case_digest": ff.b3(ff.canonical(case)),
              "region": case["region"], "unit": stock.UNIT, "evidence_class": "InferredFromAggregates",
              "gate_eligible_for_site_claim": False}
    regional_stocks = None
    if "regional_stocks" in case:
        spec = case["regional_stocks"]
        if (not isinstance(spec, dict) or set(spec) != {"opening", "closings"}
                or not isinstance(spec["closings"], list) or len(spec["closings"]) != len(months)):
            eia.unsupported("regional_stocks requires an opening volume and a closing volume for every month")
        regional_stocks = [stock.exact(spec["opening"]), *(stock.exact(value) for value in spec["closings"])]
        report["regional_stocks"] = {"opening": str(regional_stocks[0]), "closings": [str(v) for v in regional_stocks[1:]]}
    graph = Circulation()
    initial_stock = EXTERNAL
    if regional_stocks is not None:
        initial_stock = ("regional-opening",)
        graph.add(EXTERNAL, initial_stock, regional_stocks[0], regional_stocks[0])
    openings, closings, charges = {}, {}, {}
    for t, (period, _, control, details) in enumerate(months):
        regional = ("runs", t)
        graph.add(regional, EXTERNAL, control, control)
        supply = EXTERNAL
        if regional_stocks is not None:
            # Regional continuity fixes the total of all other net supplies.
            # The individual carry arcs stay separate across that boundary.
            supply = ("net-supply", t)
            required_net = regional_stocks[t + 1] - regional_stocks[t] + control
            graph.add(EXTERNAL, supply, required_net, required_net)
        for i, cohort in enumerate(details):
            opening, closing, box = cohort.opening, cohort.closing, cohort.feasible
            node = (t, i)
            if box is None:
                return dict(report, status="Infeasible", reason="CohortStockAndCapacityConflict",
                            period=period, cohort_index=i, charge_implied_by_stock_and_flows=cohort.implied.record(),
                            capacity_volume=str(cohort.capacity))
            if t == 0:
                openings[node] = graph.add(initial_stock, node, opening.low, opening.high)
            else:
                openings[node] = closings[(t - 1, i)]
            dest = EXTERNAL
            if t + 1 < len(months):
                dest = (t + 1, i)
                next_open = months[t + 1][3][i].opening
                boundary = closing.intersect(next_open)
                if boundary is None:
                    return dict(report, status="Infeasible", reason="InconsistentBoundaryStock",
                                period=period, cohort_index=i, closing=closing.record(), next_opening=next_open.record())
                closing = boundary
            closings[node] = graph.add(node, dest, closing.low, closing.high)
            graph.add(supply, node, cohort.other.low, cohort.other.high)
            charges[node] = graph.add(node, regional, box.low, box.high)
    caps, gap = graph.settle()
    if gap:
        return dict(report, status="Infeasible", reason="RegionalControlsAndInventoriesConflict",
                    unmet_circulation_demand=str(gap))
    costs = {}
    for t, (_, days, _, details) in enumerate(months):
        for i, cohort in enumerate(details):
            a, b, _ = cohort.proxies
            if a:
                costs[charges[t, i]] = (a / days**2, b / days)
    if costs:
        import regional_run_fit
        caps = regional_run_fit.fit(graph, caps, costs)
    objective = ZERO
    summaries = []
    for t, (period, days, control, details) in enumerate(months):
        rows = []
        for i, cohort in enumerate(details):
            node, arc = (t, i), charges[(t, i)]
            charge = graph.value(caps, arc)
            opening, closing = (graph.value(caps, mapping[node]) for mapping in (openings, closings))
            delta = closing - opening
            terms = dict(cohort.signed, charge=stock.Bounds(-charge, -charge))
            _, witness = stock.flows_at_change(terms, cohort.other.plus(terms["charge"]), stock.Bounds(delta, delta), delta)
            rate = charge / days
            terms = cohort.proxies[2]
            errors = [offset + slope * rate - observed for slope, offset, observed, _ in terms]
            objective += sum(w * e**2 for (*_, w), e in zip(terms, errors))
            rows.append({"cohort_index": i, "feasible_charge": graph.project(caps, arc).record(),
                         "selected_charge": str(charge), "average_thousand_barrels_per_day": str(rate),
                         "proxy_residuals": [str(value) for value in errors],
                         "stock_flow_witness": dict(witness, opening_stock=str(opening), closing_stock=str(closing))})
        summaries.append({"period": period, "days": days, "regional_charge": str(control), "cohorts": rows})
    return dict(report, status="Feasible", months=summaries, weighted_squared_error=str(objective),
                fit_basis="GlobalDeclaredAffineProxies" if costs else "FeasibleWitnessOnly")
