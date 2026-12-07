# Changelog

## 1.1.0 - 2026-12-06

A mod installed from the community list may come with a companion program: a
separate program the mod's author publishes in the same release. Cartouche
offers it only when the list has approved that exact file.

- The install dialog asks "Also install the program" and says what it is.
  Cartouche downloads it, checks its SHA-256 and unpacks it into
  `%LOCALAPPDATA%\Cartouche\companions\<mod id>`. It never starts it.
- The installed mod's details have a **Program folder** button.
- If the program changes in a new release, Cartouche asks again. If you
  decline, it remembers that until the program changes.
- A program the list approves after you installed its mod shows in the
  update check as **Program available**; Update asks about it. A declined
  one stays quiet.
- A release whose `companion` is malformed still installs its mod, without
  a program.
- Removing the mod removes its program. So does blocking the mod, or the
  program's hash in `blocked.json`; Cartouche tells you, because anything
  set up to start the program will then fail. If the program is running, its
  folder stays whole and Cartouche says "Close the program, then try again";
  it tries again each time the window refreshes.
- `cartouche check-listing` checks a release's companion and prints
  `companion: sha256:<hex> <url>`.
- Cartouche now also reads the list's `companions.json` (see PRIVACY.md).
- Windows only for now (`platform: "windows-x64"`).

## 1.0.2 - 2026-12-06

The Documentation links on the About page and the Developer page's
Developer documentation link now open their pages on knownframe.com, and the
Changelog link opens the release notes on GitHub. None of them says "Coming
soon" any more.

Both programs now say who made them, what they are and their version, in
the details Windows and security software show (Properties > Details):
Knownframe, Cartouche, the version and the MIT copyright. `cartouche.exe`
also declares that it runs with the rights it is started with, and that it
is long-path aware.

Terms (on the Browse page and in the first-use notice) shows the terms
again. Before, it said "The terms couldn't be loaded."

Update now in 1.0.1 installs 1.0.2.

## 1.0.1 - 2026-12-06

Cartouche now unzips into a folder named `Cartouche` (for example
`C:\Tools\Cartouche`) that keeps its name through updates, instead of a
folder named after the version. To update by hand, close Cartouche, then
unzip a new release into the same place and replace the files.

1.0.0's **Update now** can't install 1.0.1: update by hand once. Close
Cartouche 1.0.0, unzip 1.0.1 (for example into `C:\Tools`), start the new
`Cartouche\cartouche-manager.exe`, then delete the old
`cartouche-1.0.0-windows-x64` folder and any shortcut to it.

## 1.0.0 - 2026-12-06

First release: the loader, the `cartouche` command line and the Cartouche
manager window for Windows. On first start the manager walks you through
setup: the Wonderdraft folder, then the loader. It says when a newer Cartouche is
released and updates its loader copy itself once Wonderdraft is closed.

**Update now** downloads the new release, checks it against `SHA256SUMS`,
replaces Cartouche's files and restarts it, on request only.

**Browse** shows each listed mod's GitHub stars and downloads, from a
stats file the community list updates once a day, and sorts by Popular,
Newest or Name.
