from collections import Counter
from functools import reduce

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        counter = Counter(input.split("\n"))

        least_commons = counter.most_common()[-3:]

        return str(reduce(lambda acc, x: acc * int(x[0]), least_commons, 1))


def test_silvestre():
    """
    Run `python -m pytest ./day-01/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """
""".strip()
        )
        == None
    )
