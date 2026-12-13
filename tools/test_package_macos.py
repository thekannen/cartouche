"""tools/package_macos.py: picks Developer ID identities only."""

from __future__ import annotations

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import package_macos  # noqa: E402

LISTING = """\
  1) 1111111111111111111111111111111111111111 "Apple Development: someone@example.com (AAAAAAAAAA)"
  2) 2222222222222222222222222222222222222222 "iPhone Distribution: Some One (BBBBBBBBBB)"
  3) 3333333333333333333333333333333333333333 "Developer ID Application: Some One (BBBBBBBBBB)"
     3 valid identities found
"""


class PackageMacosTests(unittest.TestCase):
    def test_only_developer_id_application(self):
        self.assertEqual(
            package_macos.developer_ids(LISTING),
            ["Developer ID Application: Some One (BBBBBBBBBB)"],
        )

    def test_none(self):
        self.assertEqual(package_macos.developer_ids("     0 valid identities found\n"), [])

    def test_extras_exist(self):
        for extra in package_macos.EXTRAS:
            self.assertTrue(package_macos.extra_path(extra).is_file(), extra)


if __name__ == "__main__":
    unittest.main()
