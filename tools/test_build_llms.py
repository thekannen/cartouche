"""Tests of tools/build_llms.py: the llms files and the guide's checks."""

from __future__ import annotations

import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import build_llms as bl  # noqa: E402


class GuideTests(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.repo = pathlib.Path(d.name)
        self.guide = self.repo / "guide"
        self.write("README.md", "# Guide\n\nWhere to start.\n")
        self.write("getting-started/first.md", "# First mod\n\nFrom nothing to a running mod.\n")
        self.write("tutorials/panel.md", "# A panel\n\nAdd a settings panel.\n")
        self.write("reference/b.md", "# B\n\nClass B.\n")
        self.write("reference/a.md", "# A\n\nClass A.\n")
        self.write("contributing.md", "# Contributing\n\nBuild Cartouche.\n")

    def write(self, name: str, text: str) -> None:
        path = self.guide / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def test_index_lists_every_page_with_its_summary(self):
        index = bl.render_index(self.guide)
        lines = [line for line in index.splitlines() if line.startswith("- [")]
        self.assertEqual(lines, [
            "- [Guide](guide/README.md): Where to start.",
            "- [First mod](guide/getting-started/first.md): From nothing to a running mod.",
            "- [A panel](guide/tutorials/panel.md): Add a settings panel.",
            "- [A](guide/reference/a.md): Class A.",
            "- [B](guide/reference/b.md): Class B.",
            "- [Contributing](guide/contributing.md): Build Cartouche.",
        ])

    def test_pages_follow_the_guide_index_link_order(self):
        self.write("getting-started/zzz-first.md", "# Z\n\nFirst by the index.\n")
        self.write("README.md", "# Guide\n\nStart.\n\n1. [z](getting-started/zzz-first.md)\n2. [f](getting-started/first.md)\n")
        names = [p.relative_to(self.guide).as_posix() for p in bl.pages(self.guide)]
        self.assertEqual(names[:3], ["README.md", "getting-started/zzz-first.md", "getting-started/first.md"])
        self.assertEqual(names[-1], "contributing.md")
        self.assertEqual(len(names), len(set(names)))

    def test_unlinked_pages_sort_without_case_on_every_system(self):
        self.write("reference/LandSprite.md", "# LandSprite\n\nA symbol.\n")
        self.write("reference/Landmass.md", "# Landmass\n\nThe land.\n")
        names = [p.relative_to(self.guide).as_posix() for p in bl.pages(self.guide)]
        self.assertLess(names.index("reference/Landmass.md"), names.index("reference/LandSprite.md"))

    def test_full_concatenates_in_index_order(self):
        full = bl.render_full(self.guide)
        order = [full.index(f"<!-- guide/{n} -->") for n in
                 ["README.md", "getting-started/first.md", "tutorials/panel.md",
                  "reference/a.md", "reference/b.md", "contributing.md"]]
        self.assertEqual(order, sorted(order))
        self.assertIn("From nothing to a running mod.", full)

    def test_broken_and_private_links_fail(self):
        self.write("tutorials/panel.md",
                   "# A panel\n\nAdd one.\n\n[x](missing.md)\n[y](../../notes/a.md)\n"
                   "[ok](../reference/a.md#top) [web](https://example.com) [here](#a-panel)\n")
        problems = bl.link_problems(self.guide, self.repo, exported={"README.md"})
        self.assertEqual(len(problems), 2, problems)
        self.assertTrue(any("panel.md:5" in p and "missing.md" in p for p in problems), problems)
        self.assertTrue(any("panel.md:6" in p for p in problems), problems)

    def test_links_to_exported_files_outside_the_guide_pass(self):
        (self.repo / "README.md").write_text("x", encoding="utf-8")
        self.write("README.md", "# Guide\n\nStart.\n\n[home](../README.md)\n")
        self.assertEqual(bl.link_problems(self.guide, self.repo, exported={"README.md"}), [])

    def test_without_an_export_manifest_every_present_file_ships(self):
        # The public repository: no manifest; a link must only resolve.
        (self.repo / "SECURITY.md").write_text("x", encoding="utf-8")
        self.write("README.md", "# Guide\n\nStart.\n\n[s](../SECURITY.md)\n[m](../NOPE.md)\n")
        problems = bl.link_problems(self.guide, self.repo)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("NOPE.md", problems[0])

    def test_gdscript_blocks_are_checked(self):
        self.write("tutorials/panel.md",
                   "# A panel\n\nAdd one.\n\n```gdscript\nfunc f(a, b = 1):\n\tvar a := 1\n```\n")
        problems = bl.code_problems(self.guide)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("panel.md:7", problems[0])
        self.write("tutorials/panel.md",
                   "# A panel\n\nAdd one.\n\n```gdscript\nfunc f(a, b = 1):\n\tpass\n```\n")
        self.assertEqual(bl.code_problems(self.guide), [])

    def test_check_fails_when_stale(self):
        bl.write_files(self.repo, self.guide)
        self.assertEqual(bl.stale_files(self.repo, self.guide), [])
        self.write("reference/a.md", "# A\n\nClass A, changed.\n")
        self.assertEqual(bl.stale_files(self.repo, self.guide), ["llms.txt", "llms-full.txt"])


if __name__ == "__main__":
    unittest.main()
