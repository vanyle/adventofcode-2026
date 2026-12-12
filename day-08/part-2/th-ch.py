from tool.runners.python import SubmissionPy

from math import sqrt


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        seed, start, length = s.splitlines()
        seed, start, length = seed[6:], int(start[16:]), int(length[17:])
        start += 100000000000000

        def find_at_position(pos):
            while pos >= len(seed):
                n = int((1+sqrt(1+8*(pos - len(seed))))//2)
                beg_segment = len(seed) + n * (n-1) // 2
                i = pos - beg_segment
                pos = range(n-1, 2*n - 1)[::-1][i]
            return seed[pos]

        return "".join(
            find_at_position(i-1) for i in range(start, start+length)
        )


def test_th_ch():
    """
    Run `python -m pytest ./day-08/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
Seed: abcde
Password start: 60
Password length: 8
""".strip()
        )
        == "edebcaac"
    )
