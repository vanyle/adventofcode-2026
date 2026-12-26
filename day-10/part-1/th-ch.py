from tool.runners.python import SubmissionPy

from math import prod
import networkx as nx


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        regions = s.split("\n\n")
        instructions = []
        for region in regions:
            grid = [[c for c in line] for line in region.splitlines()]
            w, h = len(grid[0]), len(grid)
            paths = set([
                (x, y) for x in range(w) for y in range(h)
                if grid[y][x] == "."
            ])
            robots = [
                (x, y) for x in range(w) for y in range(h)
                if grid[y][x] == "@"
            ]
            shelters = [
                (x, y) for x in range(w) for y in range(h)
                if grid[y][x] == "S"
            ]
            G = nx.Graph()
            points = paths.union(set(robots)).union(set(shelters))
            for (x, y) in points:
                G.add_node((x, y))
                for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                    if (x+dx, y+dy) in points:
                        G.add_edge((x, y), (x+dx, y+dy))


            l = sum(nx.shortest_path_length(G, robot, shelter)
                for robot, shelter in [
                    (robots[i], shelters[i]) for i in range(len(robots))
                ]
            )
            instructions.append(l)

        return prod(instructions)


def test_th_ch():
    """
    Run `python -m pytest ./day-10/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
""".strip()
        )
        == 48384
    )
