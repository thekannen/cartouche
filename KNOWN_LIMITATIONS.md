# Known limitations

What Cartouche 1.2.2 does not do, or has not been tested on. Updated each
release from that release's acceptance tests.

## By design

- **Windows, macOS and Linux.**
  - **Linux: a `.deb` only,** for 64-bit Debian-based systems, with
    Wonderdraft in a folder you own (usually `/opt/Wonderdraft`). Cartouche
    asks for root only for Update now (pkexec, to install its own `.deb`):
    if it can't write beside Wonderdraft it changes nothing and shows the
    `chown` command to run. No Flatpak, Snap or
    AppImage.
  - **macOS: start Wonderdraft from Cartouche.** On Windows the loader
    starts from a settings file beside Wonderdraft's program. On macOS that
    place is inside the signed Wonderdraft.app, which Cartouche never
    changes, so Cartouche starts Wonderdraft with its settings file from
    `~/.cartouche`. Opening Wonderdraft from the Dock or Finder starts it
    without mods.
  - **WSL over Remote Desktop: windows may not show.** If you reach your
    Windows PC by Remote Desktop, Linux windows (Cartouche's and
    Wonderdraft's) can open where you can't see them. This comes from WSL,
    not Cartouche: run `wsl --shutdown` from inside the Remote Desktop
    session, then open Cartouche again. You may need to do this again
    before each new window.
- **Companion programs only where their author builds them.** A companion
  is offered only for mods installed from the community list, only when the
  list has approved it, and only if the mod's release has a build for your
  computer (`windows-x64`, `linux-x64`, or a Mac build). A mod you install
  from a ZIP or a pasted link gets no companion. **Program folder** is in
  the installed mod's details; the list's rows in **Browse** don't have it.
- **Not code-signed on Windows.** Windows SmartScreen may warn about an
  unknown publisher. Check the zip against `SHA256SUMS` on the release page.
  The Mac app is signed and notarized.
- **Updates on request.** The manager says when a newer Cartouche is out.
  **Update now** downloads it, replaces Cartouche and restarts it;
  nothing is downloaded or changed until you press it. On Windows an update
  cut off part-way is put back at the next start, or at the next update
  when the folder needs administrator rights (see INSTALL.txt). On macOS it
  replaces Cartouche.app, which must be in a folder you can change, such as
  Applications. On Linux it installs the new `.deb` with pkexec, which asks
  for your password, and works only for Cartouche installed from the
  `.deb`. Once the new version is in place the old one is gone: there is
  no automatic way back. The manual way (the new release from the release
  page) still works. The loader
  updates itself once Wonderdraft is closed.
- **Mods are not sandboxed.** They run inside Wonderdraft with full access
  to your computer (see SECURITY.md).
- **Changes apply at Wonderdraft's next start.** Switching a mod on or off,
  installing or updating it takes effect when Wonderdraft restarts (the
  **Mods** menu has **Restart Wonderdraft to Apply**).
- **A new Wonderdraft version switches mods off** until each mod says it
  supports that version, or you force it for that version. After an update
  Wonderdraft starts with no mods and its **Mods** menu says so: open
  **Manage Mods…** once so Cartouche notes the new version, then restart
  Wonderdraft.
- **One `override.cfg`.** Cartouche will not install over an
  `override.cfg` another tool wrote. Remove that tool's file first.
- **One account per Wonderdraft install.** The `override.cfg`
  beside Wonderdraft points at the loader in the profile of the account
  that installed Cartouche. Using that Wonderdraft from other accounts on
  the same computer is not supported.
- **Don't go back to an older Cartouche.** An older version may not read
  the settings a newer one saved, or may drop parts of them. Keep the newest
  version.
- **Run one at a time.** Changing mods with the `cartouche` command line
  while the manager is saving can lose one of the two changes.

## Not tested yet

Cartouche was tested on Windows 11, from an administrator account, with
Wonderdraft 1.1.8.2 in `C:\Program Files\Wonderdraft`, and on an Apple
Silicon Mac with Wonderdraft 1.1.8.2 in `/Applications`. On Linux,
Cartouche was tested on Ubuntu 24.04 under WSL2 with Wonderdraft 1.1.8.2
in `/opt/Wonderdraft`: installing it with apt, its window, installing the
loader and a mod, Wonderdraft's **Mods ▸ Manage Mods…** and **Restart
Wonderdraft to Apply**, and the `cartouche` command line. The setups
below have not been tried with the real Wonderdraft. If you use one, it may
just work; if anything goes wrong, please
[open an issue](https://github.com/thekannen/cartouche/issues) saying which
one you have.

- Wonderdraft versions other than 1.1.8.2.
- Windows 10.
- A Windows account without administrator rights. Installing the loader and
  updating Cartouche in a protected folder will ask for an administrator's
  password.
- Wonderdraft installed somewhere other than `C:\Program Files\Wonderdraft`.
- Folders or a Windows user name with spaces or non-English letters (such
  as `Ü`). These passed with a stand-in for Wonderdraft (loading mods,
  installing, removing and updating), but not with Wonderdraft itself.
- An Intel Mac. The app is universal and both halves ran on Apple Silicon,
  but the Intel half has not run on Intel hardware.
- Wonderdraft somewhere other than `/Applications/Wonderdraft.app` on a Mac.
- Linux on a desktop computer rather than WSL2, and distributions other than
  Ubuntu 24.04.
- On Linux: Cartouche's applications-menu entry and the update banner.
- **Update now on Linux,** through to the end. It was tested up to the
  password: without it nothing changes and Cartouche shows the command to
  run yourself. On macOS it was tested from 1.2.1 to a signed and notarized
  test version, not yet to a published release.
