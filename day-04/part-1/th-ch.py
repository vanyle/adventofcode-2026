from tool.runners.python import SubmissionPy


class ThChSubmission(SubmissionPy):
    def run(self, s: str):
        """
        :param s: input in string format
        :return: solution flag
        """
        nb_instructions = 0
        for barcode in s.splitlines():
            pattern = [barcode[0]]
            barcode_i = 1

            while barcode_i < len(barcode):
                matches = True
                for j in range(0, len(pattern)):
                    if barcode_i + j >= len(barcode):
                        break

                    if barcode[barcode_i + j] == "?":
                        continue
                    if pattern[j] == "?":
                        pattern[j] = barcode[barcode_i + j]
                    elif pattern[j] != barcode[barcode_i + j]:
                        matches = False
                        break
                if matches:
                    barcode_i += len(pattern)
                else:
                    pattern = list(barcode[0 : len(pattern) + 1])
                    barcode_i = len(pattern)

            nb_instructions += len(pattern)

        return nb_instructions


def test_th_ch():
    """
    Run `python -m pytest ./day-04/part-1/th-ch.py` to test the submission.
    """
    assert (
        ThChSubmission().run(
            """
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
""".strip()
        )
        == 16
    )
