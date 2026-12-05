# Testing your mod

Run your work-in-progress mod in Wonderdraft without installing it, and read what happened.

## A development run

Open Cartouche and go to the **Developer** page.

1. **Use Local Project…**: choose the folder that holds your `mod.json`.
   It can be anywhere, such as a Git checkout.
2. Optionally choose a test map. Cartouche copies it first, so whatever
   happens during the run, your original map stays as it was.
3. Close Wonderdraft, then choose **Run in Wonderdraft**.

Cartouche validates the project, copies its current files into a separate
test profile (leaving out `.git` and other version-control folders) and
starts Wonderdraft with that profile. Your installed mods and their data
are not touched.

- By default only your project loads. Turn on **Include enabled mods** to
  test it alongside the mods you normally use.
- Each run starts with fresh mod data, so `info["data_dir"]` is empty.
- Edit, close Wonderdraft and run again. Each run copies the files afresh,
  so there's no plan to refresh by hand.

## Reading the results

**Mod diagnostics**, on the Developer page, shows what the loader did with
each mod at the last start: **started**, **forced**, **skipped:** *why* or
**failed:** *why*. **Copy report** copies it with your local paths left
out, ready to paste into a bug report.

**Open test logs** opens the last run's folder. It holds:

- `loader.log`: Cartouche's own log of the start.
- Wonderdraft's captured standard output and standard error. Your `print()`
  lines and any GDScript errors are here.

Cartouche keeps the last 10 runs and deletes older ones.

| Outcome | What it means |
| --- | --- |
| started | `_cartouche_init` and `_ready` finished. |
| forced | Started, on a Wonderdraft version the user forced. |
| skipped: changed since plan | The mod's files changed after the plan was written. |
| skipped: script failed to load | The entry script has a parse error, or could not be loaded. |
| skipped: not a Node | The entry script doesn't extend `Node`. |
| failed: did not finish | An error stopped `_cartouche_init` or `_ready`. The error is in the standard error log. |
| failed: startup declined | `_cartouche_init` returned `false`. |

> **Note:** A mod with an error in a function that runs later, such as a
> signal handler, still shows **started**. Godot prints the error and
> carries on. Check the standard error log after trying each feature.

## Without the manager

The command line does the same checks:

```
cartouche validate path\to\my-mod
cartouche plan
```

`validate` checks a mod folder. It ends with a `warning:` line if your
icon can't be shown (missing, too large, or not a PNG); the mod still runs. `plan` rewrites the start plan after you
change an installed mod by hand.

## Testing outside Wonderdraft

Code that uses only Godot's own classes can be tried in a stock Godot
**3.0.6** editor. Code that touches Wonderdraft's classes or its
[engine classes](../reference/engine-classes.md) can only run inside
Wonderdraft.
