from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        acc = 2026
        for line in s.splitlines():
            line = line.split(" if ")
            op = line[0]
            if len(line) == 2:
                c = line[1].split(" ")
                satisfies = acc < int(c[2]) if c[1] == '<' else acc > int(c[2])
                if not satisfies:
                    continue

            op = op.split(" ")[2:]
            a = acc if op[0] == "acc" else int(op[0])
            b = acc if op[2] == "acc" else int(op[2])
            acc = a + b if op[1] == "+" else a - b

        return acc



def test_th_ch():
    """
    Run `python -m pytest ./day-11/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
""".strip()
        )
        == 3545
    )
