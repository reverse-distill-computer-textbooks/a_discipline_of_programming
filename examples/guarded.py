"""Finite demonic do-loop: each enabled transition is a possible next state."""

def preconditions(edges: tuple[int, ...], post: int) -> tuple[int, int]:
    """Return (wp, wlp) bitsets. Zero successor mask denotes normal exit."""
    universe = (1 << len(edges)) - 1
    if not 0 <= post <= universe or any(not 0 <= row <= universe for row in edges):
        raise ValueError("bit outside state space")

    def fixed_point(current: int) -> int:
        while True:
            new = sum(1 << i for i, row in enumerate(edges)
                      if ((row & ~current) == 0 if row else post & (1 << i)))
            if new == current:
                return current
            current = new

    return fixed_point(0), fixed_point(universe)


if __name__ == "__main__":
    wp, wlp = preconditions((0b011, 0b100, 0), 0b100)
    print(f"wp={wp:03b} wlp={wlp:03b}")
