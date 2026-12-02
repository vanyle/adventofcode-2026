from tool.runners.python import SubmissionPy

pattern = "roygbv"

def extract_distances(pattern: str) -> dict[tuple[str, str], int]:
    distances = {}
    for i, c1 in enumerate(pattern):
        for j, c2 in enumerate(pattern):
                distances[(c1, c2)] = (j - i) % len(pattern) if i != j else len(pattern)
    return distances

distances = extract_distances(pattern)

class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        current = pattern[0]
        total_distance = 0
        for instruction in input:
            total_distance += distances[(current, instruction)]
            current = instruction
        return str(total_distance)


def test_silvestre():
    """
    Run `python -m pytest ./day-02/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """
""".strip()
        )
        == None
    )
