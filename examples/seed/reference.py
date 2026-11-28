"""Reference implementations (witnesses) for the seed obligations.

Each one is written independently of the code under test, using a different algorithm.
"""


def insert_sorted(xs: list[int], x: int) -> list[int]:
    """Reference for `sorted.insert_sorted`: sort a copy that includes `x`."""
    return sorted([*xs, x])
