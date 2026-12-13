import networkx

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        def parse(region: str) -> networkx.Graph:
            G = networkx.Graph()
            lines = region.split("\n")
            for y, line in enumerate(lines):
                for x, c in enumerate(line):
                    if c != "#":
                        G.add_node((x, y), value=c)
                        for dx, dy in [(0, -1), (0, 1), (1, 0), (-1, 0)]:
                            nx, ny = x + dx, y + dy
                            if 0 <= ny < len(lines) and 0 <= nx < len(lines[0]) and lines[ny][nx] != "#":
                                G.add_edge((x, y), (nx, ny))
            return G
                
        regions: list[str] = input.split("\n\n")
        total = 1
        for region in regions:
            # parse
            G = parse(region)
            robots = {n for n, d in G.nodes(data=True) if d["value"] == "@"}
            shelters = {n for n, d in G.nodes(data=True) if d["value"] == "S"}
            distances =  {}
            # use nx bfs to find*shortest path to each shelter for each robot
            for robot in robots:
                distances[robot] = {
                    target: dist
                    for target, dist in networkx.single_source_dijkstra_path_length(G, source=robot).items()
                    if target in shelters
                }
            # find best allocation of shelters
            allocated_shelters = set()
            total_distance = 0
            for robot in robots:
                closest_shelter = None
                min_distance = float("inf")
                for shelter in shelters:
                    if shelter not in allocated_shelters and shelter in distances[robot]:
                        if distances[robot][shelter] < min_distance:
                            min_distance = distances[robot][shelter]
                            closest_shelter = shelter
                if closest_shelter is not None:
                    allocated_shelters.add(closest_shelter)
                    total_distance += min_distance
            total *= total_distance
        return str(total)
                    


def test_silvestre():
    """
    Run `python -m pytest ./day-10/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run(
            """
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
""".strip()
        )
        == "28"
    )
    assert (
        SilvestreSubmission().run(
            """
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
""".strip()
        )
        == "36"
    )
    assert (
        SilvestreSubmission().run(
            """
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
        == "48"
    )
    assert (
        SilvestreSubmission().run(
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
        == "48384"
    )
