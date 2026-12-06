from tool.runners.python import SubmissionPy

import networkx as nx
from sympy import *


class ThChSubmission(SubmissionPy):
    def run(self, s: str, x1: int = 47, y1: int = 30, x2: int = 29, y2: int = 59, x3: int = 56, y3: int = 35, light: int = 2026):
        """
        :param s: input in string format
        :return: solution flag
        """
        G = nx.Graph()
        for line in s.splitlines():
            source, dest = line.split("-")
            for d in dest.split(","):
                G.add_edge(int(source), int(d))

        x = Symbol('x', real=True)
        y = Symbol('y', real=True)

        p1 = len(nx.shortest_path(G, source=1, target=light)) - 1
        p2 = len(nx.shortest_path(G, source=2, target=light)) - 1
        p3 = len(nx.shortest_path(G, source=3, target=light)) - 1

        ec1 = Eq(Abs(x1-x)+Abs(y1-y), p1)
        ec2 = Eq(Abs(x2-x)+Abs(y2-y), p2)
        ec3 = Eq(Abs(x3-x)+Abs(y3-y), p3)

        pw = (piecewise_fold(And(
            ec1.rewrite(Piecewise),
            ec2.rewrite(Piecewise),
            ec3.rewrite(Piecewise),
        )))
        for e,co in pw.args:
            s = solve(e.args)
            if not (s and x in s and y in s and co.subs(s)):
                continue

            is_ok = Abs(x1-s[x])+Abs(y1-s[y]) == p1 and Abs(x2-s[x])+Abs(y2-s[y]) == p2 and Abs(x3-s[x])+Abs(y3-s[y]) == p3
            is_in_bounds = not (s[x] > max(x1,x2,x3) or s[y] > max(y1,y2,y3))
            if is_ok and is_in_bounds:
                return f"{s[x]},{s[y]}"


def test_th_ch():
    """
    Run `python -m pytest ./day-06/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
""".strip(),
        11, 20, 10, 22, 12, 20, light=7
        )
        == "12,22"
    )
