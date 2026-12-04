from tool.runners.python import SubmissionPy


from collections import Counter

class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        positions = {"r": 0, "o": 1, "y": 2, "g": 3, "b": 4, "v": 5}
        pos = 0
        dist = 0
        program = Counter([instr for instr in s])
        remaining = len(s)
        while remaining:
            c, new_pos, d = max([
                (
                    c,
                    positions[c],
                    positions[c] - pos if positions[c] > pos else 6 - (pos - positions[c]),
                ) for c in program.keys()], key=lambda x: x[2])
            dist += d
            pos = new_pos
            program[c] -= 1
            if program[c] == 0:
                del program[c]
            remaining -= 1
        return dist


def test_th_ch():
    """
    Run `python -m pytest ./day-02/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
rybryb
""".strip()
        )
        == 32
    )
