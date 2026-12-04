from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        positions = {"r": 0, "o": 1, "y": 2, "g": 3, "b": 4, "v": 5}
        pos = 0
        dist = 0
        for c in s:
            new_pos = positions[c]
            dist += new_pos - pos if new_pos > pos else 6 - (pos - new_pos)
            pos = new_pos
        return dist

def test_th_ch():
    """
    Run `python -m pytest ./day-02/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
obbvb
""".strip()
        )
        == 16
    )
