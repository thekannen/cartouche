# Cartouche developer guide

How to write, test and share mods for Wonderdraft with Cartouche, and how to work with Wonderdraft's own classes.

A Cartouche mod is a folder holding a `mod.json` and a GDScript file. It
runs inside Wonderdraft, next to the editor, and can add its own panel,
react to the map, and call Wonderdraft's classes. This guide covers all of
it. Start with **Your first mod** if you are new.

Cartouche is unofficial and free. It is not made, sponsored or endorsed by
Megasploot or Tailwind Games, LLC.

## Getting started

Never made a mod? Follow these five steps in order. They go from an empty
folder to a mod other people can install, and assume no experience.

1. [Your first mod](getting-started/your-first-mod.md): from nothing to a mod running in Wonderdraft.
2. [A settings panel](tutorials/a-settings-panel.md): something to see and press.
3. [Testing your mod](getting-started/testing.md): development runs, logs and finding mistakes.
   Then [make it your own](getting-started/make-it-your-own.md): your name, your idea.
4. [Sharing your mod](getting-started/sharing.md): GitHub, releases and updates, in your browser.
5. [Submit it to the community list](https://knownframe.com/cartouche/docs/submit-a-mod/): the pull request, step by step.

The [starter](https://github.com/thekannen/cartouche-mod-starter) is a small
finished mod to copy, with a script that makes its releases.

More to know:

- [mod.json](getting-started/mod-json.md): the file that describes your mod.
- [The entry script](getting-started/the-entry-script.md): how your script starts, and Godot 3.0's GDScript.
- [Rules for mods](getting-started/rules.md): what no mod may do.

Already know how to code, but new to Godot? [This video](https://youtu.be/q7-iibXDuFU)
builds a real mod of about 50 lines, from the first file to sharing it.

## Tutorials

One idea each, with short code you can copy.

- [A settings panel](tutorials/a-settings-panel.md) (step 2 above)
- [Saving mod data](tutorials/saving-mod-data.md)
- [Reading the map](tutorials/reading-the-map.md)
- [Placing symbols with undo](tutorials/placing-symbols-with-undo.md)
- [Labels, paths and regions](tutorials/labels-paths-regions.md)
- [Reacting to map open and save](tutorials/reacting-to-map-open-and-save.md)
- [Exporting an image](tutorials/exporting-an-image.md)
- [Surviving Wonderdraft updates](tutorials/surviving-wonderdraft-updates.md)

## Reference

- **Cartouche:** [Cartouche](reference/cartouche/cartouche.md) (the loader node),
  [ModTool](reference/cartouche/mod-tool.md) (panels),
  [info](reference/cartouche/info.md) (what your mod receives),
  [mod.json](reference/cartouche/mod-json.md) (every field and error).
- **Wonderdraft:** [all classes](reference/wonderdraft/README.md), grouped by
  what they do, with every signal, property and method.
- [Node paths](reference/node-paths.md): where things are in the scene tree.
- [Engine classes](reference/engine-classes.md): classes Wonderdraft's own
  build of Godot adds.

## How to read the reference

- Each Wonderdraft class page follows the same layout: what it extends,
  the description, then signals, properties, constants, enums and methods.
  Every type links to its page, either here or in the
  [Godot 3.0 docs](https://docs.godotengine.org/en/3.0/classes/).
- Every description says either **verified** (with the date it was checked
  in a running Wonderdraft) or *untested*. Untested means the name and
  signature are certain, and what it does is our reading of it.
- Members starting with `_` are Wonderdraft's internals. They are left out
  of the reference, and may change in any update.
- The reference is for Wonderdraft 1.1.8.2.

## For AI agents

[llms.txt](../llms.txt) lists every page of this guide with a one-line
summary. [llms-full.txt](../llms-full.txt) holds the whole guide in one
file.

## Contributing to Cartouche

[Contributing](contributing.md): building Cartouche, the source layout, and
the tests.
