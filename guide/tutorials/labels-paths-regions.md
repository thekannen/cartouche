# Labels, paths and regions

Add text, roads and borders to the map from code, each as an undoable step.

## A label

```gdscript
func add_label(text, position, size, color):
	var labels = get_node("/root/global").canvas.label_tool
	labels.size = size
	labels.color = color
	var label = labels.create_label(position)
	labels.set_text(text)
	label.cache_data()
	return label
```

`create_label(position)` adds a label centred on `position`, styled from
the label tool's `size` and `color`, and records **one** undo step by
itself. `set_text` then sets its text.

> **Note:** Set `size` and `color` *before* `create_label`. Calling
> `set_size` or `set_color` afterwards records extra undo steps, so one
> Ctrl+Z would undo only the styling. They also change the tool's defaults
> for the user's next label.

> **Note:** `cache_data()` refreshes the label's saved copy of itself.
> Without it, undoing a later change to the label can bring back the text
> "LABEL".

> **Note:** Leave the font alone. Setting a font by name on a label once
> closed Wonderdraft; the label panel's font list is the safe way.

## Try it

This adds a red label in the middle of the open map. Connect it to a button, as
[Make it your own](../getting-started/make-it-your-own.md#3-put-a-tutorials-code-to-work)
shows:

```gdscript
func _on_label():
	var g = get_node("/root/global")
	if g.canvas == null:
		print("my-mod: open a map first")
		return
	add_label("Here be dragons", Vector2(g.map_width, g.map_height) / 2, 48, Color(0.7, 0.1, 0.1))
```

The next two functions work the same way. Their `points` is a list of places on
the map, such as `[Vector2(200, 200), Vector2(600, 300), Vector2(900, 800)]`, and
their style is a texture, such as `g.path_styles[0]` or `g.border_styles[0]`.

## A path

```gdscript
func add_path(points, style_texture, width, color):
	var canvas = get_node("/root/global").canvas
	var record = {
		"position": Vector2(0, 0),
		"points": var2str(points),
		"color": color,
		"style": style_texture.resource_path,
		"width": width,
		"roughness": 0.33,
		"noise_seed": randi(),
		"z_index": 0,
		"straight": false,
	}
	canvas.draw_path.load_path(record)
	var node = canvas.paths.get_child(canvas.paths.get_child_count() - 1)
	canvas.history.record_path_v2(node)
	return node
```

`load_path` takes a path as a saved map stores it: `points` is the text
form of an Array of `Vector2`, made with `var2str`. Wonderdraft adds its
own hand-drawn wobble, set by `roughness` and `noise_seed`.
`record_path_v2` then makes it undoable.

Path styles are the textures in `global.path_styles`; pass one of them.

> **Note:** `load_path` returns nothing. It adds the new path as the last
> child of the paths layer, which is why the code above takes the last
> child.

> **Note:** Don't drive the path drawing tool (`create_line`,
> `create_segment`) from code. It follows the real mouse pointer.

## A region

```gdscript
func add_region(points, color, border_texture):
	var canvas = get_node("/root/global").canvas
	var record = {
		"position": Vector2(0, 0),
		"points": var2str(points),
		"smoothing": 0,
		"color": Color(color.r, color.g, color.b, 1.0),
		"opacity": 0.5,
		"style": border_texture.resource_path,
		"width": 4,
		"z_index": 0,
	}
	var region = canvas.territory_tool.load_territory(record, null)
	canvas.history.record_create_territory(region)
	return region
```

`load_territory(record, null)` adds a region and gives it a new id; the
`null` asks for that. Region colours have full alpha; `opacity` sets how
see-through the fill is. Border styles are the textures in
`global.border_styles`.

> **Note:** Pass `null` as the id. `false` became the region's id instead
> of a fresh one.

Reference: [LabelTool](../reference/wonderdraft/LabelTool.md),
[DrawPath](../reference/wonderdraft/DrawPath.md),
[TerritoryTool](../reference/wonderdraft/TerritoryTool.md),
[History](../reference/wonderdraft/History.md).

Verified in Wonderdraft 1.1.8.2 on 2026-11-30:
- Labels: `create_label` recording one step, `set_text`, and styling from
  `size` and `color` first. Undo, redo, save and reopen.
- Paths: `load_path` with a saved-map record, `record_path_v2`, undo and
  redo, save and reopen.
- Regions: `load_territory` with a `null` id, `record_create_territory`,
  undo and redo.

Untested: taking the path node as the last child, `cache_data()` after
`create_label`, and this exact code run from a mod.
