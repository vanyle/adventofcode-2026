from tool.runners.python import SubmissionPy

import networkx as nx


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        G = nx.Graph()
        for line in s.splitlines():
            source, dest = line.split("-")
            for d in dest.split(","):
                G.add_edge(int(source), int(d))

        while G.number_of_nodes() > 1:
            G.remove_nodes_from([
                node for node in G if len(list(G.neighbors(node))) <= 3
            ])

        return list(G.nodes)[0]


def test_th_ch():
    """
    Run `python -m pytest ./day-06/part-1/th-ch.py` to test the submission.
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
""".strip()
        )
        == 6
    )
