from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        lines = input.splitlines()
        seed = lines[0].split(": ")[1].strip()
        password_start = int(lines[1].split(": ")[1])
        password_length = int(lines[2].split(": ")[1])

        s = seed + seed[0] # assuming we need at least one step
        n = 1
        while len(s) < password_start + password_length:
            s += s[2*n:n-1:-1]
            n += 1
        return s[password_start-1:password_start + password_length-1]
        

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
        == "dceacbed"
    )
