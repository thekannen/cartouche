# Privacy

Cartouche has no account, no analytics and no telemetry. It sends nothing
about you, your maps or your mods anywhere. Every network request it makes
is listed below; each is a plain HTTPS download, and the only thing it tells
the server is what any download does (your IP address, and a user agent of
`Cartouche/<version>`).

## Network requests

| When | What is downloaded | From |
|---|---|---|
| The manager starts, **Browse**, `cartouche refresh-list` | The community list and blocklist (`mods.json`, `blocked.json`), the list's approved companion programs (`companions.json`, from its `companions` branch), and the list's daily stars and download counts (`stats.json`) | `raw.githubusercontent.com/thekannen/cartouche-mods` |
| The manager starts, **About → Check for updates** | `latest.json`: the newest Cartouche version number | `github.com/thekannen/cartouche/releases` |
| **Browse** details, **Check for updates** on the Mods page | A mod's newest release manifest (`mod.json`) | That mod's GitHub repository, or the link it was installed from |
| **Update now** on a newer Cartouche (only when you press it) | The release's file for your system (ZIP or `.deb`) and `SHA256SUMS` | `github.com/thekannen/cartouche/releases` |
| Installing or updating a mod | The mod's release manifest and ZIP | Its GitHub release, or the HTTPS link you pasted |
| Installing or updating a mod, when you say yes to its companion program | The program's ZIP | The mod's own GitHub release |
| `cartouche check-listing` (for list maintainers) | A repository's release details | `api.github.com` |

`CARTOUCHE_LIST_URL` and `CARTOUCHE_UPDATE_URL` point the first two at
another address or a local folder. `CARTOUCHE_COMPANIONS_URL` does the same
for `companions.json`.

Links you click (a release page, a mod's repository or documentation,
GitHub, the sponsor page) open in your own browser.

The **loader** inside Wonderdraft makes no network requests. **Mods** are
other people's programs: what they send is up to them and their own privacy
notes.

## What is stored on your computer

Everything is in `%USERPROFILE%\.cartouche` on Windows, or `~/.cartouche`
on macOS and Linux, and nothing of it leaves your computer:

- `settings.json`: your Wonderdraft folder, its version, which mods are on,
  where each mod came from.
- `plan.json`, `last_run.json`, `loader.log`: what the loader should start
  and what happened at the last start.
- `list-cache.json`: the last community list, blocklist and approved
  companion programs read.
- In `settings.json`, for each mod whose companion program you installed:
  the program's version and SHA-256; and for each one you declined, the
  SHA-256 you declined.
- `manager-path.txt`: where the manager is, so Wonderdraft's **Mods** menu
  can open it.
- `loader\`, `mods\` and `data\`: the loader, your mods, and each mod's own
  saved data (including panel settings in `cartouche-panel.json`).
- `development.json`: Developer page settings, if you use them.

A companion program you agreed to install is unpacked into
`%LOCALAPPDATA%\Cartouche\companions\<mod id>` on Windows, or
`~/.local/share/cartouche/companions/<mod id>` on macOS and Linux
(`$XDG_DATA_HOME/cartouche/companions` when that is set). Removing the mod removes
it (if it can't be deleted, Cartouche says so). Cartouche never starts it, so what it sends is up to the program and its
author's own privacy notes.

Beside Wonderdraft, Cartouche writes only `override.cfg`. Uninstall removes
it; deleting `%USERPROFILE%\.cartouche` and `%LOCALAPPDATA%\Cartouche`
(on macOS and Linux, `~/.cartouche`) removes the rest. On macOS, Cartouche
writes nothing beside Wonderdraft: its `override.cfg` stays in
`~/.cartouche`.
