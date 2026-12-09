import math

from tool.runners.python import SubmissionPy

OFFSET = 100_000_000_000_000

MAX_S_LENGTH = 10**6

class SilvestreSubmission(SubmissionPy):

    @staticmethod
    def get_char_at_n(s, n: int):
        len_s = len(s)
        def p(x: float) -> float: 
            return (x * (x - 1)) / 2 + len_s + 1

        def quadratic_formula_for_p(x: float) -> float:
            return 0.5 + math.sqrt(0.25 - 2 * (len_s + 1) + 2 * x)

        current = n
        length = len(s)
        while current > length:
            step = int(quadratic_formula_for_p(current))
            offset = current - int(p(step))
            next_ = 2 * step - 1 - offset
            current = next_
        return s[current - 1]

    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        lines = input.splitlines()
        seed = lines[0].split(": ")[1].strip()
        password_start = int(lines[1].split(": ")[1]) + OFFSET
        password_length = int(lines[2].split(": ")[1])
        
        return "".join(self.get_char_at_n(seed, i) for i in range(password_start, password_start + password_length))
    

def test_silvestre_get_char_at_n():
    """
    Run `python -m pytest ./day-08/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission.get_char_at_n("abcde", 60) == "d"
    )
    assert (
        SilvestreSubmission.get_char_at_n("abcde", 61) == "c"
    )
    assert (
        SilvestreSubmission.get_char_at_n("abcde", 60 + OFFSET) == "e"
    )
    assert (
        SilvestreSubmission.get_char_at_n("rvjqnghc", 1239) == "q"
    )
    assert (
        SilvestreSubmission.get_char_at_n("rvjqnghc", 1240) == "r"
    )
    assert (
        SilvestreSubmission.get_char_at_n("rvjqnghc", 1241) == "c"
    )

def test_silvestre():
    """
    Run `python -m pytest ./day-08/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """
Seed: abcde
Password start: 60
Password length: 8
""".strip()
        )
        == "edebcaac"
    )
