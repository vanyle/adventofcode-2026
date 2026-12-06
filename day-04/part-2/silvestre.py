from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        line = input.replace("\n", "")
        for n in range(1, len(line) + 1):
            if all(len(set(line[i::n]) - {"?"}) <= 1 for i in range(n)):
                return str(n)
        return "None"


def test_silvestre():
    """
    Run `python -m pytest ./day-04/part-1/silvestre.py` to test the submission.
    """
    assert SilvestreSubmission().run("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".strip()) == "16"
