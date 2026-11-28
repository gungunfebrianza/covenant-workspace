"""Seed implementation for the `sorted.insert_sorted` obligation."""


def insert_sorted(xs: list[int], x: int) -> list[int]:
    """Return a new list: `xs` (already sorted) with `x` inserted in order."""
    i = 0
    while i < len(xs) and xs[i] <= x:
        i += 1
    return xs[:i] + [x] + xs[i:]
