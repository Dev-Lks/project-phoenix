import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qa
import scenarios


class Gap(unittest.TestCase):
    def test_floor(self):
        for raw in ("0", "5", "-1", "29.9", "nan", "", None, "x"):
            self.assertEqual(qa.gap_from(raw), 30.0, raw)
        self.assertEqual(qa.gap_from("45"), 45.0)


class Target(unittest.TestCase):
    def test_fixed(self):
        self.assertEqual(qa.VOICE, "1574900893613039696")
        self.assertEqual(qa.VOICE_GUILD, "1369382919948210248")


class Cursor(unittest.TestCase):
    def feed(self, *batches):
        it = iter(batches)
        return scenarios.LogCursor(lambda: next(it))

    def test_only_new_lines_after_start(self):
        c = self.feed(["a 429 old", "b"], ["a 429 old", "b", "c"], ["b", "c", "d 403"])
        c.guard()
        with self.assertRaises(qa.StepFailed):
            c.guard()

    def test_lost_cursor_stops(self):
        c = self.feed(["a"], ["x", "y"])
        with self.assertRaises(qa.StepFailed):
            c.guard()

    def test_captcha(self):
        c = self.feed([], ["captcha required"])
        with self.assertRaises(qa.StepFailed):
            c.guard()


if __name__ == "__main__":
    unittest.main()
