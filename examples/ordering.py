"""Two in-place operations with different postconditions."""

def next_order(values: list[int]) -> bool:
    """Advance to the next distinct lexicographic permutation, if one exists."""
    i = len(values) - 2
    while i >= 0 and values[i] >= values[i + 1]:
        i -= 1
    if i < 0:
        return False
    j = len(values) - 1
    while values[j] <= values[i]:
        j -= 1
    values[i], values[j] = values[j], values[i]
    a, b = i + 1, len(values) - 1
    while a < b:
        values[a], values[b] = values[b], values[a]
        a += 1
        b -= 1
    return True


def partition(values: list[int], pivot: int) -> tuple[int, int]:
    """Return boundaries of the equal region; the partition needn't be stable."""
    lo = cursor = 0
    hi = len(values)
    while cursor < hi:
        if values[cursor] < pivot:
            values[lo], values[cursor] = values[cursor], values[lo]
            lo += 1
            cursor += 1
        elif values[cursor] > pivot:
            hi -= 1
            values[hi], values[cursor] = values[cursor], values[hi]
        else:
            cursor += 1
    return lo, hi


if __name__ == "__main__":
    values = [1, 3, 3, 2]
    next_order(values)
    print(*values)
    lo, hi = partition(values, 2)
    print(lo, hi, *values)
