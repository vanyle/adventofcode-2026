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
            for rotation_offset in range(square_size):
                for y in range(max_y - square_size):
                    for x in range(rotation_offset, max_x - square_size + rotation_offset):
                        total_squares += (
                            lines[y][x] == "#"
                            and lines[y + rotation_offset][x + square_size - rotation_offset] == "#"
                            and lines[y + square_size - rotation_offset][x - rotation_offset] == "#"
                            and lines[y + square_size][x + square_size - 2 * rotation_offset] == "#"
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
