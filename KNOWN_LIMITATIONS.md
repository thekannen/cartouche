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
- **Not code-signed.** Windows SmartScreen may warn about an unknown
  publisher. Check the zip against `SHA256SUMS` on the release page.
- **No automatic updates.** The manager says when a newer Cartouche is out
  and links its release page; you download and unzip it yourself. It then
  updates its own loader once Wonderdraft is closed.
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

- Wonderdraft versions other than 1.1.8.2.
- Windows 10 (tested on Windows 11).
- A Windows account without administrator rights.
- Wonderdraft installed somewhere other than `C:\Program Files\Wonderdraft`.
- Paths with non-English characters in the user name or install folder.
