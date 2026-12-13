from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        # Your code goes here
        pass


def test_silvestre():
    """
    Run `python -m pytest ./day-10/part-2/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """
""".strip()
        )
        == None
    )
