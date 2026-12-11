from collections import deque

from tool.runners.python import SubmissionPy

ABOVE_CONNECTED = "F7|"
ABOVE_DISCONNECTED = "JL-#"
BELOW_CONNECTED = "JL|"
BELOW_DISCONNECTED = "F7-#"
RIGHT_CONNECTED = "7J-"
RIGHT_DISCONNECTED = "FL|#"
LEFT_CONNECTED = "FL-"
LEFT_DISCONNECTED = "7J|#"

DURATION = {
    "|": 2,
    "-": 3,
    "F": 5,
    "7": 7,
    "L": 11,
    "J": 13,
}

class SilvestreSubmission(SubmissionPy):

    @staticmethod
    def get_grid_duration(grid: list[list[str]]):
        total_duration = 0
        for y in range(1, len(grid) - 1):
            for x in range(1, len(grid[0]) - 1):
                total_duration += DURATION.get(grid[y][x], 0) * (1 + (x-1) * 1000 + (y-1))
        return total_duration

    @staticmethod
    def fill_grid(grid: list[list[str]]):
        queue: deque[tuple[int, int]] = deque([
            (x, y) 
            for y in range(1, len(grid) - 1) 
            for x in range(1, len(grid[0]) - 1) if grid[y][x] == "."
        ])

        while queue:
            x, y = queue.popleft()
            if grid[y][x] != ".":
                continue
            below = grid[y + 1][x]
            above = grid[y - 1][x]
            left = grid[y][x - 1]
            right = grid[y][x + 1]

            disconnected_below = below in BELOW_DISCONNECTED
            disconnected_above = above in ABOVE_DISCONNECTED
            disconnected_left = left in LEFT_DISCONNECTED
            disconnected_right = right in RIGHT_DISCONNECTED

            nb_disconnected = disconnected_below + disconnected_above + disconnected_left + disconnected_right
            
            if nb_disconnected > 2:
                continue
            elif nb_disconnected == 2:
                if disconnected_below and disconnected_above:
                    grid[y][x] = "-"
                elif disconnected_left and disconnected_right:
                    grid[y][x] = "|"
                elif disconnected_below and disconnected_left:
                    grid[y][x] = "L"
                elif disconnected_below and disconnected_right:
                    grid[y][x] = "J"
                elif disconnected_above and disconnected_left:
                    grid[y][x] = "F"
                elif disconnected_above and disconnected_right:
                    grid[y][x] = "7"
                queue.append((x, y + 1))
                queue.append((x, y - 1))
                queue.append((x - 1, y))
                queue.append((x + 1, y))
                continue
            
            connected_below = below in BELOW_CONNECTED
            connected_above = above in ABOVE_CONNECTED
            connected_left = left in LEFT_CONNECTED
            connected_right = right in RIGHT_CONNECTED

            nb_connected = connected_below + connected_above + connected_left + connected_right
                            
            if nb_connected > 2:
                continue
            elif nb_connected == 2:
                if connected_below and connected_above:
                    grid[y][x] = "|"
                elif connected_left and connected_right:
                    grid[y][x] = "-"
                elif connected_below and connected_left:
                    grid[y][x] = "7"
                elif connected_below and connected_right:
                    grid[y][x] = "F"
                elif connected_above and connected_left:
                    grid[y][x] = "J"
                elif connected_above and connected_right:
                    grid[y][x] = "L"
                queue.append((x, y + 1))
                queue.append((x, y - 1))
                queue.append((x - 1, y))
                queue.append((x + 1, y))
                continue

    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        lines = input.splitlines()
        grid: list[list[str]] = [
            ["#"] * (len(lines[0]) + 2),
            *[list(f"#{line}#") for line in lines],
            ["#"] * (len(lines[0]) + 2), 
        ]

        SilvestreSubmission.fill_grid(grid)
        return str(SilvestreSubmission.get_grid_duration(grid))

def test_silvestre_fill_grid():
    input = """...#..
......
F...F.
L..7..
......
...#..""" 
    lines = input.splitlines()
    grid: list[list[str]] = [
        ["#"] * (len(lines[0]) + 2),
        *[list(f"#{line}#") for line in lines],
        ["#"] * (len(lines[0]) + 2), 
    ]
    SilvestreSubmission.fill_grid(grid)

    expected = """F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"""
    expected_grid = [
        ["#"] * (len(lines[0]) + 2),
        *[list(f"#{line}#") for line in expected.splitlines()],
        ["#"] * (len(lines[0]) + 2),
    ]
    assert grid == expected_grid

def test_silvestre_get_duration():
    grid = "#####\n#F-7#\n#|#|#\n#L-J#\n#####"
    assert SilvestreSubmission.get_grid_duration([list(row) for row in grid.split("\n")]) == 50104

def test_silvestre():
    """
    Run `python -m pytest ./day-09/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
""".strip()
        )
        == "1853455"
    )
