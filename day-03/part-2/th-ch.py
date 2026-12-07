from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        points = set([(x, y) for y, line in enumerate(s.splitlines()) for x, c in enumerate(line) if c == "#"])
        nb_squares = 0
        for x1, y1 in points:
            for x2, y2 in points:
                if x2 < x1 or y2 <= y1 or (x1, y1) == (x2, y2):
                    continue
                dx, dy = x2 - x1, y2 - y1

                dx, dy = -dy, dx
                x3, y3 = x2 + dx, y2 + dy
                if (x3, y3) not in points:
                    continue

                dx, dy = -dy, dx
                x4, y4 = x3 + dx, y3 + dy
                dx, dy = -dy, dx
                if (x4, y4) not in points or (x4+dx, y4+dy) != (x1, y1):
                    continue

                nb_squares += 1

        return nb_squares



def test_th_ch():
    """
    Run `python -m pytest ./day-03/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
.#...
....#
.....
#....
...#.
""".strip()
        )
        == 1
    )
    assert (
        ThChSubmission().run(
            """
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
""".strip()
        )
        == 6
    )
    assert (
        ThChSubmission().run(
            """
#.###
.##.#
##.##
.#.#.
.##.#
""".strip()
        )
        == 5
    )
