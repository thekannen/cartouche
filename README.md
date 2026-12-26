# Cartouche

Cartouche is a free mod manager for Wonderdraft. Find mods, install them,
switch them on and off, and keep them up to date, all from one window.

Cartouche is unofficial and free. It is not made, sponsored or endorsed by
Megasploot or Tailwind Games, LLC.

![Cartouche's manager, listing installed mods with their on/off switches](guide/images/manager.png)

## What it does

- **Installs mods in a few clicks.** Pick a mod's ZIP, or paste its
  release link. Cartouche shows you what's inside before anything is
  installed.
- **Switches mods on and off.** Every mod has its own switch. Choose
  **Mods ▸ Restart Wonderdraft to Apply** inside Wonderdraft, and you're
  done.
- **Keeps you safe through Wonderdraft updates.** A mod only runs on the
  Wonderdraft versions its author tested. After an update, mods wait
  until they're ready, instead of breaking your map.
- **Offers a mod's helper program, never runs it.** Some listed mods come
  with a separate program. Cartouche asks first, installs only a file the
  list has approved, and keeps it in its own folder (**Program folder**
  opens it). You start it yourself.
- **Keeps mods up to date.** **Check for updates** finds newer releases
  of the mods you installed from GitHub.
- **Updates itself on request.** When a newer Cartouche is out, **Update
  now** downloads it, checks it and restarts into it. Nothing happens until
  you press it.
- **Gives mods a home in Wonderdraft.** A **Mods** menu, and a dock where
  mods put their settings panels.
- **Leaves Wonderdraft untouched.** Cartouche adds one small file beside
  Wonderdraft and changes nothing else. One click puts plain Wonderdraft
  back.

## Build mods for Wonderdraft!

Is there a tool you wish Wonderdraft had? Build it, and share it with other
mapmakers. A mod is a folder with a `mod.json` and a script, both plain text. It can
add a settings panel, work with the open map, and call Wonderdraft's own
classes, with undo.

- **Get started:** [make your first mod](https://knownframe.com/cartouche/docs/mods/your-first-mod/), with no experience needed,
  or copy the [starter](https://github.com/thekannen/cartouche-mod-starter),
  which also makes your releases.
- **Already know how to code?** [Watch a mod being made](https://youtu.be/q7-iibXDuFU):
  about 50 lines, from the first file to sharing it. No Godot experience needed.
- **Learn more:** the [developer guide](guide/README.md), its
  [tutorials](guide/README.md#tutorials) (panels, symbols, labels, paths,
  regions, export), and the
  [reference](guide/reference/wonderdraft/README.md) to every Wonderdraft
  class.
- **Share it:** add your mod to the
  [community mods list](https://github.com/thekannen/cartouche-mods), so
  people can install it from **Browse** in Cartouche.
  [How to submit a mod](https://knownframe.com/cartouche/docs/submit-a-mod/)
  walks you through it.
- **Working with an AI agent?** Give it [llms.txt](llms.txt) or
  [llms-full.txt](llms-full.txt).

## Install

Windows, macOS or Linux, with your own copy of Wonderdraft.

Prefer to watch?
[Wonderdraft Can Be Modded: Free Mod Manager Setup](https://youtu.be/b5eVxz_NyEM)
goes from the download to your first mods, on Windows.

### Windows

1. **Download** the latest `cartouche-<version>-windows-x64.zip` from
   [Releases](https://github.com/thekannen/cartouche/releases/latest).
2. **Unzip it** into a folder where you keep programs, such as `C:\Tools`.
   That gives you `C:\Tools\Cartouche`, which keeps its name through
   updates. (Windows' **Extract All** suggests a new folder named after the
   zip; change it to `C:\Tools`.) Keep the two `.exe` files together, in a
   folder only you can change.
3. **Run `cartouche-manager.exe`.** The first time, it opens on **Set up
   Cartouche**: choose your Wonderdraft folder (it offers
   `C:\Program Files\Wonderdraft` when it finds it), then press
   **Install loader**. Windows asks for administrator rights once.
4. **Start Wonderdraft once** (**Start Wonderdraft** at the top of
   Cartouche's window does it), then come back to Cartouche. It notes your
   Wonderdraft version.
5. **Add mods.** Choose **Install Mod…**, turn the mod on, and choose
   **Mods ▸ Restart Wonderdraft to Apply** in Wonderdraft.

> Windows SmartScreen may say "Windows protected your PC" and that the
> publisher is unknown, because Cartouche isn't code-signed yet. Choose
> **Run anyway** (on some versions, **More info** first). To check your
> download, compare the ZIP's SHA-256 with `SHA256SUMS` on the release
> page. The full steps, including updating and uninstalling, are in [INSTALL.txt](packaging/INSTALL.txt).

### macOS

1. **Download** the latest `cartouche-<version>-macos-universal.zip` from
   [Releases](https://github.com/thekannen/cartouche/releases/latest). It
   runs on Intel and Apple Silicon Macs.
2. **Unzip it** and drag **Cartouche.app** into Applications.
3. **Open Cartouche.** It offers `/Applications/Wonderdraft.app`; press
   **Use this app**, then **Install loader**. Nothing inside Wonderdraft.app
   changes: Cartouche keeps its files in `~/.cartouche`.
4. **Start Wonderdraft from Cartouche** (**Start Wonderdraft** at the top
   of its window) whenever you want your mods. Opening Wonderdraft from the
   Dock or Finder starts it without mods.
5. **Add mods** as on Windows.

The Mac app is signed and notarized. The full steps are in
[INSTALL-macos.txt](packaging/INSTALL-macos.txt).

### Linux

1. **Download** the latest `cartouche-<version>-linux-amd64.deb` from
   [Releases](https://github.com/thekannen/cartouche/releases/latest). It is
   for 64-bit Ubuntu and other Debian-based systems.
2. **Install it:** `sudo apt install ./cartouche-<version>-linux-amd64.deb`.
3. **Open Cartouche** from your applications menu. It offers
   `/opt/Wonderdraft`, where Wonderdraft's own `.deb` installs it; press
   **Use this folder**, then **Install loader**. If Cartouche says it can't write there, make the
   folder yours with `sudo chown "$USER" /opt/Wonderdraft` and try again.
   Cartouche asks for root only for **Update now**, through pkexec, to
   install its own new package.
4. **Start Wonderdraft** as usual or from Cartouche: your mods load either
   way.
5. **Add mods** as on Windows.

Cartouche was tested on Ubuntu 24.04 (under WSL2); see
KNOWN_LIMITATIONS.md for what was not, and for a WSL quirk over Remote
Desktop. The full steps are in
`/usr/share/doc/cartouche/INSTALL.txt` once installed. The
`cartouche-linux-x64` file on the release page is the command line alone,
for the community mod list's automatic checks.

**After a Wonderdraft update,** open Cartouche once (**Mods ▸ Manage
Mods…**), then restart Wonderdraft.

**Back to plain Wonderdraft:** close Wonderdraft, then press **Uninstall**
in Cartouche. Your mods and their settings are kept in case you come back.

## Safety and privacy

Mods are GDScript running inside Wonderdraft, with the same access to your
computer as Wonderdraft itself. Cartouche checks a mod's package, but it
can't review what a script does. Install mods from people you trust. Mod
authors are responsible for their own mods. A companion program is a
separate program you choose to install; Cartouche never starts it.
Cartouche itself sends nothing about you.
[SECURITY.md](SECURITY.md) explains what it trusts and how to report a
problem, [PRIVACY.md](PRIVACY.md) lists every network request it makes, and
[KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) lists what it doesn't do yet.

## The fine print

Cartouche includes no Wonderdraft software, scripts, maps or art. You need
your own copy of Wonderdraft. "Wonderdraft" is a trademark of Tailwind
Games, LLC, used here only to say what this tool works with.

Contributing: [guide/contributing.md](guide/contributing.md) and
[AGENTS.md](AGENTS.md).

MIT licence. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md). More from
the same author: [knownframe.com/mods](https://knownframe.com/mods).
