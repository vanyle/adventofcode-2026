from collections import defaultdict

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
        
    def run(self, input: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        
        lines = input.splitlines()
        max_y, max_x = len(lines), len(lines[0]) if lines else 0
        corner_counter: defaultdict[tuple[int, int, int, int], int] = defaultdict(int)
        for y, line in enumerate(lines):
            for x, char in enumerate(line):
                if char != "#":
                    continue
                # toward bottom left
                for square_size in range(1, max(max_y - y, max_x - x)):
                    for rotation_offset in range(square_size):
                        corner_counter[(x, y, square_size, rotation_offset)] += 1
                # toward bottom right
                for square_size in range(1, max(max_y - y, x + 1)):
                    for rotation_offset in range(square_size):
                        corner_counter[(x-square_size + rotation_offset, y - rotation_offset, square_size, rotation_offset)] += 1
                # toward top left
                for square_size in range(1, max(y + 1, max_x - x)):
                    for rotation_offset in range(square_size):
                        corner_counter[(x + rotation_offset, y-square_size + rotation_offset, square_size, rotation_offset)] += 1
                # toward top right
                for square_size in range(1, max(y + 1, x + 1)):
                    for rotation_offset in range(square_size):
                        corner_counter[(x-square_size + 2 * rotation_offset, y-square_size, square_size, rotation_offset)] += 1
        return str(sum(count == 4 for count in corner_counter.values()))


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
