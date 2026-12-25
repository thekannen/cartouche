# mod.json

Every field of a mod's manifest, the rule it must follow, and the error you get when it doesn't.

## Description

Every mod has a `mod.json` at the root of its folder. Cartouche reads it
when it lists mods, when it installs a ZIP, and in `cartouche validate`.
A manifest that breaks a rule refuses the whole mod, with the error shown
below. Fields Cartouche does not know are ignored.

```json
{
  "app": "wonderdraft",
  "id": "grid-helper",
  "name": "Grid helper",
  "version": "1.2.0",
  "entry": "main.gd",
  "supported_wonderdraft": ["1.1.8.2"],
  "icon": "icon.png",
  "repo": "someone/grid-helper",
  "docs": "https://example.com/grid-helper"
}
```

## Fields

| Field | Type | Required | Rule |
| --- | --- | --- | --- |
| `app` | String | no | The app the mod is for: `wonderdraft` (any case). A mod without it is a Wonderdraft mod. |
| `id` | String | yes | 2 to 40 characters: lowercase letters, digits and `-`, starting with a letter or digit. In Cartouche's mods folder, the mod's folder must have this name; installing sees to that. |
| `name` | String | yes | 1 to 80 characters. Shown in the manager and the Mods menu. |
| `version` | String | yes | Not empty. Any scheme; Cartouche compares release versions as `X.Y.Z` when it checks for updates. |
| `entry` | String | yes | The entry script: a relative path with `/` separators, ending in `.gd`, with no `..`, `.`, drive, colon or leading slash. The file must exist. |
| `supported_wonderdraft` | Array of String | yes | The Wonderdraft versions you have tested, such as `["1.1.8.2"]`. |
| `icon` | String | no | A PNG inside the mod's folder, with the same path rules as `entry` but ending in `.png`. Shown in the manager and in Wonderdraft. A square 64×64 image works best. |
| `repo` | String | no | A GitHub repository as `owner/name`. The manager links to it. |
| `docs` | String | no | An `https://` page with your mod's documentation, with no user name or password and no spaces around it. |
| `platforms` | Array of String | no | The systems your mod runs on: any of `"windows"`, `"macos"` and `"linux"`, each once. Leave it out when your mod runs everywhere, as plain GDScript does. Cartouche won't install a mod on a system it doesn't list, and Browse says which systems it's for. |

A release `mod.json`, the copy you attach to a release next to the ZIP, has
two more fields. See [Sharing your mod](../../getting-started/sharing.md).

| Field | Type | Required | Rule |
| --- | --- | --- | --- |
| `download` | String | yes, in a release manifest | The `https://` address of the release ZIP. |
| `sha256` | String | yes, in a release manifest | The ZIP's SHA-256 as 64 hex digits. |

A release manifest may also offer a separate program that comes with the
mod: a `companions` list with one build per platform, and, for Cartouche
1.2.0 and earlier, which read only that field, a single `companion` object.
Each build is an object with these fields:

| Field | Type | Required | Rule |
| --- | --- | --- | --- |
| `download` | String | yes | The `https://` address of a ZIP in the same repository's release as the mod. |
| `sha256` | String | yes | The ZIP's SHA-256 as 64 hex digits. |
| `platform` | String | yes | One of `windows-x64`, `linux-x64`, `macos-arm64`, `macos-x64` or `macos-universal`. |

Cartouche offers the build for the computer it runs on. A Mac prefers a
build for its own processor (`macos-arm64` or `macos-x64`) to
`macos-universal`. With no build for the computer, the install dialog says
the program is not made for it. List each platform once; repeating your
`companion` build in `companions` is fine. Files the ZIP marks executable
stay executable on macOS and Linux. Cartouche keeps no symbolic links, so a
Mac build is best a plain program rather than an app bundle.

Cartouche offers a companion only for a mod installed from the community
list, and only when the list has approved its hash. It never starts it. The
list's [RULES.md](https://github.com/thekannen/cartouche-mods/blob/main/RULES.md)
says what a companion must be, and you upload the file to VirusTotal before
submitting. See [Sharing your mod](../../getting-started/sharing.md).

A build with a field missing or of the wrong type, a second, different
build for one platform, or a `companions` that is not a list does not stop
the mod installing: Cartouche leaves that build out, and `cartouche
check-listing` reports what is wrong.

## Errors

| Error | Cause |
| --- | --- |
| `mod.json is missing` | There is no `mod.json` in the folder. |
| `mod.json is not valid: ...` | It is not JSON, or a required field is missing or of the wrong type. The rest of the message says which. |
| `folder name "x" does not match id "y"` | The folder is not named after the id. `cartouche validate` gives only a note for this, since a checkout may have any name. |
| `id must match ^[a-z0-9][a-z0-9-]{1,39}$` | The id breaks the rule above. |
| `name must be 1 to 80 characters` | The name is empty or too long. |
| `version must not be empty` | The version is `""`. |
| `bad entry: "x": <why>` | The entry path breaks a rule: `empty`, `backslash`, `leading slash`, `drive or colon`, `not a .gd file`, `empty path segment` or `dot segment`. |
| `entry file not found` | The entry path is fine, but there is no such file. |
| `repo must be a GitHub owner/name, such as someone/my-mod` | `repo` is not two parts of letters, digits, `-`, `_` and `.`. |
| `docs must be an https:// address without credentials` | `docs` is not a plain `https://` address. |
| `this mod is for "x": Cartouche runs Wonderdraft mods` | `app` names something other than `wonderdraft`. |
| `bad icon: "x": <why>` | The icon path breaks a rule, as for `entry`; `not a .png file` if it doesn't end in `.png`. |
| `platforms must name at least one of windows, macos, linux` | `platforms` is `[]`. Leave the field out instead to mean every system. |
| `platforms: "x" is not one of windows, macos, linux` | A name in `platforms` is misspelled or in capitals. |
| `platforms: "x" is listed twice` | A system appears twice in `platforms`. |
| `non-ASCII path in mod folder: x` | A file or folder name in the mod has a character outside ASCII. Rename it. |
| `The release manifest needs "sha256": the ZIP's SHA-256 as 64 hex digits.` | A release manifest without a usable `sha256`. |

## Warnings

These don't refuse the mod. It runs without an icon, and the problem shows
on the mod's details in the manager, in `cartouche validate`
(`warning: ...`) and in `loader.log`.

| Warning | Cause |
| --- | --- |
| `icon x.png not found` | There is no such file. |
| `icon x.png is larger than 256 KB` | Keep icons small: 64×64 is plenty. |
| `icon x.png is not a PNG` | The file doesn't start like a PNG. |
| `icon x.png is not an image Godot can read` | In `loader.log`: Wonderdraft couldn't read it. |

## The folder

- Every file and folder name in the mod must be ASCII.
- At most 5000 files, in folders at most 16 deep.
- No links (shortcuts made by the file system): **link in mod folder**.
- Version-control folders (`.git`, `.hg`, `.svn` and the like) are skipped,
  both in `cartouche validate` and when Cartouche installs a ZIP.
- In a ZIP, `mod.json` must be at the root or inside one top folder.
- Cartouche refuses a package that contains a file named `Wonderdraft.exe`,
  `Wonderdraft.x86_64` or `Wonderdraft.pck`: **Wonderdraft installation file in
  mod folder**.

## When a mod runs

Cartouche plans a mod for a start only if it is turned on and the running
Wonderdraft version is in `supported_wonderdraft`. If the version isn't
listed, the mod stays off and says **off: not declared for** that version. The user can choose
**Force** to try it anyway, for that one Wonderdraft version. After a
Wonderdraft update, list the new version once you have tested it, and
publish a new release.

Check a mod before you share it:

```
cartouche validate path\to\grid-helper
```

[The cartouche command](../../getting-started/testing.md#the-cartouche-command) says where that program
is, and what to press in Cartouche instead.

The rules on this page come from Cartouche's own tests.
