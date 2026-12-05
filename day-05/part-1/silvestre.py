import re
from collections import deque
from collections.abc import Callable

from tool.runners.python import SubmissionPy


class SilvestreSubmission(SubmissionPy):

    def run(self, input: str):
        """
        :param input: input in string format
        :return: solution flag
        """

        def convert_button_to_lambda(button: str) -> Callable[[int], int]:
            if match := re.match(r"\[(\d+)\]", button):
                operand = int(match.group(1))
                return lambda current: current * 10 + operand
            if match := re.match(r"\[\*(\d+)\]", button):
                operand = int(match.group(1))
                return lambda current: current * operand
            if match := re.match(r"\[\/(\d+)\]", button):
                operand = int(match.group(1))
                return lambda current: current // operand
            if match := re.match(r"\[(\d+)->(\d+)\]", button):
                old = match.group(1)
                new = match.group(2)
                return lambda current: int(str(current).replace(old, new))
            if button == "[oct]":
                return lambda current: int(oct(current)[2:])
            if button == "[bksp]":
                return lambda current: current // 10
            return lambda current: current

        buttons = list(map(convert_button_to_lambda, input.split()))
        seen: set[int] = set()
        to_visit: deque[tuple[int, int]] = deque([(0, 0)])

        while to_visit:
            current, depth = to_visit.popleft()
            if depth == 3:
                continue
            for choice in buttons:
                next = choice(current)
                if depth + 1 > 3 or next in seen:
                    continue
                seen.add(next)
                to_visit.append((next, depth + 1))

        return str(sum(seen))


def test_silvestre():
    """
    Run `python -m pytest ./day-05/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run("[9] [*9] [/2] [1->9] [oct] [bksp]") == "4268"
    )
