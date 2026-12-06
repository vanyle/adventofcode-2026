from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        total_instructions = 0
        for line in input.splitlines():
            for n in range(1, len(line) + 1):
                constraints: list[None | str] = [None] * n
                valid = True
                for i, c in enumerate(line):
                    if c != "?":
                        idx = i % n
                        if constraints[idx] is None:
                            constraints[idx] = c
                        elif constraints[idx] != c:
                            valid = False
                            break
                if valid:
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
