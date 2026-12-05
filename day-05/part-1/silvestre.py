import re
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
                return lambda current: current * 10 + int(match.group(1))
            if match := re.match(r"\[\*(\d+)\]", button):
                return lambda current: current * int(match.group(1))
            if match := re.match(r"\[\/(\d+)\]", button):
                return lambda current: current // int(match.group(1))
            if match := re.match(r"\[(\d+)->(\d+)\]", button):
                return lambda current: int(re.sub(match.group(1), match.group(2), str(current)))
            if button == "[oct]":
                return lambda current: int(oct(current)[2:])
            if button == "[bksp]":
                return lambda current: current // 10
            return lambda current: current

        buttons = list(map(convert_button_to_lambda, input.split()))
        seen: set[tuple[int, int]] = set()

        def _run(current: int, depth: int):
            if depth > 3 or (current, depth) in seen:
                return
            seen.add((current, depth))
            for choice in buttons:
                _run(choice(current), depth + 1)

        _run(0, 0)
        return str(sum({number for number, _ in seen}))


def test_silvestre():
    """
    Run `python -m pytest ./day-05/part-1/silvestre.py` to test the submission.
    """
    assert (
        SilvestreSubmission().run("[9] [*9] [/2] [1->9] [oct] [bksp]") == "4268"
    )
