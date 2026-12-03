from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        lines = input.splitlines()
        max_y, max_x = len(lines), len(lines[0]) if lines else 0
        total_squares = 0
        for square_size in range(1, min(max_x, max_y)):
            for y in range(max_y - square_size):
                for x in range(max_x - square_size):
                    total_squares += (
                        lines[y][x] == "#"
                        and lines[y][x + square_size] == "#"
                        and lines[y + square_size][x] == "#" 
                        and lines[y + square_size][x + square_size] == "#"
                    )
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