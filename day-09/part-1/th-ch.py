from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        grid = [[c for c in line] for line in s.splitlines()]
        h, w = len(grid), len(grid[0])

        while True:
            updated = 0
            for y in range(h):
                for x in range(w):
                    if grid[y][x] != ".":
                        continue

                    must = set()
                    can = set()
                    # left: x-1, y
                    if x > 0:
                        if grid[y][x-1] in {"-", "F", "L"}:
                            must.add((x-1, y))
                        elif grid[y][x-1] in {"."}:
                            can.add((x-1, y))
                    # right: x+1, y
                    if x < w - 1:
                        if grid[y][x+1] in {"-", "7", "J"}:
                            must.add((x+1, y))
                        elif grid[y][x+1] in {"."}:
                            can.add((x+1, y))
                    # top: x, y-1
                    if y > 0:
                        if grid[y-1][x] in {"|", "F", "7"}:
                            must.add((x, y-1))
                        elif grid[y-1][x] in {"."}:
                            can.add((x, y-1))
                    # bottom: x, y+1
                    if y < h-1:
                        if grid[y+1][x] in {"|", "L", "J"}:
                            must.add((x, y+1))
                        elif grid[y+1][x] in {"."}:
                            can.add((x, y+1))

                    points = must if len(must) == 2 else must.union(can)
                    if len(points) == 2:
                        if (x-1, y) in points and (x, y-1) in points:
                            grid[y][x] = "J"
                        elif (x+1, y) in points and (x, y-1) in points:
                            grid[y][x] = "L"
                        elif (x-1, y) in points and (x, y+1) in points:
                            grid[y][x] = "7"
                        elif (x+1, y) in points and (x, y+1) in points:
                            grid[y][x] = "F"
                        elif (x-1, y) in points and (x+1, y) in points:
                            grid[y][x] = "-"
                        elif (x, y-1) in points and (x, y+1) in points:
                            grid[y][x] = "|"
                        updated += 1

            # print("\n".join(
            #     "".join(grid[y][x] for x in range(w)) for y in range(h)
            # ))
            if updated == 0:
                break

        prints = {"|": 2, "-": 3, "F": 5, "7": 7, "L": 11, "J": 13}
        return sum(
            prints.get(grid[y][x], 0) * (1 + y + x * 1000)
              for x in range(w) for y in range(h)
        )


def test_th_ch():
    """
    Run `python -m pytest ./day-09/part-1/th-ch.py` to test the submission.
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
        == 290521
    )
