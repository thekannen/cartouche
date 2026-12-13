# Sharing your mod

Package your mod so other people can install it in a few clicks, and update it later.

## 1. Check it

```
cartouche validate path\to\my-mod
```

Fix anything it reports. It prints the folder's digest when the checks pass.

## 2. Make a ZIP

Zip the mod folder so that `mod.json` is at the root of the ZIP or inside
one top folder:

```
my-mod-1.0.0.zip
  my-mod/
    mod.json
    main.gd
    icons/panel.png
```

Version-control folders such as `.git` are ignored, so zipping a checkout
is fine. Cartouche refuses a ZIP that holds a file named `Wonderdraft.exe`,
`Wonderdraft.x86_64` or `Wonderdraft.pck`, or a `mod.json` deeper than one
folder down.

That ZIP is already shareable. A user chooses **Install Mod…** in Cartouche
and picks the file, reviews what it holds, and installs it. New mods start
off; the user turns them on.

## 3. Publish a release

To let people install from a link and get updates, publish on a Git host
such as GitHub:

1. Make a release tagged with your mod's `version`.
2. Attach the ZIP.
3. Attach a **release `mod.json`**: your `mod.json` with two more fields.

```json
{
  "app": "wonderdraft",
  "id": "my-mod",
  "name": "My Mod",
  "version": "1.0.0",
  "entry": "main.gd",
  "supported_wonderdraft": ["1.1.8.2"],
  "download": "https://github.com/someone/my-mod/releases/download/1.0.0/my-mod-1.0.0.zip",
  "sha256": "<64 hex digits>"
}
```

`download` is the ZIP's address, and `sha256` is the ZIP's SHA-256. On
Windows:

```
certutil -hashfile my-mod-1.0.0.zip SHA256
```

On macOS, `shasum -a 256 my-mod-1.0.0.zip`; on Linux,
`sha256sum my-mod-1.0.0.zip`.

Users paste the release `mod.json`'s address into **Install Mod…**.
Cartouche downloads the ZIP and checks it against `sha256` before unpacking
anything. It also checks that the `mod.json` inside the ZIP matches the
release one. An install from a link has 120 seconds and 128 MiB.

> **Note:** Pasting the ZIP's own address also works, but then there is no
> `sha256` to check, so Cartouche installs whatever that address serves.
> Point people at the release `mod.json`.

## 4. Updates

For a mod installed from GitHub, Cartouche's **Check for updates** reads
the latest release's `mod.json`. When its `version` is newer, Cartouche
offers **Update**. The update replaces the mod's files and keeps its data
folder. To make an update available, publish a new release with both
files.

## A companion program

A mod may come with one separate program, such as a helper that runs next
to Wonderdraft, built for one or more systems. List the builds in the
release `mod.json`, one per platform:

```json
"companions": [
  {
    "download": "https://github.com/someone/my-mod/releases/download/1.0.0/companion-windows-x64.zip",
    "sha256": "<64 hex digits>",
    "platform": "windows-x64"
  },
  {
    "download": "https://github.com/someone/my-mod/releases/download/1.0.0/companion-linux-x64.zip",
    "sha256": "<64 hex digits>",
    "platform": "linux-x64"
  }
],
"companion": {
  "download": "https://github.com/someone/my-mod/releases/download/1.0.0/companion-windows-x64.zip",
  "sha256": "<64 hex digits>",
  "platform": "windows-x64"
}
```

The platforms are `windows-x64`, `linux-x64`, `macos-arm64`, `macos-x64`
and `macos-universal`. Cartouche 1.2.0 and earlier read only `companion`,
so repeat your Windows build there to keep offering it to them. If your mod
needs its program, set `platforms` in `mod.json` to the systems you build
it for, so Browse shows the others which systems it's for.

- It must be a ZIP in the same repository's release as the mod.
- Cartouche offers it only to users who installed your mod from the
  community list, and only once the list has approved its SHA-256. The list
  adds a hash after VirusTotal has seen the file and no engine flags it. It
  never uploads for you: **upload the file at virustotal.com before you
  submit.** A file VirusTotal has never seen waits.
- Cartouche asks the user first, checks the hash and unpacks the ZIP into a
  folder of its own. It never starts the program, and your mod must not
  start it either.
- A new release with a different companion is asked about again. A
  companion the list approves after users installed your mod shows in
  their update check as **Program available**.

The list's [RULES.md](https://github.com/thekannen/cartouche-mods/blob/main/RULES.md)
sets the rest: open source, no self-updating, and disclosure of anything
the program sends.

To check your release, run `cartouche check-listing owner/name --id my-mod`. It prints
`companion: sha256:<hex> <url>` for each build. See
[mod.json](../reference/cartouche/mod-json.md) for the fields.

## The community list

Cartouche's manager has a **Browse** page that shows a community list of
mods. The list holds pointers only: each mod stays in its author's GitHub
repository and installs from its latest release. Listed mods follow listing
rules on top of the [rules for every mod](rules.md): an open-source
licence, readable code with no bundled programs, a README that discloses
network use, no tracking, and free to use.

The list isn't open for submissions yet. This page will say how to submit
once it is.
