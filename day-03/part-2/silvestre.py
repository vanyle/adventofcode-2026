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
        # square are given by (x, y), (x + a - b, y + b), (x - b, y + a - b), (x + a - 2 * b, y + a)
        # a is what the square size used to be in part one, b is the "rotation offset"
        # Given 2 successive trees, i.e. (x1, y1) = (x, y) and (x2, y2) = (x + a - b, y + b).
        # Hence, y2 - y1 = b, x2 - x1 + b = a.
        # We can prune any case where x - b < 0, as it will be out of grid.
        # Additionally, we require a > b to ensure a valid square rotation.
        total_squares = 0
        for i, (x1, y1) in enumerate(trees_list):
            for (x2, y2) in trees_list[i+1:]:
                if x2 < x1:
                    continue
                b = y2 - y1
                if x1 - b < 0:
                    break
                a = x2 - x1 + b
                if a > b and y1 + a < max_y and (x1 - b, y1 + a -b) in trees_set and (x2 - b, y1 + a) in trees_set:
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
.#...
....#
.....
#....
...#.
""".strip()
        )
        == "1"
    )

def test_silvestre_3():
    assert (
        SilvestreSubmission().run(
            """
..#..
.....
#...#
.....
..#..
""".strip()
        )
        == "1"
    )

def test_silvestre_4():
    assert (
        SilvestreSubmission().run(
            """
....#..
.......
#......
.......
......#
.......
..#....
""".strip()
        )
        == "1"
    )

def test_silvestre_5():
    assert (
        SilvestreSubmission().run(
            """
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
""".strip()
        )
        == "6"
    )

def test_silvestre_6():
    assert (
        SilvestreSubmission().run(
            """
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
""".strip()
        )
        == "6"
    )

def test_silvestre_7():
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
        == "5"
    )

def test_silvestre_8():
    assert (
        SilvestreSubmission().run(
            """
#######
#######
#######
#######
#######
#######
#######
""".strip()
        )
        == "196"
    )
