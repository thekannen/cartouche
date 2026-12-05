# Engine classes

Classes Wonderdraft's own build of Godot 3.0 adds. Stock Godot's docs don't cover them.

## Description

Wonderdraft runs on a custom build of Godot 3.0. Its scripts use seven
classes that stock Godot 3.0.6 does not have. A mod can use them too,
because the mod runs inside that same engine. However:

- Wonderdraft's build reports no argument lists for these classes. Godot's
  `get_method_list()` gives names, with arguments shown as `arg0`, `arg1`, ...
- None of them is documented by their author. The shapes below are how
  Wonderdraft's own scripts use them, described in our words. Anything not
  marked verified is **untested** from a mod.
- A mod that names one of these classes cannot run in stock Godot, so
  Cartouche's fixture tests can't load it. Guard such code, or keep it in a
  script you load only inside Wonderdraft.

The undo records (`RecordSprites`, `RecordLabel`, `RecordMulti` and about
forty more) are not engine classes. They are inner classes of
Wonderdraft's history script; see [History](wonderdraft/History.md).

## Clipping

The landmass lasso uses it to cut out, move and paste a piece of the map.

- Made with `Clipping.new()`, with no arguments.
- Holds the lifted piece in `mask` (the landmass mask), `ground` (the
  ground colours) and `water_level`.
- `normalize()` tidies the piece after it has been filled in.
- Used by [LandmassLasso](wonderdraft/LandmassLasso.md). *untested from a mod*

## LabelEdit

The editable text control behind every map label. Each label on the map is
a `LabelEdit` node with a label script on it.

- Has alignment constants `LabelEdit.ALIGN_LEFT`, `ALIGN_CENTER` and
  `ALIGN_RIGHT`, used the way `Label`'s are.
- Make labels with the label tool's `create_label(position)` rather than by
  hand, so the map's undo and save systems know about them. See
  [LabelTool](wonderdraft/LabelTool.md).
- The node's size includes padding around the text, so measure the text
  rather than the node. *untested from a mod*

## Line2DBatch

Draws many separate line segments as one node. The grid tool uses it for
square and hex grids.

- Made with `Line2DBatch.new()`, then added as a child like any `Node2D`.
- Shares its drawing properties with `Line2D`: `default_color`,
  `start_width`, `end_width`, `texture`, `texture_mode`, `joint_mode`,
  `begin_cap_mode` and `end_cap_mode`.
- `add_line(from, to)` adds one segment; `clear_lines()` removes them all.
- Used by [GridTool](wonderdraft/GridTool.md). *untested from a mod*

## OsnNoise

OpenSimplex noise, which the land generator samples.

- Made with `OsnNoise.new()`.
- `set_seed(value)` picks the noise; `get_noise_2d(x, y)` samples it.
- Used by [WarlockPanel](wonderdraft/WarlockPanel.md), the generator's
  panel. *untested from a mod*

## OsnFractalNoise

Fractal (layered) noise built on an `OsnNoise` source.

- Made with `OsnFractalNoise.new()`, then given its source with
  `set_source_noise(noise)`.
- Shaped with `set_octaves`, `set_period`, `set_persistence` and
  `set_lacunarity`, as in Godot 3.1's `OpenSimplexNoise`.
- `get_noise_2d(x, y)` samples it.
- Used by [WarlockPanel](wonderdraft/WarlockPanel.md). *untested from a mod*

## PartialImageHistory

Keeps undo data for just the changed part of a large image, such as the
landmass mask or the water tint, rather than the whole image.

- Made with `PartialImageHistory.new(image)`, from the image before the
  change.
- The landmass and water layers make one when a brush stroke starts, and
  hand it to the history as part of an undo record.
- Prefer the layers' own paint methods, which record undo for you. See
  [Landmass](wonderdraft/Landmass.md) and [Water](wonderdraft/Water.md).
  *untested from a mod*

## Plexigon2D

A filled, outlined polygon node. Every region (territory) on the map is a
`Plexigon2D` with the territory script on it.

- Its shape is its `points`, set with `set_points(points)`.
- Make regions through the territory tool, so undo and saving know about
  them. See [Territory](wonderdraft/Territory.md) and
  [TerritoryTool](wonderdraft/TerritoryTool.md). Undo and redo of a region
  were verified live on 2026-11-30.

## Finding more

To list what one of these objects offers, ask it from your own mod. Use one
object at a time:

```gdscript
func _list_methods(object):
	for method in object.get_method_list():
		print(method["name"])
```
