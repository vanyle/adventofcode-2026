from collections import Counter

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
        # fast but hacky solution
        pattern_length = len(pattern)
        offset = pattern_length + (pattern_length - 1) * (pattern_length - 1)
        return str(pattern_length * (len(input) - pattern_length) + offset)

        # cleaner but slower
        # counter = Counter(input)
        # total_distance = counter[pattern[0]] * len(pattern) # counting red
        # offset = len(pattern) - 1
        # for char in pattern[-1:0:-1]:
        #     if char not in counter:
        #           offset -= 1
        #     else:
        #         total_distance += offset + (counter[char] - 1) * len(pattern)
        #         offset = len(pattern) - 1
        # return str(total_distance)
                


def test_silvestre():
    """
    Run `python -m pytest ./day-02/part-1/silvestre.py` to test the submission.
    """
    assert SilvestreSubmission().run("rybryb") == "32"
    assert SilvestreSubmission().run("rvvvbg") == "33"
    assert SilvestreSubmission().run("groovyyoyo") == "55"
    assert SilvestreSubmission().run("roygbvroygbvroygbv") == "103"
