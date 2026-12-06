from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        points = set([(x,y) for y, line in enumerate(s.splitlines()) for x, c in enumerate(line) if c == "#"])
        nb_squares = 0
        for x, y in points:
            same_line = [(x2, y2) for x2, y2 in points if y2 == y and x2 > x]
            for x2, _ in same_line:
                side = x2 - x
                if (x, y+side) in points and (x2, y+side) in points:
                    nb_squares += 1
        return nb_squares


def test_th_ch():
    """
    Run `python -m pytest ./day-03/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
.##..
.##.#
.....
#.##.
..##.
""".strip()
        )
        == 2
    )
    assert (
        ThChSubmission().run(
            """
#####
#####
#####
#####
#####
""".strip()
        )
        == 30
    )
