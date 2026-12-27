from tool.runners.python import SubmissionPy

from collections import deque
import heapq


class ThChSubmission(SubmissionPy):
    def run(self, s: str, recursions=8):
        """
        :param s: input in string format
        :param recursions: expansion rounds beyond level 0 (the mundane grids);
                           the expected answer sits one round beyond `recursions`
        :return: solution flag
        """
        rooms = s.split("\n\n\n")
        models = {}
        munds = {}
        for room in rooms:
            r = room.split("\n\n")
            name = r[0][6:-2]
            models[name] = [list(line) for line in r[1].splitlines()]
            munds[name] = r[2].splitlines()

        # sides: 0 = left, 1 = right, 2 = top, 3 = bottom
        OPP = [1, 0, 3, 2]                          # opposite side
        DELTA = [(-1, 0), (1, 0), (0, -1), (0, 1)]  # step direction out of each side
        m = len(munds["T"])
        mid = m // 2
        # every room has floor on its border only at the 4 mid-side doors (asserted below)
        DOORS = [(0, mid), (m - 1, mid), (mid, 0), (mid, m - 1)]

        for name in models:
            mun = munds[name]
            border = {
                (x, y)
                for y in range(len(mun))
                for x in range(len(mun[y]))
                if mun[y][x] == "." and (x == 0 or x == len(mun[y]) - 1 or y == 0 or y == len(mun) - 1)
            }
            assert border == set(DOORS), f"room {name}: border floor outside the 4 doors: {sorted(border)}"

        def bfs(mun, src, dst):
            q = deque([(src, 0)])
            seen = {src}
            while q:
                (x, y), dist = q.popleft()
                if (x, y) == dst:
                    return dist
                for dx, dy in DELTA:
                    nx_, ny_ = x + dx, y + dy
                    if 0 <= nx_ < len(mun[0]) and 0 <= ny_ < len(mun) and mun[ny_][nx_] == "." and (nx_, ny_) not in seen:
                        seen.add((nx_, ny_))
                        q.append(((nx_, ny_), dist + 1))
            return None

        # M[name][a][b] = shortest distance between any floor cell on side a and any floor
        # cell on side b of room name's region at the current level (None = unreachable).
        # Level 0: the region is the mundane grid, whose only border floor cells are the doors.
        M = {}
        for name in models:
            mat = [[0] * 4 for _ in range(4)]
            for a in range(4):
                for b in range(4):
                    if a != b:
                        mat[a][b] = bfs(munds[name], DOORS[a], DOORS[b])
            M[name] = mat

        d = len(models["T"])

        def expand(Mk, name):
            """One expansion round: M_{k+1}(name) from the children's M_k.

            Region(name, k+1) is the d x d tiling of child regions given by name's recursive
            grid. Dijkstra over nodes (child cell, side), meaning "inside this child, at this
            side":
            - traverse a child from side s to side s' costs Mk[child][s][s'];
            - step across a seam out of side s into the adjacent child costs 1 (one cell step
              between the two touching border cells) and lands on the neighbor's opposite side.
            M_{k+1}(name)[a][b] = min distance
            from any (child on the parent's side a, side a)
            to any (child on the parent's side b, side b).
            """
            deploy = models[name]

            def child(i, j):
                return deploy[j][i]

            def on_side(i, j, s):
                return (s == 0 and i == 0) or (s == 1 and i == d - 1) or (s == 2 and j == 0) or (s == 3 and j == d - 1)

            def neighbors(node):
                i, j, s = node
                mat = Mk[child(i, j)]
                for b in range(4):
                    if b != s and mat[s][b] is not None:
                        yield (i, j, b), mat[s][b]
                di, dj = DELTA[s]
                ni, nj = i + di, j + dj
                if 0 <= ni < d and 0 <= nj < d:
                    yield (ni, nj, OPP[s]), 1

            Mkplus1 = [[0] * 4 for _ in range(4)]
            for a in range(4):
                starts = [(i, j, a) for i in range(d) for j in range(d) if on_side(i, j, a)]
                dist = {n: 0 for n in starts}
                heap = [(0, n) for n in starts]
                heapq.heapify(heap)
                while heap:
                    dd, node = heapq.heappop(heap)
                    if dd > dist.get(node, float("inf")):
                        continue
                    for nb, w in neighbors(node):
                        nd = dd + w
                        if nd < dist.get(nb, float("inf")):
                            dist[nb] = nd
                            heapq.heappush(heap, (nd, nb))
                for b in range(4):
                    if a == b:
                        continue
                    best = None
                    for i in range(d):
                        for j in range(d):
                            if on_side(i, j, b):
                                v = dist.get((i, j, b))
                                if v is not None and (best is None or v < best):
                                    best = v
                    Mkplus1[a][b] = best
            return Mkplus1

        # expand all rooms, recursions + 1 rounds in a row (level 0 = the mundane grids)
        for _ in range(recursions + 1):
            new_M = {}
            for name in M:
                new_M[name] = expand(M, name)
            M = new_M

        return M["T"][0][1]


def test_th_ch():
    """
    Run `python -m pytest ./day-12/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
""".strip()
        )
        == 19472200
    )
