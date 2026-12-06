from collections import defaultdict

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        adjacency: defaultdict[str, set[str]] = defaultdict(set)
        for line in input.splitlines():
            start, ends = line.split("-")
            ends = ends.split(",")
            adjacency[start].update(ends)
            for c in ends:
                adjacency[c].add(start)

        degrees = {node: len(neighbors) for node, neighbors in adjacency.items()} 
        remaining = set(adjacency.keys())
        while len(remaining) > 1:
            to_remove = {node for node in remaining if degrees[node] < 4}
            remaining -= to_remove
            for node in to_remove:
                for neighbor in adjacency[node]:
                    degrees[neighbor] -= 1


        return remaining.pop()



def test_silvestre():
    """
    Run `python -m pytest ./day-06/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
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
        == "6"
    )
