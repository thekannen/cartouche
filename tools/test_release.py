"""tools/release.py: every version source agrees, and a tag matches."""

from __future__ import annotations

import pathlib
import shutil
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import release  # noqa: E402


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = pathlib.Path(tmp.name)
        for _, relative, _ in release.VERSION_SOURCES:
            target = self.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(release.ROOT / relative, target)
        shutil.copyfile(release.ROOT / release.CHANGELOG, self.root / release.CHANGELOG)
        self.version = release.check_versions(release.ROOT)

    def test_current_repository_agrees(self):
        self.assertEqual(release.check_versions(self.root), self.version)

    def test_tag_needs_a_released_heading(self):
        (self.root / "CHANGELOG.md").write_text(f"## {self.version} - unreleased\n", encoding="utf-8")
        release.check_versions(self.root)
        with self.assertRaisesRegex(ValueError, "unreleased"):
            release.check_versions(self.root, f"v{self.version}")

    def test_tag_must_match(self):
        (self.root / "CHANGELOG.md").write_text(f"## {self.version} - 2027-01-01\n", encoding="utf-8")
        release.check_versions(self.root, f"v{self.version}")
        with self.assertRaisesRegex(ValueError, "does not match"):
            release.check_versions(self.root, "v99.0.0")

    def test_one_differing_file_fails(self):
        path = self.root / "manager/ui/package.json"
        path.write_text(
            path.read_text(encoding="utf-8").replace(f'"version": "{self.version}"', '"version": "9.9.9"', 1),
            encoding="utf-8",
        )
        with self.assertRaisesRegex(ValueError, "disagree"):
            release.check_versions(self.root)

    def test_set_version_moves_every_source(self):
        release.set_version(self.root, "0.2.0")
        with self.assertRaisesRegex(ValueError, "CHANGELOG"):
            release.check_versions(self.root)
        (self.root / "CHANGELOG.md").write_text("# Changelog\n\n## 0.2.0\n", encoding="utf-8")
        self.assertEqual(release.check_versions(self.root, "v0.2.0"), "0.2.0")
        self.assertEqual(set(release.versions(self.root).values()), {"0.2.0"})

    def test_set_version_refuses_a_bad_version(self):
        with self.assertRaisesRegex(ValueError, "major.minor.patch"):
            release.set_version(self.root, "1.0")

    def test_changelog_needs_the_version(self):
        (self.root / "CHANGELOG.md").write_text("# Changelog\n\n## 0.0.9\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "CHANGELOG"):
            release.check_versions(self.root)


class NotesTests(unittest.TestCase):
    def test_notes_are_the_versions_changelog_section(self):
        text = "# Changelog\n\n## 1.1.0 - 2027-01-02\n\nNew things.\n\n- one\n\n## 1.0.0 - 2026-12-05\n\nFirst.\n"
        self.assertEqual(release.notes_from(text, "1.1.0"), "New things.\n\n- one")
        self.assertEqual(release.notes_from(text, "1.0.0"), "First.")

    def test_notes_need_the_section(self):
        with self.assertRaisesRegex(ValueError, "no `## 2.0.0`"):
            release.notes_from("# Changelog\n\n## 1.0.0\n\nFirst.\n", "2.0.0")


def make_zip(path: pathlib.Path, top: str, names) -> None:
    with zipfile.ZipFile(path, "w") as bundle:
        for name in names:
            bundle.writestr(f"{top}/{name}", b"x")


class FakeCli:
    """Stands in for cartouche.exe: answers --version, writes and removes
    what install and uninstall would."""

    def __init__(self, version: str, loader_version: str | None = None):
        self.version = version
        self.loader_version = loader_version or version
        self.calls = []

    def __call__(self, args):
        self.calls.append(args)
        if "--version" in args:
            return 0, f"cartouche {self.version}\n"
        state = pathlib.Path(args[args.index("--state-dir") + 1])
        game = pathlib.Path(args[-1])
        if "install" in args:
            (game / "override.cfg").write_text("; written by cartouche. x\n", encoding="utf-8")
            (state / "loader").mkdir(parents=True, exist_ok=True)
            (state / "loader" / "loader.gd").write_text(
                f'extends Node\nconst LOADER_VERSION = "{self.loader_version}"\n', encoding="utf-8"
            )
            return 0, "override.cfg: written\n"
        if "uninstall" in args:
            (game / "override.cfg").unlink()
            return 0, "Removed\n"
        return 2, "unknown\n"


class SmokeTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = pathlib.Path(tmp.name)
        self.zip = self.dir / "cartouche-1.2.3-windows-x64.zip"
        make_zip(self.zip, "Cartouche", release.ZIP_FILES)

    def test_a_good_zip_passes(self):
        cli = FakeCli("1.2.3")
        self.assertEqual(release.smoke(self.zip, "1.2.3", cli), [])
        self.assertEqual([c[-1] if "--version" not in c else "--version" for c in cli.calls][0], "--version")
        self.assertTrue(any("install" in c for c in cli.calls))
        self.assertTrue(any("uninstall" in c for c in cli.calls))

    def test_the_zip_name_must_carry_the_version(self):
        problems = release.smoke(self.zip, "1.2.4", FakeCli("1.2.4"))
        self.assertTrue(any("name" in p for p in problems), problems)

    def test_missing_extra_and_unsafe_files_are_refused(self):
        make_zip(self.zip, "Cartouche", [*release.ZIP_FILES[1:], "extra.dll"])
        problems = release.smoke(self.zip, "1.2.3", FakeCli("1.2.3"))
        self.assertTrue(any("missing" in p and "cartouche-manager.exe" in p for p in problems), problems)
        self.assertTrue(any("unexpected" in p and "extra.dll" in p for p in problems), problems)
        with zipfile.ZipFile(self.zip, "a") as bundle:
            bundle.writestr("../evil.txt", b"x")
        problems = release.smoke(self.zip, "1.2.3", FakeCli("1.2.3"))
        self.assertTrue(any("evil.txt" in p for p in problems), problems)

    def test_a_backslash_in_an_entry_is_refused(self):
        # The in-app updater refuses any entry with `\`; so must the smoke.
        top = "Cartouche"
        with zipfile.ZipFile(self.zip, "w") as bundle:
            for name in release.ZIP_FILES:
                info = zipfile.ZipInfo(f"{top}/{name}")
                if name == "cartouche.exe":
                    # Set after construction: ZipInfo() turns `\` into `/` on Windows.
                    info.filename = f"{top}\\{name}"
                bundle.writestr(info, b"x")
        problems = release.zip_problems(self.zip, "1.2.3")
        self.assertTrue(any("\\" in p and "cartouche.exe" in p for p in problems), problems)

    def test_a_versioned_folder_is_refused(self):
        make_zip(self.zip, "cartouche-1.2.3-windows-x64", release.ZIP_FILES)
        problems = release.zip_problems(self.zip, "1.2.3")
        self.assertTrue(problems)
        self.assertTrue(any("Cartouche/" in p for p in problems), problems)

    def test_a_wrong_cli_version_or_loader_version_fails(self):
        self.assertTrue(release.smoke(self.zip, "1.2.3", FakeCli("1.2.2")))
        self.assertTrue(release.smoke(self.zip, "1.2.3", FakeCli("1.2.3", loader_version="1.2.2")))

    def test_a_failing_install_is_reported(self):
        cli = FakeCli("1.2.3")

        def broken(args):
            if "install" in args and "uninstall" not in args:
                return 1, "refused\n"
            return cli(args)

        problems = release.smoke(self.zip, "1.2.3", broken)
        self.assertTrue(any("install" in p for p in problems), problems)


if __name__ == "__main__":
    unittest.main()
