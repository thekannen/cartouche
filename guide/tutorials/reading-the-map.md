# Reading the map

Find out what map is open, how big it is, and what is on it.

To use the functions on this page, copy them into your `main.gd` and call them
from something, such as a button.
[Make it your own](../getting-started/make-it-your-own.md#3-put-a-tutorials-code-to-work)
does that with the first one.

## Wonderdraft's globals

```gdscript
func _global():
	return get_node("/root/global") if has_node("/root/global") else null


func describe_map():
	var g = _global()
	if g == null or g.canvas == null:
		return "no map open"
	return "%s, %d x %d, %s" % [
		g.map_file_path if g.map_file_path != null else "unsaved map",
		g.map_width, g.map_height,
		"changed" if g.is_modified else "saved"]
```

`/root/global` is Wonderdraft's own autoload ([Global](../reference/wonderdraft/Global.md)).
It holds the open map's state:

| Property | What it tells you |
| --- | --- |
| `map_file_path` | The map's file, or `null` for a new map not yet saved. |
| `is_modified` | `true` when there are unsaved changes. |
| `map_width`, `map_height` | The map's size in pixels. |
| `is_saving`, `is_exporting`, `is_generating` | Work in progress. Wait until they're `false` before changing the map. |
| `canvas` | The open map's [Canvas](../reference/wonderdraft/Canvas.md). |

## The canvas and its layers

```gdscript
func count_symbols():
	var canvas = _global().canvas
	return canvas.sprites.get_child_count()
```

The canvas keeps each layer and tool in a property: `sprites` (symbols),
`paths`, `labels`, `water`, `landmass`, `history` and more. Prefer these
properties to spelling out node paths. See
[Node paths](../reference/node-paths.md).

## Listing symbols

```gdscript
func list_symbols():
	var out = []
	for node in _global().canvas.sprites.get_children():
		out.append({"position": node.position, "layer": node.z_index})
	return out
```

Each symbol is a [LandSprite](../reference/wonderdraft/LandSprite.md) node.
Its drawing layer is its `z_index`.

> **Note:** A symbol node also has a property named `layer`. That is its
> kind (symbol, tree or mountain) as a bit mask, not its drawing layer.

## A picture of the map

```gdscript
func map_image():
	var canvas = _global().canvas
	var image = canvas.get_viewport().get_texture().get_data()
	image.flip_y()
	return image
```

The map draws in its own viewport, so its texture is the map view without
Wonderdraft's panels. Godot 3.0 reads it back upside down; `flip_y()`
fixes that. It shows what is on screen at the current zoom. For a
full-size picture, use [Wonderdraft's export](exporting-an-image.md).

Verified in Wonderdraft 1.1.8.2:
- `map_file_path`, `is_modified` and the canvas layers: 2026-11-29.
- The map view's image, read back and flipped: 2026-11-30.
- Symbol `z_index` against `layer`: read 2026-11-29.

The functions on this page, run from a mod, are untested.
