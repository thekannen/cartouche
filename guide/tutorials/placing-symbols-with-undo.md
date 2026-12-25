# Placing symbols with undo

Add a symbol to the map from code, as one step the user can undo with Ctrl+Z.

## The recipe

```gdscript
func place_symbol(texture_path, position, radius):
	var g = get_node("/root/global")
	var common = get_node("/root/common")
	var canvas = g.canvas
	var record = {
		"texture": texture_path,
		"position": position,
		"rotation": 0.0,
		"scale": Vector2(1, 1),
		"z_index": 0,
		"offset": Vector2(0, 0),
		"radius": radius,
		"type": "symbol",
		"mirror": false,
		"sample": null,
		"custom_colors": null,
		"custom_color_mode": 0,
	}
	var node = canvas.paint_sprite.load_sprite(record)
	if node == null:
		return null
	var serialized = common.serialize_sprites([node])
	canvas.history.record_sprites(canvas.paint_sprite, serialized, false)
	if not g.is_modified:
		g.set_modified()
	return node
```

Four steps, all in one function:

1. **`load_sprite(record)`** on the symbol brush places one symbol. `record`
   has the same shape as one symbol in a saved map.
2. **`serialize_sprites([node])`** turns the new node into the form undo
   records keep.
3. **`record_sprites(brush, serialized, false)`** adds one undo step.
   `false` means "placed"; `true` would mean "erased".
4. **`set_modified()`** marks the map as changed, because `load_sprite`
   alone doesn't.

> **Note:** Leave `sample` as `null`. With `false`, the symbol is drawn solid
> black.

> **Note:** Keep all four steps in one function, and pass the serialized
> copies, not the node. Undo of a record that held the node itself was not
> tried.

> **Note:** Don't use `record_paint_sprites` for placing. It belongs to
> another feature, and undoing a placement recorded with it closed
> Wonderdraft.

## Choosing a texture

```gdscript
func first_texture_in_set(group, set_key):
	var lookup = get_node("/root/global").sprites_lookup
	if not lookup.has(group) or not lookup[group].has(set_key):
		return ""
	var textures = lookup[group][set_key]
	return textures[0].resource_path if textures.size() > 0 else ""
```

`global.sprites_lookup` holds every symbol texture Wonderdraft has loaded,
grouped as `symbols`, `trees` and `mountains`, then by set. A texture's
`resource_path` is what `record["texture"]` wants.

> **Note:** Use the textures Wonderdraft has already loaded, as above. Never
> list or read files out of Wonderdraft's pack yourself; that is not
> allowed. See [Rules for mods](../getting-started/rules.md).

## Try it

This puts one symbol in the middle of the open map. Connect it to a button, as
[Make it your own](../getting-started/make-it-your-own.md#3-put-a-tutorials-code-to-work)
shows, with both functions above in the same file:

```gdscript
func _on_place():
	var g = get_node("/root/global")
	if g.canvas == null:
		print("my-mod: open a map first")
		return
	var sets = g.sprites_lookup["symbols"].keys()
	var texture = first_texture_in_set("symbols", sets[0]) if sets.size() > 0 else ""
	if texture == "":
		print("my-mod: no symbols found")
		return
	place_symbol(texture, Vector2(g.map_width, g.map_height) / 2, 43)
```

To see the names of the sets, print them: `print(sets)`.

## Size and spacing

`radius` is the symbol's footprint for the brush's spacing. The symbol
picker's own value for a bridge was 43, for a large tree 95. Smaller is
fine for a one-off placement.

Rotation (radians), `scale` and `z_index` (the drawing layer) work as their
names say. `mirror` flips the symbol.

## Several at once

Place every node first, then serialize them all and record **one** step,
so one Ctrl+Z removes the batch:

```gdscript
func place_many(texture_path, positions, radius):
	var g = get_node("/root/global")
	var canvas = g.canvas
	var nodes = []
	for p in positions:
		var record = {"texture": texture_path, "position": p, "rotation": 0.0,
			"scale": Vector2(1, 1), "z_index": 0, "offset": Vector2(0, 0),
			"radius": radius, "type": "symbol", "mirror": false, "sample": null,
			"custom_colors": null, "custom_color_mode": 0}
		var node = canvas.paint_sprite.load_sprite(record)
		if node != null:
			nodes.append(node)
	if nodes.empty():
		return
	var serialized = get_node("/root/common").serialize_sprites(nodes)
	canvas.history.record_sprites(canvas.paint_sprite, serialized, false)
	if not g.is_modified:
		g.set_modified()
```

Reference: [SpriteBrush](../reference/wonderdraft/SpriteBrush.md),
[History](../reference/wonderdraft/History.md),
[Common](../reference/wonderdraft/Common.md).

Verified in Wonderdraft 1.1.8.2 on 2026-11-29, on a throwaway map: placing
with these four steps, undo removing the symbol, redo restoring it, and the
symbol surviving save and reopen. Rotation, scale, mirror and layer were
checked on 2026-11-29. A batch of 60 trees recorded once, removed by one
undo and restored by redo: 2026-11-30. This exact code, run from a mod, is
untested.
