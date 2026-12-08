import re
from collections import deque

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        lines = input.splitlines()
        clues: dict[str, str] = {line.split()[0]: line for line in lines}

        pattern_at = re.compile(r"(\w+) is at (\d+),(\d+)")
        pattern_from = re.compile(r"(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)")
        pattern_between = re.compile(r"(\w+) is between (\w+) and (\w+)")

        known: dict[str, tuple[int, int]] = {}
        to_locate: deque[str] = deque(["SHOVEL"])
        while to_locate:
            current = to_locate.popleft()
            clue = clues[current]
            # process clue, update to_locate and known accordingly
            if match := pattern_at.match(clue):
                name, x, y = match.groups()
                known[name] = (int(x), int(y))
            elif match := pattern_from.match(clue):
                name, dx, dy, ref = match.groups()
                if ref in known:
                    x, y = known[ref]
                    known[name] = (x + int(dx), y + int(dy))
                else:
                    to_locate.appendleft(current)  # re-add current to process later
                    to_locate.appendleft(ref)  # ensure reference is processed first
            elif match := pattern_between.match(clue):
                name, ref1, ref2 = match.groups()
                if ref1 in known and ref2 in known:
                    x1, y1 = known[ref1]
                    x2, y2 = known[ref2]
                    known[name] = ((x1 + x2) // 2, (y1 + y2) // 2)
                else:
                    to_locate.appendleft(current)
                    if ref1 not in known:
                        to_locate.appendleft(ref1)
                    if ref2 not in known:
                        to_locate.appendleft(ref2)

        return f"{known['SHOVEL'][0]},{known['SHOVEL'][1]}"


def test_silvestre():
    """
    Run `python -m pytest ./day-07/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
""".strip()
        )
        == "10185,13797"
    )
