from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        seed, start, length = s.splitlines()
        seed, start, length = seed[6:], int(start[16:]), int(length[17:])

        ext = seed
        n = 1
        while len(ext) < start + length:
            ext += ext[n-1:2*n-1][::-1]
            n += 1

        return ext[start-1:start-1+length]


def test_th_ch():
    """
    Run `python -m pytest ./day-08/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
Seed: abcde
Password start: 60
Password length: 8
""".strip()
        )
        == "dceacbed"
    )
