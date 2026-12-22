# Changelog

## 1.2.2 - 2026-12-22

Clearer about which mods are on, and fixes.

- **After an install, Cartouche asks whether to turn the mod on.** A new
  mod is still installed switched off, which was easy to miss. Leaving it
  off, or closing the question, changes nothing. If the first-use notice is
  due, that one asks instead. Updates keep a mod's switch as it was.
- **Browse** says "Installed, off" for an installed mod that is switched off.
- **Developer page:** a saved project or test map that has since been
  deleted no longer blocks every other change on the page. Starting a
  development run names the one that is missing.
- "Starting Wonderdraft…" goes away once Wonderdraft runs, or if it doesn't
  start.
- A mod the community list blocks, or stops blocking, while Cartouche opens
  is shown so at once, not only after you leave the window and come back.
- `cartouche set-version` refuses to rename a version Wonderdraft reported
  itself, instead of saying it did.
- The Cartouche window and the `cartouche` command line can no longer mix
  up their temporary files when both save the same file at once.
- **Fixed on macOS and Linux:** Cartouche took any program whose name
  starts with "wonderdraft", such as `wonderdraft-tools`, for a running
  Wonderdraft, and refused to install or change mods. It now looks for
  Wonderdraft's own process name only.

## 1.2.1 - 2026-12-13

Update now on macOS and Linux, and companion programs for every system.

- **Update now on macOS.** Cartouche downloads the new version, checks it
  against the release's `SHA256SUMS`, checks that it is signed by the same
  developer (through Apple's certificate chain, as Cartouche) and notarized
  by Apple, then replaces Cartouche.app and restarts it. Cartouche.app must be in a folder you can change, such as
  Applications; otherwise the banner links to the release page as before.
- **Update now on Linux.** Cartouche downloads the new `.deb`, checks it
  against `SHA256SUMS` and that it is the `cartouche` package at the new
  version, checks its hash again, then installs it with pkexec, which asks
  for your password, and restarts. This is the only time Cartouche asks
  for root. If the install fails, nothing changes and Cartouche shows the
  `sudo apt install` command to do it yourself; the downloaded file is
  kept for that until Cartouche next starts. Offered only for Cartouche
  installed from the `.deb`.
- **Companion programs for Windows, macOS and Linux.** A mod's release can
  list one build per platform in `companions`: `windows-x64`, `linux-x64`,
  `macos-arm64`, `macos-x64` or `macos-universal`. Cartouche offers the
  build for your computer, and on a Mac prefers one for its own processor
  to a universal one. The single `companion` field still works, and is
  what Cartouche 1.2.0 reads. `cartouche check-listing` checks every build
  and prints a `companion:` line for each.
- Files a mod or companion ZIP marks executable stay executable on macOS
  and Linux.
- Browse names the systems a mod is for, whichever they are: "macOS only",
  "Windows and Linux only", not only "Windows only".
- **Not yet run end to end:** Update now on macOS and Linux from a real
  release (see KNOWN_LIMITATIONS.md).

## 1.2.0 - 2026-12-13

Cartouche now runs on macOS and Linux, and it can start Wonderdraft for you.

- **macOS.** A universal Cartouche.app for Intel and Apple Silicon Macs,
  signed and notarized. Nothing inside Wonderdraft.app is changed: Cartouche
  keeps its files in `~/.cartouche` and starts Wonderdraft with your mods
  from its own window. Opening Wonderdraft from the Dock or Finder starts it
  without mods. See `packaging/INSTALL-macos.txt`.
- **Linux.** A `.deb` for 64-bit Ubuntu and Debian-based systems, for
  Wonderdraft in `/opt/Wonderdraft`. Cartouche adds `override.cfg` there as
  on Windows, so starting Wonderdraft as usual loads your mods. It never
  asks for root: if it can't write in the folder, it changes nothing and
  shows the `chown` command that makes the folder yours. Tested with
  Wonderdraft on Ubuntu 24.04 under WSL2: installing with apt, the window,
  the loader, a mod from Browse, Manage Mods… and Restart to Apply, and
  the command line.
  Install notes are in `/usr/share/doc/cartouche/INSTALL.txt`.
- **Start Wonderdraft** sits at the top of Cartouche's window on every page.
  While Wonderdraft runs it is off and says "Wonderdraft is running"; it
  comes back when Wonderdraft quits. Before the loader is installed it
  starts Wonderdraft without mods and says so. On Windows, starting
  Wonderdraft as usual still loads your mods.
- **Install Mod…** is a plain button now.
- **Restart Wonderdraft to Apply** on macOS brings Wonderdraft back with
  your mods. On a Mac, Manage Mods… and the restart run Cartouche natively,
  not under Rosetta.
- Companion programs are offered only on Windows, where they run. A Mac
  or Linux computer shows "Its program is not made for this computer."
- **Mods can say which systems they run on** with `platforms` in `mod.json`,
  such as `["windows"]`. A mod without it runs everywhere, as plain GDScript
  does. Browse shows "Windows only" instead of **Install** for a mod that
  doesn't run on your computer, and Cartouche refuses to install it from a
  link or a ZIP. The community list's check makes sure a list entry says the
  same as the mod's release (`cartouche check-listing --platforms`).
- Cartouche refuses a mod package holding `Wonderdraft.x86_64`, as it does
  `Wonderdraft.exe` and `Wonderdraft.pck`.
- On macOS and Linux, **Update now** is not offered: the banner links to the
  release page. Update by replacing Cartouche.app, or by installing the new
  `.deb`.
- Uninstall's note about a section another tool added to `override.cfg`
  no longer has a gap in the middle of the sentence.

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
