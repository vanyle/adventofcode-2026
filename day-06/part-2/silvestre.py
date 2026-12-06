import heapq
from collections import defaultdict
from itertools import product, combinations


from tool.runners.python import SubmissionPy

GRID_SIZE = 41

class SilvestreSubmission(SubmissionPy):

    @staticmethod
    def dijkstra(adjacency, start) -> dict[str, int]:
        distances: dict[str, int] = {node: -1 for node in adjacency}
        distances[start] = 0
        heap = [(0, start)]
        while heap:
            current_distance, current_node = heapq.heappop(heap)
            if current_distance > distances[current_node]:
                continue
            for neighbor in adjacency[current_node]:
                distance = current_distance + 1
                if distances[neighbor] == -1 or distance < distances[neighbor]:
                    distances[neighbor] = distance
                    heapq.heappush(heap, (distance, neighbor))
        return distances

    @staticmethod
    def list_points_at_distance_from_coord(coord: tuple[int, int], distance: int) -> set[tuple[int, int]]:
        x0, y0 = coord
        points = set()
        for dx in range(-distance, distance + 1):
            dy = distance - abs(dx)
            points.add((x0 + dx, y0 + dy))
            points.add((x0 + dx, y0 - dy))
        return points

    def list_candidate_coords(self, node: str, known_coords: dict[str, tuple[int, int]], distances: dict[str, dict[str, int]]) -> set[tuple[int, int]]:
        candidates: set[tuple[int, int]] | None = None
        for known_node, coord in known_coords.items():
            distance = distances[known_node][node]
            points = self.list_points_at_distance_from_coord(coord, distance)
            if candidates is None:
                candidates = points
            else:
                candidates &= points
        assert candidates is not None, "No candidates found"
        return candidates

    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        adjacency: defaultdict[str, set[str]] = defaultdict(set)
        for line in input.splitlines():
            start, ends = line.split("-")
            ends = ends.split(",")
            adjacency[start].update(ends)
            for c in ends:
                adjacency[c].add(start)

        angles: list[str] = [node for node, neighbors in adjacency.items() if len(neighbors) == 2]

        distances: dict[str, dict[str, int]] = {
            "1": self.dijkstra(adjacency, "1"),
            "2": self.dijkstra(adjacency, "2"),
            "3": self.dijkstra(adjacency, "3"),
            **{node: self.dijkstra(adjacency, node) for node in angles}
        }

        known_coords = {
            "1": (47, 30),
            "2": (29, 59),
            "3": (56, 35)
        }

        angles_candidate_coords = {angle: self.list_candidate_coords(angle, known_coords, distances) for angle in angles}
        final_angle_coords: dict[str, tuple[int, int]] = {}
        for accs in product(*[angles_candidate_coords[angle] for angle in angles]):
            is_valid = True
            for a, b in combinations(zip(angles, accs), 2):
                l1_distance = abs(a[1][0] - b[1][0]) + abs(a[1][1] - b[1][1])
                graph_distance = distances[a[0]][b[0]]
                if l1_distance != graph_distance:
                    is_valid = False
                    break
            if is_valid:
                for i, angle in enumerate(angles):
                    final_angle_coords[angle] = accs[i]
                break

        candidates = self.list_candidate_coords("2026", final_angle_coords, distances)
        
        if len(candidates) != 1:
            print("Expected exactly one candidate")
        coord_2026 = candidates.pop()
        return f"{coord_2026[0]},{coord_2026[1]}"
