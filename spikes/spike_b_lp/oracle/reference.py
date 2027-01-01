"""The exact optimum of each problem of Spike B (BD-096), with the basis that proves it.

    reference.py make OUT [FIRST LAST]     propose a basis with HiGHS, prove it, and write one line for each problem
    reference.py verify FILE [FIRST LAST]  prove the basis of each line of FILE again, without a solver

HiGHS names a basis, and nothing else of it is believed. The basis is solved in exact fractions. Then every bound, every row,
the sign of every reduced cost and the equality of the primal and the dual objective are checked in integers. A basis that fails
any of these ends the run with exit 8. One line for each problem:

    CASE optimal OBJECTIVE ROUNDED PIVOTS BASIS

OBJECTIVE is the BLAKE2 digest of the exact fraction in lowest terms, ROUNDED the fraction in thousands of dollars to 24 digits
after the point, PIVOTS what HiGHS needed. BASIS has one hexadecimal digit for each two of the columns and then of the rows, four
times the first and the second: 0 basic, 1 at the lower bound, 2 at the upper one. So the primal and the dual solution follow
from the line and the problem.
"""
import hashlib
import math
import multiprocessing
import os
import sys
from fractions import Fraction

import numpy as np

import family

P = 67_108_859  # the largest prime below 2^26, so that 2,000 products of two residues fit into 63 bits
CODES = "blu"  # basic, at the lower bound, at the upper bound


def propose(columns, rows):
    """The status of every column and row in HiGHS's basis, as letters."""
    from scipy.optimize._highspy import _core

    inf = _core.kHighsInf
    lp = _core.HighsLp()
    lp.num_col_, lp.num_row_ = len(columns), len(rows)
    lp.col_cost_ = np.array([c / 100 for c, _, _ in columns])
    lp.col_lower_ = np.zeros(len(columns))
    lp.col_upper_ = np.array([inf if m is None else m / 1000 for _, m, _ in columns])
    lp.row_lower_ = np.array([-inf if l is None else l / family.ONE / 1000 for l, _ in rows])
    lp.row_upper_ = np.array([inf if h is None else h / family.ONE / 1000 for _, h in rows])
    lp.a_matrix_.format_ = _core.MatrixFormat.kColwise
    lp.a_matrix_.start_ = np.cumsum([0] + [len(p) for _, _, p in columns])
    lp.a_matrix_.index_ = np.array([r for _, _, p in columns for r, _ in p])
    lp.a_matrix_.value_ = np.array([v / family.ONE for _, _, p in columns for _, v in p])
    solver = _core._Highs()
    solver.setOptionValue("output_flag", False)
    solver.setOptionValue("threads", 1)
    solver.setOptionValue("primal_feasibility_tolerance", 1e-10)
    solver.setOptionValue("dual_feasibility_tolerance", 1e-10)
    solver.passModel(lp)
    solver.run()
    if solver.getModelStatus() != _core.HighsModelStatus.kOptimal:
        sys.exit(f"HiGHS: {solver.getModelStatus()}")
    basis = solver.getBasis()
    names = {_core.HighsBasisStatus.kBasic: "b", _core.HighsBasisStatus.kLower: "l", _core.HighsBasisStatus.kUpper: "u"}
    return "".join(names[s] for s in list(basis.col_status) + list(basis.row_status)), solver.getInfo().simplex_iteration_count


def inverse(a):
    """The inverse of an integer matrix modulo P, or None if it has none there."""
    n = len(a)
    work = np.concatenate([a % P, np.eye(n, dtype=np.int64)], axis=1)
    for at in range(n):
        found = np.flatnonzero(work[at:, at])
        if len(found) == 0:
            return None
        if found[0]:
            work[[at, at + found[0]]] = work[[at + found[0], at]]
        work[at] = work[at] * pow(int(work[at, at]), -1, P) % P
        others = np.flatnonzero(work[:, at])
        others = others[others != at]
        work[others] = (work[others] - work[others, at][:, None] * work[at]) % P
    return work[:, n:]


def lowest(residue, modulus, limit):
    """The fraction with a denominator of at most `limit` that is `residue` modulo `modulus` (Wang)."""
    a, b, u, v = modulus, residue % modulus, 0, 1
    while b > limit:
        q = a // b
        a, b, u, v = b, a - q * b, v, u - q * v
    return (-b, -v) if v < 0 else (b, v)


def solve(a, inv, b):
    """The exact solution of `a x = b` as integers over one denominator (Dixon). `b` holds integers."""
    n = len(a)
    norms = np.sqrt((a.astype(float) ** 2).sum(axis=0))
    bits = float(np.log2(norms).sum()) + math.log2(max(1, max(abs(int(v)) for v in b))) + math.log2(n) + 2
    steps = int(2 * bits / math.log2(P)) + 2
    rest, digits = np.array(b, dtype=np.int64), []
    for _ in range(steps):
        digit = inv @ (rest % P) % P
        digits.append(digit)
        rest = rest - a @ digit
        assert not np.any(rest % P)
        rest //= P
    modulus = P**steps
    whole = [0] * n
    for digit in reversed(digits):
        whole = [w * P + int(d) for w, d in zip(whole, digit)]
    limit = math.isqrt(modulus // 2)
    below = 1
    for w in whole:
        part = w * below % modulus
        if min(part, modulus - part) > limit:
            _, more = lowest(part, modulus, limit)
            below *= more
    over = []
    for w in whole:
        part = w * below % modulus
        over.append(part - modulus if part > modulus // 2 else part)
    for row, want in zip(a, b):
        held = np.flatnonzero(row)
        assert sum(int(row[j]) * over[j] for j in held) == int(want) * below, "the solution does not solve it"
    return over, below


def prove(columns, rows, basis):
    """The exact objective in cents times thousandths, if the basis is optimal."""
    n, m = len(columns), len(rows)
    of_col, of_row = basis[:n], basis[n:]
    inside = [j for j in range(n) if of_col[j] == "b"]
    tight = [i for i in range(m) if of_row[i] != "b"]
    assert len(inside) == len(tight), "not a basis"
    place = {i: k for k, i in enumerate(tight)}
    a = np.zeros((len(tight), len(inside)), dtype=np.int64)
    for k, j in enumerate(inside):
        for i, v in columns[j][2]:
            if i in place:
                a[place[i], k] += v
    level = [0] * m  # what the columns at their upper bounds put into each row
    for j in range(n):
        if of_col[j] == "u":
            assert columns[j][1] is not None, "at a bound that is not there"
            for i, v in columns[j][2]:
                level[i] += v * columns[j][1]
    side = []
    for i in tight:
        bound = rows[i][0] if of_row[i] == "l" else rows[i][1]
        assert bound is not None, "a row at a bound that is not there"
        side.append(bound - level[i])
    inv = inverse(a)
    assert inv is not None, "singular modulo P"
    x, below = solve(a, inv, side)
    y, under = solve(a.T, inv.T, [columns[j][0] * family.ONE for j in inside])  # prices of the rows, in ten-thousandths
    for k, j in enumerate(inside):
        assert 0 <= x[k] and (columns[j][1] is None or x[k] <= columns[j][1] * below), "outside a column's bounds"
        for i, v in columns[j][2]:
            level[i] += Fraction(v * x[k], below)
    for i, (low, high) in enumerate(rows):
        assert (low is None or level[i] >= low) and (high is None or level[i] <= high), "outside a row's bounds"
    for k, i in enumerate(tight):
        if rows[i][0] != rows[i][1]:
            assert y[k] >= 0 if of_row[i] == "l" else y[k] <= 0, "a row's price has the wrong sign"
    dual = Fraction(0)
    for k, i in enumerate(tight):
        bound = rows[i][0] if of_row[i] == "l" else rows[i][1]
        dual += Fraction(bound * y[k], under * family.ONE)
    primal = Fraction(sum(columns[j][0] * x[k] for k, j in enumerate(inside)), below)
    for j in range(n):
        if of_col[j] == "b":
            continue
        reduced = columns[j][0] * family.ONE * under - sum(v * y[place[i]] for i, v in columns[j][2] if i in place)
        assert reduced >= 0 if of_col[j] == "l" else reduced <= 0, "a reduced cost has the wrong sign"
        if of_col[j] == "u":
            primal += columns[j][0] * columns[j][1]
            dual += Fraction(reduced * columns[j][1], under * family.ONE)
    assert primal == dual, "the two objectives differ"
    return primal


def said(number, columns, rows, basis, pivots):
    """The line of a problem, once its basis is proved."""
    # A volume of one is a barrel and a cost is in cents, so 100,000 of these are 1,000 dollars.
    exact = prove(columns, rows, basis) / 100_000
    digest = hashlib.blake2b(f"{exact.numerator}/{exact.denominator}".encode(), digest_size=32).hexdigest()
    scaled = round(abs(exact) * 10**24)
    rounded = f"{'-' if exact < 0 else ''}{scaled // 10**24}.{scaled % 10**24:024d}"
    codes = [CODES.index(s) for s in basis]
    packed = "".join(f"{4 * codes[k] + codes[k + 1]:x}" for k in range(0, len(codes), 2))
    return f"{number} optimal {digest} {rounded} {pivots} {packed}"


def make(number):
    columns, rows = family.case(number)
    return said(number, columns, rows, *propose(columns, rows))


def verify(line):
    """Nothing if the line is what its own basis proves, and otherwise what is wrong."""
    number, _, _, _, pivots, packed = line.split(" ")
    try:
        basis = "".join(CODES[int(two, 16) // 4] + CODES[int(two, 16) % 4] for two in packed)
        again = said(int(number), *family.case(int(number)), basis, pivots)
    except (AssertionError, IndexError) as why:
        return f"problem {number}: {why}"
    return None if again == line else f"problem {number}: its basis proves another line"


if __name__ == "__main__":
    os.nice(10)
    what, file = sys.argv[1:3]
    first, last = (int(a) for a in sys.argv[3:5]) if len(sys.argv) > 3 else (0, family.CASES)
    with multiprocessing.Pool(int(os.environ.get("FORL_JOB_CORES", "4"))) as pool:
        if what == "make":
            with open(file, "x", encoding="ascii") as out:
                out.writelines(line + "\n" for line in pool.imap(make, range(first, last)))
        else:
            with open(file, encoding="ascii") as held:
                lines = held.read().splitlines()[first:last]
            if [line.split(" ")[0] for line in lines] != [str(n) for n in range(first, last)]:
                sys.exit(f"{file}: not one line for each problem")
            wrong = [found for found in pool.imap(verify, lines) if found]
            print(f"{len(lines) - len(wrong)} of {len(lines)} optima are proved")
            if wrong:
                print("\n".join(wrong[:5]), file=sys.stderr)
                sys.exit(8)
