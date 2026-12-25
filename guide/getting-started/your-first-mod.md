# Your first mod

Create your first mod: from an empty folder to a mod running inside Wonderdraft, in about ten minutes.

You don't need to have made a mod, or written any code, before. The whole
way, from here to other people installing your mod, is five steps, one page
each:

1. **Your first mod** (this page)
2. [A settings panel](../tutorials/a-settings-panel.md)
3. [Testing your mod](testing.md), then [making it your own](make-it-your-own.md)
4. [Sharing your mod](sharing.md)
5. [Submitting it to the community list](https://knownframe.com/cartouche/docs/submit-a-mod/)

> **Note:** Rather change a small finished mod than type one? The
> [starter](https://github.com/thekannen/cartouche-mod-starter) holds the mod
> these pages build. You will meet it again in step 4.

## What you need

- **Wonderdraft**, installed and working.
- **Cartouche**, the free program that runs mods, installed. See
  [Install Cartouche](../../README.md#install). Start Wonderdraft once with
  Cartouche's **Start Wonderdraft** button, so Cartouche knows your version.
- **A text editor made for code.** These pages use
  [Visual Studio Code](https://code.visualstudio.com/), which is free and
  runs on Windows, macOS and Linux. Notepad and TextEdit can save your files
  under a wrong name or in a wrong format.

## 1. Make the folder

A mod is a folder with two files in it. Make a new folder named `hello-map`
somewhere easy to find, such as in **Documents**. This is your **working
folder**: the one you edit and keep.

That name is also your mod's **id**, its name for computers: 2 to 40 lowercase
letters, digits and `-`.

Now open the folder in Visual Studio Code: choose **File ▸ Open Folder…** and
pick `hello-map`. If it asks whether you trust the authors, say yes: that's
you.

## 2. Write mod.json

`mod.json` tells Cartouche what your mod is. In the list on the left of Visual
Studio Code, point at **HELLO-MAP**, click the **New File** icon beside it, type
`mod.json` and press Enter. An empty file opens. Copy this in, and save it with
Ctrl+S (Cmd+S on a Mac):

```json
{
  "app": "wonderdraft",
  "id": "hello-map",
  "name": "Hello map",
  "version": "0.1.0",
  "entry": "main.gd",
  "supported_wonderdraft": ["1.1.8.2"]
}
```

Keep every quote and comma: one missing comma and Cartouche can't read the
file. The last line before `}` has none.

`supported_wonderdraft` lists the Wonderdraft versions you have tested, and
your mod starts only on those. Cartouche's **Wonderdraft** page shows yours.
If it isn't `1.1.8.2`, write your version instead. Every line is explained in
[mod.json](mod-json.md).

## 3. Write the script

The script is what your mod does. It's written in **GDScript**, the language
of Godot, the engine Wonderdraft is built on. Make a second file the same way,
name it `main.gd`, copy this in and save it:

```gdscript
extends Node


func _cartouche_init(info):
	print("hello-map: starting on Wonderdraft ", info["wonderdraft_version"])


func _ready():
	print("hello-map: ready")
```

Copy it with the button in the corner of the box rather than typing it. If you
do type, every capital letter and `_` must match.

A `func` is a set of steps with a name. The lines under it belong to it
because they start with a **tab**. Cartouche runs `_cartouche_init` first, then
`_ready`. Both only print a line for now.

> **Note:** Use tabs in the whole file: a mix of tabs and spaces may stop the
> script from running. Visual Studio Code shows which one the Tab key types, at
> the bottom right of its window. If it says **Spaces: 4**, click it, choose
> **Indent Using Tabs**, then **4**.

You should have:

```
hello-map/
  mod.json
  main.gd
```

## 4. Run it

1. Close Wonderdraft if it's open.
2. In Cartouche, open the **Developer** page. Press **Use Local Project…** and
   choose your `hello-map` folder.
3. Press **Run in Wonderdraft**. Wonderdraft starts with your mod in it.
4. In Wonderdraft, open the **Mods** menu. Below its other items it says
   **Loaded: Hello map 0.1.0**.

That's a working mod. You can't see its printed lines yet;
[step 3](testing.md) shows where they go.

If Wonderdraft doesn't start, Cartouche says why beside the button:

| It says | What to do |
| --- | --- |
| **mod.json is missing** | You chose another folder, or the file has another name, such as `mod.json.txt`. |
| **mod.json is not valid** | A quote, comma or bracket is missing. The message gives the line; look there and on the line above. |
| **id must match …** | The `id` has a capital letter, a space or another character it can't have. |
| **entry file not found** | The script isn't called `main.gd`. |
| **Add Wonderdraft …** | Put the version it names in the `supported_wonderdraft` line of `mod.json`. |
| **Start Wonderdraft once …** | Press **Start Wonderdraft** at the top of the window, close Wonderdraft, and try again. |
| **Install Cartouche into Wonderdraft …** | Finish [setting up Cartouche](../../README.md#install) first. |

If Wonderdraft starts but the **Mods** menu doesn't say **Loaded**, there is a
mistake in `main.gd`. Copy it in again, or see
[Find out why it doesn't start](testing.md#find-out-why-it-doesnt-start).

**To try a change:** save the file, close Wonderdraft, and press **Run in
Wonderdraft** again. Your mod isn't installed: it runs only from this button,
and your other mods and their data are not touched.

## Next

**Step 2: [A settings panel](../tutorials/a-settings-panel.md).** Give your
mod something people can see and press.

Worth reading at some point:

- [The entry script](the-entry-script.md): how a script starts, and what
  Godot 3.0, the version Wonderdraft runs, can't do that newer ones can.
- [Rules for mods](rules.md): what a mod may and may not do.
