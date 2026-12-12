from tool.runners.python import SubmissionPy

from collections import deque


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        points = {}
        q = deque()
        for line in s.splitlines():
            if "is at" in line:
                point, coords = line.split(" is at ")
                points[point] = [int(c) for c in coords.split(",")]
            elif "from" in line:
                point, rest = line.split(" is ")
                coords, ref = rest.split(" from ")
                coords = coords.split(",")
                q.append(("from", (point, coords, ref)))
            else:
                point, refs = line.split(" is between ")
                ref_a, ref_b = refs.split(" and ")
                q.append(("between", (point, ref_a, ref_b)))

        while q:
            op, rest = q.popleft()
            if op == "from":
                point, coords, ref = rest
                if ref in points:
                    points[point] = [
                        points[ref][0] + int(coords[0]),
                        points[ref][1] + int(coords[1]),
                    ]
                else:
                    q.append((op, (point, coords, ref)))
            else:
                point, ref_a, ref_b = rest
                if ref_a in points and ref_b in points:
                    points[point] = [
                        (points[ref_a][0] + points[ref_b][0]) // 2,
                        (points[ref_a][1] + points[ref_b][1]) // 2,
                    ]
                else:
                    q.append((op, (point, ref_a, ref_b)))

            if "SHOVEL" in points:
                return ",".join(map(str, points["SHOVEL"]))


def test_th_ch():
    """
    Run `python -m pytest ./day-07/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
""".strip()
        )
        == "10185,13797"
    )
