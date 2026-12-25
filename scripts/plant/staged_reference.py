#!/usr/bin/env python3
"""The second calculation of a column of any kind, row by row (RC-33.67). It is a module: light_column_reference.py and gas_plant_reference.py run on it.

Rows count from the top. Unknown are each row's temperature, the vapor that leaves it, and what a caller leaves open: a feed's amount or the reflux. Inside,
volatilities follow the temperature, each substance's balance is solved exactly, and Newton's method closes all rows at once. Outside, the equation of state
renews volatilities, their slopes and the substances' partial heats, until nothing moves any more.

What rises from row j is part * K * x plus (1 - part) times what comes to it as vapor, from below and with a feed.
"""
import numpy as np


class Tower:
    """`mix` says what the substances do: names, kg_mol, tc, pc, w, and partials(t, p, x, liquid) with the logarithm of each fugacity coefficient, its slope
    with temperature, each substance's partial heat in J/mol and the compressibility. `feeds` are (row, vapor mol/s, liquid mol/s, W). `part` is one number for each
    row, or one for all. `cold` makes row 0 a condenser: {"kelvin": K} condenses everything and leaves it that cold, {"boiling": True} leaves it boiling,
    {"leaves": kg/s} leaves that much vapor in equilibrium with its liquid. `down` is the part of the condenser's liquid that runs down. `close` is a limit
    that the last row's heat has to reach. `chill` is {row: K}: a side cooler hands the row's liquid on at that temperature. `free` are (what, limit): what
    is ("feed", its number) or ("reflux",), the latter in moles for each mole of liquid drawn.

    Limits: ("condensed kg", kg/s of all liquid that the condenser makes), ("in bottoms", [substances], their part of the last row's liquid in moles),
    ("in vapor", [substances], part) of the vapor from row 0, ("in drawn", [substances], part) of the condenser's liquid, and for `close` alone
    ("last at", K), the last row's temperature."""

    def __init__(self, mix, pascal, feeds, part=1.0, down=1.0, cold=None, close=None, chill=None, free=()):
        self.mix, self.p, self.n = mix, np.asarray(pascal, float), len(pascal)
        self.feeds, self.free = feeds, list(free)
        self.e = np.broadcast_to(np.asarray(part, float), (self.n,))
        self.down, self.cold, self.close, self.chill = down, cold, close, chill or {}
        self.dry = cold is not None and "leaves" not in cold
        self.scale = sum((f[1] + f[2]).sum() for f in feeds) * 1e4

    def loads(self, w):
        """Feeds, their vapor and heat, and the parts that run down, for the logarithms `w` (many, unknowns) of what is free."""
        many, n, c = w.shape[:-1], self.n, len(self.mix.names)
        F, G, H = np.zeros(many + (n, c)), np.zeros(many + (n, c)), np.zeros(many + (n,))
        size = [np.ones(many)] * len(self.feeds)
        d = np.ones(many + (n,))
        d[..., 0] = self.down
        for i, (what, _) in enumerate(self.free):
            value = np.exp(w[..., i])
            if what[0] == "feed":
                size[what[1]] = value
            else:
                d[..., 0] = value / (1 + value)
        for factor, (row, vapor, liquid, watts) in zip(size, self.feeds):
            F[..., row, :] += factor[..., None] * (vapor + liquid)
            G[..., row, :] += factor[..., None] * vapor
            H[..., row] += factor * watts
        return F, G, H, d

    def substances(self, t, v, model, loads):
        """Liquid that leaves each row and vapor that rises from it, substance by substance, for temperatures and vapor flows (many, rows)."""
        k0, slope, t0 = model[:3]
        F, G, _, d = loads
        k = k0 * np.exp(slope * (t[..., None] - t0[:, None]) * (t0[:, None] / t[..., None]))
        if self.dry:
            v = v.copy()
            v[..., 0] = 0.0
        many, n = v.shape[:-1], self.n
        L, run, fed = np.zeros(many + (n,)), np.zeros(many), F.sum(-1)
        for j in range(n):
            run = run + fed[..., j] - v[..., j] + (v[..., j + 1] if j + 1 < n else 0.0)
            L[..., j] = run
            run = run * d[..., j]
        s = (self.e * v / L)[..., None] * k
        p, q = np.zeros(many + F.shape[-1:]), np.zeros(many + F.shape[-1:])
        ps, qs, gs, hs = [], [], [], []
        for j in range(n):
            stay = 1 - q
            below = 1 + stay * s[..., j, :]
            g = h = 0.0
            if self.e[j] < 1:
                under = (v[..., j + 1] if j + 1 < n else 0.0) + G[..., j, :].sum(-1)
                g = ((1 - self.e[j]) * v[..., j] / under)[..., None]
                h = g * G[..., j, :]
            p, q = (p + F[..., j, :] - stay * h) / below, (1 - stay * g) / below
            ps.append(p)
            qs.append(q)
            gs.append(g)
            hs.append(h)
            p, q = p * d[..., j, None], q * d[..., j, None]
        up = np.zeros(many + F.shape[-1:])
        ls, vs = [None] * n, [None] * n
        for j in range(n - 1, -1, -1):
            ls[j] = ps[j] + qs[j] * up
            up = s[..., j, :] * ls[j] + gs[j] * up + hs[j]
            vs[j] = up
        return np.stack(ls, -2), np.stack(vs, -2), L, k

    def miss(self, limit, ls, vs):
        kind, *rest = limit
        if kind == "condensed kg":
            return np.log((ls[..., 0, :] @ self.mix.kg_mol) / rest[0])
        which = {"in bottoms": ls[..., -1, :], "in vapor": vs[..., 0, :], "in drawn": ls[..., 0, :]}[kind]
        return np.log(which[..., rest[0]].sum(-1) / which.sum(-1) / rest[1])

    def misses(self, u, model):
        """By how much each row's sum of moles and heat and each limit is missed."""
        n = self.n
        t, v = u[..., :n], np.exp(u[..., n:2 * n])
        loads = self.loads(u[..., 2 * n:])
        d = loads[3]
        t0, hl, cl, hv, cv, hc = model[2:]
        ls, vs, L, k = self.substances(t, v, model, loads)
        warm = (t - t0)[..., None]
        jl, jv = (ls * (hl + cl * warm)).sum(-1), (vs * (hv + cv * warm)).sum(-1)
        heat = loads[2] - jl - jv
        self.taken = {}
        for row in self.chill:
            handed = (ls[..., row, :] * hc[row]).sum(-1)
            self.taken[row] = d[..., row] * (jl[..., row] - handed)
            jl[..., row] = handed
        heat[..., 1:] += (d * jl)[..., :-1]
        heat[..., :-1] += jv[..., 1:]
        self.last = heat
        heat = heat / self.scale
        with np.errstate(invalid="ignore", divide="ignore"):
            sums = np.log(ls.sum(-1) / np.where(L > 0, L, np.nan))
            if self.cold is not None:
                if "kelvin" in self.cold:
                    sums[..., 0] = (t[..., 0] - self.cold["kelvin"]) / 100
                elif self.dry:
                    sums[..., 0] = np.log((k[..., 0, :] * ls[..., 0, :]).sum(-1) / ls[..., 0, :].sum(-1))
                heat[..., 0] = u[..., n] if self.dry else np.log((vs[..., 0, :] @ self.mix.kg_mol) / self.cold["leaves"])
            if self.close is not None:
                at = self.close[0] == "last at"
                heat[..., -1] = (t[..., -1] - self.close[1]) / 100 if at else self.miss(self.close, ls, vs)
            more = [self.miss(limit, ls, vs)[..., None] for _, limit in self.free]
        return np.concatenate([sums, heat, *more], -1)

    def model(self, t, x, y):
        """The equation of state's lines at these temperatures and compositions. The heats' slopes are differences over 1 K."""
        mix = self.mix
        a, da, hl, _ = mix.partials(t, self.p, x, True)
        b, db, hv, _ = mix.partials(t, self.p, y, False)
        rise = lambda shares, liquid: mix.partials(t + 0.5, self.p, shares, liquid)[2] - mix.partials(t - 0.5, self.p, shares, liquid)[2]
        cold = {row: mix.partials([kelvin], [self.p[row]], x[row][None], True)[2][0] for row, kelvin in self.chill.items()}
        return np.exp(a - b), da - db, t, hl, rise(x, True), hv, rise(y, False), cold

    def shares(self, ls, vs, k):
        x, y = ls / ls.sum(1)[:, None], vs / np.maximum(vs.sum(1), 1e-300)[:, None]
        if self.dry:  # the first bubble
            y[0] = k[0] * x[0] / (k[0] * x[0]).sum()
        return x, y

    def run(self, t, v, x=None, y=None, w=None, within=1e-10):
        """`t`, `v`, `w` are first values for temperatures, vapor flows in mol/s and what is free; `x` and `y` the rows' shares, if they are known."""
        mix, n = self.mix, self.n
        w = np.log(np.asarray(w if w is not None else [1.0] * len(self.free), float))
        u = np.concatenate([np.asarray(t, float), np.log(np.maximum(v, 1e-12)), w])
        if self.dry:
            u[n] = 0.0
        if x is None:  # what the substances do at these temperatures and flows, before either may move
            none = np.zeros((n, len(mix.names)))
            k0 = mix.pc / self.p[:, None] * np.exp(5.373 * (1 + mix.w) * (1 - mix.tc / u[:n, None]))
            for _ in range(6):
                ls, vs = self.substances(u[:n], np.exp(u[n:2 * n]), (k0, none, u[:n]), self.loads(u[2 * n:]))[:2]
                x, y = ls / ls.sum(1)[:, None], vs / np.maximum(vs.sum(1), 1e-300)[:, None]
                if self.dry:
                    y[0] = x[0]
                k0 = np.exp(mix.partials(u[:n], self.p, x, True)[0] - mix.partials(u[:n], self.p, y, False)[0])
        h = np.concatenate([np.full(n, 1e-4), np.full(len(u) - n, 1e-6)])
        for turn in range(1, 101):
            model, start = self.model(u[:n].copy(), x, y), u.copy()
            for _ in range(40):
                f = self.misses(u, model)
                if np.abs(f).max() < 1e-12:
                    break
                slopes = (self.misses(u + np.diag(h), model) - self.misses(u - np.diag(h), model)).T / (2 * h)
                try:
                    move = np.linalg.solve(slopes, -f)
                except np.linalg.LinAlgError as error:
                    raise ArithmeticError("the column did not settle") from error
                cap = min(1.0, 20.0 / np.abs(move[:n]).max(), 0.7 / np.abs(move[n:]).max())
                for _ in range(20):
                    new = self.misses(u + cap * move, model)
                    if np.isfinite(new).all() and np.linalg.norm(new) < (1 + 1e-9) * np.linalg.norm(f):
                        break
                    cap /= 2
                u = u + cap * move
            ls, vs, _, k = self.substances(u[:n], np.exp(u[n:2 * n]), model, self.loads(u[2 * n:]))
            old, (x, y) = (x, y), self.shares(ls, vs, k)
            change = max(np.abs(u - start).max(), np.abs(x - old[0]).max(), np.abs(y - old[1]).max())
            if change < within:
                if np.abs(self.misses(u, model)).max() > 1e-9:
                    raise ArithmeticError("the column did not settle")
                if (ls < 0).any() or (vs[int(self.dry):] < 0).any():
                    raise ArithmeticError("a stage runs dry")
                self.t, self.l, self.v, self.x, self.y, self.w, self.turns = u[:n], ls, vs, x, y, np.exp(u[2 * n:]), turn
                loads = self.loads(u[2 * n:])
                # What the feeds bring, the heat that each row needs from outside, W, and the liquid that the condenser lets go.
                self.fed, self.given, self.drawn = loads[0], -self.last, (1 - loads[3][0]) * ls[0]
                return self
        raise ArithmeticError("the column did not settle")
