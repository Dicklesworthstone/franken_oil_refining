"""Exact convex quadratic proxy fitting on a feasible physical circulation.

A charge arc with coefficients (a,b) has half-gradient a*flow-b. Other arcs
carry inventory, supply or balance constraints with zero objective. The output
has exact rational flows and a residual-network optimality certificate.
"""
from fractions import Fraction


def linear_solve(matrix, rhs):
    """Solve a grounded, positive-definite graph Laplacian using rational elimination."""
    a = [row[:] + [value] for row, value in zip(matrix, rhs)]
    n = len(a)
    for k in range(n):
        for i in range(k + 1, n):
            if not a[i][k]:
                continue
            factor = a[i][k] / a[k][k]
            for j in range(k + 1, n + 1):
                a[i][j] -= factor * a[k][j]
    result = [Fraction(0)] * n
    for i in reversed(range(n)):
        result[i] = (a[i][-1] - sum(a[i][j]*result[j] for j in range(i+1, n))) / a[i][i]
    return result


def forest(nodes, links):
    """Partition an undirected graph, retaining one oriented tree per component."""
    adj = {v: [] for v in nodes}
    for i, source, target in links:
        adj[source].append((target, i, 1))
        adj[target].append((source, i, -1))
    component, branches = {}, []
    for node in nodes:
        if node in component:
            continue
        component[node] = node
        queue = [node]
        for u in queue:
            for v, arc, direction in adj[u]:
                if v not in component:
                    component[v] = node
                    queue.append(v)
                    branches.append((v, u, arc, direction))
    return component, branches


def free_direction(graph, caps, costs):
    """Minimize on the affine face obtained by holding every active bound fixed."""
    zero, weighted = [], []
    for arc in range(0, len(caps), 2):
        if caps[arc] and caps[arc + 1]:
            nodes = (arc, graph.ends[arc + 1], graph.ends[arc])
            (weighted if arc in costs else zero).append(nodes)
    if not weighted:
        return {}
    comp, branches = forest(graph.adj, zero)
    links = [(arc, comp[u], comp[v]) for arc, u, v in weighted]
    roots, _ = forest(dict.fromkeys(comp.values()), links)
    # Equal potentials within free zero-cost components. Ground one potential
    # per connected component of the remaining positive-curvature graph.
    ids = {v: i for i, v in enumerate(v for v, r in roots.items() if v != r)}
    n = len(ids)
    matrix = [[Fraction(0)] * n for _ in ids]
    rhs = [Fraction(0)] * n
    gradients = {}
    for arc, u, v in links:
        a, b = costs[arc]
        grad = a * graph.value(caps, arc) - b
        gradients[arc] = grad
        if u == v:
            continue
        for node, other, sign in ((u, v, 1), (v, u, -1)):
            if node in ids:
                i = ids[node]
                matrix[i][i] += 1 / a
                rhs[i] += sign * grad / a
                if other in ids:
                    matrix[i][ids[other]] -= 1 / a
    values = linear_solve(matrix, rhs)
    potential = {v: values[i] for v, i in ids.items()}
    direction = {}
    balance = dict.fromkeys(graph.adj, Fraction(0))
    for arc, source, target in weighted:
        change = (potential.get(comp[source], 0) - potential.get(comp[target], 0) - gradients[arc]) / costs[arc][0]
        direction[arc] = change
        balance[source] -= change
        balance[target] += change
    # Route the remaining imbalances through the free zero-cost forest.
    for child, parent, arc, orientation in reversed(branches):
        direction[arc] = -orientation * balance[child]
        balance[parent] += balance[child]
    return direction


def minimize_face(graph, caps, costs):
    while True:
        direction = free_direction(graph, caps, costs)
        step = Fraction(1)
        for arc, change in direction.items():
            if change:
                available = caps[arc if change > 0 else arc + 1]
                step = min(step, available / abs(change))
        for arc, change in direction.items():
            caps[arc] -= step * change
            caps[arc + 1] += step * change
        if step == 1:
            return
        # A new bound is now active. No previously active bound moved.


def descending_cycle(graph, caps, costs):
    # Bellman-Ford with a zero-cost source reaching every vertex. No negative
    # residual cycle is necessary and sufficient for a global convex optimum.
    potential = dict.fromkeys(graph.adj, Fraction(0))
    slope = [Fraction(0)] * len(caps)
    for arc, (a, b) in costs.items():
        slope[arc] = a * graph.value(caps, arc) - b
        slope[arc + 1] = -slope[arc]
    parent = {}
    for _ in graph.adj:
        end = None
        for arc, capacity in enumerate(caps):
            if not capacity:
                continue
            u, v = graph.ends[arc ^ 1], graph.ends[arc]
            value = potential[u] + slope[arc]
            if value < potential[v]:
                potential[v], parent[v], end = value, arc, v
        if end is None:
            return [], slope
    for _ in graph.adj:
        end = graph.ends[parent[end] ^ 1]
    start, cycle = end, []
    while True:
        arc = parent[end]
        cycle.append(arc)
        end = graph.ends[arc ^ 1]
        if end == start:
            return cycle, slope


def fit(graph, caps, costs):
    """Find a feasible optimum, keeping the unmodified network for range queries."""
    out = caps.copy()
    while True:
        minimize_face(graph, out, costs)
        cycle, gradient = descending_cycle(graph, out, costs)
        if not cycle:
            return out
        curvature = sum(costs[arc & ~1][0] for arc in cycle if (arc & ~1) in costs)
        step = min(-sum(gradient[a] for a in cycle) / curvature, *(out[a] for a in cycle))
        for arc in cycle:
            out[arc] -= step
            out[arc ^ 1] += step
        # Cost strictly decreases before each return to a face minimum. There
        # are finitely many bound faces, so an optimal face cannot recur.
