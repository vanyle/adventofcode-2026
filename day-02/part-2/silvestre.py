from collections import Counter

from tool.runners.python import SubmissionPy

pattern = "roygbv"

# def extract_distances(pattern: str) -> dict[tuple[str, str], int]:
#     distances = {}
#     for i, c1 in enumerate(pattern):
#         for j, c2 in enumerate(pattern):
#                 distances[(c1, c2)] = (j - i) % len(pattern) if i != j else len(pattern)
#     return distances

# distances = extract_distances(pattern)

class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        # counter = Counter(input)
        # total_distance = len(pattern) # initial distance for the first character
        # current = pattern[0]
        # while True:
        #     total_distance += (counter[current]- 1) * distances[(current, current)]
        #     counter.pop(current)
        #     if not counter:
        #         break
        #     next_char = max(counter, key=lambda c: distances[(current, c)])
        #     total_distance += distances[(current, next_char)]
        #     current = next_char
        # return str(total_distance)
        pattern_length = len(pattern)
        offset = pattern_length + (pattern_length - 1) * (pattern_length - 1)
        return str(pattern_length * (len(input) - pattern_length) + offset)
                


def test_silvestre():
    """
    Run `python -m pytest ./day-02/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """rybryb
""".strip()
        )
        == "32"
    )
