from tool.runners.python import SubmissionPy

from collections import deque
from functools import cache

# directions each pipe shape connects: (dx, dy)
CONNS = {"|": ((0, -1), (0, 1)), "-": ((-1, 0), (1, 0)),
         "F": ((0, 1), (1, 0)), "7": ((-1, 0), (0, 1)),
         "L": ((0, -1), (1, 0)), "J": ((-1, 0), (0, -1))}
DIRS = ((-1, 0), (1, 0), (0, -1), (0, 1))  # left, right, top, bottom
SHAPE_OF = {frozenset(d): s for s, d in CONNS.items()}
PRINTS = {"|": 2, "-": 3, "F": 5, "7": 7, "L": 11, "J": 13}


def flood(start, nbrs, seen):
    """BFS component of start under nbrs(), in visit order; updates seen."""
    comp, q = [], deque([start])
    seen.add(start)
    while q:
        cur = q.popleft()
        comp.append(cur)
        for nb in nbrs(cur):
            if nb not in seen:
                seen.add(nb)
                q.append(nb)
    return comp


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        grid = [[c for c in line] for line in s.splitlines()]
        h, w = len(grid), len(grid[0])

        def inside(x, y):
            return 0 <= x < w and 0 <= y < h

        def adjacent(p):
            x, y = p
            return ((x + dx, y + dy) for dx, dy in DIRS)

        # 1. fill every cell whose shape is forced, until fixpoint
        while True:
            updated = 0
            for y in range(h):
                for x in range(w):
                    if grid[y][x] != ".":
                        continue
                    must, can = set(), set()
                    for nx, ny in adjacent((x, y)):
                        if not inside(nx, ny):
                            continue
                        c = grid[ny][nx]
                        if c == ".":
                            can.add((nx, ny))
                        elif c in CONNS and (x - nx, y - ny) in CONNS[c]:
                            must.add((nx, ny))
                    points = must if len(must) == 2 else must | can
                    if len(points) == 2:
                        grid[y][x] = SHAPE_OF[frozenset(
                            (px - x, py - y) for px, py in points)]
                        updated += 1
            if not updated:
                break

        # domain of a cell: shapes consistent with its 4 neighbors
        # (neighbor chars aligned with DIRS; None = out of bounds, "." = free)
        @cache
        def get_choices(nbs):
            out = set()
            for sh, conns in CONNS.items():
                for (dx, dy), nb in zip(DIRS, nbs):
                    if nb == ".":
                        continue
                    if ((dx, dy) in conns) != (
                            nb in CONNS and (-dx, -dy) in CONNS[nb]):
                        break
                else:
                    out.add(sh)
            return out

        def choices_at(x, y):
            return get_choices(tuple(
                grid[y + dy][x + dx] if inside(x + dx, y + dy) else None
                for dx, dy in DIRS
            ))

        cells = [(x, y) for y in range(h) for x in range(w) if grid[y][x] == "."]
        cover_target = sum(c != "#" for row in grid for c in row)

        def loop_covers():
            # start the walk on any pipe cell: (0, 0) may be a wall
            x, y = next((x, y) for y in range(h) for x in range(w)
                        if grid[y][x] in CONNS)
            seen = set()
            while (x, y) not in seen:
                seen.add((x, y))
                if grid[y][x] not in CONNS:
                    break
                for dx, dy in CONNS[grid[y][x]]:
                    if (x + dx, y + dy) not in seen:
                        x, y = x + dx, y + dy
                        break
                else:
                    break
            return len(seen) == cover_target

        # 2. the remaining "." cells form independent pockets (4-connected
        # components). Fixed pipes form path segments whose ends dangle into
        # pockets; each pocket filling pairs those "free ends" differently.
        # Choosing one filling per pocket so that all free ends chain into a
        # single cycle solves the grid.
        cellset = set(cells)
        seen_p = set()
        pockets = []
        for c in cells:
            if c not in seen_p:
                pockets.append(flood(c, lambda p: (
                    q for q in adjacent(p) if q in cellset), seen_p))

        # free end = (fixed cell, direction) whose pipe end points into a pocket
        fe_id = {}

        def fe_of(fx, fy, dx, dy):
            key = (fx, fy, dx, dy)
            if key not in fe_id:
                fe_id[key] = len(fe_id)
            return fe_id[key]

        # 3. enumerate every valid filling of each pocket
        def solve_pocket(pocket):
            pset = set(pocket)

            def nbrs(p):
                x, y = p
                return [(x + dx, y + dy) for dx, dy in CONNS[grid[y][x]]
                        if (x + dx, y + dy) in pset
                        and (-dx, -dy) in CONNS[grid[y + dy][x + dx]]]

            dom = {c: choices_at(*c) for c in pocket}
            sols = []

            def bt():
                todo = [c for c in pocket if grid[c[1]][c[0]] == "."]
                if not todo:
                    # split the filling into path pieces; each piece must end
                    # exactly twice on fixed cells (a sub-cycle is invalid)
                    localseen, pieces = set(), []
                    for start in pocket:
                        if start in localseen:
                            continue
                        comp = flood(start, nbrs, localseen)
                        loose = [fe_of(x + dx, y + dy, -dx, -dy)
                                 for x, y in comp
                                 for dx, dy in CONNS[grid[y][x]]
                                 if (x + dx, y + dy) not in pset]
                        if len(loose) != 2:
                            return
                        pieces.append((loose[0], loose[1]))
                    sols.append(({c: grid[c[1]][c[0]] for c in pocket},
                                  tuple(pieces)))
                    return

                if any(not dom[c] for c in pocket):
                    return
                x, y = best = min(todo, key=lambda c: len(dom[c]))
                for sh in sorted(dom[best]):
                    grid[y][x] = sh
                    changed, ok = [], True
                    for nx, ny in adjacent((x, y)):
                        if (nx, ny) in pset and grid[ny][nx] == ".":
                            new = choices_at(nx, ny)
                            if new != dom[(nx, ny)]:
                                changed.append(((nx, ny), dom[(nx, ny)]))
                                dom[(nx, ny)] = new
                                if not new:
                                    ok = False
                                    break
                    if ok:
                        bt()
                    for c2, old in changed:
                        dom[c2] = old
                    grid[y][x] = "."

            bt()
            return sols

        options = []
        for p in pockets:
            sols = solve_pocket(p)
            if not sols:
                raise Exception("no solution for pocket")
            options.append(sols)

        # 4. union-find over free ends; each fixed segment joins its 2 ends
        parent = list(range(len(fe_id)))
        comps = len(fe_id)

        def find(a):
            while parent[a] != a:
                a = parent[a]
            return a

        def union(a, b):
            # returns the absorbed root (for undo), or None if already joined
            nonlocal comps
            ra, rb = find(a), find(b)
            if ra == rb:
                return None
            parent[rb] = ra
            comps -= 1
            return rb

        def undo(rb):
            nonlocal comps
            parent[rb] = rb
            comps += 1

        fixed_seen = set()
        for y in range(h):
            for x in range(w):
                if grid[y][x] not in CONNS or (x, y) in fixed_seen:
                    continue

                def nbrs(p):
                    cx, cy = p
                    return [(cx + dx, cy + dy)
                            for dx, dy in CONNS[grid[cy][cx]]
                            if inside(cx + dx, cy + dy)
                            and grid[cy + dy][cx + dx] in CONNS
                            and (-dx, -dy) in CONNS[grid[cy + dy][cx + dx]]]

                comp = flood((x, y), nbrs, fixed_seen)
                ends = [fe_of(cx, cy, dx, dy)
                        for cx, cy in comp
                        for dx, dy in CONNS[grid[cy][cx]]
                        if inside(cx + dx, cy + dy)
                        and grid[cy + dy][cx + dx] == "."]
                if len(ends) != 2 or union(ends[0], ends[1]) is None:
                    return 0

        unsolved = set(range(len(options)))

        # free ends per pocket, for cache invalidation
        pocket_of = {c: pi for pi, p in enumerate(pockets) for c in p}
        pocket_fes = [[] for _ in options]
        for (fx, fy, dx, dy), fid in fe_id.items():
            pocket_fes[pocket_of[(fx + dx, fy + dy)]].append(fid)

        # viability cache: viable options per pocket, valid while every free
        # end of the pocket keeps the same union-find root (undo restores
        # roots exactly, so caches survive backtracking)
        viable_cache = [None] * len(options)

        def viable_options(pi):
            last = len(unsolved) == 1
            cached = viable_cache[pi]
            if cached is not None:
                viable, roots, c_last, c_comps = cached
                if c_last == last and (not last or c_comps == comps) \
                        and all(find(f) == r for f, r in roots.items()):
                    return viable
            viable, roots = [], {}
            for oi, (_, pieces) in enumerate(options[pi]):
                merges = sum(find(a) != find(b) for a, b in pieces)
                closes = len(pieces) - merges
                if closes == 0 or (closes == 1 and last and comps - merges == 1):
                    viable.append(oi)
            for f in pocket_fes[pi]:
                roots[f] = find(f)
            viable_cache[pi] = (viable, roots, last, comps)
            return viable

        # static: every free-end pair some option of a pocket could connect
        possible_pairs = [
            {tuple(sorted((a, b))) for _, pieces in sols for a, b in pieces}
            for sols in options
        ]

        # 5. pick one option per pocket so all free ends form a single cycle
        def combine():
            if not unsolved:
                return grid if comps == 1 and loop_covers() else None

            # connectivity prune: optimistically merge everything the remaining
            # pockets could still merge; if that cannot reach one component,
            # this branch is dead
            p2 = parent[:]

            def find2(a):
                while p2[a] != a:
                    a = p2[a]
                return a

            for pi in unsolved:
                for a, b in possible_pairs[pi]:
                    ra, rb = find2(a), find2(b)
                    if ra != rb:
                        p2[rb] = ra
            if len({find2(a) for a in range(len(fe_id))}) > 1:
                return None

            # forced propagation: pick the pocket with the fewest viable options
            best = None
            for pi in unsolved:
                viable = viable_options(pi)
                if not viable:
                    return None
                if best is None or len(viable) < len(best[1]):
                    best = (pi, viable)
            pi, viable = best
            unsolved.discard(pi)
            for oi in viable:
                filling, pieces = options[pi][oi]
                for (x, y), sh in filling.items():
                    grid[y][x] = sh
                absorbed = []
                for a, b in pieces:
                    rb = union(a, b)
                    if rb is not None:
                        absorbed.append(rb)
                result = combine()
                if result is not None:
                    return result
                for rb in reversed(absorbed):
                    undo(rb)
                for x, y in filling:
                    grid[y][x] = "."
            unsolved.add(pi)
            return None

        grid = combine()
        if grid is None:
            raise Exception("no solution")

        return sum(
            PRINTS.get(grid[y][x], 0) * (1 + y + x * 1000)
            for x in range(w) for y in range(h)
        )


def test_th_ch():
    """
    Run `python -m pytest ./day-09/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
...#..
......
F...F.
L..7..
......
...#..
""".strip()
        )
        == 662985
    )
