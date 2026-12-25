# Testing your mod

Find out what your mod did, and why it doesn't do what you want.

This is step 3 of 5, after [A settings panel](../tutorials/a-settings-panel.md).

## A development run

You have been making **development runs**: each time you press **Run in
Wonderdraft**, Cartouche starts Wonderdraft with a fresh copy of your working
folder and keeps everything it prints. Your installed mods and their data are
not touched.

- **Choose Test Map…** opens a map with each run. It opens a copy, so your
  original stays as it was, whatever your mod does.
- By default only your mod loads. Tick **Include enabled mods** to test it
  alongside the mods you normally use.
- Each run starts with fresh mod data, so your panel is back at its defaults.

## See what your mod prints

`print` writes a line of your own to a file. It shows which lines ran, and what
a value was.

1. Close Wonderdraft, with its own close button. The lines may not be in the
   file until it has closed.
2. On the Developer page, press **Open test logs**. A folder opens.
3. Open `wonderdraft.stdout.txt`, the **output log**. Your `print` lines are
   there, among Wonderdraft's own.

The folder also holds `loader.log`, Cartouche's own log of the start, and
`wonderdraft.stderr.txt`, the error log. Look in the output log even for
errors: the error log is often empty. Cartouche keeps the last 10 runs and
deletes older ones.

## Find out why it doesn't start

**Mod diagnostics**, on the Developer page, shows what happened to each mod at
the last run. Press **Refresh** if it still says it is waiting. **Copy report**
copies it with your local paths left out, ready to paste into a bug report.

| It says | What it means |
| --- | --- |
| Loaded (startup health unverified) | Cartouche started your script. A mistake may still have cut `_cartouche_init` or `_ready` short: [look for it with print](#find-out-why-it-does-the-wrong-thing). |
| skipped: script failed to load | There is a mistake in how the script is written, so none of it ran. See the list below. |
| skipped: not a Node | The script's first line isn't `extends Node`. |
| failed: did not finish | Wonderdraft closed while your mod was starting. Calling a function on something that is `null` can do that: see [When Wonderdraft closes by itself](#when-wonderdraft-closes-by-itself). |
| failed: startup declined | `_cartouche_init` returned `false`. |
| skipped: changed since plan | A file changed while the run was starting. Run it again. |

When a script fails to load, look in the output log,
`wonderdraft.stdout.txt`, for **Parse Error**. It gives the reason, the file
and the line number. The mistake is on that line or the one above it. Usual
ones are:

- Some lines start with spaces and others with tabs. In Visual Studio Code,
  press F1, type **Convert Indentation to Tabs**, press Enter and save.
- A `:` is missing at the end of a `func`, `if` or `else` line.
- A quote or a bracket is opened and not closed.
- Code from a newer Godot. See
  [Godot 3.0 GDScript](the-entry-script.md#godot-30-gdscript).

Try it once on purpose: delete the `:` at the end of a `func` line, run, close
Wonderdraft and find the message. Then put it back.

## Find out why it does the wrong thing

Some mistakes are silent. If you call a function that doesn't exist, no log
says so, and the script carries on with the next line. You find these with
`print`.

Suppose the **Say hello** button shows **Null** instead of a greeting. It calls
this function, and one name in it is misspelt:

```gdscript
func _on_say_hello():
	var text = make_greting()
	_greeting.text = text
```

1. Add a `print` at the start, and one after each line you doubt. Give each its
   own words, and print the values too:

   ```gdscript
   func _on_say_hello():
   	print("hello-map: button pressed")
   	var text = make_greting()
   	print("hello-map: text is ", text)
   	_greeting.text = text
   ```

2. Run, press the button, close Wonderdraft and open the output log.
3. Read your lines from the top:

   | You see | What it means |
   | --- | --- |
   | Neither line | The function never ran. Look at what should call it: here, the line that makes the button. |
   | The first line only | It stopped between the two. |
   | Both, but the value is `Null` or wrong | The mistake is in the line that made the value: here, the misspelt name. |
   | Both, and the value is right | The mistake is further down. Move your `print` lines there. |

4. Fix it, run again, and take the `print` lines out.

### When Wonderdraft closes by itself

Calling a function on something that is `null`, such as
`_panel.CreateNote("Hi")` when there is no panel, can close Wonderdraft at once. The output log is then often
empty: even the lines printed before the mistake are lost. So `print` can't
find this one.

Undo your last change and run again. If it starts, the mistake is in that
change. Look there for a name followed by `.` and a function, and check that
name for `null` first:

```gdscript
if _panel != null:
	_panel.CreateNote("Hi")
```

Three habits save time:

- Change a few lines at a time, and run after each change.
- Keep a copy of the last version that worked.
- Check for `null` before you use something that may not be there, as the panel
  script does with `_panel`.

> **Note:** What the logs show was tested in Wonderdraft 1.1.8.2 on Windows,
> 2026-12-24, from the Developer page. Untested on macOS and Linux.

## The cartouche command

Everything these pages need can be done in Cartouche's window. Cartouche also
comes with a program without a window, `cartouche`, that you run by typing in
a **terminal**, a window for typed commands. You need it only if you prefer it.

| Instead of | You can |
| --- | --- |
| `cartouche validate` (checks a mod folder) | Press **Run in Wonderdraft**: it makes the same checks first, and says what is wrong. Or, for a ZIP, **Install Mod…**, then **Choose ZIP…**. |
| `cartouche plan` (looks at your files again) | Press **Start Wonderdraft** in Cartouche. |
| `cartouche check-listing` (checks a release for the community list) | Nothing: it runs by itself when you release with the [starter](sharing.md), and again on your pull request. |

Where it is, and how to run it:

**Windows.** `cartouche.exe` is in the folder you unzipped Cartouche into,
beside `cartouche-manager.exe`. Open that folder in File Explorer, click the
address bar, type `powershell` and press Enter. Then type:

```
.\cartouche.exe validate "C:\path\to\hello-map"
```

**macOS.** It is inside the Cartouche app. Open **Terminal** and type:

```
/Applications/Cartouche.app/Contents/MacOS/cartouche validate ~/Documents/hello-map
```

**Linux.** The `.deb` installs it with Cartouche. Open a terminal and type:

```
cartouche validate ~/Documents/hello-map
```

The last part is your mod's folder. To fill it in, type the rest and a space,
then drag the folder onto the terminal window. When all is well it says
`hello-map 0.1.0: package checks passed`. A line starting with `warning:`
means your icon can't be shown; the mod still runs.

Elsewhere this guide writes the command as plain `cartouche`. Use the longer
form above for your system.

## Testing outside Wonderdraft

Code that uses only Godot's own classes can be tried in a stock Godot
**3.0.6** editor. Code that touches Wonderdraft's classes or its
[engine classes](../reference/engine-classes.md) can only run inside
Wonderdraft.

## Next

**[Make it your own](make-it-your-own.md).** Turn the practice mod into one with
your own name and idea.

Then **step 4: [Sharing your mod](sharing.md)** puts it on GitHub, so other
people can install it.
