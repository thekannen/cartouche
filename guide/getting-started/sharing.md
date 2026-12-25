# Sharing your mod

Publish your mod so other people can install it in a few clicks, and update it later.

This is step 4 of 5, after [Testing your mod](testing.md). You do it all in
your web browser. You can practise with `hello-map`, but don't send that one to
the community list: [make it your own](make-it-your-own.md) first. Before you publish, read the [rules for mods](rules.md).

## Some words first

- **GitHub** is a website where people keep and share code. It's free.
- A **repository** is one project's folder on GitHub.
- A **commit** is a saved change to it.
- A **release** is a finished version people can download. Cartouche installs
  mods from releases.

## 1. Copy the starter

The [starter](https://github.com/thekannen/cartouche-mod-starter) is a
repository with everything a mod needs around it: a licence, a README to fill
in, and a script that makes your releases.

1. Sign up at [github.com](https://github.com/signup), if you have no account,
   and confirm your email address. Stay signed in: some buttons
   below show only then.
2. Open the [starter](https://github.com/thekannen/cartouche-mod-starter) and
   press **Use this template**, then **Create a new repository**.
3. Under **Repository name**, type your mod's id, such as `hello-map`.
4. Choose **Public**. People can't install from a private repository.
5. Press the green button at the bottom, **Create repository**.

You now have your own copy, at `github.com/YOUR_NAME/hello-map`.

## 2. Put your mod in it

If you want an icon, put a square PNG named `icon.png` in your working folder
first, and add this line to your `mod.json`, below the `"id"` line:

```json
  "icon": "icon.png",
```

1. In your repository, click the folder `mod`. It holds a small example mod.
2. Press **Add file**, then **Upload files**.
3. Open your working folder, select the files in it, and drag them in:
   `mod.json`, `main.gd` and any others. Don't drag the folder itself. Files
   with the same name replace the example's.
4. Press **Commit changes**.
5. Check it: `mod` should list your `mod.json` and `main.gd` directly. Click
   `mod.json`: it should show your mod's id, not `my-mod`.

The folder is called `mod` whatever your mod's id is. Leave it so.

## 3. Fill in the README and the licence

The **README** is the page people see first. The **licence** says what others
may do with your code; the starter's is MIT, which lets anyone use, change and
share it.

1. Go back to the front page of your repository and click `README.md`.
2. Press the pencil (**Edit this file**).
3. Replace the words in CAPITALS, change the title, and delete the note at the
   top.
4. Read **What it touches** and make it true for your mod. Say which online
   services it uses and why, any account it needs, and any files it touches
   outside its own data folder. If there are none, it already says so.
5. Press **Commit changes…**, then **Commit changes**.
6. Do the same in `LICENSE`: put your name, or your GitHub name, in place of
   `YOUR NAME`. Change nothing else in it.

## 4. Make a release

1. In your repository, open the **Actions** tab. **Actions** are scripts GitHub
   runs for you.
2. On the left, click **Release**. On the right, press **Run workflow**.
3. Type the version that is in your `mod.json`, such as `0.1.0`, and press the
   green **Run workflow**.
4. Wait about a minute, and reload the page if nothing shows. A green tick
   means your mod is released.

It packed your mod into a ZIP, published it with a second `mod.json` that
Cartouche installs from, and ran the community list's checks on both.

**A red cross?** Click the run's name. The reason is under **Annotations**.

| It says | What to do |
| --- | --- |
| **the release is '0.2.0', but mod/mod.json says version '0.1.0'** | Run it again and type the version from `mod.json`, or change `mod.json` first. |
| **Version 0.1.0 is already released** | Raise the version in `mod/mod.json`, then run it with the new one. |
| **mod/mod.json is not valid JSON at line …** | A comma, quote or bracket is missing there or on the line above. |
| **mod/mod.json is still the starter's example** | Your own files aren't in `mod` yet. Do part 2 again. |
| **found a second mod.json, mod/hello-map/mod.json** | You uploaded the folder instead of its files. Open `mod`, then `hello-map`, choose **…** and **Delete directory**, then upload the files into `mod`. |
| **expected exactly one folder with a mod.json in it …, found: hello-map, mod** | The same, but beside `mod`. Delete `hello-map` the same way, then upload the files into `mod`. |
| **… is released, but the mod list would refuse it** | The lines below it say why. Fix that, raise the version and release again. |

Correct the file in your working folder, then upload it into `mod` again. If you
correct it on GitHub with the pencil instead, make the same change in your
working folder, or your next upload brings the mistake back.

## 5. Try it as a user

1. In Cartouche, press **Install Mod…**.
2. Paste this address, with your own names in it, and press **Preview URL**:

   ```
   https://github.com/YOUR_NAME/hello-map/releases/latest/download/mod.json
   ```

3. Press **Install**, and turn the mod on when Cartouche asks.
4. Press **Start Wonderdraft** and try it.

This is the **installed** copy, the same one other people get. Keep making your
changes in your working folder, and trying them with **Run in Wonderdraft**:
an update replaces the installed files.

If it installs, it works for everyone. That address is what you give people;
put it in your README too.

## Releasing by hand

You don't need this if you used the starter. It's for a mod kept somewhere
else, or if you'd rather do it yourself.

1. **Make a ZIP** of the mod folder, with `mod.json` at the root of the ZIP or
   inside one top folder:

   ```
   my-mod-1.0.0.zip
     my-mod/
       mod.json
       main.gd
       icons/panel.png
   ```

   Version-control folders such as `.git` are ignored. Cartouche refuses a
   ZIP that holds a file named `Wonderdraft.exe`, `Wonderdraft.x86_64` or
   `Wonderdraft.pck`, or a `mod.json` deeper than one folder down.

   To check it, press **Install Mod…** in Cartouche and choose the ZIP. That
   ZIP is already shareable: others can install it the same way.

2. **Get its SHA-256**, a long number that changes if the file does. Cartouche
   uses it to check the download. In a terminal, in the ZIP's folder:

   | System | Type |
   | --- | --- |
   | Windows | `certutil -hashfile my-mod-1.0.0.zip SHA256` |
   | macOS | `shasum -a 256 my-mod-1.0.0.zip` |
   | Linux | `sha256sum my-mod-1.0.0.zip` |

3. **Write the release `mod.json`**: a copy of your `mod.json`, in another
   folder, with two more fields. `download` is the address the ZIP will have,
   and `sha256` is the number from the last step.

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

4. **Publish the release.** On your repository's page on GitHub, click
   **Releases**, then **Create a new release** (**Draft a new release** if you
   have made one before). Under **Choose a tag**, type your mod's version,
   such as `1.0.0`, and choose **Create new tag**. Drag the ZIP and the release
   `mod.json` into the box for files, and press **Publish release**.

Don't change the ZIP afterwards: its SHA-256 would no longer match.

## What Cartouche does with it

Users paste the release `mod.json`'s address into **Install Mod…**.
Cartouche downloads the ZIP and checks it against `sha256` before unpacking
anything. It also checks that the `mod.json` inside the ZIP matches the
release one. An install from a link has 120 seconds and 128 MiB. A new mod
starts switched off, and Cartouche asks whether to turn it on.

> **Note:** Pasting the ZIP's own address also works, but then there is no
> `sha256` to check, so Cartouche installs whatever that address serves, and
> it never finds updates.
> Point people at the release `mod.json`.

## Updates

For a mod installed from **Browse** or from a release `mod.json` address,
Cartouche's **Check for updates** reads
the latest release's `mod.json`. When its `version` is newer, Cartouche
offers **Update**. The update replaces the mod's files and keeps its data
folder.

To release an update with the starter:

1. In your working folder's `mod.json`, raise `version`, such as from `0.1.0`
   to `0.1.1`. Save, and try the mod once more.
2. Upload the changed files, `mod.json` among them, into `mod` in your
   repository.
3. Open **Actions**, then **Release**, press **Run workflow** and type the same
   version.
4. In Cartouche, press **Check for updates** to see it arrive.

By hand: publish a new release with both files.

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

The starter's **Release** script doesn't add these fields: release a mod with
a companion by hand. To check that release, run
`cartouche check-listing owner/name --id my-mod` (see
[The cartouche command](testing.md#the-cartouche-command)). It prints
`companion: sha256:<hex> <url>` for each build. See
[mod.json](../reference/cartouche/mod-json.md) for the fields.

## Next: the community list

Cartouche's manager has a **Browse** page that shows a community list of
mods. The list holds pointers only: each mod stays in its author's GitHub
repository and installs from its latest release. Listed mods follow listing
rules on top of the [rules for every mod](rules.md): an open-source
licence, readable code with no bundled programs, a README that discloses
network use, no tracking, and free to use.

The list is open, and anyone may submit a mod.
**Step 5: [Submit a mod to the community list](https://knownframe.com/cartouche/docs/submit-a-mod/)**
shows how, in your browser.
