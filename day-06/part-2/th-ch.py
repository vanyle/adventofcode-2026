from tool.runners.python import SubmissionPy

import networkx as nx
from math import sqrt


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        light = 2026
        G = nx.Graph()
        for line in s.splitlines():
            source, dest = line.split("-")
            for d in dest.split(","):
                G.add_edge(int(source), int(d))

        side = int(sqrt(G.number_of_nodes()))

        corners = set([node for node in G if len(list(G.neighbors(node))) == 2])
        distances = {
            corner: (
                len(nx.shortest_path(G, source=1, target=corner)),
                len(nx.shortest_path(G, source=2, target=corner)),
                len(nx.shortest_path(G, source=3, target=corner)),
            ) for corner in corners
        }

        # Use light 3 to sort corners
        corners = [corner[0] for corner in sorted(distances.items(), key=lambda d: d[1][2], reverse=True)]
        top_left_corner, bottom_left_corner, top_right_corner, bottom_right_corner = corners[0], corners[1], corners[2], corners[3]

        grid = [[None for _ in range(side)] for _ in range(side)]
        grid[0][0] = top_left_corner
        grid[0][side-1] = top_right_corner
        grid[side-1][0] = bottom_left_corner
        grid[side-1][side-1] = bottom_right_corner

        # First line
        lights = set(corners)
        for x in range(1, side-1):
            for n in G.neighbors(grid[0][x-1]):
                if len(nx.shortest_path(G, source=n, target=top_right_corner)) == side - x:
                    grid[0][x] = n
                    lights.add(n)
                    break

        for y in range(1, side):
            for x in range(side):
                if grid[y][x]:
                    continue

                for n in G.neighbors(grid[y-1][x]):
                    if n not in lights:
                        grid[y][x] = n
                        # Use light 1 to find dx
                        if n == 1:
                            dx = 47-x
                        lights.add(n)
                        break

        for y in range(side):
            for x in range(side):
                if grid[y][x] == light:
                    light_x = x+dx
                    light_y = abs(len(nx.shortest_path(G, source=1, target=light)) - 1 - abs(light_x-47) + 30)
                    return f"{light_x},{light_y}"
