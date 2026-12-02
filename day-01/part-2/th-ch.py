from tool.runners.python import SubmissionPy

from collections import Counter
from math import prod


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        counts = Counter([int(x) for x in s.splitlines()])
        sorted_counts = sorted(counts.items(), key=lambda x: x[1], reverse=False)
        return prod([x[0] for x in sorted_counts[:3]])


def test_th_ch():
    """
    Run `python -m pytest ./day-01/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
""".strip()
        )
        == 193050
    )
