"""Checks that the parts of the simulation tests are complete and even."""
import unittest

from simulation_tests import jobs_of, split

TESTS = [("strategy", f"long::{n}") for n in range(20)] + [("foundation", f"short::{n}") for n in range(300)]
SECONDS = {f"long::{n}": 10 * n + 10 for n in range(20)} | {"removed::test": 500}


class PartTests(unittest.TestCase):
    def test_every_test_is_in_exactly_one_part_and_one_job(self):
        for parts in (1, 3, 4):
            dealt = split(TESTS, SECONDS, parts)
            ran = [(program, name) for part in dealt for program, names in jobs_of(part, SECONDS) for name in names]
            self.assertEqual(sorted(ran), sorted(TESTS))

    def test_parts_take_about_as_long(self):
        load = [sum(SECONDS.get(name, 0.5) for _, name in part) for part in split(TESTS, SECONDS, 4)]
        self.assertLess(max(load) - min(load), 0.05 * max(load))

    def test_the_longest_test_starts_first(self):
        self.assertEqual(jobs_of(split(TESTS, SECONDS, 1)[0], SECONDS)[0], ("strategy", ["long::19"]))


if __name__ == "__main__":
    unittest.main()
