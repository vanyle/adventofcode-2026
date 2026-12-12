from tool.runners.python import SubmissionPy

from collections import deque
import networkx as nx
from sympy import *


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        eqs = []
        G = nx.Graph()

        for line in s.splitlines():
            if "is at" in line:
                point, coords = line.split(" is at ")
                coords = coords.split(",")

                x = Symbol(point+"_x")
                y = Symbol(point+"_y")
                eqs.append(x-int(coords[0]))
                eqs.append(y-int(coords[1]))

                if point not in G:
                    G.add_node(point)
                    G.nodes[point]["coords"] = (x, y)
            elif "from" in line:
                point, rest = line.split(" is ")
                coords, ref = rest.split(" from ")
                coords = list(map(int, coords.split(",")))

                x = Symbol(point+"_x")
                y = Symbol(point+"_y")
                eqs.append(x - Symbol(ref+"_x") - coords[0])
                eqs.append(y - Symbol(ref+"_y") - coords[1])

                if point not in G:
                    G.add_node(point)
                if ref not in G:
                    G.add_node(ref)
                G.add_edge(point, ref)
                G[point][ref]['type'] = "from"
                G[point][ref]['dist'] = coords
            else:
                point, refs = line.split(" is between ")
                ref_a, ref_b = refs.split(" and ")

                x = Symbol(point+"_x")
                y = Symbol(point+"_y")
                eqs.append(2 * x - Symbol(ref_a+"_x") - Symbol(ref_b+"_x"))
                eqs.append(2 * y - Symbol(ref_a+"_y") - Symbol(ref_b+"_y"))

                if point not in G:
                    G.add_node(point)
                if ref_a not in G:
                    G.add_node(ref_a)
                if ref_b not in G:
                    G.add_node(ref_b)
                G.add_edge(point, ref_a)
                G.add_edge(point, ref_b)
                G[point][ref_a]['type'] = "between"
                G[point][ref_b]['type'] = "between"

        q = deque(["X"])
        seen = set()
        while q:
            node = q.popleft()
            if node in seen:
                continue
            seen.add(node)
            if "coords" in node:
                continue

            for neighbor in G.neighbors(node):
                edge = G.get_edge_data(node, neighbor)
                if neighbor in seen:
                    continue
                if edge["type"] == "from":
                    if "coords" in neighbor:
                        dx, dy = neighbor["coords"]
                        node["coords"] = (x+dx, y+dy)
                    else:
                        q.append(neighbor)
                else:
                    q.append(neighbor)

        vars = []
        for v in seen:
            vars.append(f"{v}_x")
            vars.append(f"{v}_y")
        solutions = solve(eqs, vars)
        return f"{solutions[Symbol('X_x')]},{solutions[Symbol('X_y')]}"
