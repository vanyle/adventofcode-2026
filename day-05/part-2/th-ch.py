from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        buttons = [button[1:-1] for button in s.split(" ")]

        values = set([0])
        while True:
            previous_nb_values = len(values)
            for value in list(values):
                for button in buttons:
                    new_value = value
                    if button.startswith("*"):
                        new_value *= int(button[1:])
                    elif button.startswith("/"):
                        new_value //= int(button[1:])
                    elif "->" in button:
                        index = button.index("->")
                        new_value = int(str(value).replace(button[:index], button[index+2:]))
                    elif button == "bksp":
                        new_value //= 10
                    elif button == "oct":
                        new_value = int(str(oct(value))[2:])
                    else:
                        new_value = value * 10 + int(button)

                    if len(str(new_value)) <= 4:
                        values.add(new_value)

            if len(values) == previous_nb_values:
                break

        return sum(values)


def test_th_ch():
    """
    Run `python -m pytest ./day-05/part-2/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
[9] [*9] [/2] [1->9] [oct] [bksp]
""".strip()
        )
        == 35332647
    )
