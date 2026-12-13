"""Build llms.txt and llms-full.txt from guide/, and check the guide.

llms.txt lists every guide page with its one-sentence summary; llms-full.txt
is every page in the same order, so an AI agent can read the whole guide in
one fetch. The checks: every relative link resolves to a guide page or a file
that ships, and every ```gdscript block runs on Godot 3.0
(tools/check_gdscript.py's rules).

    python tools/build_llms.py            # write llms.txt and llms-full.txt
    python tools/build_llms.py --check    # exit 1 if stale or a check fails
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_gdscript  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parents[1]
GUIDE = REPO / "guide"
SECTIONS = ("getting-started", "tutorials", "reference")
LINK = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
INDEX_HEAD = (
    "# Cartouche developer guide\n\n"
    "> How to write, test and share mods for Wonderdraft with Cartouche, and how\n"
    "> to work with Wonderdraft's own classes. Every page in the guide, in\n"
    "> reading order; llms-full.txt has them all in one file.\n\n"
)


def _index_links(guide: pathlib.Path) -> list[pathlib.Path]:
    """Guide pages the index links to, in the index's order."""
    index = guide / "README.md"
    found = []
    for target in LINK.findall(index.read_text(encoding="utf-8")):
        path = (guide / target.split("#", 1)[0]).resolve()
        if path.suffix == ".md" and path.is_file() and path != index.resolve():
            found.append(path)
    return found


def _by_name(path: pathlib.Path) -> tuple[str, str]:
    """One page order on every system: Windows compares paths without case,
    macOS and Linux with it, so `sorted` alone gives different files."""
    text = path.as_posix()
    return (text.casefold(), text)


def pages(guide: pathlib.Path) -> list[pathlib.Path]:
    """Every Markdown page, in reading order: the index; each section, its
    pages in the order the index links them, then the others by name; the rest."""
    if not (guide / "README.md").is_file():
        return sorted(guide.rglob("*.md"), key=_by_name)
    linked = _index_links(guide)
    ordered = [guide / "README.md"]
    for section in SECTIONS:
        folder = guide / section
        if not folder.is_dir():
            continue
        found = sorted(folder.rglob("*.md"), key=_by_name)
        first = [p for p in found if p.resolve() in linked]
        first.sort(key=lambda p: linked.index(p.resolve()))
        ordered += first + [p for p in found if p not in first]
    rest = sorted((p for p in guide.rglob("*.md") if p not in ordered), key=_by_name)
    return ordered + rest


def _title_and_summary(page: pathlib.Path) -> tuple[str, str]:
    title, summary = page.stem, ""
    for line in page.read_text(encoding="utf-8").splitlines():
        if line.startswith("# ") and title == page.stem:
            title = line[2:].strip()
        elif line.strip() and not line.startswith("#"):
            summary = line.strip()
            break
    return title, summary


def summary(page: pathlib.Path) -> str:
    return _title_and_summary(page)[1]


def _rel(page: pathlib.Path, guide: pathlib.Path) -> str:
    return "guide/" + page.relative_to(guide).as_posix()


def render_index(guide: pathlib.Path) -> str:
    lines = []
    for page in pages(guide):
        title, text = _title_and_summary(page)
        lines.append(f"- [{title}]({_rel(page, guide)}): {text}")
    return INDEX_HEAD + "\n".join(lines) + "\n"


def render_full(guide: pathlib.Path) -> str:
    parts = [INDEX_HEAD.rstrip("\n") + "\n"]
    for page in pages(guide):
        parts.append(f"<!-- {_rel(page, guide)} -->\n\n" + page.read_text(encoding="utf-8").rstrip("\n") + "\n")
    return "\n".join(parts)


def exported_names(repo: pathlib.Path = REPO) -> set[str] | None:
    """Paths that ship outside guide/: the export manifest and the templates.
    None where there is no manifest (the public repository: what is there
    ships)."""
    manifest = repo / "tools" / "public_export_manifest.json"
    if not manifest.is_file():
        return None
    names = set(json.loads(manifest.read_text(encoding="utf-8")))
    templates = repo / "tools" / "public_export_templates"
    names |= {p.relative_to(templates).as_posix() for p in templates.rglob("*") if p.is_file()}
    return names | {"llms.txt", "llms-full.txt"}


def link_problems(guide: pathlib.Path, repo: pathlib.Path, exported: set[str] | None = None) -> list[str]:
    """Relative links that point nowhere, or at a file that doesn't ship."""
    if exported is None:
        exported = exported_names(repo)
    found = []
    for page in pages(guide):
        in_code = False
        for number, line in enumerate(page.read_text(encoding="utf-8").splitlines(), start=1):
            if line.lstrip().startswith("```"):
                in_code = not in_code
            if in_code:
                continue
            for target in LINK.findall(line):
                if re.match(r"^[a-z]+:", target) or target.startswith("#"):
                    continue
                path = target.split("#", 1)[0]
                resolved = (page.parent / path).resolve()
                where = f"{_rel(page, guide)}:{number}: {target}"
                try:
                    inside = resolved.relative_to(guide.resolve())
                except ValueError:
                    inside = None
                if inside is not None:
                    if not resolved.exists():
                        found.append(f"{where}: no such page")
                    continue
                try:
                    name = resolved.relative_to(repo.resolve()).as_posix()
                except ValueError:
                    found.append(f"{where}: outside the repository")
                    continue
                if exported is not None and name not in exported:
                    found.append(f"{where}: not a file that ships")
                elif not resolved.exists():
                    found.append(f"{where}: missing")
    return found


def code_problems(guide: pathlib.Path) -> list[str]:
    """Godot 3.1+ code in ```gdscript blocks, by tools/check_gdscript.py's rules."""
    found = []
    for page in pages(guide):
        lines = page.read_text(encoding="utf-8").splitlines()
        start = None
        for number, line in enumerate(lines, start=1):
            stripped = line.strip()
            if start is None and stripped == "```gdscript":
                start = number
            elif start is not None and stripped == "```":
                block = "\n".join(lines[start:number - 1]) + "\n"
                for offset, why in check_gdscript.check_source(block):
                    found.append(f"{_rel(page, guide)}:{start + offset}: {why}")
                start = None
    return found


def outputs(guide: pathlib.Path) -> dict[str, str]:
    return {"llms.txt": render_index(guide), "llms-full.txt": render_full(guide)}


def write_files(repo: pathlib.Path, guide: pathlib.Path) -> None:
    for name, text in outputs(guide).items():
        (repo / name).write_text(text, encoding="utf-8", newline="\n")


def stale_files(repo: pathlib.Path, guide: pathlib.Path) -> list[str]:
    stale = []
    for name, text in outputs(guide).items():
        path = repo / name
        if not path.is_file() or path.read_text(encoding="utf-8").replace("\r\n", "\n") != text:
            stale.append(name)
    return stale


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="exit 1 if stale or a check fails")
    args = parser.parse_args(argv)
    if not GUIDE.is_dir():
        print("guide: no guide/ folder")
        return 1
    problems = link_problems(GUIDE, REPO) + code_problems(GUIDE)
    if args.check:
        problems += [f"{name} is stale: run python tools/build_llms.py" for name in stale_files(REPO, GUIDE)]
    else:
        write_files(REPO, GUIDE)
    for problem in problems:
        print(problem)
    print(f"guide: {len(pages(GUIDE))} page(s), {len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
