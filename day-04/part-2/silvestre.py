import sys

from tool.runners.python import SubmissionPy

sys.setrecursionlimit(15000)

COLORS = "rgboyv"

class SilvestreSubmission(SubmissionPy):

    @staticmethod
    def check_line_and_pattern_length(line: str, n: int) -> bool:
        constraints: list[None | str] = [None for _ in range(n)]
        for i, c in enumerate(line):
            if c != "?":
                if constraints[i % n] is None:
                    constraints[i % n] = c
                elif constraints[i % n] != c:
                    return False
        return True
    
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        line = input.replace("\n", "")
        for n in range(1, len(line) + 1):
            if self.check_line_and_pattern_length(line, n):
                return str(n)
        return "None"


def test_silvestre():
    """
    Run `python -m pytest ./day-04/part-1/silvestre.py` to test the submission.
    """
    assert SilvestreSubmission().run("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".strip()) == "16"
