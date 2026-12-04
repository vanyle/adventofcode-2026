from tool.runners.python import SubmissionPy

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
        total_instructions = 0
        for line in input.splitlines():
            for n in range(1, len(line) + 1):
                if self.check_line_and_pattern_length(line, n):
                    total_instructions += n
                    break
        return str(total_instructions)



def test_silvestre():
    """
    Run `python -m pytest ./day-04/part-1/silvestre.py` to test the submission.
    """
    assert SilvestreSubmission().run("rgbrgbrgbr".strip()) == "3"
    assert SilvestreSubmission().run("?vr".strip()) == "2"
    assert SilvestreSubmission().run("o??v???y".strip()) == "5"
    assert SilvestreSubmission().run("??bg?v??".strip()) == "4"
    assert SilvestreSubmission().run("??b?????".strip()) == "1"
    assert SilvestreSubmission().run("???".strip()) == "1"
    assert (
        SilvestreSubmission().run(
            """
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
""".strip()
        )
        == "16"
    )
