# Privacy

Cartouche has no account, no analytics and no telemetry. It sends nothing
about you, your maps or your mods anywhere. Every network request it makes
is listed below; each is a plain HTTPS download, and the only thing it tells
the server is what any download does (your IP address, and a user agent of
`Cartouche/<version>`).

## Network requests

| When | What is downloaded | From |
|---|---|---|
| The manager starts, **Browse**, `cartouche refresh-list` | The community list and blocklist (`mods.json`, `blocked.json`), and the list's daily stars and download counts (`stats.json`) | `raw.githubusercontent.com/thekannen/cartouche-mods` |
| The manager starts, **About → Check for updates** | `latest.json`: the newest Cartouche version number | `github.com/thekannen/cartouche/releases` |
| **Browse** details, **Check for updates** on the Mods page | A mod's newest release manifest (`mod.json`) | That mod's GitHub repository, or the link it was installed from |
| **Update now** on a newer Cartouche (only when you press it) | The release's ZIP and `SHA256SUMS` | `github.com/thekannen/cartouche/releases` |
| Installing or updating a mod | The mod's release manifest and ZIP | Its GitHub release, or the HTTPS link you pasted |
| Installing or updating a mod from the list that has a companion program | `companions.json`: the program files the list has approved. Then, only if you say yes, the program's ZIP | The `companions` branch of `raw.githubusercontent.com/thekannen/cartouche-mods`; the program's ZIP from the mod's own GitHub release |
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

Everything is in `%USERPROFILE%\.cartouche`, and nothing of it leaves your
computer:

- `settings.json`: your Wonderdraft folder, its version, which mods are on,
  where each mod came from.
- `plan.json`, `last_run.json`, `loader.log`: what the loader should start
  and what happened at the last start.
- `list-cache.json`: the last community list read.
- In `settings.json`, for each companion program you installed: its version
  and SHA-256; and, for one you declined, which version you declined.
- `manager-path.txt`: where the manager is, so Wonderdraft's **Mods** menu
  can open it.
- `loader\`, `mods\` and `data\`: the loader, your mods, and each mod's own
  saved data (including panel settings in `cartouche-panel.json`).
- `development.json`: Developer page settings, if you use them.

A companion program you agreed to install is unpacked into
`%LOCALAPPDATA%\Cartouche\companions\<mod id>`. Removing the mod removes
it. Cartouche never starts it, so what it sends is up to the program and its
author's own privacy notes.

Beside Wonderdraft, Cartouche writes only `override.cfg`. Uninstall removes
it; deleting `%USERPROFILE%\.cartouche` and `%LOCALAPPDATA%\Cartouche`
removes the rest.
