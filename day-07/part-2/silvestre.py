import re

import numpy as np
from scipy.sparse import csc_array
from scipy.sparse.linalg import lsqr, spsolve

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):
    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """
        pattern_at = re.compile(r"(\w+) is at (\d+),(\d+)")
        pattern_from = re.compile(r"(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)")
        pattern_between = re.compile(r"(\w+) is between (\w+) and (\w+)")

        lhs: list[dict[str, int]] = []
        rhs: list[tuple[int, int]] = []

        for line in input.splitlines():
            if match := pattern_at.match(line):
                name, x, y = match.groups()
                lhs.append({name: 1})
                rhs.append((int(x), int(y)))
            elif match := pattern_from.match(line):
                name, dx, dy, ref = match.groups()
                lhs.append({name: 1, ref: -1})
                rhs.append((int(dx), int(dy)))
            elif match := pattern_between.match(line):
                name, ref1, ref2 = match.groups()
                lhs.append({name: 2, ref1: -1, ref2: -1})
                rhs.append((0, 0))

        col_labels = {name: i for i, name in enumerate({name for row in lhs for name in row})}

        data, row_ind, col_ind = [], [], []

        for i, row in enumerate(lhs):
            for name, value in row.items():
                j = col_labels[name]
                data.append(value)
                row_ind.append(i)
                col_ind.append(j)
        A = csc_array((data, (row_ind, col_ind)), shape=(len(lhs), len(col_labels)), dtype=np.float64)
        b = np.array(rhs, dtype=np.float64)

        x_ = spsolve(A @ A.T, b)
        x = A.T @ x_
        index_x = col_labels["X"]
        return f"{round(x[index_x, 0])},{round(x[index_x, 1])}"