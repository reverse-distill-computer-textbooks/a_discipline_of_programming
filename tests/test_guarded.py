from itertools import product
from unittest import TestCase

from examples.guarded import preconditions


def outcomes(edges, post, state, ancestors=frozenset()):
    if state in ancestors:
        return False, True  # Repeat the cycle indefinitely.
    if not edges[state]:
        good = bool(post & (1 << state))
        return good, good
    children = [outcomes(edges, post, j, ancestors | {state})
                for j in range(len(edges)) if edges[state] & (1 << j)]
    return all(w for w, _ in children), all(l for _, l in children)


class Preconditions(TestCase):
    def test_all_three_state_graphs_and_postconditions(self):
        for edges in product(range(8), repeat=3):
            for post in range(8):
                wp, wlp = preconditions(edges, post)
                for i in range(3):
                    self.assertEqual((bool(wp & (1 << i)), bool(wlp & (1 << i))),
                                     outcomes(edges, post, i), (edges, post, i))

    def test_correct_exit_and_possible_divergence(self):
        self.assertEqual(preconditions((0b011, 0b100, 0), 0b100), (0b110, 0b111))
        self.assertEqual(preconditions((0b011, 0b100, 0), 0), (0, 0))

    def test_empty_state_space_and_invalid_masks(self):
        self.assertEqual(preconditions((), 0), (0, 0))
        with self.assertRaises(ValueError):
            preconditions((), 1)
        with self.assertRaises(ValueError):
            preconditions((2,), 0)
        with self.assertRaises(ValueError):
            preconditions((-1,), 0)
