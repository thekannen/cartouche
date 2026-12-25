# mod.json

The short file that tells Cartouche what your mod is called, which script starts it, and which Wonderdraft versions it runs on.

## A complete example

```json
{
  "app": "wonderdraft",
  "id": "grid-helper",
  "name": "Grid helper",
  "version": "1.0.0",
  "entry": "main.gd",
  "supported_wonderdraft": ["1.1.8.2"],
  "icon": "icon.png",
  "repo": "someone/grid-helper",
  "docs": "https://example.com/grid-helper"
}
```

`id`, `name`, `version`, `entry` and `supported_wonderdraft` are required.
`app`, `icon`, `repo`, `docs` and `platforms` are optional.

## The fields

**app**: the app your mod is for, `wonderdraft`. It's optional: a mod
without it is a Wonderdraft mod, but saying so costs nothing.

**id**: your mod's name for machines. It uses lowercase letters, digits
and `-`, 2 to 40 characters, such as `grid-helper`. In Cartouche's
mods folder, your mod's folder has the same name; installing sees to that.
Pick it once: Cartouche keeps a mod's on/off setting and its
data folder under this id, so a changed id is a different mod.

**name**: what people see in the manager and the **Mods** menu, up to 80
characters.

**version**: your mod's version. Any text works, but use `1.2.3`
style if you publish releases, because Cartouche compares them that way
when it checks for updates.

**entry**: the script Cartouche starts, relative to your folder, such as
`main.gd` or `src/main.gd`. Use `/`, never `\`.

**supported_wonderdraft**: the Wonderdraft versions you have tested your mod
on. Cartouche starts your mod only on these. If a user runs another
version, the mod stays off and says **off: not declared for** that version. They can choose
**Force** to try it on their version anyway.

**icon**: a PNG in your folder, such as `icon.png`. Cartouche shows it
beside your mod in the manager, and Wonderdraft shows it on your panel's
dock button and in the **Mods** menu. Use a square image, 64×64 is plenty,
under 256 KB. A missing or unreadable icon is only a warning: your mod
still runs.

**repo**: your GitHub repository as `owner/name`. The manager shows a link
to it.

**docs**: an `https://` page about your mod. The manager shows a link to it.

**platforms**: the systems your mod runs on, such as `["windows"]`. Leave
it out if your mod runs everywhere: plain GDScript runs on Windows, macOS
and Linux alike. Add it only if your mod needs something one system has,
such as a companion program built only for some systems. Cartouche won't
install your mod on a system it doesn't list, and Browse shows which
systems it's for ("Windows only", "macOS only", "Windows and Linux only")
instead of **Install** there.

> **Note:** Every file and folder name in your mod must be plain ASCII. A
> name such as `café.png` refuses the whole mod.

## Check it

```
cartouche validate path\to\grid-helper
```

[The cartouche command](testing.md#the-cartouche-command) says where that program
is, and what to press in Cartouche instead.

This reads `mod.json`, checks every rule and finds the entry script, without
running anything. It prints the folder's digest, which is the same one
Cartouche sees after installing a ZIP of the folder.

## When Wonderdraft updates

A new Wonderdraft version isn't in your `supported_wonderdraft` yet, so
your mod stops starting for users who update. Test it on the new version,
add the version to the list, and publish a release. See
[Surviving Wonderdraft updates](../tutorials/surviving-wonderdraft-updates.md).

## More

[The mod.json reference](../reference/cartouche/mod-json.md) has every
rule and every error message, and the extra fields of a release
`mod.json`.
