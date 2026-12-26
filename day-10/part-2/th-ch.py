from tool.runners.python import SubmissionPy

from collections import deque
from heapq import heappop, heappush
from math import prod

MOVES = [(-1, 0), (1, 0), (0, -1), (0, 1)]


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        return prod(get_path(region) for region in s.split("\n\n"))


def get_path(region):
    """Minimum number of simultaneous moves to park every robot on a shelter.

    All robots move in the same direction at each step; a robot blocked by a
    wall stays put. Robots do not block each other.
    """
    grid = [list(line) for line in region.splitlines()]
    w, h = len(grid[0]), len(grid)
    robots = [(x, y) for y in range(h) for x in range(w) if grid[y][x] == "@"]
    shelters = {(x, y) for y in range(h) for x in range(w) if grid[y][x] == "S"}
    if not robots:
        return 0

    # One automaton per robot over its reachable cells: nexts[i][d] is the
    # index of the cell reached by moving in direction d (itself when blocked).
    autos = []
    for start in robots:
        cells = [start]
        index = {start: 0}
        i = 0
        while i < len(cells):
            x, y = cells[i]
            for dx, dy in MOVES:
                nx, ny = x + dx, y + dy
                if (
                    0 <= nx < w
                    and 0 <= ny < h
                    and grid[ny][nx] != "#"
                    and (nx, ny) not in index
                ):
                    index[(nx, ny)] = len(cells)
                    cells.append((nx, ny))
            i += 1
        nexts = [
            [
                index[(x + dx, y + dy)]
                if 0 <= x + dx < w
                and 0 <= y + dy < h
                and grid[y + dy][x + dx] != "#"
                else i
                for dx, dy in MOVES
            ]
            for i, (x, y) in enumerate(cells)
        ]
        autos.append((nexts, [cell in shelters for cell in cells]))

    # Exact lockstep distance for every pair of robots, combined into an
    # admissible A* heuristic: h(state) = max over pairs of the number of
    # steps needed to park both robots of the pair on shelters.
    n = len(autos)
    pairs = [
        (i, j, pair_dist(autos[i], autos[j]))
        for i in range(n)
        for j in range(i if n == 1 else i + 1, n)
    ]

    def heuristic(state):
        return max(
            dist[state[i] * len(autos[j][0]) + state[j]] for i, j, dist in pairs
        )

    start = (0,) * n
    best = {start: 0}
    heap = [(heuristic(start), 0, start)]
    while heap:
        _, g, state = heappop(heap)
        if best[state] < g:
            continue
        if heuristic(state) == 0:
            return g
        for d in range(4):
            ns = tuple(autos[i][0][state[i]][d] for i in range(n))
            if ns in best and best[ns] <= g + 1:
                continue
            best[ns] = g + 1
            heappush(heap, (g + 1 + heuristic(ns), g + 1, ns))
    raise ValueError("no solution")


def pair_dist(a, b):
    """Reverse BFS on the product of two robot automata.

    Returns a flat list where dist[x * lb + y] is the minimum number of
    simultaneous moves to get robot a in cell x and robot b in cell y both
    onto shelters.
    """
    nexts_a, on_goal_a = a
    nexts_b, on_goal_b = b
    la, lb = len(nexts_a), len(nexts_b)
    # rev[d][nx] = indices of cells that move to nx in direction d
    rev_a = [[[] for _ in range(la)] for _ in range(4)]
    rev_b = [[[] for _ in range(lb)] for _ in range(4)]
    for px in range(la):
        for d in range(4):
            rev_a[d][nexts_a[px][d]].append(px)
    for py in range(lb):
        for d in range(4):
            rev_b[d][nexts_b[py][d]].append(py)

    inf = la * lb + 1
    dist = [inf] * (la * lb)
    queue = deque()
    for x in range(la):
        if on_goal_a[x]:
            base = x * lb
            for y in range(lb):
                if on_goal_b[y]:
                    dist[base + y] = 0
                    queue.append(base + y)
    while queue:
        p = queue.popleft()
        x, y = divmod(p, lb)
        nd = dist[p] + 1
        for d in range(4):
            for px in rev_a[d][x]:
                base = px * lb
                for py in rev_b[d][y]:
                    q = base + py
                    if dist[q] == inf:
                        dist[q] = nd
                        queue.append(q)
    return dist


def test_th_ch():
    """
    Run `python -m pytest ./day-10/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
""".strip()
        )
        == 11424
    )
