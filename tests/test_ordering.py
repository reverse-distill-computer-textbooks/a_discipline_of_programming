from collections import defaultdict
from itertools import product
from unittest import TestCase

from examples.ordering import next_order, partition


class OrderingLab(TestCase):
    def test_agrees_with_finite_specification(self):
        for n in range(7):
            families = defaultdict(list)
            for values in product(range(3), repeat=n):
                key = sorted(values)
                families[tuple(key)].append(values)
                for pivot in range(-1, 4):
                    got = list(values)
                    a, b = partition(got, pivot)
                    self.assertLessEqual(0, a)
                    self.assertLessEqual(a, b)
                    self.assertLessEqual(b, len(got))
                    self.assertTrue(all(x < pivot for x in got[:a]))
                    self.assertTrue(all(x == pivot for x in got[a:b]))
                    self.assertTrue(all(x > pivot for x in got[b:]))
                    self.assertEqual(sorted(got), key)
            for family in families.values():
                for i, values in enumerate(family):
                    got = list(values)
                    changed = next_order(got)
                    self.assertEqual(changed, i + 1 < len(family))
                    self.assertEqual(tuple(got), family[min(i + 1, len(family) - 1)])
