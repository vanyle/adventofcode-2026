from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        lines = input.splitlines()
        trees_list = [(x,y) for y, line in enumerate(lines) for x, char in enumerate(line) if char == "#"]
        max_y = len(lines)
        trees_set = set(trees_list)
        total_squares = 0
        for i, (x1, y1) in enumerate(trees_list):
            for (x2, y2) in trees_list[i+1:]:
                if y2 - y1 != 0:
                    break
                dx = x2 - x1
                if y1 + dx < max_y and (x1, y1 + dx) in trees_set and (x2, y2 + dx) in trees_set:
                    total_squares += 1
                    
        return str(total_squares)

def test_silvestre_1():
    assert (
        SilvestreSubmission().run(
            """
#...#
.....
.....
.....
#...#
""".strip()
        )
        == "1"
    )

def test_silvestre_2():
    assert (
        SilvestreSubmission().run(
            """
.#..#
.....
.....
.#..#
.....
""".strip()
        )
        == "1"
    )

def test_silvestre_3():
    assert (
        SilvestreSubmission().run(
            """
.....
.....
.##..
.##..
.....
""".strip()
        )
        == "1"
    )

def test_silvestre_4():
    assert (
        SilvestreSubmission().run(
            """
#.###
.##.#
##.##
.#.#.
.##.#
""".strip()
        )
        == "1"
    )

def test_silvestre_5():
    assert (
        SilvestreSubmission().run(
            """
#..#
.##.
.##.
#..#
""".strip()
        )
        == "2"
    )

def test_silvestre_6():
    assert (
        SilvestreSubmission().run(
            """
#...#
.....
..#.#
.....
#.#.#
""".strip()
        )
        == "2"
    )

def test_silvestre_7():
    assert (
        SilvestreSubmission().run(
            """
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
""".strip()
        )
        == "2"
    )

def test_silvestre_8():
    assert (
        SilvestreSubmission().run(
            """
.##..
.##.#
.....
#.##.
..##.
""".strip()
        )
        == "2"
    )

def test_silvestre_9():
    assert (
        SilvestreSubmission().run(
            """
#.#.#
.....
#.#.#
.....
#.#.#
""".strip()
        )
        == "5"
    )

def test_silvestre_10():
    assert (
        SilvestreSubmission().run(
            """
#####
#####
#####
#####
#####
""".strip()
        )
        == "30"
    )