"""Weights of paths under the six kinds of hazard law, worked out without FORL (BD-148). Written from the formula of §25.6:

    log w = sum over failures of log(h/h') + integral over the time at risk of (h' - h) dt

Usage: reference.py > laws.json. Uses 50 digits for the weights. The means of w^2 come from SciPy's quadrature, and for renewals from a fine grid.
A path is walked from event to event with its own clock. Nothing is shared with crates/forl-scenario.
"""
import json
import math
from decimal import Decimal as D, getcontext

from scipy.integrate import quad

getcontext().prec = 50
YEAR = 31_536_000_000_000_000
Q = YEAR // 4
constant = lambda rate: {"rate": rate}
power = lambda scale, shape: {"scale": scale, "shape": shape}
table = lambda *rows: {"table": [list(row) for row in rows]}
channels = lambda base, **weights: {"base": base, "weights": weights}
chance = lambda p: {"chance": p}


def path(*spans, age=0, failures=(), replaced=(), given=()):
    given = list(given) or [{}] * len(spans)
    return {"age": age, "spans": [[a, b, g] for (a, b), g in zip(spans, given)], "failures": list(failures), "replaced": list(replaced)}


LAWS = [
    ("homogeneous", "HomogeneousPoisson", "MinimalRepair", constant("0.3"), constant("2"), [
        path((0, YEAR)), path((0, YEAR), failures=[Q, 3 * Q]), path((0, Q), (2 * Q, 7 * Q), failures=[Q, 5 * Q])], path((0, YEAR))),
    ("five years", "HomogeneousPoisson", "MinimalRepair", constant("0.02"), constant("0.25"), [
        path((0, 5 * YEAR)), path((0, 5 * YEAR), failures=[6 * Q])], path((0, 5 * YEAR))),
    ("table", "Nhpp", "MinimalRepair", table((0, "0.1"), (2 * Q, "0.5")), table((0, "0.6"), (3 * Q, "1.5")), [
        path((0, YEAR), failures=[Q, 5 * Q // 2, 7 * Q // 2]), path((Q, 2 * Q), (3 * Q, 6 * Q), failures=[4 * Q])], path((0, YEAR))),
    ("wearing out", "Nhpp", "MinimalRepair", power("0.4", "1.8"), power("1.1", "1.8"), [
        path((0, YEAR), age=3 * Q, failures=[Q, 2 * Q]), path((0, 2 * YEAR), failures=[YEAR], replaced=[3 * Q])], path((0, YEAR), age=3 * Q)),
    ("other shape", "Nhpp", "MinimalRepair", power("0.4", "1.8"), power("0.9", "1.3"), [
        path((0, YEAR), failures=[Q, 3 * Q])], path((0, YEAR))),
    ("first failure", "CensoredFirstFailure", "FirstFailure", constant("0.3"), constant("2"), [
        path((0, Q), failures=[Q]), path((0, YEAR)), path((0, 2 * Q))], path((0, YEAR))),
    ("first failure of an item that ages", "CensoredFirstFailure", "FirstFailure", power("0.5", "2.5"), power("1.4", "2.5"), [
        path((0, 3 * Q), age=Q, failures=[3 * Q]), path((0, YEAR), age=Q)], path((0, YEAR), age=Q)),
    ("renewal", "Renewal", "Renewal", power("0.5", "2.2"), power("1.5", "2.2"), [
        path((0, 2 * YEAR), age=2 * Q, failures=[Q, 4 * Q]), path((0, 3 * Q), (YEAR, 2 * YEAR), failures=[2 * Q, 6 * Q], replaced=[7 * Q // 2])],
        path((0, 2 * YEAR), age=2 * Q)),
    ("infant failures", "Renewal", "Renewal", power("0.6", "0.7"), power("1.3", "0.7"), [
        path((0, 2 * YEAR), failures=[Q, Q + 1_000_000_000, 5 * Q])], path((0, 2 * YEAR))),
    ("condition", "ConditionDependent", "MinimalRepair", channels(constant("0.1"), fouling="0.8", window="-0.3"),
        channels(constant("0.4"), fouling="0.8", window="-0.3"), [
        path((0, Q), (Q, YEAR), failures=[Q, 3 * Q], given=[{"fouling": "0.5", "window": "0"}, {"fouling": "1.5", "window": "2"}])],
        path((0, YEAR), given=[{"fouling": "1.5", "window": "0"}])),
    ("condition of an item that ages", "ConditionDependent", "Renewal", channels(power("0.4", "1.5"), fouling="0.5"),
        channels(power("1.0", "1.5"), fouling="0.5"), [
        path((0, 2 * Q), (2 * Q, 2 * YEAR), failures=[3 * Q], given=[{"fouling": "0.2"}, {"fouling": "0.9"}])], None),
    ("a draw a year", "BernoulliYear", "MinimalRepair", chance("0.02"), chance("0.25"), [
        path((0, 5 * YEAR)), path((0, 5 * YEAR), failures=[2 * YEAR, 9 * Q])], path((0, 5 * YEAR))),
]


def raised(form, given):
    return D(sum(D(w) * D(given[name]) for name, w in form["weights"].items())).exp() if "base" in form else D(1)


def expected(form, t0, t1, age0, given):
    """Failures between two moments in which nothing but the clock changes. The age at the first is age0."""
    inner = form.get("base", form)
    years = lambda ns: D(ns) / D(YEAR)
    if "scale" in inner:
        b = D(inner["shape"])
        up = lambda a: years(a) ** b if a else D(0)
        return raised(form, given) * D(inner["scale"]) * (up(age0 + t1 - t0) - up(age0))
    if "table" in inner:
        rows, total = inner["table"], D(0)
        for i, (since, rate) in enumerate(rows):
            until = rows[i + 1][0] if i + 1 < len(rows) else t1
            total += D(rate) * years(max(0, min(t1, until) - max(t0, since)))
        return raised(form, given) * total
    return raised(form, given) * D(inner["rate"]) * years(t1 - t0)


def rate(form, t, age, given):
    inner = form.get("base", form)
    if "scale" in inner:
        b = D(inner["shape"])
        here = D(inner["scale"]) * b * (D(age) / D(YEAR)) ** (b - 1)
    elif "table" in inner:
        # A failure at the moment of a change belongs to the time before it. No path here has one.
        here = D([r for since, r in inner["table"] if since < t][-1])
    else:
        here = D(inner["rate"])
    return raised(form, given) * here


def log_weight(repair, natural, stressed, p):
    if "chance" in natural:
        total = D(0)
        for a, b, _ in p["spans"]:
            for year in range((b - a) // YEAR):
                failed = any(a + year * YEAR < t <= a + (year + 1) * YEAR for t in p["failures"])
                u, v = D(natural["chance"]), D(stressed["chance"])
                total += ((u if failed else 1 - u) / (v if failed else 1 - v)).ln()
        return total
    total, age, done = D(0), p["age"], []
    for a, b, given in p["spans"]:
        t = a
        while t < b:
            for r in p["replaced"]:
                if r <= t and r not in done:
                    done.append(r)
                    age = 0
            upto = min([x for x in p["failures"] + p["replaced"] if x > t] + [b])
            total += expected(stressed, t, upto, age, given) - expected(natural, t, upto, age, given)
            age += upto - t
            t = upto
            if t in p["failures"]:
                total += (rate(natural, t, age, given) / rate(stressed, t, age, given)).ln()
                if repair == "Renewal":
                    age = 0
    return total


def second_moment(kind, repair, natural, stressed, p):
    """The mean of w^2 on a plan of one span."""
    (a, b, given), = p["spans"]
    if "chance" in natural:
        u, v = float(natural["chance"]), float(stressed["chance"])
        return (u * u / v + (1 - u) ** 2 / (1 - v)) ** ((b - a) // YEAR)
    hours = (b - a) / YEAR
    many = lambda form: lambda x: float(expected(form, a, a + int(round(x * YEAR)), p["age"], given))
    one = lambda form: lambda x: float(rate(form, max(a + int(round(x * YEAR)), a + 1), p["age"] + max(int(round(x * YEAR)), 1), given))
    h, g, H, G = one(natural), one(stressed), many(natural), many(stressed)
    edges = sorted({0.0, hours, *(since / YEAR for form in (natural, stressed) for since, _ in form.get("table", []) if 0 < since / YEAR < hours)})
    over = lambda f: sum(quad(f, lo + 1e-12 * (lo > 0), hi, epsabs=1e-12, epsrel=1e-11, limit=200)[0] for lo, hi in zip(edges, edges[1:]))
    if repair == "MinimalRepair":
        return math.exp(over(lambda x: h(x) ** 2 / g(x)) - 2 * H(hours) + G(hours))
    if repair == "FirstFailure":
        return over(lambda x: h(x) ** 2 / g(x) * math.exp(G(x) - 2 * H(x))) + math.exp(G(hours) - 2 * H(hours))
    return renewals(natural, stressed, p["age"] / YEAR, hours)


def renewals(natural, stressed, age, hours):
    """M(T) = Q(T) + integral of Q(x) h^2/h' M(T - x) dx, where h = k h', by the midpoint of M in each step and then to steps of no width."""
    s, v, b = float(natural["scale"]), float(stressed["scale"]), float(natural["shape"])
    squares, grows = s * s / v, v - 2 * s

    def on(n):
        step = hours / n
        u = lambda a, i: (a + step * i) ** b - a ** b
        part = lambda a, i: squares / grows * (math.exp(grows * u(a, i + 1)) - math.exp(grows * u(a, i)))
        fails = [part(0.0, i) for i in range(n)]
        m = [1.0]
        for j in range(1, n + 1):
            later = sum(fails[i] * 0.5 * (m[j - i] + m[j - i - 1]) for i in range(1, j))
            m.append((math.exp(grows * u(0.0, j)) + later + fails[0] * 0.5 * m[j - 1]) / (1 - 0.5 * fails[0]))
        return math.exp(grows * u(age, n)) + sum(part(age, i) * 0.5 * (m[n - i] + m[n - i - 1]) for i in range(n))

    coarse, fine = on(1000), on(2000)
    return fine + (fine - coarse) / 3


out = []
for name, kind, repair, natural, stressed, paths, plan in LAWS:
    for p in paths:
        p["log_weight"] = str(+log_weight(repair, natural, stressed, p).quantize(D(10) ** -30))
    row = {"name": name, "kind": kind, "repair": repair, "natural": natural, "stressed": stressed, "paths": paths}
    if plan:
        row["plan"] = plan | {"second_moment": second_moment(kind, repair, natural, stressed, plan)}
    out.append(row)
print(json.dumps(out, indent=1))
