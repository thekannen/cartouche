# Known limitations

What Cartouche 1.0.0 does not do, or has not been tested on. Updated each
release from that release's acceptance tests.

## By design

- **Windows only.** The manager and the Wonderdraft menu's helpers are
  Windows programs.
  - **Linux:** not supported yet. A Linux `cartouche` command line exists
    for the community list's checks, not for installing mods.
  - **macOS:** not supported. The loader starts from a settings file that
    must sit beside Wonderdraft's program, which on macOS is inside the
    signed app bundle. Cartouche never changes Wonderdraft's own files.
- **Companion programs are Windows only.** A companion is offered only for
  mods installed from the community list, only when the list has approved
  it, and only if it is made for `windows-x64`. A mod you install from a
  ZIP or a pasted link gets no companion. **Program folder** is in
  the installed mod's details; the list's rows in **Browse** don't have it.
- **Not code-signed.** Windows SmartScreen may warn about an unknown
  publisher. Check the zip against `SHA256SUMS` on the release page.
- **Updates on request.** The manager says when a newer Cartouche is out.
  **Update now** downloads it, replaces Cartouche's files and restarts it;
  nothing is downloaded or changed until you press it. An update cut off
  part-way is put back at the next start, or at the next update when the
  folder needs administrator rights (see INSTALL.txt). The manual way (close
  Cartouche, unzip the new release over the old one, start the manager)
  still works. The loader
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
- **One Windows account per Wonderdraft install.** The `override.cfg`
  beside Wonderdraft points at the loader in the profile of the account
  that installed Cartouche. Using that Wonderdraft from other accounts on
  the same computer is not supported.
- **Don't go back to an older Cartouche.** An older version may not read
  the settings a newer one saved, or may drop parts of them. Keep the newest
  version.
- **Run one at a time.** Changing mods with the `cartouche` command line
  while the manager is saving can lose one of the two changes.

## Not tested yet

Cartouche 1.0.0 was tested on Windows 11, from an administrator account,
with Wonderdraft 1.1.8.2 in `C:\Program Files\Wonderdraft`. The setups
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
