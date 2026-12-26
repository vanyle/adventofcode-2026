from tool.runners.python import SubmissionPy


def merge(intervals):
    """Merge overlapping or adjacent intervals to keep the list small."""
    merged = []
    for lo, hi in sorted(intervals):
        if merged and lo <= merged[-1][1] + 1:
            merged[-1] = (merged[-1][0], max(merged[-1][1], hi))
        else:
            merged.append((lo, hi))
    return merged


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        intervals = [(2026, 2026)]
        for line in s.splitlines()[::-1]:
            line = line.split(" if ")
            op = line[0]
            op = op.split(" ")[2:]

            def reverse_interval(interval):
                lo, hi = interval
                # applied branch: transform the interval (before-values that
                # land in [lo, hi]); reflection reverses the endpoints
                if op[1] == "-":
                    k = int(op[0])
                    plo, phi = k - hi, k - lo
                else:
                    k = int(op[2])
                    plo, phi = lo - k, hi - k

                if len(line) == 1:
                    return [(plo, phi)]

                c = line[1].split(" ")
                bound = int(c[2])
                intervals = []
                if c[1] == "<":
                    # applied: before < bound ; unchanged: before >= bound
                    phi = min(phi, bound - 1)
                    if plo <= phi:
                        intervals.append((plo, phi))
                    lo = max(lo, bound)
                    if lo <= hi:
                        intervals.append((lo, hi))
                else:
                    # applied: before > bound ; unchanged: before <= bound
                    plo = max(plo, bound + 1)
                    if plo <= phi:
                        intervals.append((plo, phi))
                    hi = min(hi, bound)
                    if lo <= hi:
                        intervals.append((lo, hi))
                return intervals

            intervals = merge([
                new_intervals
                for interval in intervals
                for new_intervals in reverse_interval(interval)
            ])

        return sum(hi - lo + 1 for lo, hi in intervals)


def test_th_ch():
    """
    Run `python -m pytest ./day-11/part-2/th-ch.py` to test the submission.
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
        == 40
    )
