# History

The undo stack for a map, reached as canvas.history; it is a plain object, not a node in the scene tree.

Extends: (none) · Script: `scripts/history.gd`

## Description

The undo stack for a map, reached as canvas.history; it is a plain object, not a node in the scene tree. Each record_ method adds one step, using one of the inner Record classes that hold what is needed to undo and redo that kind of edit. Mods that change the map call the matching record_ method so the edit can be undone; RecordMulti groups several records into one step.

## Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `records` | `[]` | The undo stack, oldest record first. *untested* |
| int | `undone_count` | `0` | How many records at the end of the stack are currently undone and can be redone. *untested* |
| int | `max_undos` | `10` | The most records kept, from the Undo Limit preference; 0 turns recording off. *untested* |
| [Canvas](Canvas.md) | `canvas` |  | The canvas this history belongs to. *untested* |

## Constants

| Name | Value | Description |
| --- | --- | --- |
| `Path` | *set in code* | The path script, used to rebuild path nodes when undoing or redoing. *untested* |

## Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `check_history()` | Makes room for a new record by dropping any undone records and the oldest entry at the limit. *untested* |
| void | `undo()` | Undoes the latest record, marks the map modified and updates the Undo and Redo buttons. *untested* |
| void | `redo()` | Redoes the latest undone record, marks the map modified and updates the buttons. *untested* |
| void | `clear()` | Empties the undo stack. *untested* |
| void | `update_buttons()` | Enables or disables the Undo and Redo buttons to match the stack. *untested* |
| void | `record_landmass_mask(landmass)` | Records a whole-land change as one step; use after replacing the land mask in one go. Takes the landmass. *untested* |
| void | `record_partial_landmass_mask(landmass, delta)` | Records a local land change, such as a brush stroke, given the landmass and the changed region. *untested* |
| void | `record_landmass_mask_invert()` | Records swapping land and water. *untested* |
| void | `record_landmass_ground(landmass)` | Records a whole ground-colour change for the landmass. *untested* |
| void | `record_partial_landmass_ground(landmass, delta)` | Records a local ground-colour change, given the landmass and the changed region. *untested* |
| void | `record_water_tint()` | Records a whole water colour tint change. *untested* |
| void | `record_partial_water_tint(delta)` | Records a local water tint change, given the changed region. *untested* |
| void | `record_freshwater_image(freshwater)` | Records a snapshot change of a freshwater image. *untested* |
| void | `record_water_level(landmass, old, new)` | Records a land generator water level change, from an old value to a new one. (verified: live 2026-11-30) |
| void | `record_coastal_fx_distance(landmass, old, new)` | Records a coastline effect distance change, from an old value to a new one. *untested* |
| void | `record_vignette_strength(old, new)` | Records a vignette strength change, from an old value to a new one. *untested* |
| void | `record_outline_blend(old, new)` | Records a land outline blend change, from an old value to a new one. *untested* |
| void | `record_sprites(paint_sprite, sprites, eraser)` | Records symbols placed (eraser false) or erased (eraser true); pass serialized sprites, not nodes. (verified: live 2026-11-29) |
| void | `record_paint_sprites(resampled_sprites)` | Records symbol colour re-sampling; it is not the record for placing symbols. *untested* |
| void | `record_modify_sprites(old, new)` | Records symbols replaced by edited copies, given the old and new serialized sprites. (verified: live 2026-11-30) |
| void | `record_move_sprites(sprites, delta)` | Records symbols moved by an offset. (verified: live 2026-11-30) |
| void | `record_sprites_merge(paint_sprite, mergees, merged)` | Records symbols merged into one image symbol, as a single step. *untested* |
| void | `record_clone_sprites(paint_sprite, cloned, moved, delta)` | Records cloned symbols and their move, as a single step. *untested* |
| void | `record_path(line)` | Records adding an older line-style path. *untested* |
| void | `record_path_v2(path)` | Records adding a path node, so undo removes it and redo rebuilds it. (verified: live 2026-11-30) |
| void | `record_mass_delete_paths_v2(paths)` | Records deleting several paths as a single step. *untested* |
| void | `record_modify_path(old, new)` | Records edited older line-style paths, given old and new data by id. *untested* |
| void | `record_modify_path_v2(old, new)` | Records edited paths, given old and new save data keyed by editor id. *untested* |
| void | `record_windrose(windrose)` | Records adding a compass rose. *untested* |
| void | `record_delete_windrose(windrose)` | Records deleting a compass rose. *untested* |
| void | `record_label(label)` | Records adding a label. *untested* |
| void | `record_delete_label(label)` | Records deleting a label. *untested* |
| void | `record_label_change(cache, label)` | Records a label edit, given the label's earlier saved data and the label. *untested* |
| void | `record_mass_delete_labels(labels)` | Records deleting several labels as a single step. *untested* |
| void | `record_mass_label_change(labels)` | Records edits to several labels as a single step. *untested* |
| void | `record_randomize_water(old, new)` | Records a randomized water texture offset and stain, given old and new values. *untested* |
| void | `record_water_hsv(old, new)` | Records a water hue, saturation and value change, given old and new dictionaries. (verified: live 2026-11-30) |
| void | `record_water_stain(old, new)` | Records a water stain amount change, from an old value to a new one. (verified: live 2026-11-30) |
| void | `record_water_texture(old, new)` | Records a water texture change, given old and new texture names. *untested* |
| void | `record_ground_texture(old, new)` | Records a ground texture change, given old and new texture names. *untested* |
| void | `record_coastline_style(old, new)` | Records a coastline style change, from an old style to a new one. *untested* |
| void | `record_coastline_color(old, new)` | Records a coastline colour change, from an old colour to a new one. *untested* |
| void | `record_landmass_outline_color(old, new)` | Records a land outline colour change, from an old colour to a new one. *untested* |
| void | `record_freshwater_color(old, new)` | Records a freshwater colour change, from an old colour to a new one. *untested* |
| void | `record_freshwater_outline_color(old, new)` | Records a freshwater outline colour change, from an old colour to a new one. *untested* |
| void | `record_move_object(object, old, new)` | Records moving one or more boxes or compass roses to a new position. *untested* |
| void | `record_delete_object(object)` | Records deleting a box or other node, so undo restores it. *untested* |
| void | `record_mass_delete_objects(objects)` | Records deleting several nodes as a single step. *untested* |
| void | `record_create_object(object)` | Records creating a box or other node, so undo removes it. (verified: live 2026-11-30) |
| void | `record_resize_object(object, old, new)` | Records resizing a Control, from an old rectangle to a new one. *untested* |
| void | `record_create_territory(t)` | Records adding a region, so undo removes it and redo rebuilds it. (verified: live 2026-11-30) |
| void | `record_delete_territory(id, data)` | Records deleting a region, given its id and saved data. *untested* |
| void | `record_edit_territory(id, old, new)` | Records editing a region, given its id and old and new saved data. *untested* |

## Inner classes

### History.RecordMulti

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `records` |  | The records that are undone and redone together. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Undoes every grouped record. *untested* |
| void | `redo()` | Redoes every grouped record. Use it to bundle several edits into one undo step. *untested* |

### History.RecordLandmassMask

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` |  | The landmass whose land mask changed. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `old` |  | The land mask before the change. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `new` |  | The land mask after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old land mask. *untested* |
| void | `redo()` | Restores the new land mask. Use it for edits that replace the whole mask at once. *untested* |

### History.RecordPartialLandmassMask

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` |  | The landmass whose land mask changed. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `stack` |  | The landmass's list of stored partial mask changes. *untested* |
| int | `bookmark` |  | The position of this record's change in the stack. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rolls the land mask back to before this change. *untested* |
| void | `redo()` | Reapplies this change to the land mask. Use it for brush strokes and other local land edits. *untested* |

### History.RecordLandmassMaskInvert

Extends: (none)

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Swaps land and water back and updates the Wizard panel's water level. *untested* |
| void | `redo()` | Swaps land and water again and updates the Wizard panel's water level. Has no stored data. *untested* |

### History.RecordLandmassGround

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` |  | The landmass whose ground colours changed. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `old` |  | The ground image before the change. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `new` |  | The ground image after the change. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `resampled_sprites` |  | Symbol colour samples that changed along with the ground, by symbol id, as old and new pairs. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old ground image and symbol colour samples. *untested* |
| void | `redo()` | Restores the new ground image and symbol colour samples. Use it for whole-ground changes. *untested* |

### History.RecordPartialLandmassGround

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` |  | The landmass whose ground colours changed. *untested* |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `stack` |  | The landmass's list of stored partial ground changes. *untested* |
| int | `bookmark` |  | The position of this record's change in the stack. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `resampled_sprites` |  | Symbol colour samples that changed along with the ground, by symbol id, as old and new pairs. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rolls the ground back to before this change and restores symbol colours. *untested* |
| void | `redo()` | Reapplies this ground change and symbol colours. Use it for ground brush strokes. *untested* |

### History.RecordWaterTint

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `old` |  | The water tint image before the change. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `new` |  | The water tint image after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old water tint image. *untested* |
| void | `redo()` | Restores the new water tint image. Use it for whole-tint changes. *untested* |

### History.RecordPartialWaterTint

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `stack` |  | The water's list of stored partial tint changes. *untested* |
| int | `bookmark` |  | The position of this record's change in the stack. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rolls the water tint back to before this change. *untested* |
| void | `redo()` | Reapplies this water tint change. Use it for water colour brush strokes. *untested* |

### History.RecordFreshwaterImage

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Object](https://docs.godotengine.org/en/3.0/classes/class_object.html) | `freshwater` |  | The freshwater object whose image changed. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `old` | *set in code* | The freshwater image before the change. *untested* |
| [Image](https://docs.godotengine.org/en/3.0/classes/class_image.html) | `new` | *set in code* | The freshwater image after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old freshwater image. *untested* |
| void | `redo()` | Restores the new freshwater image. *untested* |

### History.RecordWaterLevel

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` |  | The landmass the water level belongs to. *untested* |
| float | `old` |  | The water level before the change. *untested* |
| float | `new` |  | The water level after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the generator's water level back to the old value. *untested* |
| void | `redo()` | Sets the generator's water level to the new value. *untested* |

### History.RecordCoastalFXDistance

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Landmass](Landmass.md) | `landmass` |  | The landmass the setting belongs to. *untested* |
| float | `old` |  | The coastline effect distance before the change. *untested* |
| float | `new` |  | The coastline effect distance after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the coastline effect distance back. *untested* |
| void | `redo()` | Sets the coastline effect distance forward again. *untested* |

### History.RecordVignetteStrength

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| float | `old` |  | The vignette strength before the change. *untested* |
| float | `new` |  | The vignette strength after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the vignette strength back. *untested* |
| void | `redo()` | Sets the vignette strength forward again. *untested* |

### History.RecordOutlineBlend

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| float | `old` |  | The land outline blend before the change. *untested* |
| float | `new` |  | The land outline blend after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the land outline blend back. *untested* |
| void | `redo()` | Sets the land outline blend forward again. *untested* |

### History.RecordSprites

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [SpriteBrush](SpriteBrush.md) | `paint_sprite` |  | The symbol brush used to create and delete the symbols. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `sprites` |  | The serialized sprites that were placed or erased. *untested* |
| bool | `eraser` |  | True when the record is an erase, so undo brings the symbols back. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Reverses the action: removes placed symbols, or restores erased ones. *untested* |
| void | `redo()` | Repeats the action: places the symbols again, or erases them again. *untested* |
| void | `delete()` | Removes the recorded symbols from the map. *untested* |
| void | `create()` | Rebuilds the recorded symbols on the map from their serialized sprites. Use RecordSprites for symbols placed or erased. *untested* |

### History.RecordPaintSprites

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `resampled_sprites` |  | Symbol colour samples by symbol id, as old and new pairs. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old colour sample of each symbol. *untested* |
| void | `redo()` | Restores the new colour sample of each symbol. Use it only for colour re-sampling, never for placing symbols. *untested* |

### History.RecordModifySprites

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `old` |  | The serialized sprites before the edit. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `new` |  | The serialized sprites after the edit. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Replaces the edited symbols with their old versions. *untested* |
| void | `redo()` | Replaces the old symbols with their edited versions. Use it for rotate, scale, mirror and recolour edits. *untested* |
| void | `delete(sprites)` | Removes the given serialized sprites from the map. *untested* |
| void | `create(sprites)` | Rebuilds the given serialized sprites on the map. *untested* |

### History.RecordMoveSprites

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `delta` |  | The offset the symbols were moved by. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `ids` | `[]` | The editor ids of the moved symbols. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Moves the symbols back by the offset. *untested* |
| void | `redo()` | Moves the symbols forward by the offset. Use it for moves and nudges of symbols. *untested* |

### History.RecordPath

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [PoolByteArray](https://docs.godotengine.org/en/3.0/classes/class_poolbytearray.html) | `data` |  | The stored line-style path node. *untested* |
| int | `id` |  | The path's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Removes the path. *untested* |
| void | `redo()` | Restores the path from its stored data. This is the older Line2D path; new paths use RecordPathV2. *untested* |

### History.RecordPathV2

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The path's save data. *untested* |
| int | `id` |  | The path's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Removes the path. *untested* |
| void | `redo()` | Rebuilds the path from its save data. Use it for a path that was added. *untested* |

### History.RecordDeletePathV2

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The deleted path's save data. *untested* |
| int | `id` |  | The path's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rebuilds the deleted path from its save data. *untested* |
| void | `redo()` | Deletes the path again. Use it for a path that was removed. *untested* |

### History.RecordModifyPath

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old` | `{}` | Stored older-style paths before the edit, by editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `new` | `{}` | Stored older-style paths after the edit, by editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Swaps the edited paths back for their old versions. *untested* |
| void | `redo()` | Swaps in the edited paths. This is the older Line2D form; see RecordModifyPathV2. *untested* |

### History.RecordModifyPathV2

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old` | `{}` | Path save data before the edit, by editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `new` | `{}` | Path save data after the edit, by editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Swaps the edited paths back for their old versions. *untested* |
| void | `redo()` | Swaps in the edited paths. Use it for path edits such as moves, restyles and reshapes. *untested* |

### History.RecordWindrose

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The compass rose's save data. *untested* |
| int | `id` |  | The compass rose's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Removes the compass rose. *untested* |
| void | `redo()` | Rebuilds the compass rose from its save data. Use it for a rose that was placed. *untested* |

### History.RecordDeleteWindrose

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The deleted compass rose's save data. *untested* |
| int | `id` |  | The compass rose's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rebuilds the deleted compass rose. *untested* |
| void | `redo()` | Deletes the compass rose again. Use it for a rose that was removed. *untested* |

### History.RecordLabel

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The label's editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The label's save data, filled in when the record is first undone. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Removes the label, keeping its data for redo. *untested* |
| void | `redo()` | Rebuilds the label from the kept data. Use it for a label that was added. *untested* |

### History.RecordDeleteLabel

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The label's editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The deleted label's save data. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rebuilds the deleted label. *untested* |
| void | `redo()` | Deletes the label again. Use it for a label that was removed. *untested* |

### History.RecordLabelChange

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old` |  | The label's save data before the edit. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `new` |  | The label's save data after the edit. *untested* |
| int | `id` |  | The label's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Loads the old data back into the label. *untested* |
| void | `redo()` | Loads the new data into the label. Use it for text, font, colour and position edits of one label. *untested* |

### History.RecordRandomizeWater

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old` |  | The water offset, flips and stain before randomizing. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `new` |  | The water offset, flips and stain after randomizing. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old water texture offset, flips and stain. *untested* |
| void | `redo()` | Restores the new water texture offset, flips and stain. *untested* |

### History.RecordWaterHSV

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old` |  | The water hue, saturation and value before the change, keyed h, s and v. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `new` |  | The water hue, saturation and value after the change, keyed h, s and v. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the water hue, saturation and value back. *untested* |
| void | `redo()` | Sets the water hue, saturation and value forward again. *untested* |

### History.RecordWaterStain

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| float | `old` |  | The water stain amount before the change. *untested* |
| float | `new` |  | The water stain amount after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the water stain back. *untested* |
| void | `redo()` | Sets the water stain forward again. *untested* |

### History.RecordWaterTexture

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `old` |  | The water texture name before the change. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `new` |  | The water texture name after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Switches back to the old water texture. *untested* |
| void | `redo()` | Switches to the new water texture. *untested* |

### History.RecordGroundTexture

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `old` |  | The ground texture name before the change. *untested* |
| [String](https://docs.godotengine.org/en/3.0/classes/class_string.html) | `new` |  | The ground texture name after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Switches back to the old ground texture. *untested* |
| void | `redo()` | Switches to the new ground texture. *untested* |

### History.RecordCoastlineStyle

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `old` |  | The coastline style before the change. *untested* |
| int | `new` |  | The coastline style after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Switches back to the old coastline style. *untested* |
| void | `redo()` | Switches to the new coastline style. *untested* |

### History.RecordCoastlineColor

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `old` |  | The coastline colour before the change. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `new` |  | The coastline colour after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the old coastline colour. *untested* |
| void | `redo()` | Sets the new coastline colour. *untested* |

### History.RecordLandmassOutlineColor

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `old` |  | The land outline colour before the change. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `new` |  | The land outline colour after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the old land outline colour. *untested* |
| void | `redo()` | Sets the new land outline colour. *untested* |

### History.RecordFreshwaterColor

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `old` |  | The freshwater colour before the change. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `new` |  | The freshwater colour after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the old freshwater colour. *untested* |
| void | `redo()` | Sets the new freshwater colour. *untested* |

### History.RecordFreshwaterOutlineColor

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `old` |  | The freshwater outline colour before the change. *untested* |
| [Color](https://docs.godotengine.org/en/3.0/classes/class_color.html) | `new` |  | The freshwater outline colour after the change. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Sets the old freshwater outline colour. *untested* |
| void | `redo()` | Sets the new freshwater outline colour. *untested* |

### History.RecordMoveObject

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `old` |  | The position the objects had before the move. *untested* |
| [Vector2](https://docs.godotengine.org/en/3.0/classes/class_vector2.html) | `new` |  | The position the objects have after the move. *untested* |
| [Array](https://docs.godotengine.org/en/3.0/classes/class_array.html) | `ids` | `[]` | The editor ids of the moved objects. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Puts the objects back at the old position. *untested* |
| void | `redo()` | Puts the objects at the new position. Use it for moving a box or compass rose. *untested* |

### History.RecordDeleteObject

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `parent` |  | The node the deleted objects belonged to. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` | `{}` | The stored deleted nodes, by editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the deleted nodes under their parent. *untested* |
| void | `redo()` | Deletes the nodes again. Use it for deleting boxes and similar nodes. *untested* |

### History.RecordCreateObject

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The created node's editor id. *untested* |
| [Node](https://docs.godotengine.org/en/3.0/classes/class_node.html) | `parent` |  | The node the new object was added to. *untested* |
| [PoolByteArray](https://docs.godotengine.org/en/3.0/classes/class_poolbytearray.html) | `data` |  | The stored copy of the created node. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Removes the created node. *untested* |
| void | `redo()` | Restores the node from its stored copy. Use it for creating boxes and similar nodes. *untested* |

### History.RecordResizeObject

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `old` |  | The position and size before the resize. *untested* |
| [Rect2](https://docs.godotengine.org/en/3.0/classes/class_rect2.html) | `new` |  | The position and size after the resize. *untested* |
| int | `id` |  | The resized Control's editor id. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Restores the old position and size. *untested* |
| void | `redo()` | Applies the new position and size. Use it for resizing a Control such as a box. *untested* |

### History.RecordCreateTerritory

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The region's editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The region's save data. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Removes the region, clearing the region tool's selection if needed. *untested* |
| void | `redo()` | Rebuilds the region from its save data. Use it for a region that was added. *untested* |

### History.RecordDeleteTerritory

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The region's editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `data` |  | The deleted region's save data. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rebuilds the deleted region. *untested* |
| void | `redo()` | Deletes the region again. Use it for a region that was removed. *untested* |

### History.RecordEditTerritory

Extends: (none)

#### Properties

| Type | Name | Default | Description |
| --- | --- | --- | --- |
| int | `id` |  | The region's editor id. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `old` |  | The region's save data before the edit. *untested* |
| [Dictionary](https://docs.godotengine.org/en/3.0/classes/class_dictionary.html) | `new` |  | The region's save data after the edit. *untested* |

#### Methods

| Returns | Signature | Description |
| --- | --- | --- |
| void | `undo()` | Rebuilds the region from its old data. *untested* |
| void | `redo()` | Rebuilds the region from its new data. Use it for style, colour, width and point edits. *untested* |

## Notes

Tutorials: [Placing symbols with undo](../../tutorials/placing-symbols-with-undo.md), [Labels, paths and regions](../../tutorials/labels-paths-regions.md).

---

*Generated from Wonderdraft 1.1.8.2. Descriptions are ours; each says whether it was verified, and how. Names and signatures can change in any Wonderdraft update.*
