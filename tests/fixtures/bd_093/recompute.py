#!/usr/bin/env python3
"""recompute.py: works out the known answers of registries/oracles.toml again from the inputs that stand there, without FORL's code.

It prints `ID CASE ANSWER VALUE` with 17 digits. `--check` holds each of them against the registry: the registry's number has to be this one,
rounded to the digits that the registry prints. An input that no equation here reads is a finding, and so is an answer that nobody worked out.
The laws and their constants stand here and nowhere in the registry. FROM_TEXT names the rows whose answers are read in a text only.
Only the standard library is used: 40-digit decimals, and exact fractions where the answer is rational.
"""
import itertools
import pathlib
import sys
import tomllib
from decimal import Decimal as D
from decimal import getcontext
from fractions import Fraction as F

getcontext().prec = 40
REGISTRY = pathlib.Path(__file__).resolve().parents[3] / "registries/oracles.toml"
PI = D("3.141592653589793238462643383279502884197")
# IF97 needs its tables of coefficients, and C_TL(60 degF) = 1 is a definition.
FROM_TEXT = {"ORC-01", "ORC-02", "ORC-03", "ORC-04", "ORC-26.1"}


def dec(x):
    return D(x.numerator) / D(x.denominator) if isinstance(x, F) else D(x)


def numbers(text):
    """The numbers at the front of a quantity, as they are printed."""
    return list(itertools.takewhile(lambda w: w.lstrip("-")[:1].isdigit(), text.split()))


class Case:
    """One case's inputs. It remembers which of them were read."""

    def __init__(self, inputs):
        self.inputs, self.unread = inputs, set(inputs)

    def list(self, name, kind=D):
        self.unread.discard(name)
        return [kind(w) for w in numbers(self.inputs[name])]

    def one(self, name, kind=D):
        (value,) = self.list(name, kind)
        return value


def root(rises, low, high):
    """Where a function that is negative below its root and positive above it is nothing."""
    for _ in range(140):
        middle = (low + high) / 2
        low, high = (low, middle) if rises(middle) > 0 else (middle, high)
    return (low + high) / 2


def solve(rows, goal):
    """Cramer's rule for two or three equations."""
    def det(m):
        if len(m) == 2:
            return m[0][0] * m[1][1] - m[0][1] * m[1][0]
        return sum((-1) ** c * m[0][c] * det([r[:c] + r[c + 1:] for r in m[1:]]) for c in range(3))

    whole = det(rows)
    if whole == 0:
        return None
    return [det([r[:c] + [g] + r[c + 1:] for r, g in zip(rows, goal)]) / whole for c in range(len(rows))]


def tbp(case):
    """ORC-05: the 1994 API method for 0, 10, 30, 50, 70, 90 and 100% distilled."""
    if case.list("distilled") != [0, 10, 30, 50, 70, 90, 100]:
        raise ValueError("the method knows these seven points only")
    d86 = case.list("d86")
    a, b = ["7.4012", "4.9004", "3.0305", "2.5282", "3.0419", "0.11798"], ["0.60244", "0.71644", "0.80076", "0.82002", "0.75497", "1.6606"]
    step = [D(x) * (hi - lo) ** D(y) for x, y, lo, hi in zip(a, b, d86, d86[1:])]
    half = D("0.87180") * d86[3] ** D("1.0258")
    yield "tbp", [half - step[2] - step[1] - step[0], half - step[2] - step[1], half - step[2], half, half + step[3], half + step[3] + step[4],
                  half + step[3] + step[4] + step[5]]


def maxwell_bonnell(case):
    """ORC-06 as the source prints it, in degrees Rankine. At K_W = 12 the correction is nothing. RR6 multiplies the equation out and rounds
    748.1 * 0.0002867 to 0.2145, which gives 1094.94."""
    if case.one("k_w") != 12:
        raise ValueError("the correction for K_W is not written here")
    lp, t = case.one("p").log10(), case.one("t") + D("459.67")
    x = (D("5.994296") - D("0.972546") * lp) / (D("2663.129") - D("95.76") * lp)
    yield "t_b", 1 / ((1 / t - D("0.0002867")) / (D("748.1") * x) + D("0.0002867"))


def shrinkage(case):
    """ORC-07: API MPMS 12.3 as Jechura prints it."""
    light, heavy = case.one("light"), case.one("heavy")
    api_l, api_h = case.one("light_gravity"), case.one("heavy_gravity")
    c = 100 * light / (light + heavy)
    s = D("4.86e-8") * c * (100 - c) ** D("0.819") * (api_l - api_h) ** D("2.28")
    yield "shrinkage", s
    yield "volume", (light + heavy) * (1 - s / 100)
    mass = sum(part * D("141.5") / (api + D("131.5")) for part, api in ((c, api_l), (100 - c, api_h)))
    yield "gravity", D("141.5") / (mass / (100 - s)) - D("131.5")


def blend(case):
    """ORC-08: three stocks for one octane and one vapour pressure on the index RVP^1.25."""
    index = [p ** D("1.25") for p in case.list("rvp")]
    yield "fractions", solve([[D(1)] * 3, case.list("octane"), index], [D(1), case.one("blend_octane"), case.one("blend_rvp") ** D("1.25")])


def cetane(case):
    """ORC-09: ASTM D4737, procedure A."""
    b = (D("-3.5") * (case.one("density") - D("0.85"))).exp() - 1
    x, y, z = case.one("t10") - 215, case.one("t50") - 260, case.one("t90") - 310
    yield "cci", (D("45.2") + D("0.0892") * x + (D("0.131") + D("0.901") * b) * y + (D("0.0523") - D("0.420") * b) * z
                  + D("0.00049") * (x * x - z * z) + 107 * b + 60 * b * b)


def delta_base(case):
    """ORC-10: the base vector at activity 1, and each delta at its own."""
    yield "yield", sum(v * a for v, a in zip(case.list("base", F) + case.list("delta", F), case.list("activity", F), strict=True))


def riazi_daubert(case):
    """ORC-11: molar mass, critical temperature and critical pressure (1987)."""
    cards = {"m": ("42.965", "2.097e-4", "-7.78712", "2.08476e-3", "1.26007", "4.98308"),
             "t_c": ("9.5233", "-9.314e-4", "-0.544442", "6.4791e-4", "0.81067", "0.53691"),
             "p_c": ("3.1958e5", "-8.505e-3", "-4.8014", "5.749e-3", "-0.4844", "4.0846")}
    tb, sg = case.one("t_b"), case.one("sg")
    for name, card in cards.items():
        a, b, c, d, e, f = map(D, card)
        yield name, a * (b * tb + c * sg + d * tb * sg).exp() * tb**e * sg**f


def kesler_lee(case):
    g, r = case.one("sg"), case.one("t_b") * D("1.8")
    yield "t_c", (D("341.7") + 811 * g + (D("0.4244") + D("0.1174") * g) * r + (D("0.4669") - D("3.2623") * g) * 100_000 / r) / D("1.8")


def penetration_index(case):
    a = (D(800).log10() - case.one("penetration").log10()) / (case.one("softening_point") - 25)
    yield "pi", (20 - 500 * a) / (1 + 50 * a)


def haverly(case):
    """ORC-13. A and B share a pool, C goes past it, and two buyers each have a price, a demand and a limit of sulfur. For a pool that is A to the
    part f each buyer is served on its own, with as much C as pays and as its limit allows. Between the values of f at which a limit begins to
    bind the profit has no other peak, and every thousandth is tried as well."""
    (s_a, s_b, s_c), (c_a, c_b, c_c) = case.list("sulfur", F), case.list("cost", F)
    buyers = list(zip(case.list("demand", F), case.list("price", F), case.list("most_sulfur", F), strict=True))
    bends = {(limit - s_b) / (s_a - s_b) for limit in [s_c] + [b[2] for b in buyers]}
    best = (F(-1), None)
    for f in sorted({F(n, 1000) for n in range(1001)} | {f for f in bends if 0 <= f <= 1}):
        sulfur, pool = s_a * f + s_b * (1 - f), c_a * f + c_b * (1 - f)
        profit = F(0)
        for most, price, limit in buyers:
            shares = [F(0), F(1)] + ([(limit - sulfur) / (s_c - sulfur)] if sulfur != s_c else [])
            costs = [c * c_c + (1 - c) * pool for c in shares if 0 <= c <= 1 and c * s_c + (1 - c) * sulfur <= limit]
            profit += most * max([price - cost for cost in costs] + [F(0)])
        best = max(best, (profit, sulfur), key=lambda b: b[0])
    yield "profit", best[0]
    yield "pool_sulfur", best[1]


def refinery_lp(case):
    """ORC-14: every corner of the two crudes' region, exactly, and the prices of the limits that bind at the best one."""
    yields = list(zip(case.list("yields_1", F), case.list("yields_2", F), strict=True))
    prices = case.list("price", F)
    margin = [sum(y[c] / 100 * p for y, p in zip(yields, prices, strict=True)) - cost for c, cost in enumerate(case.list("cost", F))]
    products = [([a / 100, b / 100], most) for (a, b), most in zip(yields, case.list("capacity", F), strict=True)]
    supply = [([F(1), F(0)], case.list("available", F)[0]), ([F(0), F(1)], case.list("available", F)[1])]
    limits = products + supply + [([F(-1), F(0)], F(0)), ([F(0), F(-1)], F(0))]
    corners = []
    for one, two in itertools.combinations(limits, 2):
        x = solve([one[0], two[0]], [one[1], two[1]])
        if x and all(row[0] * x[0] + row[1] * x[1] <= most for row, most in limits):
            corners.append((margin[0] * x[0] + margin[1] * x[1], x))
    profit, x = max(corners)
    slack = [most - row[0] * x[0] - row[1] * x[1] for row, most in products]
    binding = [row for (row, _), left in zip(products, slack) if left == 0]
    duals = solve([[row[c] for row in binding] for c in (0, 1)], margin)
    if min(duals) < 0 or max(corners)[0] != sum(d * most for d, (_, most) in zip(duals, [p for p, left in zip(products, slack) if left == 0])):
        raise ValueError("this corner is not the best one")
    yield "profit", profit
    yield "crude", x
    yield "duals", duals


def idle_duals(case):
    """The products whose limit does not bind have the price nothing (complementary slackness)."""
    answers = dict(refinery_lp(case))
    x = answers["crude"]
    left = [most - (a * x[0] + b * x[1]) / 100
            for a, b, most in zip(case.list("yields_1", F), case.list("yields_2", F), case.list("capacity", F), strict=True)]
    yield "duals", [F(0) for spare in left if spare > 0]


def rachford_rice(case):
    """ORC-16: the function falls all the way between no vapour and vapour only."""
    z, k = case.list("z"), case.list("k")
    beta = root(lambda b: -sum(zi * (ki - 1) / (1 + b * (ki - 1)) for zi, ki in zip(z, k, strict=True)), D(0), D(1))
    x = [zi / (1 + beta * (ki - 1)) for zi, ki in zip(z, k)]
    yield "vapour", beta
    yield "x", x
    yield "y", [xi * ki for xi, ki in zip(x, k)]


def shortcut(case):
    """ORC-17: Fenske, Underwood, and Gilliland's curve as Molokanov writes it."""
    alpha, x_d, x_b, z, q = (case.one(n) for n in ("alpha", "x_d", "x_b", "z", "q"))
    n_min = (x_d / (1 - x_d) * (1 - x_b) / x_b).ln() / alpha.ln()
    theta = root(lambda t: alpha * z / (alpha - t) + (1 - z) / (1 - t) - (1 - q), D(1) + D("1e-30"), alpha - D("1e-30"))
    r_min = alpha * x_d / (alpha - theta) + (1 - x_d) / (1 - theta) - 1
    r = case.one("r")
    x = (r - r_min) / (r + 1)
    y = 1 - ((1 + D("54.4") * x) / (11 + D("117.2") * x) * (x - 1) / x.sqrt()).exp()
    yield from (("n_min", n_min), ("r_min", r_min), ("y", y), ("n", (n_min + y) / (1 - y)))


def reforming(case):
    """ORC-23.1: Smith's equilibrium constant and rate constant of the first reaction."""
    t = case.one("t")
    yield "k_p1", (D("46.15") - 46045 / t).exp()
    yield "k_f1", (D("23.21") - 34750 / t).exp()


def splitter(case):
    """ORC-24: weighted least squares under one balance, feed = first product + second product."""
    y, variance = case.list("measured", F), [s * s for s in case.list("sigma", F)]
    off = y[0] - y[1] - y[2]
    yield "x", [m - v * sign * off / sum(variance) for m, v, sign in zip(y, variance, (1, -1, -1), strict=True)]
    gamma = off * off / sum(variance)
    yield "gamma", gamma
    yield "z", dec(gamma).sqrt()


def coke_burn(case):
    yield "co2", case.one("feed", F) * case.one("burned", F) / 1000 * case.one("carbon", F) * F(44, 12)


def tonnes_weighted(case):
    """ORC-28: the crude unit stands first, and its throughput counts for the off-sites too."""
    through = case.list("throughput", F)
    total = sum(f * t for f, t in zip(case.list("factor", F), through, strict=True))
    yield "sum", total
    yield "cwt", F("1.0183") * total + 298 + F("0.315") * through[0]


def nelson(case):
    size = case.list("capacity", F)
    yield "nci", sum(f * s for f, s in zip(case.list("factor", F), size, strict=True)) / size[0]


def ornstein_uhlenbeck(case):
    kappa, theta, sigma, start, t = (case.one(n) for n in ("kappa", "theta", "sigma", "x_0", "t"))
    fade = (-kappa * t).exp()
    yield "mean", theta + (start - theta) * fade
    yield "variance", sigma**2 * (1 - fade * fade) / (2 * kappa)


def weibull(case):
    if case.one("beta") != 2:
        raise ValueError("only gamma(3/2) = sqrt(pi) / 2 is written here")
    yield "mttf", case.one("eta") * PI.sqrt() / 2


def refutas(case):
    index = [D("14.534") * (nu + D("0.8")).ln().ln() + D("10.975") for nu in case.list("viscosity")]
    v = sum(i * w for i, w in zip(index, case.list("mass_fraction"), strict=True))
    yield "blend", ((v - D("10.975")) / D("14.534")).exp().exp() - D("0.8")


LAWS = {
    "ORC-05": [tbp], "ORC-06": [maxwell_bonnell], "ORC-07": [shrinkage], "ORC-08": [blend] * 2, "ORC-09": [cetane] * 2, "ORC-10": [delta_base],
    "ORC-11": [riazi_daubert, riazi_daubert, kesler_lee], "ORC-12": [penetration_index], "ORC-13": [haverly] * 3,
    "ORC-14": [refinery_lp, idle_duals], "ORC-16": [rachford_rice] * 2, "ORC-17": [shortcut], "ORC-23.1": [reforming], "ORC-24": [splitter],
    "ORC-27": [coke_burn], "ORC-28": [tonnes_weighted], "ORC-29": [nelson], "ORC-33": [ornstein_uhlenbeck], "ORC-34": [weibull],
    "ORC-37": [refutas],
}


def answers(rows, wrong):
    """Every case with inputs: ID, CASE, ANSWER, what the registry prints, and what it is. What is not worked out goes to `wrong`."""
    for row in rows:
        laws = iter(LAWS.get(row["id"], ()))
        for n, given in enumerate(row.get("case", [])):
            if "inputs" not in given or row["id"] in FROM_TEXT:
                continue
            law, at = next(laws, None), f"{row['id']} case {n + 1}"
            if law is None:
                wrong.append(f"{at}: no law here works it out")
                continue
            case, left = Case(given["inputs"]), dict(given["answers"])
            try:
                for name, value in law(case):
                    if name in left:
                        yield row["id"], n, name, left.pop(name), value
            except (ValueError, LookupError, TypeError, ArithmeticError) as e:
                wrong.append(f"{at}: {e!r}")
                continue
            wrong.extend(f"{at}: nobody reads the input {name}" for name in sorted(case.unread))
            wrong.extend(f"{at}: nobody works out {name}" for name in left)


def shown(value):
    return " ".join(f"{dec(v):.17g}" for v in value) if isinstance(value, list) else f"{dec(value):.17g}"


def check(rows):
    """What is wrong with the registry's answers, at the digits that it prints, and how many numbers were compared."""
    wrong, seen = [], 0
    for oracle, case, name, said, value in answers(rows, wrong):
        printed, mine = numbers(said), value if isinstance(value, list) else [value]
        seen += len(mine)
        if len(printed) != len(mine):
            wrong.append(f"{oracle} case {case + 1} {name}: {len(printed)} numbers, not {len(mine)}")
            continue
        for word, exact in zip(printed, mine):
            if "/" in word:
                good = F(word) == exact if isinstance(exact, F) else abs(dec(F(word)) - exact) < D("1e-30")
            else:
                good = abs(D(word) - dec(exact)) <= D(1).scaleb(D(word).as_tuple().exponent) / 2
            if not good:
                wrong.append(f"{oracle} case {case + 1} {name}: {word}, and it is {dec(exact):.17g}")
    return wrong, seen


if __name__ == "__main__":
    registry = tomllib.loads(REGISTRY.read_text(encoding="utf-8"))["oracle"]
    if sys.argv[1:] == ["--check"]:
        off, count = check(registry)
        print("\n".join(off) or f"{count} answers are what follows from their inputs")
        sys.exit(8 if off else 0)
    for line in answers(registry, []):
        print(*line[:3], shown(line[4]))
