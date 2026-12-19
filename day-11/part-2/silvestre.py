import re

from tool.runners.python import SubmissionPy

# match "acc = acc + -359" and "acc = acc + -359 if acc < 2384"
ADD_PATTERN = re.compile(r"acc = acc \+ (-?\d+)( if .+)?")
SUBSTRACT_PATTERN = re.compile(r"acc = (-?\d+) - acc( if .+)?")
# "if acc > 2385" or "if acc < -2385", capture the operand and the operator
CONDITION_PATTERN = re.compile(r"acc ([<>]) (-?\d+)")

class SilvestreSubmission(SubmissionPy):

    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        old: list[tuple[int, int]] = []
        new: list[tuple[int, int]] = [(2026, 2026)]
        for line in input.splitlines()[::-1]:
            # parse line
            condition = None
            add = True
            k = 0
            if match := ADD_PATTERN.match(line):
                k = int(match[1])
                condition = match[2][4:] if match[2] is not None else None
            elif match := SUBSTRACT_PATTERN.match(line):
                add = False
                k = int(match[1])
                condition = match[2][4:] if match[2] is not None else None
            else:
                raise ValueError(f"Unknown operation: {line}")

            # parse condition
            is_greater = None
            op = 0
            if condition is not None:
                match = CONDITION_PATTERN.match(condition)
                if match:
                    is_greater = match[1] == ">"
                    op = int(match[2])
                else:
                    raise ValueError(f"Unknown condition: {condition}")

            # LOGIC HERE
            old = new
            new = []
            for lo, hi in old:
                # preimage of [lo, hi] when the instruction is applied
                nl, nh = (lo - k, hi - k) if add else (k - hi, k - lo)
                if condition is None:
                    new.append((nl, nh))
                    continue
                if is_greater:
                    # applied when x > op, unchanged when x <= op
                    applied = (max(nl, op + 1), nh)
                    unchanged = (lo, min(hi, op))
                else:
                    # applied when x < op, unchanged when x >= op
                    applied = (nl, min(nh, op - 1))
                    unchanged = (max(lo, op), hi)
                for a, b in (applied, unchanged):
                    if a <= b:
                        new.append((a, b))
            new = merge(new)

        return str(sum(hi - lo + 1 for lo, hi in new))


def merge(intervals: list[tuple[int, int]]) -> list[tuple[int, int]]:
    """Merge overlapping or adjacent intervals to keep the set small."""
    merged: list[tuple[int, int]] = []
    for lo, hi in sorted(intervals):
        if merged and lo <= merged[-1][1] + 1:
            merged[-1] = (merged[-1][0], max(merged[-1][1], hi))
        else:
            merged.append((lo, hi))
    return merged


def test_silvestre():
    """
    Run `python -m pytest ./day-11/part-2/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
""".strip()
        )
        == "40"
        #"[412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497, 498, 503, 504, 507]"
    )
